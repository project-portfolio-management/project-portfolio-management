//! Milestones: create, list, reschedule, complete.

use super::super::unprocessable;
use serde::Deserialize;
use uuid::Uuid;

use crate::auth::MaybeAuthUser;
use crate::models::_entities::milestones;
use crate::models::audit_logs::Model as AuditModel;
use crate::models::visibility as vis_models;
use crate::prelude::*;
use crate::validation::MAX_TEXT_LEN;

/// `POST /api/plans/{pid}/milestones` body.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct MilestonePayload {
    /// Milestone name; required and capped at `MAX_TEXT_LEN`.
    name: String,
    /// Due date.
    due: crate::datetime::Date,
    /// Optional kind (`milestone` / `demo` / `release` / `checkpoint`);
    /// absent reads as `milestone`.
    #[serde(default)]
    kind: Option<String>,
    /// Optional accountable owner (`person:` / `worker:` URN; OF-6).
    #[serde(default)]
    owner_ref: Option<String>,
    /// Optional owner role label for non-ranked role load views (OF-6, OF-P4).
    #[serde(default)]
    owner_role: Option<String>,
    /// Optional owner post state (`confirmed` default, `interim`, or `vacant`; OF-6).
    #[serde(default)]
    owner_status: Option<String>,
    /// Optional authority declaration (`not_asked` default, `yes`, `in_part`, or `no`; OF-6).
    #[serde(default)]
    authority_held: Option<String>,
    /// What authority is missing (required when `authority_held` is `no`, optional for `in_part`; OF-6).
    #[serde(default)]
    authority_missing: Option<String>,
}

/// `POST /api/plans/{pid}/milestones`. Adds a not-yet-done milestone to a live plan after validating name, kind and optional ownership fields (OF-6), and audits `milestone_added` in the same transaction.
#[debug_handler]
pub(super) async fn create_milestone(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
    Json(payload): Json<MilestonePayload>,
) -> Result<Response> {
    if payload.name.trim().is_empty() || crate::validation::too_long(&payload.name, MAX_TEXT_LEN) {
        return Err(unprocessable("name is required (and capped)"));
    }
    if let Some(kind) = payload.kind.as_deref()
        && !crate::engineering::MILESTONE_KINDS.contains(&kind)
    {
        return Err(unprocessable(&format!(
            "kind must be one of {:?}",
            crate::engineering::MILESTONE_KINDS
        )));
    }
    let owner_ref = match payload.owner_ref.as_deref() {
        None => None,
        Some(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty()
                || trimmed.chars().count() > 200
                || !super::super::governance::valid_ref(trimmed, &["person", "worker"])
            {
                return Err(unprocessable(
                    "owner_ref must be a person:/worker: URN (at most 200 characters)",
                ));
            }
            Some(trimmed.to_string())
        }
    };
    let ownership = crate::milestones::validate_ownership(
        payload.owner_role.as_deref(),
        payload.owner_status.as_deref().unwrap_or("confirmed"),
        payload.authority_held.as_deref().unwrap_or("not_asked"),
        payload.authority_missing.as_deref(),
    )
    .map_err(|msg| unprocessable(&msg))?;
    let item = super::super::governance::find_item(&ctx, &pid).await?;
    let row_pid = Uuid::new_v4();
    let mut tx = crate::db::begin(&ctx).await?;
    sqlx::query(
        "INSERT INTO milestones
            (pid, plan_pid, name, due, kind, done, deleted_at,
             owner_ref, owner_role, owner_status, authority_held, authority_missing)
         VALUES ($1, $2, $3, $4, $5, FALSE, NULL, $6, $7, $8, $9, $10)",
    )
    .bind(row_pid)
    .bind(item.pid)
    .bind(&payload.name)
    .bind(payload.due)
    .bind(&payload.kind)
    .bind(owner_ref.as_deref())
    .bind(ownership.owner_role.as_deref())
    .bind(ownership.owner_status)
    .bind(ownership.authority_held)
    .bind(ownership.authority_missing.as_deref())
    .execute(tx.conn())
    .await?;
    AuditModel::record_on(tx.conn(), row_pid, "milestone_added", caller.actor(), None)
        .await
        .map_err(super::super::audit_failed)?;
    tx.commit().await?;
    format::json(serde_json::json!({ "pid": row_pid.to_string() }))
}

/// `GET /api/plans/{pid}/milestones` — due-date order, with
/// overdue flags and ownership / authority fields (OF-6).
#[debug_handler]
pub(super) async fn list_milestones(
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let item = super::super::governance::find_item(&ctx, &pid).await?;
    let today = crate::tz::deployment_today();
    let rows = vis_models::milestones_for(&ctx, item.pid).await?;
    let views: Vec<_> = rows
        .into_iter()
        .map(|m| {
            serde_json::json!({
                "pid": m.pid.to_string(), "name": m.name, "due": m.due,
                "kind": m.kind.as_deref().unwrap_or("milestone"),
                "done": m.done, "overdue": !m.done && m.due < today,
                "owner_ref": m.owner_ref,
                "owner_role": m.owner_role,
                "owner_status": m.owner_status,
                "authority_held": m.authority_held,
                "authority_missing": m.authority_missing,
            })
        })
        .collect();
    format::json(views)
}

/// `PUT /api/plans/{pid}/milestones/{m_pid}` body.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct MilestoneReschedulePayload {
    /// New due date; the `milestone_due_changed` trigger fires only when it differs from the current one.
    due: crate::datetime::Date,
    /// Why it moved; kept in the slip history (optional, up to 500 characters).
    #[serde(default)]
    reason: Option<String>,
}

/// `PUT /api/plans/{pid}/milestones/{m_pid}` — reschedule a milestone's
/// `due` date.
///
/// Added for T-28g: the `milestone_due_changed` trigger needs a real
/// write path, and none existed before this — a milestone could be
/// created and completed, never moved. Fires the trigger only when
/// `due` actually changes, mirroring `plans::update`'s
/// `plan_timeframe_changed` firing.
#[debug_handler]
pub(super) async fn reschedule_milestone(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path((pid, m_pid)): Path<(String, String)>,
    Json(payload): Json<MilestoneReschedulePayload>,
) -> Result<Response> {
    let item = super::super::governance::find_item(&ctx, &pid).await?;
    let m_pid = super::super::parse_pid(&m_pid)?;
    let milestone = vis_models::find_milestone(&ctx, m_pid).await?;
    if milestone.plan_pid != item.pid {
        return Err(Error::NotFound);
    }
    if payload
        .reason
        .as_deref()
        .is_some_and(|r| r.chars().count() > 500)
    {
        return Err(unprocessable("reason is at most 500 characters"));
    }
    let row_pid = milestone.pid;
    let mut tx = crate::db::begin(&ctx).await?;
    // The date it moves from is the one it has now: of two requests at once, the second must not record the first's move.
    let old_due: crate::datetime::Date = sqlx::query_scalar(
        "SELECT due FROM milestones WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(milestone.id)
    .fetch_optional(tx.conn())
    .await?
    .ok_or(Error::NotFound)?;
    // The one column the update set before SQ-1, by id; no row back is an error, as before.
    let row: milestones::Model =
        sqlx::query_as("UPDATE milestones SET due = $1 WHERE id = $2 RETURNING *")
            .bind(payload.due)
            .bind(milestone.id)
            .fetch_one(tx.conn())
            .await?;
    // The slip history: one append-only row per actual move.
    if old_due != payload.due {
        sqlx::query(
            "INSERT INTO milestone_slips (pid, milestone_pid, from_due, to_due, reason, actor)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(Uuid::new_v4())
        .bind(row_pid)
        .bind(old_due)
        .bind(payload.due)
        .bind(
            payload
                .reason
                .as_deref()
                .map(str::trim)
                .filter(|r| !r.is_empty()),
        )
        .bind(caller.actor())
        .execute(tx.conn())
        .await?;
    }
    AuditModel::record_on(
        tx.conn(),
        row_pid,
        "milestone_rescheduled",
        caller.actor(),
        None,
    )
    .await
    .map_err(super::super::audit_failed)?;
    tx.commit().await?;

    if old_due != payload.due {
        super::super::automation::fire(
            &ctx,
            &crate::automation::TriggerFact {
                kind: "milestone_due_changed".to_string(),
                plan_pid: item.pid,
                from_status: Some(old_due.to_string()),
                to_status: Some(payload.due.to_string()),
            },
            "milestone",
            row_pid,
            caller.actor(),
        )
        .await;
    }

    format::json(serde_json::json!({
        "pid": row.pid.to_string(), "name": row.name, "due": row.due,
    }))
}

/// `POST /api/plans/{pid}/milestones/{m_pid}/complete` body (optional).
#[derive(Debug, Deserialize, Default, schemars::JsonSchema)]
pub(crate) struct MilestoneCompletePayload {
    /// Why. **Required** when the milestone is linked to tasks that are not all
    /// done: completing it by hand over open work is allowed, but not silently.
    #[serde(default)]
    reason: Option<String>,
}

/// `POST /api/plans/{pid}/milestones/{m_pid}/complete` — mark a milestone done.
/// The body is optional; a linked milestone with open tasks needs a `reason`.
#[debug_handler]
pub(super) async fn complete_milestone(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path((pid, m_pid)): Path<(String, String)>,
    body: axum::body::Bytes,
) -> Result<Response> {
    let payload: MilestoneCompletePayload = if body.iter().all(u8::is_ascii_whitespace) {
        MilestoneCompletePayload::default()
    } else {
        serde_json::from_slice(&body)
            .map_err(|_| unprocessable("body must be JSON like {\"reason\": \"…\"}"))?
    };
    let item = super::super::governance::find_item(&ctx, &pid).await?;
    let m_pid = super::super::parse_pid(&m_pid)?;
    let milestone = vis_models::find_milestone(&ctx, m_pid).await?;
    if milestone.plan_pid != item.pid {
        return Err(Error::NotFound);
    }
    let reason = payload
        .reason
        .as_deref()
        .map(str::trim)
        .filter(|r| !r.is_empty())
        .map(str::to_string);
    if reason.as_deref().is_some_and(|r| r.chars().count() > 500) {
        return Err(unprocessable("reason is at most 500 characters"));
    }
    // A linked milestone with open tasks may be completed by hand, but only
    // with a reason that says so.
    let progress = super::super::milestones::linked_progress(&ctx, &milestone).await?;
    let open = progress.iter().filter(|c| !**c).count();
    if milestone.completion_mode == "linked" && open > 0 && reason.is_none() {
        return Err(unprocessable(&format!(
            "{open} of {} linked tasks are not done; give a reason to complete the milestone anyway",
            progress.len()
        )));
    }
    let row_pid = milestone.pid;
    // Stamp the completion instant for the delivery-flow metrics
    // (idempotent completes keep the first stamp).
    let done_at: crate::datetime::OffsetDateTime = milestone
        .done_at
        .unwrap_or_else(|| crate::datetime::Timestamp::now().into());
    let mut tx = crate::db::begin(&ctx).await?;
    // The columns the update set before SQ-1 (`done_reason` only when a reason is given), by id; no row back is an
    // error.
    let row: milestones::Model = if let Some(reason) = reason.as_deref() {
        sqlx::query_as(
            "UPDATE milestones SET done = TRUE, done_at = $1, done_reason = $2 WHERE id = $3 RETURNING *",
        )
        .bind(done_at)
        .bind(reason)
        .bind(milestone.id)
        .fetch_one(tx.conn())
        .await?
    } else {
        sqlx::query_as("UPDATE milestones SET done = TRUE, done_at = $1 WHERE id = $2 RETURNING *")
            .bind(done_at)
            .bind(milestone.id)
            .fetch_one(tx.conn())
            .await?
    };
    AuditModel::record_on(
        tx.conn(),
        row_pid,
        "milestone_completed",
        caller.actor(),
        reason
            .as_ref()
            .map(|r| serde_json::json!({ "reason": r, "open_linked_tasks": open })),
    )
    .await
    .map_err(super::super::audit_failed)?;
    tx.commit().await?;
    format::json(row)
}
