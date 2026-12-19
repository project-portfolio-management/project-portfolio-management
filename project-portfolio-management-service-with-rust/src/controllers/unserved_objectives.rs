//! Objectives that no work serves (OF-7 step 1): the reverse of `GET /api/executive/alignment`.
//!
//! An objective counts as served when a plan that is not closed is linked to it (`objective_links`). One linked only to
//! closed plans is shown as that, beside those plans, and one with no link as that. Plans the caller cannot read are
//! left out, so the answer is about the plans they can read, and says so.

use std::collections::HashMap;

use crate::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::auth::MaybeAuthUser;
use crate::models::_entities::objectives;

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
    let mut links: Vec<(Uuid, Uuid, String, bool)> = sqlx::query_as(
        "SELECT l.objective_pid, p.pid, p.name, p.active
         FROM objective_links l JOIN plans p ON p.pid = l.plan_pid
         WHERE l.objective_pid = ANY($1) AND p.deleted_at IS NULL ORDER BY p.name, p.id",
    )
    .bind(&pids)
    .fetch_all(crate::db::pool(&ctx))
    .await?;
    // Plans the caller cannot read are left out without a trace.
    let mut plans: Vec<Uuid> = links.iter().map(|l| l.1).collect();
    plans.sort();
    plans.dedup();
    let readable = super::plan_access::readable_plans(&ctx, &caller, &plans).await;
    links.retain(|l| readable.contains(&l.1));

    let mut by_objective: HashMap<Uuid, Vec<(Uuid, String, bool)>> = HashMap::new();
    for (objective, plan, name, active) in links {
        by_objective
            .entry(objective)
            .or_default()
            .push((plan, name, active));
    }
    let (mut no_plan, mut only_closed) = (0usize, 0usize);
    let mut listed: Vec<Value> = Vec::new();
    for o in &objectives {
        let linked = by_objective.get(&o.pid).map_or(&[][..], Vec::as_slice);
        if linked.iter().any(|(_, _, active)| *active) {
            continue;
        }
        let state = if linked.is_empty() {
            no_plan += 1;
            "no_plan"
        } else {
            only_closed += 1;
            "only_closed_plans"
        };
        listed.push(json!({
            "pid": o.pid, "title": o.title, "period": o.period, "state": state,
            "closed_plans": linked.iter().map(|(pid, name, _)| json!({ "plan_pid": pid, "plan": name })).collect::<Vec<_>>(),
        }));
    }
    format::json(json!({
        "period": q.period,
        "objectives": listed,
        "counts": { "objectives": objectives.len(), "served": objectives.len() - no_plan - only_closed,
            "no_plan": no_plan, "only_closed_plans": only_closed },
        "derivation": "An objective is served when at least one plan that you can read, and that is not closed, is linked to it. The rest are listed: no_plan when no plan that you can read is linked, only_closed_plans when every one that is linked is closed. A plan that you cannot read is not counted, and nothing says that there is one. period is the objective's own, as it was written; a deleted objective or plan is not counted. A link says that a plan was mapped to the objective, not that its work moves it.",
    }))
}
