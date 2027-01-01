//! Cross-item dependencies and the portfolio schedule view.

use super::super::unprocessable;
use serde::Deserialize;
use uuid::Uuid;

use super::{find_any_item, schedule_item};
use crate::auth::MaybeAuthUser;
use crate::models::_entities::plans;
use crate::models::audit_logs::Model as AuditModel;
use crate::models::visibility as vis_models;
use crate::prelude::*;
use crate::visibility as rules;

/// The most dependencies one answer lists.
const LISTED: usize = 500;

/// `POST /api/dependencies` body: a dependency between two plans, two tasks,
/// or one of each (SC-1): a relationship `kind` (`fs` default, `ss`, `ff`,
/// `sf`) and a lag in business days, **negative for a lead**.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct DependencyPayload {
    /// The plan or task that must come first.
    predecessor_pid: Uuid,
    /// The plan or task that follows.
    successor_pid: Uuid,
    /// Lag in business days; negative is a lead. Defaults to 0.
    #[serde(default)]
    lag_days: i32,
    /// Relationship: `fs` (default when absent), `ss`, `ff` or `sf`.
    #[serde(default)]
    kind: Option<String>,
}

/// Whether `pid` is a live plan or a live task (a dependency endpoint).
async fn node_exists(ctx: &AppContext, pid: Uuid) -> Result<bool> {
    if sqlx::query("SELECT 1 FROM plans WHERE pid = $1 AND deleted_at IS NULL LIMIT 1")
        .bind(pid)
        .fetch_optional(crate::db::pool(ctx))
        .await?
        .is_some()
    {
        return Ok(true);
    }
    Ok(
        sqlx::query("SELECT 1 FROM tasks WHERE pid = $1 AND deleted_at IS NULL LIMIT 1")
            .bind(pid)
            .fetch_optional(crate::db::pool(ctx))
            .await?
            .is_some(),
    )
}

/// `POST /api/dependencies` — add an edge (both items must exist,
/// any collection; self-edges, duplicates, and cycles refuse).
#[debug_handler]
pub(super) async fn create_dependency(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Json(payload): Json<DependencyPayload>,
) -> Result<Response> {
    if !(-3650..=3650).contains(&payload.lag_days) {
        return Err(unprocessable(
            "lag_days must be -3650 to 3650 (negative is a lead)",
        ));
    }
    let kind = payload.kind.as_deref().unwrap_or("fs").to_ascii_lowercase();
    if crate::cpm::Kind::parse(&kind).is_none() {
        return Err(unprocessable("kind must be one of fs, ss, ff, sf"));
    }
    for end in [payload.predecessor_pid, payload.successor_pid] {
        if !node_exists(&ctx, end).await? {
            return Err(Error::NotFound);
        }
    }
    // A plan or task the caller cannot read does not exist for them: no probing for ids.
    let readable = super::super::cpm::readable_endpoints(
        &ctx,
        &caller,
        &[payload.predecessor_pid, payload.successor_pid],
    )
    .await?;
    if !readable.contains(&payload.predecessor_pid) || !readable.contains(&payload.successor_pid) {
        return Err(Error::NotFound);
    }
    // A hammock is a derived span, not work: it is linked through hammock links, never dependencies.
    if sqlx::query("SELECT 1 FROM tasks WHERE is_hammock = $1 AND pid = ANY($2) LIMIT 1")
        .bind(true)
        .bind(vec![payload.predecessor_pid, payload.successor_pid])
        .fetch_optional(crate::db::pool(&ctx))
        .await?
        .is_some()
    {
        return Err(unprocessable(
            "a hammock is a derived span, not work: link it with hammock links, not a dependency",
        ));
    }
    if payload.predecessor_pid == payload.successor_pid {
        return Err(unprocessable("this dependency would create a cycle"));
    }
    let mut tx = crate::db::begin(&ctx).await?;
    let ends = [payload.predecessor_pid, payload.successor_pid];
    if super::super::cpm::hold_endpoints(&mut tx, &ends)
        .await?
        .len()
        != ends.len()
    {
        return Err(Error::NotFound);
    }
    // Task `precedes` relations are schedule edges too: a cycle through them is a cycle. Read under the lock on the links.
    let links = super::super::cpm::hold_schedule_links(&mut tx, &ends).await?;
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM plan_dependencies WHERE predecessor_pid = $1 AND successor_pid = $2)",
    )
    .bind(payload.predecessor_pid)
    .bind(payload.successor_pid)
    .fetch_one(tx.conn())
    .await?;
    if exists {
        return Err(unprocessable("this dependency already exists"));
    }
    if links
        .closes_loop(&mut tx, payload.predecessor_pid, payload.successor_pid)
        .await?
    {
        return Err(unprocessable("this dependency would create a cycle"));
    }
    let row_pid: Uuid = sqlx::query_scalar(
        "INSERT INTO plan_dependencies (pid, predecessor_pid, successor_pid, lag_days, kind)
         VALUES ($1, $2, $3, $4, $5)
         RETURNING pid",
    )
    .bind(Uuid::new_v4())
    .bind(payload.predecessor_pid)
    .bind(payload.successor_pid)
    .bind(payload.lag_days)
    .bind(kind)
    .fetch_one(tx.conn())
    .await?;
    AuditModel::record_on(tx.conn(), row_pid, "dependency_added", caller.actor(), None)
        .await
        .map_err(super::super::audit_failed)?;
    tx.commit().await?;
    format::json(serde_json::json!({ "pid": row_pid.to_string() }))
}

/// `GET /api/dependencies?item={pid}` — edges touching one item (or
/// all, capped 500).
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct DependencyParams {
    /// Restrict to edges touching this plan or task; absent lists all, capped at 500.
    #[serde(default)]
    item: Option<Uuid>,
}

/// `GET /api/dependencies` — dependency edges. An edge with an end the caller cannot read is returned as an opaque restricted edge, and an unreadable `item` filter answers like an item with no links, so ids cannot be probed.
#[debug_handler]
pub(super) async fn list_dependencies(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Query(params): Query<DependencyParams>,
) -> Result<Response> {
    // Filtering by an item the caller cannot read answers exactly as for an item with no
    // links: an empty list, so the filter cannot be used to probe for ids.
    if let Some(item) = params.item
        && !super::super::cpm::readable_endpoints(&ctx, &caller, &[item])
            .await?
            .contains(&item)
    {
        return format::json(Vec::<serde_json::Value>::new());
    }
    let rows = vis_models::all_dependencies(&ctx).await?;
    let mut rows: Vec<_> = rows
        .into_iter()
        .filter(|e| {
            params
                .item
                .is_none_or(|pid| e.predecessor_pid == pid || e.successor_pid == pid)
        })
        .collect();
    let truncated = super::super::cut(&mut rows, LISTED);
    // An edge is shown only when the caller can read **both** ends; otherwise it is
    // an opaque "external dependency (restricted)" with nothing about the hidden side.
    let ends: Vec<Uuid> = rows
        .iter()
        .flat_map(|e| [e.predecessor_pid, e.successor_pid])
        .collect();
    let readable = super::super::cpm::readable_endpoints(&ctx, &caller, &ends).await?;
    let out: Vec<serde_json::Value> = rows
        .into_iter()
        .map(|e| {
            if readable.contains(&e.predecessor_pid) && readable.contains(&e.successor_pid) {
                serde_json::to_value(&e).unwrap_or_default()
            } else {
                serde_json::json!({ "pid": e.pid, "restricted": true,
                    "label": "external dependency (restricted)" })
            }
        })
        .collect();
    Ok(super::super::say_cut(format::json(out)?, truncated))
}

/// `DELETE /api/dependencies/{pid}`.
#[debug_handler]
pub(super) async fn delete_dependency(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
) -> Result<Response> {
    let pid = super::super::parse_pid(&pid)?;
    let row = vis_models::find_dependency(&ctx, pid).await?;
    // Removing a link needs to be able to read both ends; otherwise it is as if it were not there.
    let readable = super::super::cpm::readable_endpoints(
        &ctx,
        &caller,
        &[row.predecessor_pid, row.successor_pid],
    )
    .await?;
    if !readable.contains(&row.predecessor_pid) || !readable.contains(&row.successor_pid) {
        return Err(Error::NotFound);
    }
    let row_pid = row.pid;
    let mut tx = crate::db::begin(&ctx).await?;
    sqlx::query("DELETE FROM plan_dependencies WHERE id = $1")
        .bind(row.id)
        .execute(tx.conn())
        .await?;
    AuditModel::record_on(
        tx.conn(),
        row_pid,
        "dependency_removed",
        caller.actor(),
        None,
    )
    .await
    .map_err(super::super::audit_failed)?;
    tx.commit().await?;
    format::empty_json()
}

/// `GET /api/plans/{pid}/schedule` — the roadmap view for one plan: its
/// children's timeframes, the dependency edges among them, finish-start
/// violations, and the critical path. Any plan may contain children, so
/// this is no longer restricted to a `Portfolio`-kind plan. The critical path
/// is the items with no total float in the `cpm` block, which reads each
/// link's type and lag.
#[debug_handler]
pub(super) async fn portfolio_schedule(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
) -> Result<Response> {
    let scope = super::super::plan_access::HiddenScope::of(&ctx, &caller).await?;
    let parent_pid = super::super::parse_pid(&pid)?;
    let portfolio = find_any_item(&ctx, parent_pid).await?;
    let members: Vec<plans::Model> = sqlx::query_as(
        "SELECT * FROM plans WHERE parent_pid = $1 AND deleted_at IS NULL ORDER BY id",
    )
    .bind(parent_pid)
    .fetch_all(crate::db::pool(&ctx))
    .await?;
    // A child plan the caller may not see is not on their roadmap.
    let mut members = scope.keep(members);
    members.insert(0, portfolio);
    let facts: Vec<rules::ScheduleItem> = members.iter().map(schedule_item).collect();
    let member_pids: std::collections::HashSet<Uuid> = facts.iter().map(|f| f.pid).collect();
    let edges: Vec<rules::ScheduleEdge> = vis_models::all_dependencies(&ctx)
        .await?
        .into_iter()
        .filter(|e| {
            member_pids.contains(&e.predecessor_pid) && member_pids.contains(&e.successor_pid)
        })
        .map(|e| rules::ScheduleEdge {
            pid: e.pid,
            predecessor: e.predecessor_pid,
            successor: e.successor_pid,
            lag_days: e.lag_days,
            kind: crate::cpm::Kind::parse(&e.kind).unwrap_or(crate::cpm::Kind::Fs),
        })
        .collect();
    let violations = rules::violations(&facts, &edges);
    let (plan_cal, cal_source) = super::super::calendars::plan_calendar(&ctx, parent_pid).await?;
    let (cpm_block, critical) = plan_level_cpm(&members, &facts, &edges, &plan_cal, cal_source);
    let items: Vec<_> = members
        .iter()
        .zip(&facts)
        .map(|(m, f)| {
            serde_json::json!({
                "pid": m.pid.to_string(), "kind": m.kind.as_deref().unwrap_or("unspecified"), "name": m.name,
                "stage": m.stage, "start": f.start, "end": f.end,
                "on_critical_path": critical.contains(&m.pid),
            })
        })
        .collect();
    format::json(serde_json::json!({
        "parent_pid": parent_pid.to_string(),
        "items": items,
        "edges": edges.iter().map(|e| serde_json::json!({
            "pid": e.pid.to_string(),
            "predecessor_pid": e.predecessor.to_string(),
            "successor_pid": e.successor.to_string(),
            "lag_days": e.lag_days,
            "kind": e.kind,
        })).collect::<Vec<_>>(),
        "cpm": cpm_block,
        "violations": violations,
        "critical_path": critical.iter().map(ToString::to_string).collect::<Vec<_>>(),
        "undated": facts.iter().filter(|f| f.start.is_none() || f.end.is_none())
            .map(|f| f.pid.to_string()).collect::<Vec<_>>(),
    }))
}

/// The float-based critical path over a plan's **children** (the container is a
/// summary, not work, so it is not a node). Plan durations are the business days
/// between the parsed start and target (all seven days work until calendars,
/// SC-2); lag and kind come from the dependency. With the block come the children
/// it marks critical, by early start and then as listed: the schedule's
/// `critical_path` and `on_critical_path`, so the two cannot disagree (AU-265).
/// None is marked when there is a cycle.
fn plan_level_cpm(
    members: &[plans::Model],
    facts: &[rules::ScheduleItem],
    edges: &[rules::ScheduleEdge],
    calendar: &crate::cpm::WorkCalendar,
    calendar_source: &str,
) -> (serde_json::Value, Vec<Uuid>) {
    use crate::cpm::{self, Edge, Node, Options};
    let container = members.first().map(|m| m.pid);
    let nodes: Vec<Node> = facts
        .iter()
        .filter(|f| Some(f.pid) != container)
        .map(|f| Node {
            pid: f.pid,
            duration: match (f.start, f.end) {
                (Some(s), Some(e)) if e >= s => Some((e - s).num_days() + 1),
                _ => None,
            },
            planned_start: f.start,
            ..Node::default()
        })
        .collect();
    let cpm_edges: Vec<Edge> = edges
        .iter()
        .map(|e| Edge {
            pid: e.pid,
            pred: e.predecessor,
            succ: e.successor,
            kind: e.kind,
            lag: i64::from(e.lag_days),
        })
        .collect();
    match cpm::analyze(&nodes, &cpm_edges, calendar, Options::default()) {
        Ok(r) => {
            let mut critical: Vec<_> = r.nodes.iter().filter(|n| n.critical).collect();
            critical.sort_by_key(|n| n.es_index);
            let critical = critical.iter().map(|n| n.pid).collect();
            let block = serde_json::json!({
                "calendar": calendar_source,
                "project_finish": r.project_finish,
                "nodes": r.nodes.iter().map(|n| serde_json::json!({
                    "pid": n.pid, "total_float": n.total_float, "free_float": n.free_float,
                    "critical": n.critical, "near_critical": n.near_critical,
                    "early_start": n.early_start, "early_finish": n.early_finish,
                    "pushed_days": n.pushed_days })).collect::<Vec<_>>(),
                "unscheduled": r.unscheduled,
                "critical_chains": r.chains,
            });
            (block, critical)
        }
        Err(cpm::CpmError::Cycle(on)) => (
            serde_json::json!({ "error": "cycle", "on": on }),
            Vec::new(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cpm::{Kind, WorkCalendar};
    use crate::datetime::Date;
    use serde_json::json;

    fn day(d: u32) -> Date {
        Date::from_ymd_opt(2026, 3, d).unwrap()
    }

    fn item(n: u128, start: u32, end: u32) -> rules::ScheduleItem {
        rules::ScheduleItem {
            pid: Uuid::from_u128(n),
            start: Some(day(start)),
            end: Some(day(end)),
        }
    }

    fn edge(n: u128, from: u128, to: u128) -> rules::ScheduleEdge {
        rules::ScheduleEdge {
            pid: Uuid::from_u128(n),
            predecessor: Uuid::from_u128(from),
            successor: Uuid::from_u128(to),
            lag_days: 0,
            kind: Kind::Fs,
        }
    }

    fn members(n: u128) -> Vec<plans::Model> {
        let at = crate::datetime::OffsetDateTime::parse_from_rfc3339("2026-03-01T00:00:00+00:00")
            .unwrap();
        vec![plans::Model {
            created_at: at,
            updated_at: at,
            id: 1,
            pid: Uuid::from_u128(n),
            kind: None,
            name: "Container".to_string(),
            data: json!({}),
            parent_pid: None,
            active: true,
            stage: None,
            phase: None,
            deleted_at: None,
            content_hash: None,
            content_hash_sha3: None,
            content_mac: None,
        }]
    }

    #[test]
    fn the_container_is_a_summary_not_a_node() {
        // 100 is the container (first member); 1 and 2 are the work.
        let facts = [item(100, 1, 20), item(1, 1, 5), item(2, 6, 10)];
        let (out, _) = plan_level_cpm(
            &members(100),
            &facts,
            &[edge(9, 1, 2)],
            &WorkCalendar::seven_day(),
            "default",
        );
        assert_eq!(out["calendar"], "default");
        let nodes = out["nodes"].as_array().unwrap();
        assert_eq!(nodes.len(), 2, "the container is left out");
        assert!(
            nodes
                .iter()
                .all(|n| n["pid"] != json!(Uuid::from_u128(100)))
        );
    }

    /// AU-265: two 20-day items linked start to start are side by side, so the 30-day chain sets the finish.
    #[test]
    fn the_marks_read_the_link_type() {
        let facts = [
            item(100, 1, 30),
            item(1, 1, 20),
            item(2, 1, 20),
            item(3, 1, 15),
            item(4, 16, 30),
        ];
        let side_by_side = rules::ScheduleEdge {
            kind: Kind::Ss,
            ..edge(8, 1, 2)
        };
        // Listed successor first: the marks are by early start, not as listed.
        let mut listed = facts;
        listed.swap(3, 4);
        for facts in [facts, listed] {
            let (block, critical) = plan_level_cpm(
                &members(100),
                &facts,
                &[side_by_side, edge(9, 3, 4)],
                &WorkCalendar::seven_day(),
                "default",
            );
            assert_eq!(
                critical,
                [Uuid::from_u128(3), Uuid::from_u128(4)],
                "{block}"
            );
        }
    }

    #[test]
    fn a_dependency_cycle_is_reported_not_raised() {
        let facts = [item(100, 1, 20), item(1, 1, 5), item(2, 6, 10)];
        let (out, critical) = plan_level_cpm(
            &members(100),
            &facts,
            &[edge(8, 1, 2), edge(9, 2, 1)],
            &WorkCalendar::seven_day(),
            "default",
        );
        assert_eq!(out["error"], "cycle");
        assert!(critical.is_empty(), "nothing is marked: {critical:?}");
    }

    #[test]
    fn an_item_with_no_usable_dates_is_unscheduled() {
        let mut undated = item(2, 6, 10);
        undated.end = None;
        let facts = [item(100, 1, 20), item(1, 1, 5), undated];
        let (out, _) = plan_level_cpm(
            &members(100),
            &facts,
            &[],
            &WorkCalendar::seven_day(),
            "default",
        );
        assert!(
            out["unscheduled"]
                .to_string()
                .contains(&Uuid::from_u128(2).to_string()),
            "{out}"
        );
    }
}
