//! The audit feed for a customer's security monitoring (SA-8): `GET /api/auditor/feed?after=&limit=`.
//!
//! A collector asks for the rows after the last id it holds, oldest first, and keeps the `next_after` it is given. The
//! promise is that **no row is passed over**. An id is handed out when a row is inserted and the row is seen when its
//! transaction commits, so a row with a lower id can appear after one with a higher id, and a reader that keeps only the
//! highest id would never ask for it again. `settled` closes that: where an id is missing it waits for the transactions
//! that were writing audit rows then, and a page never goes past an id that one of them may still fill.

use std::time::Duration;

use crate::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{forbidden, refuse, unprocessable};
use crate::auth::{AUDIT_FEED, MaybeAuthUser, area_allows};
use crate::models::_entities::audit_logs;
use crate::models::audit_logs::Model as AuditModel;
use authentication_verifier::Action;

/// The version of the answer's shape, described in `operations/audit-feed.md`. A field may be added without a new one.
const SCHEMA: &str = "audit-feed/1";

/// The action of the row that records a read of the feed.
const FEED_READ: &str = "oversight_audit_feed_read";

/// Rows in a page when no `limit` is given, and the most a page holds.
const DEFAULT_LIMIT: u16 = 500;
const MAX_LIMIT: u16 = 1_000;

/// How often, and how many times, the open transactions are looked at again: two seconds in all.
const LOOK_EVERY: Duration = Duration::from_millis(50);
const LOOKS: u8 = 40;

/// Query for the audit feed.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct FeedQuery {
    /// The highest id the reader holds: `next_after` of its last page. 0, or absent, starts at the oldest row.
    after: Option<i64>,
    /// Maximum rows, 1 to 1,000 (default 500), oldest first.
    limit: Option<u16>,
}

/// One audit row as the feed gives it.
#[derive(Debug, Serialize)]
struct FeedRow {
    id: i64,
    created_at: crate::models::_entities::DateTimeWithTimeZone,
    entity_pid: Uuid,
    action: String,
    actor: Option<String>,
    snapshot: Option<serde_json::Value>,
    hash: Option<String>,
    hash_sha3: Option<String>,
    mac: Option<String>,
}

impl From<audit_logs::Model> for FeedRow {
    fn from(row: audit_logs::Model) -> Self {
        Self {
            id: row.id,
            created_at: row.created_at,
            entity_pid: row.entity_pid,
            action: row.action,
            actor: row.actor,
            snapshot: row.snapshot,
            hash: row.hash,
            hash_sha3: row.hash_sha3,
            mac: row.mac,
        }
    }
}

/// How many of `rows`, which come after `after` in order of id, stand before the first missing id.
fn before_gap(after: i64, rows: &[audit_logs::Model]) -> usize {
    let mut last = after;
    for (index, row) in rows.iter().enumerate() {
        if last.checked_add(1) != Some(row.id) {
            return index;
        }
        last = row.id;
    }
    rows.len()
}

/// Up to `fetch` rows after `after` and up to `through`, oldest first.
async fn rows_after(
    ctx: &AppContext,
    after: i64,
    through: i64,
    fetch: i64,
) -> Result<Vec<audit_logs::Model>> {
    Ok(
        sqlx::query_as("SELECT * FROM audit_logs WHERE id > $1 AND id <= $2 ORDER BY id LIMIT $3")
            .bind(after)
            .bind(through)
            .bind(fetch)
            .fetch_all(crate::db::pool(ctx))
            .await?,
    )
}

/// The open transactions that may have an audit row to commit. An insert takes this lock before it takes its id and
/// keeps it until its transaction ends, after the rows can be seen. A prepared transaction would change the name it is known
/// by here; the service makes none, and PostgreSQL refuses them unless it is configured otherwise.
async fn open_writers(ctx: &AppContext) -> Result<Vec<String>> {
    Ok(sqlx::query_scalar(
        "SELECT DISTINCT virtualtransaction FROM pg_locks
         WHERE locktype = 'relation' AND relation = 'audit_logs'::regclass AND mode = 'RowExclusiveLock' AND granted
           AND database = (SELECT oid FROM pg_database WHERE datname = current_database())",
    )
    .fetch_all(crate::db::pool(ctx))
    .await?)
}

/// The rows after `after` that no open transaction can still put another row before, and whether some were held back.
///
/// With every id there, nothing can come between. With one missing, its transaction rolled back, or is among the open
/// writers read **after** the rows: it took its lock before the id, and the id before the higher one that was seen. Once
/// those have ended, what is still missing in a new read stays missing.
async fn settled(
    ctx: &AppContext,
    after: i64,
    fetch: i64,
) -> Result<(Vec<audit_logs::Model>, bool)> {
    let rows = rows_after(ctx, after, i64::MAX, fetch).await?;
    let Some(through) = rows.last().map(|row| row.id) else {
        return Ok((rows, false));
    };
    if before_gap(after, &rows) == rows.len() {
        return Ok((rows, false));
    }
    let mut open = open_writers(ctx).await?;
    for _ in 0..LOOKS {
        if open.is_empty() {
            break;
        }
        tokio::time::sleep(LOOK_EVERY).await;
        let now = open_writers(ctx).await?;
        open.retain(|writer| now.contains(writer));
    }
    let mut rows = rows_after(ctx, after, through, fetch).await?;
    if open.is_empty() {
        return Ok((rows, false));
    }
    let safe = before_gap(after, &rows);
    let held = safe < rows.len();
    rows.truncate(safe);
    Ok((rows, held))
}

/// The highest id handed out so far, or 0.
async fn newest_id(ctx: &AppContext) -> Result<i64> {
    Ok(sqlx::query_scalar(
        "SELECT COALESCE(pg_sequence_last_value(pg_get_serial_sequence('audit_logs', 'id')::regclass), 0)",
    )
    .fetch_one(crate::db::pool(ctx))
    .await?)
}

/// `GET /api/auditor/feed?after=&limit=` — every audit row, oldest first, for a collector that keeps its place (SA-8).
///
/// Needs `access=admin` or `audit=feed`, and a read-only token may hold the latter. As in the trail, a row about a rate
/// or a cost stays, with what it holds withheld, unless the caller has finance access (SA-5). The read is audited before
/// it is served (SEC-PPM-2), except for a page that holds only such records: otherwise each read would give the next one
/// something to fetch, and a collector would never be done.
#[debug_handler]
async fn audit_feed(
    axa::extract::Query(query): axa::extract::Query<FeedQuery>,
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
) -> Result<Response> {
    if !area_allows(&caller, AUDIT_FEED, Action::Read) {
        return Err(forbidden("the audit feed needs access=admin or audit=feed"));
    }
    let after = query.after.unwrap_or(0);
    let limit = query.limit.unwrap_or(DEFAULT_LIMIT);
    if after < 0 || !(1..=MAX_LIMIT).contains(&limit) {
        return Err(unprocessable(&format!(
            "after is 0 or the next_after of the last page, and limit is 1 to {MAX_LIMIT}"
        )));
    }
    if after > newest_id(&ctx).await? {
        return Err(refuse(
            axum::http::StatusCode::CONFLICT,
            "feed_position_unknown",
            "no audit row has this id yet: the database may have been restored from a backup, so read again from an id before it",
        ));
    }
    // One row more than the page, to tell whether more follow.
    let fetch = i64::from(limit) + 1;
    let (mut rows, waiting) = settled(&ctx, after, fetch).await?;
    let more = rows.len() > usize::from(limit);
    rows.truncate(usize::from(limit));
    let next_after = rows.last().map_or(after, |row| row.id);
    if rows.iter().any(|row| row.action != FEED_READ) {
        AuditModel::record_on(
            crate::db::pool(&ctx),
            Uuid::nil(),
            FEED_READ,
            caller.actor(),
            Some(serde_json::json!({ "after": after, "through": next_after, "rows": rows.len() })),
        )
        .await?;
    }
    super::cost_rates::withhold_costs(&caller, &mut rows);
    let rows: Vec<FeedRow> = rows.into_iter().map(FeedRow::from).collect();
    format::json(serde_json::json!({
        "schema": SCHEMA,
        "rows": rows,
        "next_after": next_after,
        "more": more,
        "waiting": waiting,
    }))
}

/// The feed's route.
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/auditor/feed", get(audit_feed))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: i64) -> audit_logs::Model {
        let at = crate::datetime::Timestamp::now().into();
        audit_logs::Model {
            created_at: at,
            updated_at: at,
            id,
            entity_pid: Uuid::nil(),
            action: "plan_created".into(),
            actor: None,
            snapshot: None,
            hash: None,
            hash_sha3: None,
            mac: None,
        }
    }

    #[test]
    fn a_page_is_whole_up_to_the_first_missing_id() {
        let rows = [row(3), row(4), row(6)];
        assert_eq!(before_gap(2, &rows), 2, "5 is missing");
        assert_eq!(
            before_gap(1, &rows),
            0,
            "2 is missing, right after the place held"
        );
        assert_eq!(before_gap(2, &rows[..2]), 2);
        assert_eq!(before_gap(2, &[]), 0);
        assert_eq!(before_gap(i64::MAX, &rows), 0);
    }
}
