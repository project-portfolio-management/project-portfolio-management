//! `search_reindex` task — rebuild the Tantivy index from Postgres.
//!
//! The database is the source of truth and the index is a derived
//! artifact ([`crate::search`]), so it must be reconstructible from
//! scratch. This is the repair path for every way the two can diverge:
//! a fresh deployment whose index directory is empty, an index lost with
//! an ephemeral disk, or a schema change to the indexed field set.
//!
//! While the service runs, a [`Follower`](crate::tasks::search::Follower) writes what else changed: the plans saved through another replica, and those
//! whose own write to the index failed (AU-190).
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
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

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
    engine.set_complete(None)?;
    blocking(|| engine.clear()).await?;
    fill(ctx, engine, batch).await
}

/// Run a write to the index on the blocking pool: it ends in a commit (an fsync), and the service answers meanwhile.
async fn blocking<T: Send + 'static>(
    write: impl FnOnce() -> Result<T> + Send + 'static,
) -> Result<T> {
    tokio::task::spawn_blocking(write)
        .await
        .map_err(|e| Error::string(&format!("the index write did not finish: {e}")))?
}

/// Write every active row into the index, oldest first, without clearing it first, take out every deleted one, and mark the index complete
/// up to the changes made before the fill began. The plans are those there at the start: one created later is indexed as it is
/// saved, and by the [`Follower`], so that the fill ends however many are.
async fn fill(
    ctx: &AppContext,
    engine: &'static SearchEngine,
    batch: u64,
) -> Result<ReindexReport> {
    let (through, _) = horizon(ctx).await?;
    let mut report = ReindexReport::default();
    // Page by page rather than all at once: the table can be far larger than the process's memory budget. A page begins
    // after the last id of the one before, so that a plan deleted meanwhile moves no other past the reader.
    let size = i64::try_from(batch.max(1)).unwrap_or(i64::MAX);
    let mut after = 0_i64;
    let last_at_start: i64 = sqlx::query_scalar("SELECT coalesce(max(id), 0) FROM plans")
        .fetch_one(crate::db::pool(ctx))
        .await?;
    while after < last_at_start {
        let rows: Vec<plans::Model> = sqlx::query_as(
            "SELECT * FROM plans WHERE id > $1 AND id <= $2 ORDER BY id ASC LIMIT $3",
        )
        .bind(after)
        .bind(last_at_start)
        .bind(size)
        .fetch_all(crate::db::pool(ctx))
        .await?;
        let Some(last) = rows.last() else {
            break;
        };
        after = last.id;
        let active = rows.iter().filter(|row| row.deleted_at.is_none()).count();
        let (rows, indexed) = index_rows(engine, rows).await?;
        report.scanned += active;
        report.indexed += indexed;
        report.skipped += active - indexed;
        again_if_changed(ctx, engine, rows).await?;
    }
    blocking(move || engine.set_complete(Some(through))).await?;
    tracing::info!(
        scanned = report.scanned,
        indexed = report.indexed,
        skipped = report.skipped,
        "search reindex complete"
    );
    Ok(report)
}

/// Index a page of rows in one commit, and take out those of deleted plans; the rows again, and how many were indexed.
async fn index_rows(
    engine: &'static SearchEngine,
    rows: Vec<plans::Model>,
) -> Result<(Vec<plans::Model>, usize)> {
    blocking(move || {
        let mut plans = Vec::with_capacity(rows.len());
        for row in &rows {
            if row.deleted_at.is_some() {
                plans.push((row.pid, None));
                continue;
            }
            match row.to_plan() {
                Ok(plan) => plans.push((row.pid, Some(plan))),
                Err(err) => {
                    tracing::error!(pid = %row.pid, error = %err, "reindex: unreadable payload; skipped");
                }
            }
        }
        engine.write_plans(plans.iter().map(|(pid, plan)| (*pid, plan.as_ref())))?;
        let indexed = plans.iter().filter(|(_, plan)| plan.is_some()).count();
        Ok((rows, indexed))
    })
    .await
}

/// The service writes meanwhile, and a row read before a change and indexed after it would leave the old text in the index.
/// So the rows are read again after they are indexed, and those that changed are written. Once: a plan can be changed for
/// ever, and what changes after this has a number that the next look finds.
async fn again_if_changed(
    ctx: &AppContext,
    engine: &'static SearchEngine,
    indexed: Vec<plans::Model>,
) -> Result<()> {
    let ids: Vec<_> = indexed.iter().map(|row| row.id).collect();
    let now: Vec<plans::Model> = sqlx::query_as("SELECT * FROM plans WHERE id = ANY($1)")
        .bind(ids)
        .fetch_all(crate::db::pool(ctx))
        .await?;
    let before: HashMap<_, _> = indexed
        .iter()
        .map(|row| (row.id, (&row.data, row.deleted_at)))
        .collect();
    let changed: Vec<plans::Model> = now
        .into_iter()
        .filter(|row| before.get(&row.id) != Some(&(&row.data, row.deleted_at)))
        .collect();
    if !changed.is_empty() {
        index_rows(engine, changed).await?;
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
/// filled once, and so is one that is ahead of the database, which is then another database. What the index holds already stays until its row is read, so search finds no less meanwhile.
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
    let (through, _) = horizon(ctx).await?;
    let complete = engine.complete_through().is_some_and(|to| to <= through);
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
            engine.set_complete(Some(through))?;
        }
        return Ok(None);
    }
    tracing::info!(
        rows,
        "the search index is empty or was not completed; reindexing"
    );
    engine.set_complete(None)?;
    Ok(Some(fill(ctx, engine, DEFAULT_BATCH).await?))
}

/// The oldest transaction that is still under way, or the next one to begin, and the next one to begin. Every transaction
/// before the first has ended, so a read made after this sees all that they wrote.
async fn horizon(ctx: &AppContext) -> Result<(i64, i64)> {
    Ok(sqlx::query_as(
        "SELECT pg_snapshot_xmin(now)::text::bigint, pg_snapshot_xmax(now)::text::bigint
         FROM pg_current_snapshot() AS now",
    )
    .fetch_one(crate::db::pool(ctx))
    .await?)
}

/// Writes to an index the changes of plans that it has not got (AU-190): those made through another replica, and those whose
/// own write to the index failed or was cut off by a crash.
///
/// Each plan has the number of the transaction that last wrote it (`plans.changed_in`, set by a trigger). A transaction can
/// commit after one with a higher number, so a look reads again from the oldest one that was still under way at the look
/// before, and passes over what it read then.
pub struct Follower {
    /// The index to write to.
    engine: &'static SearchEngine,
    /// Every change made before this transaction is in the index.
    through: i64,
    /// The plans already read that were written by this transaction or a later one: id, and transaction.
    seen: HashMap<i64, i64>,
    /// The plans to read again because a request of this process wrote them ([`SearchEngine::write_own`]).
    own: HashSet<Uuid>,
}

impl Follower {
    /// Follow from where the index says it is complete; an index that does not say is followed from now.
    ///
    /// # Errors
    ///
    /// When the database cannot be read.
    pub async fn start(ctx: &AppContext, engine: &'static SearchEngine) -> Result<Self> {
        let through = match engine.complete_through() {
            Some(through) => through,
            None => horizon(ctx).await?.0,
        };
        engine.remember_own_writes(true);
        Ok(Self {
            engine,
            through,
            seen: HashMap::new(),
            own: HashSet::new(),
        })
    }

    /// Write every change made since the last look; how many plans were written. After an error the next look begins at
    /// the same place. A database whose transactions are behind the index is another one, or an older copy of it: the index
    /// is then marked as not complete, and followed from now.
    ///
    /// # Errors
    ///
    /// When the database cannot be read or the index cannot be written.
    pub async fn look(&mut self, ctx: &AppContext) -> Result<usize> {
        let (settled, end) = horizon(ctx).await?;
        if settled < self.through {
            tracing::warn!(
                "the database is behind the search index: it is another one, or an older copy of it; the index is to be filled"
            );
            let engine = self.engine;
            blocking(move || engine.set_complete(None)).await?;
            self.through = settled;
            self.seen.clear();
        }
        self.own.extend(self.engine.take_own_writes());
        let mut seen = HashMap::new();
        let mut written = 0;
        // Ids begin at 1, so this is before the first plan of the transaction.
        let mut after = (self.through, 0_i64);
        loop {
            // What is written after this look began is for the next one, so that this one ends; and a number that is not
            // handed out yet came with a backup of another server, and says nothing. The order names the
            // table's column, not the one selected, which no index has.
            let page: Vec<(i64, i64)> = sqlx::query_as(
                "SELECT id, changed_in::text::bigint FROM plans
                 WHERE (changed_in, id) > ($1::bigint::text::xid8, $2)
                   AND changed_in < $3::bigint::text::xid8
                 ORDER BY plans.changed_in, id LIMIT $4",
            )
            .bind(after.0)
            .bind(after.1)
            .bind(end)
            .bind(i64::try_from(DEFAULT_BATCH).unwrap_or(i64::MAX))
            .fetch_all(crate::db::pool(ctx))
            .await?;
            let Some(&(id, changed)) = page.last() else {
                break;
            };
            after = (changed, id);
            let new: Vec<i64> = page
                .iter()
                .filter(|(id, changed)| self.seen.get(id) != Some(changed))
                .map(|(id, _)| *id)
                .collect();
            if !new.is_empty() {
                let rows: Vec<plans::Model> =
                    sqlx::query_as("SELECT * FROM plans WHERE id = ANY($1)")
                        .bind(new)
                        .fetch_all(crate::db::pool(ctx))
                        .await?;
                written += self.write(ctx, rows).await?;
            }
            seen.extend(page.into_iter().filter(|(_, changed)| *changed >= settled));
        }
        let own: Vec<Uuid> = self.own.iter().copied().collect();
        for pids in own.chunks(usize::try_from(DEFAULT_BATCH).unwrap_or(usize::MAX)) {
            let rows = sqlx::query_as("SELECT * FROM plans WHERE pid = ANY($1)")
                .bind(pids.to_vec())
                .fetch_all(crate::db::pool(ctx))
                .await?;
            written += self.write(ctx, rows).await?;
        }
        self.own.clear();
        self.through = settled;
        self.seen = seen;
        // An index that is not known to hold every plan is not marked by this.
        if written > 0 && self.engine.complete_through().is_some() {
            let engine = self.engine;
            blocking(move || engine.set_complete(Some(settled))).await?;
        }
        Ok(written)
    }

    /// Write rows read in this look; how many.
    async fn write(&mut self, ctx: &AppContext, rows: Vec<plans::Model>) -> Result<usize> {
        let (rows, _) = index_rows(self.engine, rows).await?;
        let written = rows.len();
        for row in &rows {
            self.own.remove(&row.pid);
        }
        again_if_changed(ctx, self.engine, rows).await?;
        Ok(written)
    }
}

/// How often the changes are looked for, in seconds; `0` turns it off.
pub const FOLLOW_ENV: &str = "PROJECT_PORTFOLIO_MANAGEMENT_SEARCH_FOLLOW_SECS";

/// The seconds between two looks when [`FOLLOW_ENV`] is not set.
const FOLLOW_SECS: u64 = 15;

/// The time between two looks, or `None` when they are off. `crate::settings` has refused a value that is no number.
fn follow_every(value: Option<&str>) -> Option<std::time::Duration> {
    let secs = value
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(FOLLOW_SECS);
    (secs > 0).then(|| std::time::Duration::from_secs(secs))
}

/// In the background, so that boot is not held up: fill the index if it needs it ([`reindex_if_incomplete`]), then write the
/// changes made since it was complete, and go on looking for changes. A fill that failed is tried again before the next look. With the looks turned off the start still catches up;
/// with the boot rebuild off too, nothing is done. Failures are logged, never fatal — a service that cannot write its index
/// should still serve everything else.
pub fn spawn(ctx: AppContext) {
    let every = follow_every(std::env::var(FOLLOW_ENV).ok().as_deref());
    let boot = boot_reindex_enabled();
    if every.is_none() && !boot {
        tracing::debug!(
            "the search index is not kept up: {BOOT_REINDEX_ENV} and {FOLLOW_ENV} are off"
        );
        return;
    }
    tokio::spawn(async move {
        let Some(engine) = crate::search::engine() else {
            return;
        };
        // Before the fill, which can write a plan that a request then writes with an older text.
        engine.remember_own_writes(true);
        let mut follower = None;
        let mut first = true;
        loop {
            if boot && (first || engine.complete_through().is_none()) {
                // The place to follow from is then another.
                follower = None;
                if let Err(error) = reindex_if_incomplete(&ctx).await {
                    tracing::error!(%error, "the search index could not be filled; the next look or start tries again");
                }
            }
            first = false;
            if let Err(error) = look_with(&ctx, engine, &mut follower).await {
                tracing::warn!(%error, "the changes of plans did not reach the search index; the next look tries again");
            }
            let Some(every) = every else {
                engine.remember_own_writes(false);
                return;
            };
            tokio::time::sleep(every).await;
        }
    });
}

/// One look, by the follower there is or by a new one.
async fn look_with(
    ctx: &AppContext,
    engine: &'static SearchEngine,
    follower: &mut Option<Follower>,
) -> Result<usize> {
    if follower.is_none() {
        *follower = Some(Follower::start(ctx, engine).await?);
    }
    match follower {
        Some(follower) => follower.look(ctx).await,
        None => Ok(0),
    }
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

    /// The looks are on unless they are set to 0.
    #[test]
    fn the_changes_are_looked_for_every_fifteen_seconds_unless_set() {
        let secs = |value| follow_every(value).map(|every| every.as_secs());
        assert_eq!(secs(None), Some(15));
        assert_eq!(secs(Some("")), Some(15));
        assert_eq!(secs(Some(" 60 ")), Some(60));
        assert_eq!(secs(Some("0")), None);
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
