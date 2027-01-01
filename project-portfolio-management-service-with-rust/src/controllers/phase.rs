//! The **project phase** surface (entity spec §5.9.4 / §9.2b / FR-30).
//!
//! Pure rules live in [`crate::phase`]. Three things this controller is
//! responsible for keeping true:
//!
//! - **The payload and the column agree.** `phase` is a field on the
//!   matcher's `Plan` (informational-only, never scored) *and* a
//!   denormalized column, and both are written together — the same
//!   contract `name` and `parent_pid` already carry.
//! - **The log is append-only.** There is no edit or delete route: a
//!   phase history that can be rewritten cannot support a duration
//!   claim.
//! - **Phase never gates an operational write.** Nothing here is
//!   consulted by the task, issue, or sprint paths, and that is
//!   deliberate — refusing writes on the basis of a phase teaches
//!   operators to misreport it.

use crate::prelude::*;
use axa::error::ErrorDetail;
use axum::http::{HeaderMap, StatusCode};
use project_portfolio_management_matcher::PlanPhase;
use serde::Deserialize;
use uuid::Uuid;

use super::find_live_plan as find_plan;
use crate::auth::MaybeAuthUser;
use crate::models::_entities::phase_transitions;
use crate::models::audit_logs::Model as AuditModel;
use crate::phase as rules;

/// `422` naming what was wrong, not merely that something was.
fn refuse(detail: &rules::Refusal) -> Error {
    let message = match detail {
        rules::Refusal::SkippedPhase { skipped } => format!(
            "advancement is one step at a time: this would skip `{skipped}`. \
             Move through it, or record the plan where it truly is."
        ),
        rules::Refusal::SilentRegression => {
            "a backward move is permitted but must carry a `reason`: re-planning is \
             normal, an unexplained regression is not"
                .to_string()
        }
        rules::Refusal::NoChange => "the plan is already in that phase".to_string(),
    };
    Error::CustomError(
        StatusCode::UNPROCESSABLE_ENTITY,
        ErrorDetail::new("unprocessable", &message),
    )
}

/// `PUT /api/plans/{pid}/phase` body.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct PhasePayload {
    /// Target phase name. An unrecognized name is refused, never coerced.
    phase: String,
    /// Why; required for a backward move, and recorded with the transition.
    #[serde(default)]
    reason: Option<String>,
    /// Start control (EX-8): why a refused start should go ahead anyway (10 or more characters).
    #[serde(default)]
    start_override_reason: Option<String>,
}

/// How often a start asks for a place that another programme takes before it.
const START_TRIES: usize = 3;

/// The transaction of a phase move, with the plan locked, the move checked on the plan as it is now, and, for a
/// programme that starts (EX-8), its place in delivery taken.
async fn begin_move(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
    mut plan: crate::models::plans::Model,
    to: PlanPhase,
    payload: &PhasePayload,
) -> Result<(
    crate::db::Tx,
    crate::models::plans::Model,
    Option<PlanPhase>,
)> {
    for _ in 0..START_TRIES {
        // A programme moving into delivery meets the limit and the constraint pool.
        let start = if to == PlanPhase::Executing {
            super::start_control::gate(ctx, caller, &plan, payload.start_override_reason.as_deref())
                .await?
        } else {
            None
        };
        let mut tx = crate::db::begin(ctx).await?;
        // Lock the row and check the move again: another change may have landed since it was read, and the digests must
        // cover the row as it is now.
        let now: crate::models::plans::Model =
            sqlx::query_as("SELECT * FROM plans WHERE id = $1 AND deleted_at IS NULL FOR UPDATE")
                .bind(plan.id)
                .fetch_optional(tx.conn())
                .await?
                .ok_or(Error::NotFound)?;
        let from = now.phase.as_deref().and_then(PlanPhase::parse);
        rules::check_move(from, to, payload.reason.as_deref()).map_err(|e| refuse(&e))?;
        // The gate judged a plan in another phase: ask it about this one (AU-134).
        if to == PlanPhase::Executing && (&now.phase, &now.kind) != (&plan.phase, &plan.kind) {
            tx.rollback().await?;
            plan = now;
            continue;
        }
        let placed = match &start {
            Some(start) => start.take_place(&mut tx, caller, now.pid).await?,
            None => true,
        };
        if placed {
            return Ok((tx, now, from));
        }
        // The last place went to another programme since the gate counted: ask again, which refuses and queues this one.
        tx.rollback().await?;
    }
    Err(super::conflict(
        "this programme or others are changing at the same moment; try again",
    ))
}

/// `PUT /api/plans/{pid}/phase` — advance one step, or move back with a
/// stated reason.
#[debug_handler]
async fn set_phase(
    Path(pid): Path<String>,
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Json(payload): Json<PhasePayload>,
) -> Result<Response> {
    let plan = find_plan(&ctx, &pid).await?;

    // An unrecognized token is refused, never coerced to a default: a
    // typo must not silently place a plan in Initiating.
    let Some(to) = PlanPhase::parse(&payload.phase) else {
        return Err(Error::CustomError(
            StatusCode::UNPROCESSABLE_ENTITY,
            ErrorDetail::new(
                "unprocessable",
                "phase must be one of initiating, planning, executing, controlling, closing",
            ),
        ));
    };
    let from = plan.phase.as_deref().and_then(PlanPhase::parse);
    rules::check_move(from, to, payload.reason.as_deref()).map_err(|e| refuse(&e))?;
    let (mut tx, plan, from) = begin_move(&ctx, &caller, plan, to, &payload).await?;
    sqlx::query(
        "INSERT INTO phase_transitions (pid, plan_pid, from_phase, to_phase, actor, reason, occurred_at)
         VALUES ($1, $2, $3, $4, $5, $6, clock_timestamp())",
    )
    .bind(Uuid::new_v4())
    .bind(plan.pid)
    .bind(from.map(PlanPhase::token))
    .bind(to.token())
    .bind(caller.actor())
    .bind(payload.reason.as_deref())
    .execute(tx.conn())
    .await?;

    // Payload and column together, so the two cannot drift.
    let plan_pid = plan.pid;
    plan.set_phase_on(&mut tx, to).await?;

    // OF-10: schedule a follow-up review if a published phase-entry assessment exists for `to`.
    // Phase never gates an operational write: unmet criteria are recorded as a finding only.
    let follow_up_review =
        super::phase_entry::schedule_follow_up_on(&mut tx, &caller, plan_pid, to.token()).await?;

    AuditModel::record_on(tx.conn(), plan_pid, "phase_changed", caller.actor(), None)
        .await
        .map_err(super::audit_failed)?;
    tx.commit().await?;

    // Workflow automation (FR-32). The phase change is already
    // committed, so a rule that fails is logged as a failed run and
    // never undoes the operator's move — the invariant the board move
    // already holds.
    //
    // `plan_phase_changed` is deliberately its own trigger, not folded
    // into `plan_stage_changed`: the gate stage and the project phase
    // are separate ordered vocabularies (§1.5.1), and one rule firing
    // on both would fire on the wrong kind of change half the time.
    super::automation::fire(
        &ctx,
        &crate::automation::TriggerFact {
            kind: "plan_phase_changed".to_string(),
            plan_pid,
            from_status: from.map(|phase| phase.token().to_string()),
            to_status: Some(to.token().to_string()),
        },
        "plan",
        plan_pid,
        caller.actor(),
    )
    .await;

    format::json(serde_json::json!({
        "phase": to.token(),
        "next_phase": rules::next_phase(Some(to)).map(PlanPhase::token),
        "follow_up_review": follow_up_review,
    }))
}

/// `GET /api/plans/{pid}/phase-history` — the transitions and the time
/// spent in each phase, **every phase present even at zero**.
#[debug_handler]
async fn history(
    Path(pid): Path<String>,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
) -> Result<Response> {
    let plan = find_plan(&ctx, &pid).await?;
    let rows: Vec<phase_transitions::Model> =
        sqlx::query_as("SELECT * FROM phase_transitions WHERE plan_pid = $1 ORDER BY occurred_at")
            .bind(plan.pid)
            .fetch_all(crate::db::pool(&ctx))
            .await?;

    let facts: Vec<rules::TransitionFact> = rows
        .iter()
        .filter_map(|row| {
            PlanPhase::parse(&row.to_phase).map(|to| rules::TransitionFact {
                to,
                at_ms: row.occurred_at.timestamp_millis(),
            })
        })
        .collect();

    let current = plan.phase.as_deref().and_then(PlanPhase::parse);
    let body = serde_json::json!({
        "plan_pid": plan.pid.to_string(),
        "current_phase": current.map(PlanPhase::token),
        "next_phase": rules::next_phase(current).map(PlanPhase::token),
        "transitions": rows,
        "durations": super::or_overflow(
            rules::durations(&facts, crate::datetime::Timestamp::now().timestamp_millis()),
            "phase durations",
        )?,
        "as_of": crate::datetime::Timestamp::now(),
    });
    let etag = super::etag_of(&body);
    super::conditional_json(&headers, &etag, &body)
}

/// The phase routes. **No edit or delete route on the log** — that is
/// the append-only property, expressed as an absence.
#[must_use]
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/plans/{pid}/phase", put(set_phase))
        .add("/plans/{pid}/phase-history", get(history))
}
