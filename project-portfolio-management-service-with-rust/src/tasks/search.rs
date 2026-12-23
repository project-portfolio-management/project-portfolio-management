//! `search_reindex` task — rebuild the Tantivy index from Postgres.
//!
//! The database is the source of truth and the index is a derived
//! artifact ([`crate::search`]), so it must be reconstructible from
//! scratch. This is the repair path for every way the two can diverge:
//! a fresh deployment whose index directory is empty, an index lost with
//! an ephemeral disk, a write whose best-effort indexing failed, or a
//! schema change to the indexed field set.
//!
//! The service holds the index for as long as it runs, so **stop it before the task**. Without that, remove the file
//! `complete` from the index directory and restart the service: it then fills the index while it serves.
//!
//! ```text
//! cargo run -- task search_reindex            # rebuild everything
//! cargo run -- task search_reindex batch:1000 # tune the page size
//! ```

use crate::prelude::*;

use crate::models::_entities::plans;
use crate::search::SearchEngine;
use std::collections::HashMap;

/// Rows fetched per page when replaying the table. Bounds peak memory:
/// a reindex must not need the whole table resident.
pub const DEFAULT_BATCH: u64 = 500;

/// Counts from one rebuild pass.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ReindexReport {
    /// Rows read from the database.
    pub scanned: usize,
    /// Rows written to the index.
    pub indexed: usize,
    /// Rows skipped because their stored payload would not deserialize.
    pub skipped: usize,
}

/// Rebuild the index from every active row, oldest first.
///
/// Clears first, so a record deleted while the index was stale does not
/// survive the rebuild — the point of a rebuild is that the result
/// depends only on the database, never on what the index held before.
///
/// A row whose payload will not deserialize is **skipped and counted**,
/// not fatal: one corrupt row must not stop the other 99 999 from being
/// searchable.
///
/// The index is marked complete only at the end, so a rebuild that is
/// interrupted is finished at the next start ([`reindex_if_incomplete`]).
///
/// # Errors
///
/// When the index is unavailable or a database page cannot be read.
pub async fn reindex(ctx: &AppContext, batch: u64) -> Result<ReindexReport> {
    let engine = crate::search::engine().ok_or_else(|| {
        Error::string(
            "search index unavailable: stop the service first (it holds the index while it runs), or check \
             PROJECT_PORTFOLIO_MANAGEMENT_SEARCH_INDEX_PATH",
        )
    })?;
    engine.set_complete(false)?;
    engine.clear()?;
    let report = fill(ctx, engine, batch).await?;
    engine.set_complete(true)?;
    Ok(report)
}

/// Write every active row into the index, oldest first, without clearing it first.
async fn fill(ctx: &AppContext, engine: &SearchEngine, batch: u64) -> Result<ReindexReport> {
    let mut report = ReindexReport::default();
    // Page by page rather than all at once: the table can be far larger than the process's memory budget. A page is
    // `LIMIT`/`OFFSET` in id order, as the paginator read it before SQ-1, until a page comes back empty.
    let size = i64::try_from(batch.max(1)).unwrap_or(i64::MAX);
    let mut page: i64 = 0;
    // An offset past `i64` is past the last row: there is no further page.
    while let Some(offset) = size.checked_mul(page) {
        let rows: Vec<plans::Model> = sqlx::query_as(
            "SELECT * FROM plans WHERE deleted_at IS NULL ORDER BY id ASC LIMIT $1 OFFSET $2",
        )
        .bind(size)
        .bind(offset)
        .fetch_all(crate::db::pool(ctx))
        .await?;
        if rows.is_empty() {
            break;
        }
        page += 1;
        for row in &rows {
            report.scanned += 1;
            if index_row(engine, row)? {
                report.indexed += 1;
            } else {
                report.skipped += 1;
            }
        }
        again_if_changed(ctx, engine, rows).await?;
    }
    tracing::info!(
        scanned = report.scanned,
        indexed = report.indexed,
        skipped = report.skipped,
        "search reindex complete"
    );
    Ok(report)
}

/// Index one row; `false` when its payload is unreadable.
fn index_row(engine: &SearchEngine, row: &plans::Model) -> Result<bool> {
    match row.to_plan() {
        Ok(plan) => engine.index_plan(row.pid, &plan).map(|()| true),
        Err(err) => {
            tracing::error!(pid = %row.pid, error = %err, "reindex: unreadable payload; skipped");
            Ok(false)
        }
    }
}

/// The service writes while its start rebuilds, and a row read before a change and indexed after it would leave the old
/// text in the index. So the rows are read again after they are indexed, until they are what was indexed: a change
/// committed later than that reaches the index by itself, after this.
async fn again_if_changed(
    ctx: &AppContext,
    engine: &SearchEngine,
    mut indexed: Vec<plans::Model>,
) -> Result<()> {
    while !indexed.is_empty() {
        let ids: Vec<_> = indexed.iter().map(|row| row.id).collect();
        let now: Vec<plans::Model> =
            sqlx::query_as("SELECT * FROM plans WHERE id = ANY($1) AND deleted_at IS NULL")
                .bind(ids)
                .fetch_all(crate::db::pool(ctx))
                .await?;
        let before: HashMap<_, _> = indexed.iter().map(|row| (row.id, &row.data)).collect();
        let changed: Vec<plans::Model> = now
            .into_iter()
            .filter(|row| before.get(&row.id) != Some(&&row.data))
            .collect();
        for row in &changed {
            index_row(engine, row)?;
        }
        indexed = changed;
    }
    Ok(())
}

/// Environment switch for the boot-time rebuild ([`boot_reindex_enabled`]).
pub const BOOT_REINDEX_ENV: &str = "PROJECT_PORTFOLIO_MANAGEMENT_SEARCH_BOOT_REINDEX";

/// Whether the boot-time rebuild is enabled. Default **on**, because the
/// failure it prevents (a live deployment serving empty search results
/// after an upgrade or a lost volume) is silent. An operator with a very
/// large table can set the variable to a falsy value and rebuild by hand
/// instead.
#[must_use]
pub fn boot_reindex_enabled() -> bool {
    boot_reindex_enabled_for(std::env::var(BOOT_REINDEX_ENV).ok().as_deref())
}

/// The pure decision behind [`boot_reindex_enabled`]: unset ⇒ on, and
/// only an explicitly falsy spelling turns it off.
#[must_use]
fn boot_reindex_enabled_for(value: Option<&str>) -> bool {
    value.is_none_or(|v| {
        !matches!(
            v.trim().to_ascii_lowercase().as_str(),
            "0" | "false" | "no" | "off"
        )
    })
}

/// Fill the index at the start of the service, **only if it is not known to be complete** or is empty while the table
/// is not: the upgrade path for a service whose records predate the index, for an index directory that did not survive a
/// restart, and for a rebuild that a restart interrupted (AU-137). An index built before completeness was recorded is
/// filled once. What the index holds already stays, so search finds no less meanwhile; a document of a deleted plan
/// that stays with it resolves to nothing.
///
/// Returns `None` when no rebuild was needed (or possible), so a caller
/// — and a test — can tell "skipped" from "rebuilt nothing".
///
/// # Errors
///
/// When the row count fails, or the rebuild itself does.
pub async fn reindex_if_incomplete(ctx: &AppContext) -> Result<Option<ReindexReport>> {
    let Some(engine) = crate::search::engine() else {
        // The error was already logged at engine init; nothing to rebuild
        // into.
        return Ok(None);
    };
    let complete = engine.is_complete();
    if complete && engine.stats()?.num_docs > 0 {
        return Ok(None);
    }
    let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM plans WHERE deleted_at IS NULL")
        .fetch_one(crate::db::pool(ctx))
        .await?;
    // An empty index over an empty table is the normal fresh-install
    // case, not a rebuild. Every plan from here on is indexed as it is written.
    if rows == 0 {
        if !complete {
            engine.set_complete(true)?;
        }
        return Ok(None);
    }
    tracing::info!(
        rows,
        "the search index is empty or was not completed; reindexing"
    );
    engine.set_complete(false)?;
    let report = fill(ctx, engine, DEFAULT_BATCH).await?;
    engine.set_complete(true)?;
    Ok(Some(report))
}

/// Run [`reindex_if_incomplete`] in the background, so boot is not blocked by
/// a rebuild proportional to table size. Failures are logged, never
/// fatal — a service that cannot rebuild its index should still serve
/// everything else.
pub fn spawn_reindex_if_incomplete(ctx: AppContext) {
    if !boot_reindex_enabled() {
        tracing::debug!("boot reindex disabled by {BOOT_REINDEX_ENV}");
        return;
    }
    tokio::spawn(async move {
        if let Err(err) = reindex_if_incomplete(&ctx).await {
            tracing::error!(error = %err, "boot reindex failed; the next start tries again");
        }
    });
}

/// The `search_reindex` CLI task.
pub struct SearchReindex;

#[async_trait]
impl Task for SearchReindex {
    /// Task metadata (name + one-line description) for the command line.
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "search_reindex".to_string(),
            detail: "Rebuild the full-text search index from the database. Args: [batch:<rows-per-page>]."
                .to_string(),
        }
    }

    /// Rebuild the index and print the resulting counts.
    ///
    /// # Errors
    ///
    /// When `batch:` is not a positive integer, the index is
    /// unavailable, or a database read fails.
    async fn run(&self, ctx: &AppContext, vars: &task::Vars) -> Result<()> {
        let batch = match vars.cli.get("batch") {
            Some(raw) => raw
                .parse::<u64>()
                .map_err(|e| Error::string(&format!("batch must be a positive integer: {e}")))?,
            None => DEFAULT_BATCH,
        };
        let report = reindex(ctx, batch).await?;
        println!(
            "reindexed {} of {} plans ({} skipped)",
            report.indexed, report.scanned, report.skipped
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh report is all zeros, so a rebuild that indexes nothing is
    /// distinguishable from one that was never run.
    #[test]
    fn report_starts_empty() {
        let report = ReindexReport::default();
        assert_eq!(report.scanned, 0);
        assert_eq!(report.indexed, 0);
        assert_eq!(report.skipped, 0);
    }

    /// The task advertises the name operators type.
    #[test]
    fn task_is_named_search_reindex() {
        assert_eq!(SearchReindex.task().name, "search_reindex");
    }

    /// The boot rebuild is on unless explicitly switched off, and only
    /// the falsy spellings switch it off — a stray value must not
    /// silently disable the self-heal.
    #[test]
    fn boot_reindex_defaults_on() {
        assert!(boot_reindex_enabled_for(None));
        for on in ["1", "true", "yes", "on", "", "junk"] {
            assert!(boot_reindex_enabled_for(Some(on)), "value {on:?}");
        }
        for off in ["0", "false", "no", "off", " OFF "] {
            assert!(!boot_reindex_enabled_for(Some(off)), "value {off:?}");
        }
    }
}
