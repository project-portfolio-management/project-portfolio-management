//! Stop checklists on DP-5 stop decisions and long-pause findings (OF-9).
//! Rules in [`crate::stop_checklist`].
//!
//! A stop is never automatic (OF-P6) and deletes nothing. Once a programme has a recorded DP-5
//! `stopped` decision, a stop checklist captures who must be told and by when, snapshots every
//! waiting child plan, planned gate and outgoing dependency so each receives an explicit answer
//! (`released`, `re_pointed`, or `closed`), records thanks and lessons review, and keeps any
//! workforce-service hold reference. An unanswered dependant always keeps the checklist open.
//!
//! `GET /api/programmes/long-pauses` covers the opposite case: programmes paused past a stated
//! calendar-day threshold, with what is still waiting on them.

use std::collections::{HashMap, HashSet};

use crate::datetime::Date;
use crate::prelude::*;
use axum::http::StatusCode;
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use super::{refuse, unprocessable_entity as unprocessable};
use crate::auth::MaybeAuthUser;
use crate::gate_decisions::{self as gate_rules, Decision};
use crate::models::_entities::{
    plans, programme_status_decisions as decisions, stop_checklist_dependants, stop_checklists,
};
use crate::models::audit_logs::Model as AuditModel;
use crate::stop_checklist::{self as rules, NotifyEntry};

/// Most long-paused programmes listed in one answer; `counts` covers all, `truncated` says when
/// there were more.
const MAX_LISTED: usize = 500;

/// Optional patch field distinguishing omitted (keep existing) from explicit JSON `null` (clear).
#[derive(Debug, Default)]
enum PatchOpt<T> {
    #[default]
    Missing,
    Null,
    Set(T),
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for PatchOpt<T> {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        Option::<T>::deserialize(deserializer).map(|opt| match opt {
            Some(v) => Self::Set(v),
            None => Self::Null,
        })
    }
}

impl<T: schemars::JsonSchema> schemars::JsonSchema for PatchOpt<T> {
    fn inline_schema() -> bool {
        Option::<T>::inline_schema()
    }

    fn schema_name() -> std::borrow::Cow<'static, str> {
        Option::<T>::schema_name()
    }

    fn json_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        Option::<T>::json_schema(generator)
    }
}

/// The stop-checklist and long-pause routes.
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/plans/{pid}/stop-checklist", post(open_checklist))
        .add("/plans/{pid}/stop-checklist", get(get_checklist))
        .add("/plans/{pid}/stop-checklist", put(update_checklist))
        .add(
            "/plans/{pid}/stop-checklist/dependants/{dep_pid}",
            put(answer_dependant),
        )
        .add(
            "/plans/{pid}/stop-checklist/complete",
            post(complete_checklist),
        )
        .add("/programmes/long-pauses", get(long_pauses))
}

/// `POST /api/plans/{pid}/stop-checklist` body.
#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
pub(crate) struct OpenChecklistBody {
    /// Who needs to be told and by when (shown, never auto-sent).
    #[serde(default)]
    notify_list: Vec<NotifyEntry>,
    /// Optional note of thanks to the people who worked on the programme.
    #[serde(default)]
    thanks_note: Option<String>,
    /// Whether lessons learned have been reviewed/recorded.
    #[serde(default)]
    lessons_reviewed: bool,
    /// Optional reference to a hold owned by the workforce service (e.g. recruitment freeze).
    #[serde(default)]
    workforce_hold_ref: Option<String>,
}

/// Load a stop checklist and render its full view (dependants, lessons, blockers).
/// Filters out dependants whose target plan or dependency successor belongs to a plan the caller
/// cannot read, without ever touching the pool while a transaction is open.
async fn checklist_view(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
    row: &stop_checklists::Model,
) -> Result<Value> {
    let pool = crate::db::pool(ctx);
    let mut dependants: Vec<stop_checklist_dependants::Model> = sqlx::query_as(
        "SELECT * FROM stop_checklist_dependants WHERE checklist_pid = $1 ORDER BY id",
    )
    .bind(row.pid)
    .fetch_all(pool)
    .await?;

    // Check target readability via the snapshotted `target_plan_pid` so private children or
    // dependency successors are never disclosed even after a dependency row is deleted (OF-9 / RM-8).
    let mut check_plans: Vec<Uuid> = dependants.iter().map(|d| d.target_plan_pid).collect();
    check_plans.sort_unstable();
    check_plans.dedup();
    let readable = if check_plans.is_empty() {
        HashSet::new()
    } else {
        super::plan_access::readable_plans(ctx, caller, &check_plans).await
    };
    let total_unanswered = dependants.iter().filter(|d| d.answer.is_none()).count();
    dependants.retain(|d| readable.contains(&d.target_plan_pid));

    let lessons: Vec<(
        Uuid,
        String,
        String,
        String,
        crate::datetime::OffsetDateTime,
    )> = sqlx::query_as(
        "SELECT pid, summary, occasion, category, created_at FROM lessons
             WHERE plan_pid = $1 AND deleted_at IS NULL ORDER BY id",
    )
    .bind(row.plan_pid)
    .fetch_all(pool)
    .await?;

    let visible_unanswered = dependants.iter().filter(|d| d.answer.is_none()).count();
    let blockers = rules::completion_blockers(
        total_unanswered,
        row.thanks_note.is_some(),
        row.lessons_reviewed,
    );
    let dep_views: Vec<Value> = dependants
        .iter()
        .map(|d| {
            json!({
                "pid": d.pid,
                "dependant_kind": d.dependant_kind,
                "dependant_pid": d.dependant_pid,
                "label": d.label,
                "answer": d.answer,
                "answer_note": d.answer_note,
                "answered_by": d.answered_by,
                "answered_at": d.answered_at,
            })
        })
        .collect();
    let lesson_views: Vec<Value> = lessons
        .into_iter()
        .map(|(pid, summary, occasion, category, created_at)| {
            json!({
                "pid": pid,
                "summary": summary,
                "occasion": occasion,
                "category": category,
                "created_at": created_at,
            })
        })
        .collect();

    Ok(json!({
        "pid": row.pid,
        "plan_pid": row.plan_pid,
        "decision_pid": row.decision_pid,
        "status": row.status,
        "notify_list": row.notify_list,
        "thanks_note": row.thanks_note,
        "thanks_recorded_at": row.thanks_recorded_at,
        "lessons_reviewed": row.lessons_reviewed,
        "lessons": lesson_views,
        "workforce_hold_ref": row.workforce_hold_ref,
        "workforce_hold_forwarded": false,
        "dependants": dep_views,
        "counts": {
            "dependants_total": dependants.len(),
            "dependants_answered": dependants.len() - visible_unanswered,
            "dependants_unanswered": visible_unanswered,
            "lessons_count": lesson_views.len(),
        },
        "ready_to_complete": row.status == "open" && blockers.is_empty(),
        "blockers": blockers,
        "opened_by": row.opened_by,
        "completed_by": row.completed_by,
        "completed_at": row.completed_at,
        "note": "A stop deletes nothing and is never automatic (OF-9, OF-P6). The notify_list is shown for a person to act on, not sent automatically. An unanswered dependant (including any in a plan the caller cannot read) keeps the checklist open. workforce_hold_ref is stored as a reference for the workforce service; live dispatch over the workforce bridge is not yet wired.",
    }))
}

/// `POST /api/plans/{pid}/stop-checklist` — open a stop checklist on a stopped programme,
/// snapshotting every waiting child plan, unsettled planned gate and live outgoing dependency
/// without deleting any record (OF-9).
#[expect(clippy::too_many_lines)] // one atomic transaction snapshotting three dependant kinds
#[debug_handler]
async fn open_checklist(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
    Json(b): Json<OpenChecklistBody>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let notify = rules::validate_notify_list(&b.notify_list).map_err(|e| unprocessable(&e))?;
    let thanks =
        rules::validate_optional_text("thanks_note", b.thanks_note.as_deref(), rules::MAX_NOTE_LEN)
            .map_err(|e| unprocessable(&e))?;
    let hold_ref = rules::validate_optional_text(
        "workforce_hold_ref",
        b.workforce_hold_ref.as_deref(),
        rules::MAX_HOLD_REF_LEN,
    )
    .map_err(|e| unprocessable(&e))?;

    let mut tx = crate::db::begin(&ctx).await?;
    super::advisory_lock_on(&mut tx, "stop-checklist", plan.pid).await?;

    let stopped: Option<decisions::Model> = sqlx::query_as(
        "SELECT * FROM programme_status_decisions
         WHERE plan_pid = $1 AND status = 'stopped'
         ORDER BY id DESC LIMIT 1",
    )
    .bind(plan.pid)
    .fetch_optional(tx.conn())
    .await?;
    let Some(decision) = stopped else {
        return Err(refuse(
            StatusCode::CONFLICT,
            "conflict",
            "a stop checklist requires a recorded DP-5 stop decision on this programme",
        ));
    };

    let existing: Option<Uuid> =
        sqlx::query_scalar("SELECT pid FROM stop_checklists WHERE plan_pid = $1 LIMIT 1")
            .bind(plan.pid)
            .fetch_optional(tx.conn())
            .await?;
    if existing.is_some() {
        return Err(refuse(
            StatusCode::CONFLICT,
            "conflict",
            "this programme already has a stop checklist",
        ));
    }

    let checklist_pid = Uuid::new_v4();
    let notify_json = serde_json::to_value(&notify)
        .map_err(|e| Error::string(&format!("serialize notify_list: {e}")))?;
    let thanks_at = thanks
        .as_ref()
        .map(|_| crate::datetime::OffsetDateTime::from(crate::datetime::Timestamp::now()));
    let row: stop_checklists::Model = sqlx::query_as(
        "INSERT INTO stop_checklists
            (pid, plan_pid, decision_pid, status, notify_list, thanks_note, thanks_recorded_at,
             lessons_reviewed, workforce_hold_ref, opened_by)
         VALUES ($1, $2, $3, 'open', $4, $5, $6, $7, $8, $9)
         RETURNING *",
    )
    .bind(checklist_pid)
    .bind(plan.pid)
    .bind(decision.pid)
    .bind(notify_json)
    .bind(thanks.as_deref())
    .bind(thanks_at)
    .bind(b.lessons_reviewed)
    .bind(hold_ref.as_deref())
    .bind(caller.actor())
    .fetch_one(tx.conn())
    .await?;

    // Snapshot waiting child plans, unsettled planned gates, and live outgoing cross-plan dependencies.
    let child_plans: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT pid, name FROM plans WHERE parent_pid = $1 AND deleted_at IS NULL ORDER BY id",
    )
    .bind(plan.pid)
    .fetch_all(tx.conn())
    .await?;
    for (child_pid, name) in child_plans {
        sqlx::query(
            "INSERT INTO stop_checklist_dependants
                (pid, checklist_pid, plan_pid, dependant_kind, dependant_pid, target_plan_pid, label)
             VALUES ($1, $2, $3, 'plan', $4, $4, $5)
             ON CONFLICT (checklist_pid, dependant_kind, dependant_pid) DO NOTHING",
        )
        .bind(Uuid::new_v4())
        .bind(checklist_pid)
        .bind(plan.pid)
        .bind(child_pid)
        .bind(name)
        .execute(tx.conn())
        .await?;
    }

    let gates: Vec<(Uuid, String, Date)> = sqlx::query_as(
        "SELECT pg.pid, pg.gate, pg.planned_on FROM planned_gates pg
         WHERE pg.plan_pid = $1
           AND NOT EXISTS (
               SELECT 1 FROM gate_reviews gr
               WHERE gr.plan_pid = pg.plan_pid
                 AND gr.gate = pg.gate
                 AND gr.decision IN ('approved', 'approved_with_conditions', 'rejected')
           )
         ORDER BY pg.gate",
    )
    .bind(plan.pid)
    .fetch_all(tx.conn())
    .await?;
    for (gate_pid, gate, planned_on) in gates {
        sqlx::query(
            "INSERT INTO stop_checklist_dependants
                (pid, checklist_pid, plan_pid, dependant_kind, dependant_pid, target_plan_pid, label)
             VALUES ($1, $2, $3, 'gate', $4, $3, $5)
             ON CONFLICT (checklist_pid, dependant_kind, dependant_pid) DO NOTHING",
        )
        .bind(Uuid::new_v4())
        .bind(checklist_pid)
        .bind(plan.pid)
        .bind(gate_pid)
        .bind(format!("{gate} ({planned_on})"))
        .execute(tx.conn())
        .await?;
    }

    let deps: Vec<(Uuid, Uuid, Uuid)> = sqlx::query_as(
        "SELECT d.pid, d.successor_pid, COALESCE(p_succ.pid, p_task.pid) AS target_plan_pid
         FROM plan_dependencies d
         LEFT JOIN plans p_succ ON p_succ.pid = d.successor_pid AND p_succ.deleted_at IS NULL
         LEFT JOIN tasks t_succ ON t_succ.pid = d.successor_pid AND t_succ.deleted_at IS NULL
         LEFT JOIN plans p_task ON p_task.pid = t_succ.plan_pid AND p_task.deleted_at IS NULL
         WHERE (d.predecessor_pid = $1
                OR EXISTS (SELECT 1 FROM tasks t WHERE t.pid = d.predecessor_pid AND t.plan_pid = $1 AND t.deleted_at IS NULL))
           AND d.successor_pid <> $1
           AND (p_succ.pid IS NOT NULL OR (t_succ.pid IS NOT NULL AND p_task.pid IS NOT NULL AND t_succ.plan_pid <> $1))
         ORDER BY d.id",
    )
    .bind(plan.pid)
    .fetch_all(tx.conn())
    .await?;
    for (dep_pid, successor_pid, target_plan_pid) in deps {
        sqlx::query(
            "INSERT INTO stop_checklist_dependants
                (pid, checklist_pid, plan_pid, dependant_kind, dependant_pid, target_plan_pid, label)
             VALUES ($1, $2, $3, 'dependency', $4, $5, $6)
             ON CONFLICT (checklist_pid, dependant_kind, dependant_pid) DO NOTHING",
        )
        .bind(Uuid::new_v4())
        .bind(checklist_pid)
        .bind(plan.pid)
        .bind(dep_pid)
        .bind(target_plan_pid)
        .bind(format!("dependency -> {successor_pid}"))
        .execute(tx.conn())
        .await?;
    }

    AuditModel::record_on(
        tx.conn(),
        plan.pid,
        "stop_checklist_opened",
        caller.actor(),
        Some(json!({ "checklist_pid": checklist_pid, "decision_pid": decision.pid })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;

    format::json(checklist_view(&ctx, &caller, &row).await?)
}

/// `GET /api/plans/{pid}/stop-checklist` — read a stopped programme's stop checklist.
#[debug_handler]
async fn get_checklist(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let row: stop_checklists::Model =
        sqlx::query_as("SELECT * FROM stop_checklists WHERE plan_pid = $1 LIMIT 1")
            .bind(plan.pid)
            .fetch_optional(crate::db::pool(&ctx))
            .await?
            .ok_or(Error::NotFound)?;
    format::json(checklist_view(&ctx, &caller, &row).await?)
}

/// `PUT /api/plans/{pid}/stop-checklist` body.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct UpdateChecklistBody {
    /// Replace the "who is told and by when" list; omit to keep.
    #[serde(default)]
    notify_list: Option<Vec<NotifyEntry>>,
    /// Thanks note; omit to keep, `null` to clear.
    #[serde(default)]
    thanks_note: PatchOpt<String>,
    /// Whether lessons have been reviewed; omit to keep.
    #[serde(default)]
    lessons_reviewed: Option<bool>,
    /// Workforce-service hold reference; omit to keep, `null` to clear.
    #[serde(default)]
    workforce_hold_ref: PatchOpt<String>,
}

/// `PUT /api/plans/{pid}/stop-checklist` — update notify list, thanks, lessons flag or workforce
/// hold reference while the checklist is open (OF-9).
#[debug_handler]
async fn update_checklist(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
    Json(b): Json<UpdateChecklistBody>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let mut tx = crate::db::begin(&ctx).await?;
    let existing: stop_checklists::Model =
        sqlx::query_as("SELECT * FROM stop_checklists WHERE plan_pid = $1 FOR UPDATE")
            .bind(plan.pid)
            .fetch_optional(tx.conn())
            .await?
            .ok_or(Error::NotFound)?;
    if existing.status != "open" {
        return Err(refuse(
            StatusCode::CONFLICT,
            "conflict",
            "completed stop checklists cannot be edited",
        ));
    }

    let next_notify = match b.notify_list {
        Some(entries) => {
            let valid = rules::validate_notify_list(&entries).map_err(|e| unprocessable(&e))?;
            serde_json::to_value(&valid)
                .map_err(|e| Error::string(&format!("serialize notify_list: {e}")))?
        }
        None => existing.notify_list.clone(),
    };
    let (next_thanks, next_thanks_at) = match b.thanks_note {
        PatchOpt::Missing => (existing.thanks_note.clone(), existing.thanks_recorded_at),
        PatchOpt::Null => (None, None),
        PatchOpt::Set(raw) => {
            let clean =
                rules::validate_optional_text("thanks_note", Some(&raw), rules::MAX_NOTE_LEN)
                    .map_err(|e| unprocessable(&e))?;
            let at = existing.thanks_recorded_at.unwrap_or_else(|| {
                crate::datetime::OffsetDateTime::from(crate::datetime::Timestamp::now())
            });
            (clean, Some(at))
        }
    };
    let next_lessons = b.lessons_reviewed.unwrap_or(existing.lessons_reviewed);
    let next_hold = match b.workforce_hold_ref {
        PatchOpt::Missing => existing.workforce_hold_ref.clone(),
        PatchOpt::Null => None,
        PatchOpt::Set(raw) => {
            rules::validate_optional_text("workforce_hold_ref", Some(&raw), rules::MAX_HOLD_REF_LEN)
                .map_err(|e| unprocessable(&e))?
        }
    };

    let row: stop_checklists::Model = sqlx::query_as(
        "UPDATE stop_checklists
         SET notify_list = $1,
             thanks_note = $2,
             thanks_recorded_at = $3,
             lessons_reviewed = $4,
             workforce_hold_ref = $5,
             updated_at = now()
         WHERE id = $6
         RETURNING *",
    )
    .bind(next_notify)
    .bind(next_thanks.as_deref())
    .bind(next_thanks_at)
    .bind(next_lessons)
    .bind(next_hold.as_deref())
    .bind(existing.id)
    .fetch_one(tx.conn())
    .await?;

    AuditModel::record_on(
        tx.conn(),
        plan.pid,
        "stop_checklist_updated",
        caller.actor(),
        Some(json!({
            "checklist_pid": row.pid,
            "lessons_reviewed": row.lessons_reviewed,
            "thanks_recorded": row.thanks_note.is_some(),
            "workforce_hold_ref": row.workforce_hold_ref,
        })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;

    format::json(checklist_view(&ctx, &caller, &row).await?)
}

/// `PUT /api/plans/{pid}/stop-checklist/dependants/{dep_pid}` body.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct AnswerDependantBody {
    /// Disposition of the waiting item: `released`, `re_pointed`, or `closed`.
    answer: String,
    /// Optional note explaining the disposition (up to 1000 characters).
    #[serde(default)]
    note: Option<String>,
}

/// `PUT /api/plans/{pid}/stop-checklist/dependants/{dep_pid}` — answer one waiting dependant on an
/// open stop checklist (OF-9).
#[debug_handler]
async fn answer_dependant(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path((pid, dep_pid)): Path<(String, String)>,
    Json(b): Json<AnswerDependantBody>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let dep_pid = super::parse_pid(&dep_pid)?;
    let (answer, note) = rules::validate_dependant_answer(&b.answer, b.note.as_deref())
        .map_err(|e| unprocessable(&e))?;

    // Check target readability via snapshotted `target_plan_pid` on the pool BEFORE opening `tx`
    // (avoids deadlocking a 1-connection pool, prevents answering or disclosing a private child or
    // successor, and continues working even after a dependency row is hard-deleted).
    let pool = crate::db::pool(&ctx);
    let target_plan_pid: Option<Uuid> = sqlx::query_scalar(
        "SELECT target_plan_pid FROM stop_checklist_dependants
         WHERE pid = $1 AND plan_pid = $2 LIMIT 1",
    )
    .bind(dep_pid)
    .bind(plan.pid)
    .fetch_optional(pool)
    .await?;
    let Some(target_plan_pid) = target_plan_pid else {
        return Err(Error::NotFound);
    };
    let readable = super::plan_access::readable_plans(&ctx, &caller, &[target_plan_pid]).await;
    if !readable.contains(&target_plan_pid) {
        return Err(Error::NotFound);
    }

    let mut tx = crate::db::begin(&ctx).await?;
    let checklist: stop_checklists::Model =
        sqlx::query_as("SELECT * FROM stop_checklists WHERE plan_pid = $1 FOR UPDATE")
            .bind(plan.pid)
            .fetch_optional(tx.conn())
            .await?
            .ok_or(Error::NotFound)?;
    if checklist.status != "open" {
        return Err(refuse(
            StatusCode::CONFLICT,
            "conflict",
            "completed stop checklists cannot be edited",
        ));
    }

    let updated: Option<stop_checklist_dependants::Model> = sqlx::query_as(
        "UPDATE stop_checklist_dependants
         SET answer = $1,
             answer_note = $2,
             answered_by = $3,
             answered_at = now(),
             updated_at = now()
         WHERE pid = $4 AND checklist_pid = $5 AND plan_pid = $6
         RETURNING *",
    )
    .bind(answer)
    .bind(note.as_deref())
    .bind(caller.actor())
    .bind(dep_pid)
    .bind(checklist.pid)
    .bind(plan.pid)
    .fetch_optional(tx.conn())
    .await?;
    let Some(dep) = updated else {
        return Err(Error::NotFound);
    };

    AuditModel::record_on(
        tx.conn(),
        plan.pid,
        "stop_dependant_answered",
        caller.actor(),
        Some(json!({
            "checklist_pid": checklist.pid,
            "dependant_row_pid": dep.pid,
            "dependant_pid": dep.dependant_pid,
            "dependant_kind": dep.dependant_kind,
            "answer": dep.answer,
        })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;

    format::json(json!({
        "pid": dep.pid,
        "dependant_kind": dep.dependant_kind,
        "dependant_pid": dep.dependant_pid,
        "label": dep.label,
        "answer": dep.answer,
        "answer_note": dep.answer_note,
        "answered_by": dep.answered_by,
        "answered_at": dep.answered_at,
    }))
}

/// `POST /api/plans/{pid}/stop-checklist/complete` — complete a stop checklist once every
/// dependant is answered and thanks and lessons review are recorded (OF-9).
#[debug_handler]
async fn complete_checklist(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let mut tx = crate::db::begin(&ctx).await?;
    let existing: stop_checklists::Model =
        sqlx::query_as("SELECT * FROM stop_checklists WHERE plan_pid = $1 FOR UPDATE")
            .bind(plan.pid)
            .fetch_optional(tx.conn())
            .await?
            .ok_or(Error::NotFound)?;
    if existing.status != "open" {
        return Err(refuse(
            StatusCode::CONFLICT,
            "conflict",
            "stop checklist is already completed",
        ));
    }

    let unanswered: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM stop_checklist_dependants
         WHERE checklist_pid = $1 AND answer IS NULL",
    )
    .bind(existing.pid)
    .fetch_one(tx.conn())
    .await?;
    let blockers = rules::completion_blockers(
        usize::try_from(unanswered).unwrap_or(usize::MAX),
        existing.thanks_note.is_some(),
        existing.lessons_reviewed,
    );
    if !blockers.is_empty() {
        return Err(refuse(
            StatusCode::CONFLICT,
            "checklist_incomplete",
            &format!(
                "stop checklist cannot complete while these remain open: {}",
                blockers.join(", ")
            ),
        ));
    }

    let row: stop_checklists::Model = sqlx::query_as(
        "UPDATE stop_checklists
         SET status = 'completed',
             completed_by = $1,
             completed_at = now(),
             updated_at = now()
         WHERE id = $2
         RETURNING *",
    )
    .bind(caller.actor())
    .bind(existing.id)
    .fetch_one(tx.conn())
    .await?;

    AuditModel::record_on(
        tx.conn(),
        plan.pid,
        "stop_checklist_completed",
        caller.actor(),
        Some(json!({ "checklist_pid": row.pid })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;

    format::json(checklist_view(&ctx, &caller, &row).await?)
}

/// Query parameters for `GET /api/programmes/long-pauses`.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct LongPauseParams {
    /// Calendar days paused at or above which a paused programme is reported (1..=3650, default 90).
    #[serde(default)]
    threshold_days: Option<i64>,
    /// Date "today" means (default deployment today).
    #[serde(default)]
    as_of: Option<Date>,
}

/// `GET /api/programmes/long-pauses` — finding listing programmes paused past `threshold_days`
/// calendar days, with what is still waiting on them (OF-9). Never stops anything automatically.
#[expect(clippy::too_many_lines)] // one linear batch-loaded finding read
#[debug_handler]
async fn long_pauses(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Query(q): Query<LongPauseParams>,
) -> Result<Response> {
    let threshold = q.threshold_days.unwrap_or(rules::DEFAULT_LONG_PAUSE_DAYS);
    if !(1..=rules::MAX_LONG_PAUSE_DAYS).contains(&threshold) {
        return Err(unprocessable(&format!(
            "threshold_days must be 1 to {}",
            rules::MAX_LONG_PAUSE_DAYS
        )));
    }
    let as_of = q.as_of.unwrap_or_else(crate::tz::deployment_today);
    let pool = crate::db::pool(&ctx);

    let mut programmes: Vec<plans::Model> = sqlx::query_as(
        "SELECT * FROM plans WHERE kind = 'Program' AND deleted_at IS NULL ORDER BY id",
    )
    .fetch_all(pool)
    .await?;
    let all_pids: Vec<Uuid> = programmes.iter().map(|p| p.pid).collect();
    let readable = super::plan_access::readable_plans(&ctx, &caller, &all_pids).await;
    programmes.retain(|p| readable.contains(&p.pid));

    let prog_pids: Vec<Uuid> = programmes.iter().map(|p| p.pid).collect();
    let history_rows: Vec<decisions::Model> = if prog_pids.is_empty() {
        Vec::new()
    } else {
        sqlx::query_as(
            "SELECT * FROM programme_status_decisions WHERE plan_pid = ANY($1) ORDER BY id",
        )
        .bind(&prog_pids)
        .fetch_all(pool)
        .await?
    };
    let mut history_by_plan: HashMap<Uuid, Vec<decisions::Model>> = HashMap::new();
    for d in history_rows {
        history_by_plan.entry(d.plan_pid).or_default().push(d);
    }

    let mut paused_total = 0usize;
    let mut within_threshold = 0usize;
    let mut flagged: Vec<(&plans::Model, Date, i64, String)> = Vec::new();

    for p in &programmes {
        let Some(h) = history_by_plan.get(&p.pid) else {
            continue;
        };
        let rule_decisions: Vec<Decision> = h
            .iter()
            .map(|d| Decision {
                status: d.status.clone(),
                decided_on: d.decided_on,
            })
            .collect();
        if gate_rules::status_at(&rule_decisions, as_of) != "paused" {
            continue;
        }
        let Some(latest_pause) = h
            .iter()
            .rfind(|d| d.decided_on <= as_of && d.status == "paused")
        else {
            continue;
        };
        paused_total += 1;
        let days = rules::paused_calendar_days(latest_pause.decided_on, as_of);
        if rules::is_long_pause(latest_pause.decided_on, as_of, threshold) {
            flagged.push((
                p,
                latest_pause.decided_on,
                days,
                latest_pause.reason.clone(),
            ));
        } else {
            within_threshold += 1;
        }
    }

    flagged.sort_by_key(|(p, paused_on, _, _)| (*paused_on, p.id));
    let long_paused_count = flagged.len();
    let truncated = super::cut(&mut flagged, MAX_LISTED);
    let flagged_pids: Vec<Uuid> = flagged.iter().map(|(p, _, _, _)| p.pid).collect();

    // Load what is still waiting on the listed long-paused programmes (filtered by caller readability).
    let child_rows: Vec<(Uuid, Uuid, String)> = if flagged_pids.is_empty() {
        Vec::new()
    } else {
        sqlx::query_as(
            "SELECT parent_pid, pid, name FROM plans
             WHERE parent_pid = ANY($1) AND deleted_at IS NULL ORDER BY id",
        )
        .bind(&flagged_pids)
        .fetch_all(pool)
        .await?
    };
    let child_pids: Vec<Uuid> = child_rows.iter().map(|(_, pid, _)| *pid).collect();
    let readable_children: HashSet<Uuid> = if child_pids.is_empty() {
        HashSet::new()
    } else {
        super::plan_access::readable_plans(&ctx, &caller, &child_pids).await
    };
    let mut children_by_parent: HashMap<Uuid, Vec<Value>> = HashMap::new();
    for (parent, pid, name) in child_rows {
        if readable_children.contains(&pid) {
            children_by_parent
                .entry(parent)
                .or_default()
                .push(json!({ "plan_pid": pid, "name": name }));
        }
    }

    let gate_rows: Vec<(Uuid, String, Date)> = if flagged_pids.is_empty() {
        Vec::new()
    } else {
        sqlx::query_as(
            "SELECT pg.plan_pid, pg.gate, pg.planned_on FROM planned_gates pg
             WHERE pg.plan_pid = ANY($1)
               AND NOT EXISTS (
                   SELECT 1 FROM gate_reviews gr
                   WHERE gr.plan_pid = pg.plan_pid
                     AND gr.gate = pg.gate
                     AND gr.decision IN ('approved', 'approved_with_conditions', 'rejected')
               )
             ORDER BY pg.gate",
        )
        .bind(&flagged_pids)
        .fetch_all(pool)
        .await?
    };
    let mut gates_by_plan: HashMap<Uuid, Vec<Value>> = HashMap::new();
    for (plan_pid, gate, planned_on) in gate_rows {
        gates_by_plan
            .entry(plan_pid)
            .or_default()
            .push(json!({ "gate": gate, "planned_on": planned_on }));
    }

    let alloc_counts: HashMap<Uuid, i64> = if flagged_pids.is_empty() {
        HashMap::new()
    } else {
        sqlx::query_as::<_, (Uuid, i64)>(
            "SELECT plan_pid, COUNT(*) FROM allocations
             WHERE plan_pid = ANY($1) AND deleted_at IS NULL GROUP BY plan_pid",
        )
        .bind(&flagged_pids)
        .fetch_all(pool)
        .await?
        .into_iter()
        .collect()
    };

    let dep_rows: Vec<(Uuid, Uuid, Uuid, Option<Uuid>)> = if flagged_pids.is_empty() {
        Vec::new()
    } else {
        sqlx::query_as(
            "SELECT COALESCE(t_pred.plan_pid, d.predecessor_pid) AS pred_plan_pid,
                    d.pid,
                    d.successor_pid,
                    COALESCE(p_succ.pid, p_task.pid) AS successor_plan_pid
             FROM plan_dependencies d
             LEFT JOIN tasks t_pred ON t_pred.pid = d.predecessor_pid AND t_pred.deleted_at IS NULL
             LEFT JOIN plans p_succ ON p_succ.pid = d.successor_pid AND p_succ.deleted_at IS NULL
             LEFT JOIN tasks t_succ ON t_succ.pid = d.successor_pid AND t_succ.deleted_at IS NULL
             LEFT JOIN plans p_task ON p_task.pid = t_succ.plan_pid AND p_task.deleted_at IS NULL
             WHERE (d.predecessor_pid = ANY($1) OR t_pred.plan_pid = ANY($1))
               AND (p_succ.pid IS NOT NULL OR p_task.pid IS NOT NULL)
               AND COALESCE(p_succ.pid, p_task.pid) <> COALESCE(t_pred.plan_pid, d.predecessor_pid)
             ORDER BY d.id",
        )
        .bind(&flagged_pids)
        .fetch_all(pool)
        .await?
    };
    let succ_plan_pids: Vec<Uuid> = dep_rows.iter().filter_map(|(_, _, _, p)| *p).collect();
    let readable_succs: HashSet<Uuid> = if succ_plan_pids.is_empty() {
        HashSet::new()
    } else {
        super::plan_access::readable_plans(&ctx, &caller, &succ_plan_pids).await
    };
    let mut deps_by_plan: HashMap<Uuid, Vec<Value>> = HashMap::new();
    for (pred, pid, succ, succ_plan) in dep_rows {
        if succ_plan.is_some_and(|sp| readable_succs.contains(&sp)) {
            deps_by_plan
                .entry(pred)
                .or_default()
                .push(json!({ "dependency_pid": pid, "successor_pid": succ }));
        }
    }

    let items: Vec<Value> = flagged
        .into_iter()
        .map(|(p, paused_on, days, reason)| {
            json!({
                "plan_pid": p.pid,
                "name": p.name,
                "paused_on": paused_on,
                "paused_days": days,
                "pause_reason": reason,
                "still_waiting": {
                    "child_plans": children_by_parent.remove(&p.pid).unwrap_or_default(),
                    "planned_gates": gates_by_plan.remove(&p.pid).unwrap_or_default(),
                    "outgoing_dependencies": deps_by_plan.remove(&p.pid).unwrap_or_default(),
                    "flagged_allocations": alloc_counts.get(&p.pid).copied().unwrap_or(0),
                },
            })
        })
        .collect();

    format::json(json!({
        "as_of": as_of,
        "rule": {
            "threshold_days": threshold,
            "days": "calendar",
            "automatic_stop": false,
        },
        "counts": {
            "paused_total": paused_total,
            "long_paused": long_paused_count,
            "within_threshold": within_threshold,
        },
        "programmes": items,
        "truncated": truncated,
        "note": "Lists readable programmes whose recorded DP-5 status at as_of is paused for at least threshold_days calendar days, oldest pause first, with what is still waiting on them (child plans, planned gates, outgoing dependencies, flagged allocations). A finding only: nothing stops or deletes automatically (OF-9, OF-P6). Unreadable plans are omitted without a trace; at most 500 are listed (truncated says when there were more).",
    }))
}
