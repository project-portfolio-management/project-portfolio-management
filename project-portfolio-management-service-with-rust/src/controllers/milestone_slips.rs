//! Milestones that slip repeatedly (OF-8). Rules in [`crate::milestones`].
//!
//! `GET /api/milestone-slips` lists the milestones moved later at least twice, with the date each started with, the
//! net days, every recorded move with its reason, and how often the plan's schedule was re-baselined. It asks a
//! question (re-plan, reduce, or stop) and scores nobody: plans are not ranked, and who moved a date is not said
//! (the milestone's own page has its history). A delay for safety is shown and not counted (EX-6).

use std::collections::{BTreeMap, HashMap};

use crate::datetime::Date;
use crate::prelude::*;
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use super::unprocessable_entity as unprocessable;
use crate::auth::MaybeAuthUser;
use crate::milestones::{self as rules, MoveCount, Slip};
use crate::models::_entities::{milestone_slips, milestones};

/// Most milestones in one answer; `truncated` says when there were more.
const MAX_LISTED: usize = 500;

/// The route.
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/milestone-slips", get(list))
}

/// Query parameters of `GET /api/milestone-slips`.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct SlipParams {
    /// Only this plan's milestones.
    #[serde(default)]
    plan: Option<Uuid>,
    /// Count the moves recorded on or after this date (default: from the first).
    #[serde(default)]
    from: Option<Date>,
    /// Count the moves recorded on or before this date (default: to the last).
    #[serde(default)]
    to: Option<Date>,
}

/// What is held about the milestones and their plans.
struct Held {
    /// Each milestone's recorded moves, oldest first.
    history: HashMap<Uuid, Vec<milestone_slips::Model>>,
    /// The days on which a cutover of the plan was delayed for safety.
    delays: HashMap<Uuid, Vec<Date>>,
    /// The plans' names.
    names: HashMap<Uuid, String>,
    /// How many schedule baselines each plan has; a plan with none is not here.
    baselines: HashMap<Uuid, i64>,
}

/// Reads what is held about these milestones and the plans they are in.
async fn held(ctx: &AppContext, rows: &[milestones::Model], plans: &[Uuid]) -> Result<Held> {
    let pool = crate::db::pool(ctx);
    let pids: Vec<Uuid> = rows.iter().map(|m| m.pid).collect();
    let mut history: HashMap<Uuid, Vec<milestone_slips::Model>> = HashMap::new();
    for slip in sqlx::query_as::<_, milestone_slips::Model>(
        "SELECT * FROM milestone_slips WHERE milestone_pid = ANY($1) ORDER BY id",
    )
    .bind(&pids)
    .fetch_all(pool)
    .await?
    {
        history.entry(slip.milestone_pid).or_default().push(slip);
    }
    let mut delays: HashMap<Uuid, Vec<Date>> = HashMap::new();
    for (plan, on) in sqlx::query_as::<_, (Uuid, Date)>(
        "SELECT plan_pid, decided_on FROM cutover_decisions
         WHERE plan_pid = ANY($1) AND outcome = 'delay_for_safety' AND decided_on IS NOT NULL",
    )
    .bind(plans)
    .fetch_all(pool)
    .await?
    {
        delays.entry(plan).or_default().push(on);
    }
    let names: HashMap<Uuid, String> =
        sqlx::query_as::<_, (Uuid, String)>("SELECT pid, name FROM plans WHERE pid = ANY($1)")
            .bind(plans)
            .fetch_all(pool)
            .await?
            .into_iter()
            .collect();
    let baselines: HashMap<Uuid, i64> = sqlx::query_as::<_, (Uuid, i64)>(
        "SELECT plan_pid, COUNT(*) FROM schedule_baselines WHERE plan_pid = ANY($1) GROUP BY plan_pid",
    )
    .bind(plans)
    .fetch_all(pool)
    .await?
    .into_iter()
    .collect();
    Ok(Held {
        history,
        delays,
        names,
        baselines,
    })
}

/// `GET /api/milestone-slips` — milestones moved later more than once, in the plans you can read.
#[debug_handler]
async fn list(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Query(q): Query<SlipParams>,
) -> Result<Response> {
    if let (Some(a), Some(b)) = (q.from, q.to)
        && b < a
    {
        return Err(unprocessable("to is before from"));
    }
    let mut rows: Vec<milestones::Model> = sqlx::query_as(
        "SELECT * FROM milestones m
         WHERE deleted_at IS NULL AND NOT done AND ($1::uuid IS NULL OR plan_pid = $1)
           AND (SELECT COUNT(*) FROM milestone_slips s WHERE s.milestone_pid = m.pid AND s.to_due > s.from_due) >= $2
         ORDER BY due, id",
    )
    .bind(q.plan)
    .bind(i64::try_from(rules::REPEATED_MOVES).unwrap_or(i64::MAX))
    .fetch_all(crate::db::pool(&ctx))
    .await?;
    // Plans the caller cannot read are left out without a trace.
    let mut plans: Vec<Uuid> = rows.iter().map(|m| m.plan_pid).collect();
    plans.sort();
    plans.dedup();
    let readable = super::plan_access::readable_plans(&ctx, &caller, &plans).await;
    rows.retain(|m| readable.contains(&m.plan_pid));
    // Achieved through its tasks, so there is nothing left to re-plan.
    let linked: Vec<milestones::Model> = rows
        .iter()
        .filter(|m| rules::Mode::parse(&m.completion_mode) == Some(rules::Mode::Linked))
        .cloned()
        .collect();
    let achieved = super::milestones::achieved_by_tasks(&ctx, &linked).await?;
    rows.retain(|m| !achieved.contains(&m.pid));
    plans.retain(|p| readable.contains(p));

    let held = held(&ctx, &rows, &plans).await?;
    let zone = crate::tz::today_zone();
    let mut listed = Vec::new();
    let mut per_plan: BTreeMap<Uuid, usize> = BTreeMap::new();
    let mut truncated = false;
    for m in &rows {
        let slips = held.history.get(&m.pid).map_or(&[][..], Vec::as_slice);
        let safety = held.delays.get(&m.plan_pid).map_or(&[][..], Vec::as_slice);
        let mut counts = (0usize, 0usize);
        let mut moves = Vec::with_capacity(slips.len());
        let mut pairs = Vec::with_capacity(slips.len());
        for s in slips {
            let slip = Slip {
                from: s.from_due,
                to: s.to_due,
            };
            let recorded_on = crate::tz::local_today(s.created_at.into(), zone);
            let counted = rules::move_count(slip, recorded_on, (q.from, q.to), safety);
            counts.0 += usize::from(counted == MoveCount::Later);
            counts.1 += usize::from(counted == MoveCount::ForSafety);
            moves.push(json!({ "from": s.from_due, "to": s.to_due, "days": (s.to_due - s.from_due).num_days(),
                "recorded_on": recorded_on, "reason": s.reason, "counted_as": counted }));
            pairs.push(slip);
        }
        if counts.0 < rules::REPEATED_MOVES {
            continue;
        }
        if listed.len() == MAX_LISTED {
            truncated = true;
            break;
        }
        let summary = rules::slip_summary(&pairs, m.due);
        *per_plan.entry(m.plan_pid).or_default() += 1;
        listed.push(json!({
            "pid": m.pid, "plan_pid": m.plan_pid, "name": m.name,
            "kind": m.kind.as_deref().unwrap_or("milestone"),
            "due": m.due, "original_due": summary.original_due, "net_days": summary.net_days,
            "later_moves": counts.0, "later_moves_for_safety": counts.1, "moves": moves,
        }));
    }
    let plans: Vec<serde_json::Value> = per_plan
        .iter()
        .map(|(pid, n)| {
            let kept = held.baselines.get(pid);
            json!({ "plan_pid": pid, "plan": held.names.get(pid), "milestones": n,
                "baselines": kept.copied().unwrap_or(0), "rebaselines": kept.map(|k| k - 1) })
        })
        .collect();
    format::json(json!({
        "rule": { "later_moves_at_least": rules::REPEATED_MOVES, "safety_delay_days": rules::SAFETY_DELAY_DAYS, "days": "calendar" },
        "period": { "from": q.from, "to": q.to },
        "question": ["re_plan", "reduce", "stop"],
        "milestones": listed,
        "plans": plans,
        "truncated": truncated,
        "note": "A milestone is listed when its due date was moved later at least twice, counting the moves recorded in the period. A later move recorded from the day a cutover of the same plan was delayed for safety until fourteen days after it is shown as for_safety and not counted: the decision names no milestone, so another milestone of the plan moved in those days is not counted either. It works the other way too: a delay for safety whose date was moved before the decision was recorded, or later than those days, is counted as later. original_due, net_days, baselines and rebaselines are over the whole history whatever the period, in calendar days; original_due is the first recorded date. A milestone that is achieved, or has no recorded move, is not here; moves made before this service recorded them are unknown. rebaselines is null for a plan whose schedule was never baselined. The order is by due date, not by how much a date moved.",
    }))
}
