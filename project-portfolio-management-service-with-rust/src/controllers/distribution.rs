//! **Flow Distribution** — the read surface over
//! [`crate::distribution`] (entity spec §9.2b / FR-31).
//!
//! The fifth Flow Framework metric, and the only one that was not
//! already computed under time-based-analysis vocabulary. The other
//! four are served by `/api/plans/{pid}/{time-analysis,flow}` and are
//! deliberately **not** re-exposed here under Flow-Framework names: the
//! same number behind two names is exactly what §1.6's mapping exists
//! to prevent.
//!
//! Counted over **completed** work in the window, because a mix of
//! what was *started* measures intent rather than delivery.

use crate::prelude::*;
use axum::http::HeaderMap;
use serde::Deserialize;
use uuid::Uuid;

use super::find_live_plan as find_plan;
use crate::distribution as rules;
use crate::models::_entities::{risks, tasks};
use crate::tba;

/// Default window, matching the flow-analysis default.
const DEFAULT_WINDOW_DAYS: i64 = 90;

/// Rows scanned per read, so an unbounded estate cannot become an
/// unbounded query.
const MAX_ROWS: usize = 5000;

/// The deployment's declared intended mix, or `None`.
///
/// A malformed value is warned about and ignored **wholesale**, never
/// half-applied — the Smart Score weights posture.
fn intent() -> Vec<(rules::FlowType, i64)> {
    let raw = std::env::var("PROJECT_PORTFOLIO_MANAGEMENT_FLOW_INTENT").ok();
    match (raw.as_deref(), rules::parse_intent(raw.as_deref())) {
        (_, Some(parsed)) => parsed,
        (Some(raw), None) if !raw.trim().is_empty() => {
            tracing::warn!(
                "PROJECT_PORTFOLIO_MANAGEMENT_FLOW_INTENT is not a valid basis-point mix \
                 (e.g. `feature=6000,debt=2000`); reporting the mix without an intent"
            );
            Vec::new()
        }
        _ => Vec::new(),
    }
}

/// Classified completed work for one plan within the window, the latest [`MAX_ROWS`] tasks and as many risks, and whether
/// there was more. The window is part of the query, so that old work takes no place in the limit (AU-132).
async fn items_for(
    ctx: &AppContext,
    plan_pid: Uuid,
    since: crate::datetime::Timestamp,
) -> Result<(Vec<rules::FlowType>, bool)> {
    let mut task_rows: Vec<tasks::Model> = sqlx::query_as(
        "SELECT * FROM tasks
         WHERE plan_pid = $1 AND deleted_at IS NULL AND done_at >= $2
         ORDER BY done_at DESC, id DESC
         LIMIT $3",
    )
    .bind(plan_pid)
    .bind(since)
    .bind(super::one_more(MAX_ROWS))
    .fetch_all(crate::db::pool(ctx))
    .await?;
    let more_tasks = super::cut(&mut task_rows, MAX_ROWS);

    let mut items: Vec<rules::FlowType> = task_rows
        .iter()
        .map(|row| rules::FlowType::parse(row.flow_type.as_deref()))
        .collect();

    // Closed risk-register rows contribute the risk and debt this
    // service already tracks, so those two types are not left empty
    // merely because nobody declared a task for them.
    let mut risk_rows: Vec<risks::Model> = sqlx::query_as(
        "SELECT * FROM risks
         WHERE plan_pid = $1 AND deleted_at IS NULL AND status = 'closed'
         ORDER BY id DESC
         LIMIT $2",
    )
    .bind(plan_pid)
    .bind(super::one_more(MAX_ROWS))
    .fetch_all(crate::db::pool(ctx))
    .await?;
    let more_risks = super::cut(&mut risk_rows, MAX_ROWS);
    items.extend(
        risk_rows
            .iter()
            .filter_map(|row| rules::FlowType::from_risk_category(row.category.as_deref())),
    );

    Ok((items, more_tasks || more_risks))
}

/// `GET /api/plans/{pid}/flow-distribution` query.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct Params {
    /// Look-back window in days for completed work, 1 to 3650; anything else (or absent) means 90.
    #[serde(default)]
    window_days: Option<i64>,
    /// `true` includes the plan's descendants; absent means just this plan.
    #[serde(default)]
    rollup: Option<bool>,
    /// Deepest level of descendants to include when rolling up; absent uses the rollup maximum.
    #[serde(default)]
    depth: Option<usize>,
}

/// `GET /api/plans/{pid}/flow-distribution` — the feature / defect /
/// risk / debt mix of completed work, optionally across the plan's
/// containment subtree.
#[debug_handler]
async fn flow_distribution(
    Path(pid): Path<String>,
    State(ctx): State<AppContext>,
    caller: crate::auth::MaybeAuthUser,
    Query(params): Query<Params>,
    headers: HeaderMap,
) -> Result<Response> {
    let scope = super::plan_access::HiddenScope::of(&ctx, &caller).await?;
    let plan = find_plan(&ctx, &pid).await?;
    let window_days = params
        .window_days
        .filter(|d| *d > 0 && *d <= 3650)
        .unwrap_or(DEFAULT_WINDOW_DAYS);
    let since = super::timestamp_before(
        crate::datetime::Timestamp::now(),
        window_days,
        "window_days",
    )?;
    let declared = intent();

    let (items, scanned_plans, capped) = if params.rollup.unwrap_or(false) {
        // A child plan the caller may not see is not part of the subtree they roll up.
        let depth = params.depth.unwrap_or(tba::MAX_ROLLUP_DEPTH);
        let tree =
            super::tba::load_subtree(&ctx, &scope, plan.pid, tba::MAX_ROLLUP_NODES, depth).await?;
        let walk = tba::walk_descendants(&tree.children, plan.pid, tba::MAX_ROLLUP_NODES, depth);
        let mut all_items = Vec::new();
        let mut capped = walk.truncated;
        for node in &walk.nodes {
            let (items, more) = items_for(&ctx, node.pid, since).await?;
            all_items.extend(items);
            capped |= more;
        }
        (all_items, walk.nodes.len(), capped)
    } else {
        let (items, more) = items_for(&ctx, plan.pid, since).await?;
        (items, 1, more)
    };

    let mix = rules::distribution(&items, &declared);
    let body = serde_json::json!({
        "plan_pid": plan.pid.to_string(),
        "window_days": window_days,
        "rollup": params.rollup.unwrap_or(false),
        "plans_counted": scanned_plans,
        // Reported rather than silent: a truncated walk, or a plan with more work than is read, is a smaller
        // answer than the caller asked for.
        "truncated": capped,
        "distribution": mix,
        "as_of": crate::datetime::Timestamp::now(),
        "note": "Flow Time, Velocity, Efficiency and Load are served by \
                 /api/plans/{pid}/time-analysis and /flow — the same number \
                 is deliberately not published under two names.",
    });
    let etag = super::etag_of(&body);
    super::conditional_json(&headers, &etag, &body)
}

/// The Flow Distribution route.
#[must_use]
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/plans/{pid}/flow-distribution", get(flow_distribution))
}
