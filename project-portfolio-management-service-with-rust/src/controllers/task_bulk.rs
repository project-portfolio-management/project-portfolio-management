//! Bulk task operations (RM-9): edit, copy and move many tasks in one call.
//! Pure rules in [`crate::task_bulk`].
//!
//! **One result per requested task**, so one bad item never aborts the rest
//! and the counts reconcile (`ok + refused == requested`). Every item goes
//! through the same read check as any task access (record-level ABAC and
//! private plans); every change is audited.
//!
//! - **edit** sets `assignee_ref`, `due_date`, `start_date` and/or `component_pid`
//!   (`status` is deliberately *not* bulk-editable: a status change must pass
//!   the workflow, WIP, role and blocker rules, which belong to the board
//!   move);
//! - **copy** makes fresh tasks in a plan (no transition history, assignee
//!   only if asked), records a `copied_from` relation, and carries the custom
//!   field values so a required field is never left empty;
//! - **move** re-homes tasks, re-validating against the **target** workflow:
//!   a status it lacks maps to its initial state **and the result says so**. A
//!   move changes which workflow applies, so it could step round a gate on
//!   either side: where the source or the target restricts moves, it needs an
//!   administrator.

use super::unprocessable;
use std::collections::BTreeMap;

use crate::prelude::*;
use serde::Deserialize;
use serde_json::Value;
use uuid::Uuid;

use super::discussion::resolve_subject;
use super::governance::valid_ref;
use crate::auth::MaybeAuthUser;
use crate::models::_entities::tasks;
use crate::models::audit_logs::Model as AuditModel;
use crate::models::capabilities as cap_models;
use crate::task_bulk::{self as rules, Change, ItemResult};

/// The human text of an error, for a per-item refusal note.
fn error_text(e: &Error) -> String {
    match e {
        Error::CustomError(_, detail) => detail
            .detail
            .clone()
            .or_else(|| detail.code.clone())
            .unwrap_or_else(|| "refused".to_string()),
        other => other.to_string(),
    }
}

/// Build the uniform bulk response: requested, ok and refused counts (which always add up) plus the per-task results.
fn summary(results: &[ItemResult]) -> Result<Response> {
    let ok = results.iter().filter(|r| r.result == "ok").count();
    format::json(serde_json::json!({
        "requested": results.len(),
        "ok": ok,
        "refused": results.len() - ok,
        "results": results,
    }))
}

/// Per-item failure carrier for bulk copy/move, converting DB/framework errors once at the caller.
enum ItemErr {
    Refused(String),
}

impl ItemErr {
    fn into_message(self) -> String {
        match self {
            Self::Refused(msg) => msg,
        }
    }
}

impl From<String> for ItemErr {
    fn from(msg: String) -> Self {
        Self::Refused(msg)
    }
}

impl From<sqlx::Error> for ItemErr {
    fn from(e: sqlx::Error) -> Self {
        Self::Refused(e.to_string())
    }
}

impl From<Error> for ItemErr {
    fn from(e: Error) -> Self {
        Self::Refused(error_text(&e))
    }
}

/// Load a task the caller may read, or the refusal text.
async fn readable_task(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
    pid: Uuid,
) -> std::result::Result<tasks::Model, ItemErr> {
    resolve_subject(ctx, caller, "task", &pid.to_string())
        .await
        .map_err(|_| {
            ItemErr::Refused("unknown task, or not readable by this caller".to_string())
        })?;
    sqlx::query_as("SELECT * FROM tasks WHERE pid = $1 AND deleted_at IS NULL LIMIT 1")
        .bind(pid)
        .fetch_optional(crate::db::pool(ctx))
        .await?
        .ok_or_else(|| ItemErr::Refused("unknown task".to_string()))
}

/// The fields a bulk edit may set.
const ALLOWED: &[&str] = &["assignee_ref", "due_date", "component_pid", "start_date"];

/// `POST /api/tasks/bulk` body.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct EditBody {
    /// Tasks to edit; duplicates are removed by `dedupe_ids` and an over-long list is refused.
    ids: Vec<Uuid>,
    /// Any of `assignee_ref`, `due_date`, `component_pid`, `start_date`; `null` clears.
    set: BTreeMap<String, Value>,
}

/// `POST /api/tasks/bulk` — set the same fields on many tasks.
#[debug_handler]
async fn bulk_edit(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Json(b): Json<EditBody>,
) -> Result<Response> {
    let ids = rules::dedupe_ids(&b.ids).map_err(|m| unprocessable(&m))?;
    if b.set.is_empty() {
        return Err(unprocessable("set must name at least one field"));
    }
    if let Some(bad) = b.set.keys().find(|k| !ALLOWED.contains(&k.as_str())) {
        return Err(unprocessable(&format!(
            "{bad:?} is not bulk-editable (allowed: {ALLOWED:?}); status changes go through the board move"
        )));
    }
    // Validate the values once, up front: a malformed value is the caller's
    // mistake, not a per-item outcome.
    let assignee = match b.set.get("assignee_ref") {
        None => Change::Keep,
        Some(Value::Null) => Change::Clear,
        Some(Value::String(s)) if valid_ref(s, &["worker", "person"]) => Change::Set(s.clone()),
        Some(_) => {
            return Err(unprocessable(
                "assignee_ref must be a person:/worker: URN or null",
            ));
        }
    };
    let due = match b.set.get("due_date") {
        None => Change::Keep,
        Some(Value::Null) => Change::Clear,
        Some(Value::String(s)) => Change::Set(
            crate::datetime::Date::parse_from_str(s, "%Y-%m-%d")
                .map_err(|_| unprocessable("due_date must be YYYY-MM-DD or null"))?,
        ),
        Some(_) => return Err(unprocessable("due_date must be YYYY-MM-DD or null")),
    };
    let component = match b.set.get("component_pid") {
        None => Change::Keep,
        Some(Value::Null) => Change::Clear,
        Some(Value::String(s)) => Change::Set(
            Uuid::parse_str(s)
                .map_err(|_| unprocessable("component_pid must be a UUID or null"))?,
        ),
        Some(_) => return Err(unprocessable("component_pid must be a UUID or null")),
    };

    let start = match b.set.get("start_date") {
        None => Change::Keep,
        Some(Value::Null) => Change::Clear,
        Some(Value::String(s)) => Change::Set(
            crate::datetime::Date::parse_from_str(s, "%Y-%m-%d")
                .map_err(|_| unprocessable("start_date must be YYYY-MM-DD or null"))?,
        ),
        Some(_) => return Err(unprocessable("start_date must be YYYY-MM-DD or null")),
    };
    if let Change::Set(d) = &start {
        let problems = crate::cpm::schedule_problems(Some(*d), None);
        if !problems.is_empty() {
            return Err(unprocessable(&problems.join("; ")));
        }
    }

    let edit = Edit {
        assignee,
        due,
        component,
        start,
    };
    let mut results = Vec::new();
    for pid in ids {
        results.push(edit_one(&ctx, &caller, pid, &edit, "task_bulk_edited", None).await);
    }
    summary(&results)
}

/// What one bulk edit does to each field.
pub(super) struct Edit {
    /// Assignee reference (a person URN); `Clear` unassigns.
    pub(super) assignee: Change<String>,
    /// Due date; `Clear` removes it.
    pub(super) due: Change<crate::datetime::Date>,
    /// Component the task belongs to; `Clear` detaches it.
    pub(super) component: Change<Uuid>,
    /// Start date; `Clear` removes it.
    pub(super) start: Change<crate::datetime::Date>,
}

/// Edit one task. `audit_kind` and `audit_detail` name the single audit entry
/// written (the bulk edit's own, or the caller's, e.g. leveling's).
pub(super) async fn edit_one(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
    pid: Uuid,
    edit: &Edit,
    audit_kind: &str,
    audit_detail: Option<Value>,
) -> ItemResult {
    match edit_one_inner(ctx, caller, pid, edit, audit_kind, audit_detail).await {
        Ok(()) => ItemResult::ok(pid, None),
        Err(why) => ItemResult::refused(pid, why.into_message()),
    }
}

async fn edit_one_inner(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
    pid: Uuid,
    edit: &Edit,
    audit_kind: &str,
    audit_detail: Option<Value>,
) -> std::result::Result<(), ItemErr> {
    let (assignee, due, component) = (&edit.assignee, &edit.due, &edit.component);
    let task = readable_task(ctx, caller, pid).await?;
    if let Change::Set(c) = component {
        // A lookup that fails counts as no such component, as before.
        let ok = sqlx::query(
            "SELECT 1 FROM components
             WHERE pid = $1 AND plan_pid = $2 AND deleted_at IS NULL
             LIMIT 1",
        )
        .bind(*c)
        .bind(task.plan_pid)
        .fetch_optional(crate::db::pool(ctx))
        .await
        .ok()
        .flatten()
        .is_some();
        if !ok {
            return Err("component_pid is not a component of this task's plan"
                .to_string()
                .into());
        }
    }
    // The change and its audit row are one change: an item whose audit row cannot be written is refused.
    // The task is read again under its row lock: a field left alone keeps what it holds now (AU-27).
    let mut tx = crate::db::begin(ctx).await?;
    let task: tasks::Model = sqlx::query_as(
        "SELECT * FROM tasks WHERE id = $1 AND plan_pid = $2 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(task.id)
    .bind(task.plan_pid)
    .fetch_optional(tx.conn())
    .await?
    .ok_or_else(|| ItemErr::Refused("unknown task".to_string()))?;
    let (new_assignee, new_due, new_component) = (
        assignee.apply(task.assignee_ref.clone()),
        due.apply(task.due_date),
        component.apply(task.component_pid),
    );
    let new_start = edit.start.apply(task.start_date);
    if new_due != task.due_date {
        super::task_relations::check_due_change(&mut tx, pid, new_due).await?;
    }
    // `fetch_one`: an update that finds no row is an error, as before SQ-1.
    sqlx::query_scalar::<_, i32>(
        "UPDATE tasks SET assignee_ref = $1, due_date = $2, start_date = $3, component_pid = $4
         WHERE id = $5
         RETURNING id",
    )
    .bind(new_assignee)
    .bind(new_due)
    .bind(new_start)
    .bind(new_component)
    .bind(task.id)
    .fetch_one(tx.conn())
    .await?;
    AuditModel::record_on(tx.conn(), pid, audit_kind, caller.actor(), audit_detail)
        .await
        .map_err(|e| {
            let _ = super::audit_failed(e);
            ItemErr::Refused("the change was not made because it could not be recorded".to_string())
        })?;
    tx.commit().await?;
    if let Change::Set(who) = assignee {
        cap_models::notify_on(
            &mut crate::db::pool(ctx),
            who,
            "task",
            pid,
            "task_assigned",
            "You were assigned a task",
        )
        .await
        .ok();
        if let Some(sub) = crate::notification_prefs::recipient_sub(who) {
            super::watchers::ensure_watching(ctx, "task", pid, &sub).await;
        }
    }
    Ok(())
}

/// `POST /api/tasks/copy` and `/move` body.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct TransferBody {
    /// Tasks to copy or move; duplicates are removed before processing.
    ids: Vec<Uuid>,
    /// Destination plan; must be visible to the caller, otherwise the whole request is a 422.
    to_plan_pid: Uuid,
    /// Copy only: keep the source's assignee (default false).
    #[serde(default)]
    keep_assignee: bool,
}

/// Check that the caller can see the destination plan and return its id; the error is deliberately vague so an unreadable plan is not confirmed to exist.
async fn target_plan(ctx: &AppContext, caller: &MaybeAuthUser, pid: Uuid) -> Result<Uuid> {
    resolve_subject(ctx, caller, "plan", &pid.to_string())
        .await
        .map_err(|_| unprocessable("to_plan_pid names no plan this caller can see"))?;
    Ok(pid)
}

/// Hold the target plan, and `others`, until the transaction ends, so that a delete of one waits for the task and its
/// links (AU-114). Refused when the target is gone; a task is still moved out of a plan that is.
async fn hold_target(
    tx: &mut crate::db::Tx,
    target: Uuid,
    others: &[Uuid],
) -> std::result::Result<(), ItemErr> {
    let plans: Vec<Uuid> = others.iter().copied().chain([target]).collect();
    if super::cpm::hold_endpoints(tx, &plans)
        .await?
        .contains(&target)
    {
        Ok(())
    } else {
        Err("the plan to put it in has been deleted".to_string().into())
    }
}

/// `POST /api/tasks/copy` — copy tasks into a plan.
#[debug_handler]
async fn bulk_copy(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Json(b): Json<TransferBody>,
) -> Result<Response> {
    let ids = rules::dedupe_ids(&b.ids).map_err(|m| unprocessable(&m))?;
    let target = target_plan(&ctx, &caller, b.to_plan_pid).await?;
    let workflow = super::workflow::in_force(&ctx, target, "task").await?;
    let mut results = Vec::new();
    for pid in ids {
        results.push(
            match copy_one(&ctx, &caller, pid, target, &workflow, b.keep_assignee).await {
                Ok(new) => ItemResult::ok(pid, Some(format!("copied as {new}"))),
                Err(why) => ItemResult::refused(pid, why.into_message()),
            },
        );
    }
    summary(&results)
}

/// Copy one task into the target plan as a new task in the target workflow's initial state, carrying custom field values and recording a `copied_from` relation. Returns the new task id, or the refusal text for this item.
async fn copy_one(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
    pid: Uuid,
    target: Uuid,
    workflow: &crate::workflow::WorkflowDef,
    keep_assignee: bool,
) -> std::result::Result<Uuid, ItemErr> {
    let src = readable_task(ctx, caller, pid).await?;
    let initial = workflow
        .states
        .iter()
        .find(|s| s.is_initial)
        .map_or("todo", |s| s.key.as_str())
        .to_string();
    let now = crate::datetime::Timestamp::now();
    let new_pid = Uuid::new_v4();
    let assignee = keep_assignee.then(|| src.assignee_ref.clone()).flatten();
    let prepared: Vec<(String, Option<Value>)> = sqlx::query_as::<_, (String, Value)>(
        "SELECT field_key, value FROM custom_field_values WHERE subject_kind = 'task' AND subject_pid = $1",
    )
    .bind(pid)
    .fetch_all(crate::db::pool(ctx))
    .await?
    .into_iter()
    .map(|(key, value)| (key, Some(value)))
    .collect();
    let at = crate::datetime::OffsetDateTime::from(now);
    let mut tx = crate::db::begin(ctx).await?;
    hold_target(&mut tx, target, &[]).await?;
    let row_pid: Uuid = sqlx::query_scalar(
        "INSERT INTO tasks
             (pid, plan_pid, sprint_pid, title, description, status, assignee_ref, points, due_date,
              component_pid, parent_task_pid, status_changed_at, flow_type, done_at, deleted_at)
         VALUES ($1, $2, NULL, $3, $4, $5, $6, $7, $8, NULL, NULL, $9, $10, $11, NULL)
         RETURNING pid",
    )
    .bind(new_pid)
    .bind(target)
    .bind(&src.title)
    .bind(src.description.as_deref())
    .bind(&initial)
    .bind(assignee.as_deref())
    .bind(src.points)
    .bind(src.due_date)
    .bind(at)
    .bind(src.flow_type.as_deref())
    .bind(crate::workflow::is_done(workflow, &initial).then_some(at))
    .fetch_one(tx.conn())
    .await?;
    super::custom_fields::store_on(&mut tx, "task", new_pid, &prepared).await?;
    crate::tba::insert_transition_on(
        &mut tx,
        crate::tba::NewTransition {
            task_pid: new_pid,
            plan_pid: target,
            from_status: None,
            to_status: &initial,
            at: now,
            actor_ref: caller.actor(),
            assignee_ref: assignee.as_deref(),
            blocked_reason: None,
        },
    )
    .await?;
    sqlx::query(
        "INSERT INTO task_relations (pid, from_task_pid, to_task_pid, kind, deleted_at)
         VALUES ($1, $2, $3, 'copied_from', NULL)",
    )
    .bind(Uuid::new_v4())
    .bind(row_pid)
    .bind(pid)
    .execute(tx.conn())
    .await?;
    AuditModel::record_on(
        tx.conn(),
        new_pid,
        "task_copied",
        caller.actor(),
        Some(serde_json::json!({ "from": pid })),
    )
    .await?;
    tx.commit().await?;
    Ok(new_pid)
}

/// `POST /api/tasks/move` — re-home tasks into another plan.
#[debug_handler]
async fn bulk_move(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Json(b): Json<TransferBody>,
) -> Result<Response> {
    let ids = rules::dedupe_ids(&b.ids).map_err(|m| unprocessable(&m))?;
    let target = target_plan(&ctx, &caller, b.to_plan_pid).await?;
    let workflow = super::workflow::in_force(&ctx, target, "task").await?;
    let mut results = Vec::new();
    for pid in ids {
        results.push(
            match move_one(&ctx, &caller, pid, target, &workflow).await {
                Ok(note) => ItemResult::ok(pid, note),
                Err(why) => ItemResult::refused(pid, why.into_message()),
            },
        );
    }
    summary(&results)
}

/// A task's current working records follow it. The source milestones stay
/// with the plan. Lock them in one order before changing their links or mode.
async fn move_records(
    tx: &mut crate::db::Tx,
    task: Uuid,
    source: Uuid,
    target: Uuid,
) -> Result<rules::MoveEffects> {
    let estimates_moved = sqlx::query(
        "UPDATE task_ccpm_estimates SET plan_pid = $1 WHERE task_pid = $2 AND plan_pid = $3",
    )
    .bind(target)
    .bind(task)
    .bind(source)
    .execute(tx.conn())
    .await?
    .rows_affected();
    let raci_roles_moved = sqlx::query(
        "UPDATE raci_assignments SET plan_pid = $1
         WHERE task_pid = $2 AND plan_pid = $3 AND deleted_at IS NULL",
    )
    .bind(target)
    .bind(task)
    .bind(source)
    .execute(tx.conn())
    .await?
    .rows_affected();
    let milestones: Vec<Uuid> = sqlx::query_scalar(
        "SELECT m.pid FROM milestones m JOIN milestone_tasks l ON l.milestone_pid = m.pid
         WHERE m.plan_pid = $1 AND l.task_pid = $2 ORDER BY m.id FOR UPDATE OF m",
    )
    .bind(source)
    .bind(task)
    .fetch_all(tx.conn())
    .await?;
    let mut effects = rules::MoveEffects {
        estimates_moved,
        raci_roles_moved,
        ..Default::default()
    };
    if !milestones.is_empty() {
        effects.milestones_detached = sqlx::query(
            "DELETE FROM milestone_tasks WHERE task_pid = $1 AND milestone_pid = ANY($2)",
        )
        .bind(task)
        .bind(&milestones)
        .execute(tx.conn())
        .await?
        .rows_affected();
        effects.milestones_reset = sqlx::query(
            "UPDATE milestones m SET completion_mode = 'manual'
             WHERE m.pid = ANY($1) AND m.completion_mode = 'linked'
               AND NOT EXISTS (SELECT 1 FROM milestone_tasks l WHERE l.milestone_pid = m.pid)",
        )
        .bind(&milestones)
        .execute(tx.conn())
        .await?
        .rows_affected();
    }
    Ok(effects)
}

/// Move a task and its live records, refusing a task already there or with
/// subtasks. Report any status mapping and changes to related records.
async fn move_one(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
    pid: Uuid,
    target: Uuid,
    workflow: &crate::workflow::WorkflowDef,
) -> std::result::Result<Option<String>, ItemErr> {
    let task = readable_task(ctx, caller, pid).await?;
    if task.plan_pid == target {
        return Err("the task is already in that plan".to_string().into());
    }
    let source = super::workflow::in_force(ctx, task.plan_pid, "task").await?;
    let gated =
        crate::workflow::restricts_saves(&source) || crate::workflow::restricts_saves(workflow);
    if gated && !super::plan_access::is_admin(caller.claims()) {
        return Err(
            "only an administrator can move a task between plans when either workflow restricts moves"
                .to_string()
                .into(),
        );
    }
    let old_plan = task.plan_pid;
    let now = crate::datetime::Timestamp::now();
    let at = crate::datetime::OffsetDateTime::from(now);
    let mut tx = crate::db::begin(ctx).await?;
    hold_target(&mut tx, target, &[old_plan]).await?;
    // Take the same lock before the task as a RACI edit or handover.
    super::advisory_lock_on(&mut tx, "handover", old_plan).await?;
    // What follows is decided on the task as it is now: it may have been moved, deleted or changed while this waited.
    let task: tasks::Model = sqlx::query_as(
        "SELECT * FROM tasks WHERE id = $1 AND plan_pid = $2 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(task.id)
    .bind(old_plan)
    .fetch_optional(tx.conn())
    .await?
    .ok_or_else(|| "the task was moved or deleted meanwhile; read it again".to_string())?;
    let children: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM tasks WHERE parent_task_pid = $1 AND deleted_at IS NULL",
    )
    .bind(pid)
    .fetch_one(tx.conn())
    .await?;
    if children > 0 {
        return Err(format!("it has {children} subtask(s); move or detach them first").into());
    }
    let (status, mapped) = rules::map_status(workflow, &task.status);
    let (from_status, assignee) = (task.status.clone(), task.assignee_ref.clone());
    // Plan-specific links do not survive the move; a status the target lacks is mapped and stamped.
    let moved = if mapped {
        sqlx::query_scalar::<_, i32>(
            "UPDATE tasks
             SET plan_pid = $1, component_pid = NULL, sprint_pid = NULL, parent_task_pid = NULL,
                 status = $2, status_changed_at = $3, done_at = $4
             WHERE id = $5
             RETURNING id",
        )
        .bind(target)
        .bind(&status)
        .bind(at)
        .bind(crate::workflow::is_done(workflow, &status).then_some(at))
        .bind(task.id)
    } else {
        sqlx::query_scalar::<_, i32>(
            "UPDATE tasks
             SET plan_pid = $1, component_pid = NULL, sprint_pid = NULL, parent_task_pid = NULL
             WHERE id = $2
             RETURNING id",
        )
        .bind(target)
        .bind(task.id)
    };
    // `fetch_one`: an update that finds no row is an error, as before SQ-1.
    moved.fetch_one(tx.conn()).await?;
    if mapped {
        crate::tba::insert_transition_on(
            &mut tx,
            crate::tba::NewTransition {
                task_pid: pid,
                plan_pid: target,
                from_status: Some(&from_status),
                to_status: &status,
                at: now,
                actor_ref: caller.actor(),
                assignee_ref: assignee.as_deref(),
                blocked_reason: None,
            },
        )
        .await?;
    }
    let effects = move_records(&mut tx, pid, old_plan, target).await?;
    AuditModel::record_on(
        tx.conn(),
        pid,
        "task_moved_plan",
        caller.actor(),
        Some(serde_json::json!({
            "from_plan": old_plan, "to_plan": target,
            "estimates_moved": effects.estimates_moved, "raci_roles_moved": effects.raci_roles_moved,
            "milestones_detached": effects.milestones_detached, "milestones_reset": effects.milestones_reset,
        })),
    )
    .await?;
    tx.commit().await?;
    Ok(effects.note(mapped.then_some((&from_status, &status))))
}

/// The bulk-task routes.
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/tasks/bulk", post(bulk_edit))
        .add("/tasks/copy", post(bulk_copy))
        .add("/tasks/move", post(bulk_move))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_text_and_item_err_handle_all_variants() {
        assert_eq!(error_text(&Error::NotFound), Error::NotFound.to_string());
        let no_detail = Error::CustomError(
            axum::http::StatusCode::CONFLICT,
            axa::error::ErrorDetail::new("code_only", ""),
        );
        assert!(!error_text(&no_detail).is_empty());
        assert_eq!(ItemErr::from("nope".to_string()).into_message(), "nope");
        assert!(
            !ItemErr::from(sqlx::Error::RowNotFound)
                .into_message()
                .is_empty()
        );
        assert!(!ItemErr::from(Error::NotFound).into_message().is_empty());
    }
}
