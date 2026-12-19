//! Objectives that no work serves (OF-7 step 1): the reverse of `GET /api/executive/alignment`.
//!
//! An objective counts as served when a plan that is not closed is linked to it (`objective_links`). A plan is closed
//! when a recorded decision stopped it, or when its closeout checklist was completed; the phase `closing` is still work
//! under way. An objective linked only to closed plans is shown as that, beside those plans, and one with no link as
//! that. Plans the caller cannot read are left out, so the answer is about the plans they can read, and says so.

use std::collections::HashMap;

use crate::prelude::*;
use project_portfolio_management_matcher::PlanPhase;
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::auth::MaybeAuthUser;
use crate::models::_entities::objectives;

/// Most objectives in one answer; `counts` covers them all, and `truncated` says when there were more.
const MAX_LISTED: usize = 500;

/// The route.
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/executive/unserved-objectives", get(list))
}

/// Query parameters of `GET /api/executive/unserved-objectives`.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct ObjectiveParams {
    /// Only objectives of this period (an exact match).
    #[serde(default)]
    period: Option<String>,
}

/// `GET /api/executive/unserved-objectives` — objectives with no live plan linked, over the plans you can read.
#[debug_handler]
async fn list(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Query(q): Query<ObjectiveParams>,
) -> Result<Response> {
    let objectives: Vec<objectives::Model> = sqlx::query_as(
        "SELECT * FROM objectives WHERE deleted_at IS NULL AND ($1::text IS NULL OR period = $1)
         ORDER BY period NULLS LAST, id",
    )
    .bind(q.period.as_deref())
    .fetch_all(crate::db::pool(&ctx))
    .await?;
    let pids: Vec<Uuid> = objectives.iter().map(|o| o.pid).collect();
    let mut links: Vec<(Uuid, Uuid, String, Option<String>)> = sqlx::query_as(
        "SELECT l.objective_pid, p.pid, p.name,
                CASE WHEN EXISTS (SELECT 1 FROM programme_status_decisions d WHERE d.plan_pid = p.pid AND d.status = 'stopped')
                          THEN 'stopped'
                     WHEN EXISTS (SELECT 1 FROM onboarding_cases c
                                   WHERE c.plan_pid = p.pid AND c.kind = 'plan_closeout' AND c.status = 'completed'
                                     AND NOT EXISTS (SELECT 1 FROM phase_transitions t
                                                      WHERE t.plan_pid = p.pid AND t.occurred_at > c.closed_at
                                                        AND array_position($2, t.to_phase::text) < array_position($2, t.from_phase::text)))
                          AND NOT EXISTS (SELECT 1 FROM onboarding_cases c
                                           WHERE c.plan_pid = p.pid AND c.kind = 'plan_closeout' AND c.status = 'open')
                          THEN 'closeout_completed'
                END
         FROM objective_links l JOIN plans p ON p.pid = l.plan_pid
         WHERE l.objective_pid = ANY($1) AND p.deleted_at IS NULL ORDER BY p.name, p.id",
    )
    .bind(&pids)
    .bind(PlanPhase::ALL.map(PlanPhase::token))
    .fetch_all(crate::db::pool(&ctx))
    .await?;
    // Plans the caller cannot read are left out without a trace.
    let mut plans: Vec<Uuid> = links.iter().map(|l| l.1).collect();
    plans.sort();
    plans.dedup();
    let readable = super::plan_access::readable_plans(&ctx, &caller, &plans).await;
    links.retain(|l| readable.contains(&l.1));

    let mut by_objective: HashMap<Uuid, Vec<(Uuid, String, Option<String>)>> = HashMap::new();
    for (objective, plan, name, closed_by) in links {
        by_objective
            .entry(objective)
            .or_default()
            .push((plan, name, closed_by));
    }
    let (mut no_plan, mut only_closed) = (0usize, 0usize);
    let mut listed: Vec<Value> = Vec::new();
    for o in &objectives {
        let linked = by_objective.get(&o.pid).map_or(&[][..], Vec::as_slice);
        if linked.iter().any(|(_, _, closed_by)| closed_by.is_none()) {
            continue;
        }
        let state = if linked.is_empty() {
            no_plan += 1;
            "no_plan"
        } else {
            only_closed += 1;
            "only_closed_plans"
        };
        if listed.len() == MAX_LISTED {
            continue;
        }
        listed.push(json!({
            "pid": o.pid, "title": o.title, "period": o.period, "state": state,
            "closed_plans": linked.iter().map(|(pid, name, by)| json!({ "plan_pid": pid, "plan": name, "closed_by": by })).collect::<Vec<_>>(),
        }));
    }
    format::json(json!({
        "period": q.period,
        "objectives": listed,
        "counts": { "objectives": objectives.len(), "served": objectives.len() - no_plan - only_closed,
            "no_plan": no_plan, "only_closed_plans": only_closed },
        "truncated": no_plan + only_closed > listed.len(),
        "derivation": "An objective is served when at least one plan that you can read, and that is not closed, is linked to it. The rest are listed: no_plan when no plan that you can read is linked, only_closed_plans when every one that is linked is closed. A plan is closed when a recorded decision stopped it (closed_by stopped) or its closeout checklist was completed (closeout_completed); a plan in the phase closing, or one that moved back to an earlier phase or opened a new closeout after that, is still under way. Stopping a programme does not close the plans beneath it. A plan that you cannot read is not counted, and nothing says that there is one. period is the objective's own, as it was written; a deleted objective or plan is not counted. A link says that a plan was mapped to the objective, not that its work moves it.",
    }))
}
