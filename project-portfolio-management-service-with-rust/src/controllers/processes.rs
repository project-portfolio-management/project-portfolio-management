//! Multi-step approval processes (PL-2). Rules in [`crate::processes`]; this is the wiring.
//!
//! * A **process** is a named list of steps (`approve`, `todo`, `notify`). Each edit
//!   adds a new immutable version; the one a process is on is `current_version`.
//! * Starting one makes an **execution** pinned to that version, so editing the
//!   process mid-run changes nothing for a run already under way.
//! * An execution keeps **all its state in the database** (which step it is on, an
//!   append-only log of what happened), so it survives a restart; `resume` reconciles
//!   one with the approval it is waiting on.
//! * A step starts only after the one before it completes. A rejected approval ends
//!   the execution `rejected` and **skips, and logs, every step after it**.

use super::unprocessable;
use super::{conflict, forbidden};
use crate::datetime::Timestamp;
use crate::db::Tx;
use crate::prelude::*;
use serde::Deserialize;
use uuid::Uuid;

use super::discussion::resolve_subject;
use crate::approvals::is_approver;
use crate::auth::{AuthUser, MaybeAuthUser};
use crate::models::_entities::{
    approval_requests, process_execution_logs, process_executions, process_versions, processes,
};
use crate::models::audit_logs::Model as AuditModel;
use crate::models::capabilities as cap_models;
use crate::processes::{self as rules, Kind, Status, Step};

/// True when the caller holds the `admin` access attribute; admins may act on any execution regardless of who started it.
fn is_admin(claims: &authentication_verifier::Claims) -> bool {
    crate::auth::has_attr(claims, "access", "admin")
}

// ───────────────────────── definitions ─────────────────────────

/// Request body for defining a process or adding a new version of one.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct DefinitionBody {
    /// Display name, 1 to 120 characters. Absent on an edit means keep the current name; required when creating.
    #[serde(default)]
    name: Option<String>,
    /// Ordered steps (`approve`, `todo`, `notify`); validated by `rules::problems` before anything is stored.
    steps: Vec<Step>,
}

/// Validate a name and step list, returning a 422 that joins every problem so the client sees them all at once.
fn check_definition(name: Option<&str>, steps: &[Step]) -> Result<()> {
    let mut problems = rules::problems(steps);
    if name.is_some_and(|n| n.trim().is_empty() || n.chars().count() > 120) {
        problems.push("name is 1 to 120 characters".to_string());
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(unprocessable(&problems.join("; ")))
    }
}

/// Load a live (not soft-deleted) process by its public id, or 404.
async fn find_process(ctx: &AppContext, pid: &str) -> Result<processes::Model> {
    let pid = super::parse_pid(pid)?;
    sqlx::query_as("SELECT * FROM processes WHERE pid = $1 AND deleted_at IS NULL LIMIT 1")
        .bind(pid)
        .fetch_optional(crate::db::pool(ctx))
        .await?
        .ok_or(Error::NotFound)
}

/// Load the immutable step list of one process version; executions use it so edits never affect a run in flight.
async fn version_steps(
    db: &mut impl crate::db::Session,
    process: Uuid,
    version: i32,
) -> Result<Vec<Step>> {
    let row: process_versions::Model = sqlx::query_as(
        "SELECT * FROM process_versions WHERE process_pid = $1 AND version = $2 LIMIT 1",
    )
    .bind(process)
    .bind(version)
    .fetch_optional(db.ex())
    .await?
    .ok_or(Error::NotFound)?;
    serde_json::from_value(row.steps).map_err(|e| Error::Any(e.into()))
}

/// `POST /api/processes` — define a process (version 1).
#[debug_handler]
async fn create_process(
    State(ctx): State<AppContext>,
    AuthUser(claims): AuthUser,
    Json(b): Json<DefinitionBody>,
) -> Result<Response> {
    let name = b.name.clone().unwrap_or_default();
    if name.trim().is_empty() {
        return Err(unprocessable("name is required"));
    }
    check_definition(Some(&name), &b.steps)?;
    let mut tx = crate::db::begin(&ctx).await?;
    let p: processes::Model = sqlx::query_as(
        "INSERT INTO processes (pid, name, current_version, created_by, deleted_at)
         VALUES ($1, $2, 1, $3, NULL)
         RETURNING *",
    )
    .bind(Uuid::new_v4())
    .bind(name.trim())
    .bind(&claims.sub)
    .fetch_one(tx.conn())
    .await?;
    add_version(&mut tx, p.pid, 1, &b.steps, &claims.sub).await?;
    AuditModel::record_on(
        tx.conn(),
        p.pid,
        "process_defined",
        Some(&claims.sub),
        Some(serde_json::json!({ "name": p.name, "steps": b.steps.len() })),
    )
    .await?;
    tx.commit().await?;
    process_view(&ctx, &p).await
}

/// Insert a new immutable version row for a process; the caller bumps `current_version` in the same transaction.
async fn add_version(
    tx: &mut Tx,
    process: Uuid,
    version: i32,
    steps: &[Step],
    by: &str,
) -> Result<()> {
    sqlx::query(
        "INSERT INTO process_versions (pid, process_pid, version, steps, created_by)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(Uuid::new_v4())
    .bind(process)
    .bind(version)
    .bind(serde_json::to_value(steps).unwrap_or_default())
    .bind(by)
    .execute(tx.conn())
    .await?;
    Ok(())
}

/// Render a process with its current steps and the full version history, oldest first.
async fn process_view(ctx: &AppContext, p: &processes::Model) -> Result<Response> {
    let versions: Vec<process_versions::Model> =
        sqlx::query_as("SELECT * FROM process_versions WHERE process_pid = $1 ORDER BY version")
            .bind(p.pid)
            .fetch_all(crate::db::pool(ctx))
            .await?;
    format::json(serde_json::json!({
        "pid": p.pid, "name": p.name, "current_version": p.current_version, "created_by": p.created_by,
        "steps": versions.iter().find(|v| v.version == p.current_version).map(|v| v.steps.clone()),
        "versions": versions.iter().map(|v| serde_json::json!({ "version": v.version, "steps": v.steps, "created_by": v.created_by, "created_at": v.created_at })).collect::<Vec<_>>(),
    }))
}

/// `GET /api/processes` — the live definitions.
#[debug_handler]
async fn list_processes(
    State(ctx): State<AppContext>,
    cursor: super::pagination::Cursor,
    AuthUser(_): AuthUser,
) -> Result<Response> {
    let page = cursor.page(super::pagination::MAX_LIMIT)?;
    let (limit, offset) = (page.fetch(), page.offset());
    let rows: Vec<processes::Model> = sqlx::query_as(
        "SELECT * FROM processes WHERE deleted_at IS NULL ORDER BY id LIMIT $1 OFFSET $2",
    )
    .bind(i64::try_from(limit).unwrap_or(i64::MAX))
    .bind(i64::try_from(offset).unwrap_or(i64::MAX))
    .fetch_all(crate::db::pool(&ctx))
    .await?;
    let body = rows.iter().map(|p| serde_json::json!({ "pid": p.pid, "name": p.name, "current_version": p.current_version })).collect::<Vec<_>>();
    Ok(page.respond(body))
}

/// `GET /api/processes/{pid}` — a definition with every version.
#[debug_handler]
async fn get_process(
    State(ctx): State<AppContext>,
    AuthUser(_): AuthUser,
    Path(pid): Path<String>,
) -> Result<Response> {
    let p = find_process(&ctx, &pid).await?;
    process_view(&ctx, &p).await
}

/// `PUT /api/processes/{pid}` — edit: adds a **new version**; running executions keep theirs.
/// Only the definer or an admin.
#[debug_handler]
async fn update_process(
    State(ctx): State<AppContext>,
    AuthUser(claims): AuthUser,
    Path(pid): Path<String>,
    Json(b): Json<DefinitionBody>,
) -> Result<Response> {
    let p = find_process(&ctx, &pid).await?;
    if p.created_by.as_deref() != Some(claims.sub.as_str()) && !is_admin(&claims) {
        return Err(forbidden(
            "only the person who defined this process, or an admin, may change it",
        ));
    }
    check_definition(b.name.as_deref(), &b.steps)?;
    let next = p.current_version + 1;
    let mut tx = crate::db::begin(&ctx).await?;
    add_version(&mut tx, p.pid, next, &b.steps, &claims.sub).await?;
    let row: processes::Model = match &b.name {
        Some(n) => sqlx::query_as(
            "UPDATE processes SET current_version = $1, name = $2 WHERE id = $3 RETURNING *",
        )
        .bind(next)
        .bind(n.trim())
        .bind(p.id),
        None => {
            sqlx::query_as("UPDATE processes SET current_version = $1 WHERE id = $2 RETURNING *")
                .bind(next)
                .bind(p.id)
        }
    }
    .fetch_one(tx.conn())
    .await?;
    AuditModel::record_on(
        tx.conn(),
        row.pid,
        "process_versioned",
        Some(&claims.sub),
        Some(serde_json::json!({ "version": next, "steps": b.steps.len() })),
    )
    .await?;
    tx.commit().await?;
    process_view(&ctx, &row).await
}

/// `DELETE /api/processes/{pid}` — retire a definition (running executions continue).
#[debug_handler]
async fn delete_process(
    State(ctx): State<AppContext>,
    AuthUser(claims): AuthUser,
    Path(pid): Path<String>,
) -> Result<Response> {
    let p = find_process(&ctx, &pid).await?;
    if p.created_by.as_deref() != Some(claims.sub.as_str()) && !is_admin(&claims) {
        return Err(forbidden(
            "only the person who defined this process, or an admin, may retire it",
        ));
    }
    let pid = p.pid;
    let mut tx = crate::db::begin(&ctx).await?;
    sqlx::query("UPDATE processes SET deleted_at = $1 WHERE id = $2 RETURNING id")
        .bind(Timestamp::now().fixed_offset())
        .bind(p.id)
        .fetch_one(tx.conn())
        .await?;
    AuditModel::record_on(tx.conn(), pid, "process_retired", Some(&claims.sub), None)
        .await
        .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::empty_json()
}

// ───────────────────────── the runner ─────────────────────────

/// Append one event to an execution's log. `step` is None for events about the execution as a whole; the log is append-only.
async fn log(
    tx: &mut Tx,
    execution: Uuid,
    step: Option<usize>,
    event: &str,
    actor: Option<&str>,
    note: Option<&str>,
) -> Result<()> {
    sqlx::query(
        "INSERT INTO process_execution_logs (pid, execution_pid, step_index, event, actor, note)
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(Uuid::new_v4())
    .bind(execution)
    .bind(step.and_then(|s| i32::try_from(s).ok()))
    .bind(event)
    .bind(actor)
    .bind(note)
    .execute(tx.conn())
    .await?;
    Ok(())
}

/// Lock an execution row for the rest of the transaction (so two completions cannot race).
async fn lock(tx: &mut Tx, pid: Uuid) -> Result<process_executions::Model> {
    sqlx::query_as("SELECT * FROM process_executions WHERE pid = $1 LIMIT 1 FOR UPDATE")
        .bind(pid)
        .fetch_optional(tx.conn())
        .await?
        .ok_or(Error::NotFound)
}

/// Mark an execution finished: set its terminal status, stamp `finished_at` and store the optional note.
async fn finish(
    tx: &mut Tx,
    ex: process_executions::Model,
    status: Status,
    note: Option<&str>,
) -> Result<process_executions::Model> {
    Ok(sqlx::query_as(
        "UPDATE process_executions SET status = $1, finished_at = $2, note = $3
         WHERE id = $4 RETURNING *",
    )
    .bind(status.token())
    .bind(Timestamp::now().fixed_offset())
    .bind(note)
    .bind(ex.id)
    .fetch_one(tx.conn())
    .await?)
}

/// End an execution early: every step after `from` (and `from` itself when
/// `include_from`) is skipped, **and logged**, then the final event.
struct Ending<'a> {
    /// The step it ended at.
    from: usize,
    /// Whether that step is itself skipped (it never completed).
    include_from: bool,
    /// Terminal status the execution ends in.
    status: Status,
    /// Log event name written as the final entry.
    event: &'a str,
    /// Subject of the person who caused the ending; None when the system did (for example a reconcile).
    actor: Option<&'a str>,
    /// Optional free-text reason recorded in the log and on the execution.
    note: Option<&'a str>,
}

/// Finish an execution ahead of its last step, logging each skipped step so the record shows what never ran.
async fn end_early(
    tx: &mut Tx,
    ex: process_executions::Model,
    steps: &[Step],
    e: Ending<'_>,
) -> Result<process_executions::Model> {
    let Ending {
        from,
        include_from,
        status,
        event,
        actor,
        note,
    } = e;
    // A step that never completed (cancel, withdrawal) is skipped too; a step that completed and was then rejected is not.
    let start = if include_from { from } else { from + 1 };
    for i in start..steps.len() {
        log(
            tx,
            ex.pid,
            Some(i),
            "step_skipped",
            actor,
            Some(&format!("the process {}", status.token())),
        )
        .await?;
    }
    log(tx, ex.pid, Some(from), event, actor, note).await?;
    AuditModel::record_on(
        tx.conn(),
        ex.pid,
        &format!("process_{}", status.token()),
        actor,
        note.map(|n| serde_json::json!({ "note": n })),
    )
    .await?;
    finish(tx, ex, status, note).await
}

/// Run from step `from`: notices go out at once, the first step that needs a person
/// starts and the execution waits on it, and with none left it completes. Nobody is asked to do anything for a record
/// that is gone, or whose plan is: the execution fails instead, and says why.
async fn run_from(
    tx: &mut Tx,
    ex: process_executions::Model,
    steps: &[Step],
    from: usize,
    actor: Option<&str>,
) -> Result<process_executions::Model> {
    let adv = rules::advance(steps, from);
    if adv.waiting.is_some()
        && !super::approvals::can_still_be_approved(tx, &ex.subject_kind, ex.subject_pid).await?
    {
        let ending = Ending {
            from,
            include_from: true,
            status: Status::Failed,
            event: "execution_failed",
            actor,
            note: Some("the record, or its plan, was deleted"),
        };
        return end_early(tx, ex, steps, ending).await;
    }
    for &i in &adv.completed {
        log(
            tx,
            ex.pid,
            Some(i),
            "step_started",
            actor,
            Some(&steps[i].title),
        )
        .await?;
        cap_models::notify_on(
            tx,
            &steps[i].person_ref,
            &ex.subject_kind,
            ex.subject_pid,
            "process_notice",
            &steps[i].title,
        )
        .await?;
        log(tx, ex.pid, Some(i), "step_completed", actor, None).await?;
    }
    if let Some((i, kind)) = adv.waiting {
        log(
            tx,
            ex.pid,
            Some(i),
            "step_started",
            actor,
            Some(&steps[i].title),
        )
        .await?;
        match kind {
            Kind::Approve => {
                sqlx::query(
                    "INSERT INTO approval_requests
                         (pid, subject_kind, subject_pid, requested_by, approver_ref, message, status,
                          decision_comment, decided_by, decided_at, process_execution_pid, process_step)
                     VALUES ($1, $2, $3, $4, $5, $6, 'pending', NULL, NULL, NULL, $7, $8)",
                )
                .bind(Uuid::new_v4())
                .bind(&ex.subject_kind)
                .bind(ex.subject_pid)
                .bind(&ex.started_by)
                .bind(&steps[i].person_ref)
                .bind(&steps[i].title)
                .bind(ex.pid)
                .bind(i32::try_from(i).ok())
                .execute(tx.conn())
                .await?;
                cap_models::notify_on(
                    tx,
                    &steps[i].person_ref,
                    &ex.subject_kind,
                    ex.subject_pid,
                    "approval_requested",
                    "Your approval has been requested",
                )
                .await?;
            }
            _ => {
                cap_models::notify_on(
                    tx,
                    &steps[i].person_ref,
                    &ex.subject_kind,
                    ex.subject_pid,
                    "process_todo",
                    &steps[i].title,
                )
                .await?;
            }
        }
        return Ok(set_step(tx, ex.id, i32::try_from(i).unwrap_or(i32::MAX)).await?);
    }
    log(tx, ex.pid, None, "execution_completed", actor, None).await?;
    AuditModel::record_on(tx.conn(), ex.pid, "process_completed", actor, None).await?;
    let ex = set_step(tx, ex.id, i32::try_from(steps.len()).unwrap_or(i32::MAX)).await?;
    finish(tx, ex, Status::Completed, None).await
}

/// Move an execution to step `step`, naming only that column.
async fn set_step(
    tx: &mut Tx,
    id: i64,
    step: i32,
) -> std::result::Result<process_executions::Model, sqlx::Error> {
    sqlx::query_as("UPDATE process_executions SET current_step = $1 WHERE id = $2 RETURNING *")
        .bind(step)
        .bind(id)
        .fetch_one(tx.conn())
        .await
}

// ───────────────────────── executions ─────────────────────────

/// Request body for starting an execution on a subject.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct StartBody {
    /// Kind of the subject the process runs on, as accepted by `resolve_subject`.
    subject_kind: String,
    /// Public id of the subject; the caller must be able to read it.
    subject_pid: String,
}

/// `POST /api/processes/{pid}/start` — run a process on a subject, pinned to its
/// current version. The caller must be able to read the subject.
#[debug_handler]
async fn start(
    State(ctx): State<AppContext>,
    AuthUser(claims): AuthUser,
    Path(pid): Path<String>,
    Json(b): Json<StartBody>,
) -> Result<Response> {
    let process = find_process(&ctx, &pid).await?;
    let caller = MaybeAuthUser(Some(claims.clone()));
    if !crate::discussion::is_token(crate::discussion::SUBJECT_KINDS, &b.subject_kind) {
        return Err(unprocessable(&format!(
            "unknown subject_kind (allowed: {:?})",
            crate::discussion::SUBJECT_KINDS
        )));
    }
    let subject = resolve_subject(&ctx, &caller, &b.subject_kind, &b.subject_pid).await?;
    let steps = version_steps(
        &mut crate::db::pool(&ctx),
        process.pid,
        process.current_version,
    )
    .await?;
    let mut tx = crate::db::begin(&ctx).await?;
    if !super::approvals::can_still_be_approved(&mut tx, &b.subject_kind, subject.pid).await? {
        return Err(Error::NotFound);
    }
    let ex: process_executions::Model = sqlx::query_as(
        "INSERT INTO process_executions
             (pid, process_pid, version, subject_kind, subject_pid, status, current_step, started_by,
              finished_at, note)
         VALUES ($1, $2, $3, $4, $5, 'running', 0, $6, NULL, NULL)
         RETURNING *",
    )
    .bind(Uuid::new_v4())
    .bind(process.pid)
    .bind(process.current_version)
    .bind(&b.subject_kind)
    .bind(subject.pid)
    .bind(&claims.sub)
    .fetch_one(tx.conn())
    .await?;
    log(
        &mut tx,
        ex.pid,
        None,
        "execution_started",
        Some(&claims.sub),
        Some(&format!("{} v{}", process.name, process.current_version)),
    )
    .await?;
    AuditModel::record_on(tx.conn(), ex.pid, "process_started", Some(&claims.sub), Some(serde_json::json!({ "process_pid": process.pid, "version": process.current_version, "subject_kind": b.subject_kind, "subject_pid": subject.pid })))
        .await?;
    tx.commit().await?;
    // The steps run in a second transaction: if one cannot start, the execution exists
    // and says it failed, rather than vanishing.
    let ex_pid = ex.pid;
    advance_or_fail(&ctx, ex_pid, 0, &steps, Some(&claims.sub)).await?;
    execution_response(&ctx, ex_pid).await
}

/// Whether an execution has begun its step `index`: a step that began has an entry in the log.
async fn begun(db: &mut impl crate::db::Session, ex: Uuid, index: usize) -> Result<bool> {
    let index = i32::try_from(index).unwrap_or(i32::MAX);
    Ok(sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM process_execution_logs WHERE execution_pid = $1 AND step_index = $2)",
    )
    .bind(ex)
    .bind(index)
    .fetch_one(db.ex())
    .await?)
}

/// Run from `from` in one transaction; if it fails, record the failure on the execution.
async fn advance_or_fail(
    ctx: &AppContext,
    ex_pid: Uuid,
    from: usize,
    steps: &[Step],
    actor: Option<&str>,
) -> Result<()> {
    // First try in one transaction so a half-started step leaves nothing behind.
    let attempt = async {
        let mut tx = crate::db::begin(ctx).await?;
        let ex = lock(&mut tx, ex_pid).await?;
        // Asked for twice at once, a step begins once (AU-174).
        if Status::is_final(&ex.status) || begun(&mut tx, ex.pid, from).await? {
            return Ok(());
        }
        run_from(&mut tx, ex, steps, from, actor).await?;
        tx.commit().await?;
        Ok::<(), Error>(())
    };
    if let Err(e) = attempt.await {
        let mut tx = crate::db::begin(ctx).await?;
        let ex = lock(&mut tx, ex_pid).await?;
        if !Status::is_final(&ex.status) {
            let at = usize::try_from(ex.current_step).unwrap_or(0).max(from);
            let why = format!("{e}");
            log(&mut tx, ex.pid, Some(at), "step_failed", actor, Some(&why)).await?;
            end_early(
                &mut tx,
                ex,
                steps,
                Ending {
                    from: at,
                    include_from: false,
                    status: Status::Failed,
                    event: "execution_failed",
                    actor,
                    note: Some(&why),
                },
            )
            .await?;
        }
        tx.commit().await?;
    }
    Ok(())
}

/// Render an execution with per-step state derived from the latest `step_*` log event for each step (no event means pending), plus the whole log.
async fn execution_json(
    ctx: &AppContext,
    ex: &process_executions::Model,
) -> Result<serde_json::Value> {
    let steps = version_steps(&mut crate::db::pool(ctx), ex.process_pid, ex.version).await?;
    let logs: Vec<process_execution_logs::Model> =
        sqlx::query_as("SELECT * FROM process_execution_logs WHERE execution_pid = $1 ORDER BY id")
            .bind(ex.pid)
            .fetch_all(crate::db::pool(ctx))
            .await?;
    let state_of = |i: usize| -> &'static str {
        let latest = logs
            .iter()
            .rev()
            .find(|l| l.step_index == i32::try_from(i).ok() && l.event.starts_with("step_"))
            .map(|l| l.event.as_str());
        match latest {
            Some("step_completed") => "completed",
            Some("step_skipped") => "skipped",
            Some("step_rejected") => "rejected",
            Some("step_failed") => "failed",
            Some("step_started") => "waiting",
            _ => "pending",
        }
    };
    let name: Option<String> =
        sqlx::query_scalar("SELECT name FROM processes WHERE pid = $1 LIMIT 1")
            .bind(ex.process_pid)
            .fetch_optional(crate::db::pool(ctx))
            .await?;
    Ok(serde_json::json!({
        "pid": ex.pid, "process_pid": ex.process_pid, "process_name": name, "version": ex.version,
        "subject_kind": ex.subject_kind, "subject_pid": ex.subject_pid,
        "status": ex.status, "current_step": ex.current_step, "started_by": ex.started_by,
        "finished_at": ex.finished_at, "note": ex.note,
        "steps": steps.iter().enumerate().map(|(i, s)| serde_json::json!({
            "index": i, "kind": s.kind, "person_ref": s.person_ref, "title": s.title, "state": state_of(i) })).collect::<Vec<_>>(),
        "log": logs.iter().map(|l| serde_json::json!({
            "step": l.step_index, "event": l.event, "actor": l.actor, "note": l.note, "at": l.created_at })).collect::<Vec<_>>(),
    }))
}

/// Load an execution by id and return its JSON view, or 404.
async fn execution_response(ctx: &AppContext, pid: Uuid) -> Result<Response> {
    let ex = execution_by_pid(ctx, pid).await?.ok_or(Error::NotFound)?;
    format::json(execution_json(ctx, &ex).await?)
}

/// Load an execution by its public id from a path string, or 404.
async fn find_execution(ctx: &AppContext, pid: &str) -> Result<process_executions::Model> {
    let pid = super::parse_pid(pid)?;
    execution_by_pid(ctx, pid).await?.ok_or(Error::NotFound)
}

/// An execution by its public id, if there is one.
async fn execution_by_pid(
    ctx: &AppContext,
    pid: Uuid,
) -> Result<Option<process_executions::Model>> {
    Ok(
        sqlx::query_as("SELECT * FROM process_executions WHERE pid = $1 LIMIT 1")
            .bind(pid)
            .fetch_optional(crate::db::pool(ctx))
            .await?,
    )
}

/// Whether the caller may read an execution: who started it, an admin, anyone named in
/// one of its steps, or anyone who can read its subject.
async fn may_read(
    ctx: &AppContext,
    claims: &authentication_verifier::Claims,
    ex: &process_executions::Model,
) -> bool {
    // Cheapest checks first; the subject read is last because it queries the database.
    if ex.started_by == claims.sub || is_admin(claims) {
        return true;
    }
    if let Ok(steps) = version_steps(&mut crate::db::pool(ctx), ex.process_pid, ex.version).await
        && steps
            .iter()
            .any(|s| is_approver(&s.person_ref, Some(&claims.sub)))
    {
        return true;
    }
    resolve_subject(
        ctx,
        &MaybeAuthUser(Some(claims.clone())),
        &ex.subject_kind,
        &ex.subject_pid.to_string(),
    )
    .await
    .is_ok()
}

/// `GET /api/process-executions/{pid}` — an execution, its steps and its log.
#[debug_handler]
async fn get_execution(
    State(ctx): State<AppContext>,
    AuthUser(claims): AuthUser,
    Path(pid): Path<String>,
) -> Result<Response> {
    let ex = find_execution(&ctx, &pid).await?;
    if !may_read(&ctx, &claims, &ex).await {
        return Err(Error::NotFound);
    }
    format::json(execution_json(&ctx, &ex).await?)
}

/// Query parameters for listing executions.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct ListParams {
    /// Only executions with this status token.
    #[serde(default)]
    status: Option<String>,
    /// Subject kind filter; must be given together with `subject_pid`.
    #[serde(default)]
    subject_kind: Option<String>,
    /// Subject id filter; must be given together with `subject_kind`.
    #[serde(default)]
    subject_pid: Option<String>,
}

/// `GET /api/process-executions` — the caller's own runs, or (with `subject_kind` and
/// `subject_pid`) every run on one subject the caller can read.
#[debug_handler]
async fn list_executions(
    State(ctx): State<AppContext>,
    cursor: super::pagination::Cursor,
    AuthUser(claims): AuthUser,
    Query(q): Query<ListParams>,
) -> Result<Response> {
    let mut query =
        sqlx::QueryBuilder::<sqlx::Postgres>::new("SELECT * FROM process_executions WHERE TRUE");
    if let Some(s) = &q.status {
        query.push(" AND status = ").push_bind(s.clone());
    }
    match (&q.subject_kind, &q.subject_pid) {
        (Some(k), Some(p)) => {
            let subject = resolve_subject(&ctx, &MaybeAuthUser(Some(claims.clone())), k, p).await?;
            query
                .push(" AND subject_kind = ")
                .push_bind(k.clone())
                .push(" AND subject_pid = ")
                .push_bind(subject.pid);
        }
        (None, None) => {
            if !is_admin(&claims) {
                query
                    .push(" AND started_by = ")
                    .push_bind(claims.sub.clone());
            }
        }
        _ => return Err(unprocessable("give subject_kind and subject_pid together")),
    }
    // Paged in the database: the page is all that is read.
    let page = cursor.page(super::pagination::MAX_LIMIT)?;
    let (limit, offset) = (page.fetch(), page.offset());
    query
        .push(" ORDER BY id DESC LIMIT ")
        .push_bind(i64::try_from(limit).unwrap_or(i64::MAX))
        .push(" OFFSET ")
        .push_bind(i64::try_from(offset).unwrap_or(i64::MAX));
    let rows: Vec<process_executions::Model> = query
        .build_query_as()
        .fetch_all(crate::db::pool(&ctx))
        .await?;
    let body = rows.iter()
            .map(|e| serde_json::json!({ "pid": e.pid, "process_pid": e.process_pid, "version": e.version,
                "subject_kind": e.subject_kind, "subject_pid": e.subject_pid, "status": e.status,
                "current_step": e.current_step, "started_by": e.started_by, "finished_at": e.finished_at }))
            .collect::<Vec<_>>();
    Ok(page.respond(body))
}

/// Request body carrying an optional note for a step completion or similar action.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct NoteBody {
    /// Free-text note stored in the execution log; absent means none.
    #[serde(default)]
    note: Option<String>,
}

/// `POST /api/process-executions/{pid}/steps/{index}/complete` — the named person says
/// their `todo` step is done; the next step starts.
#[debug_handler]
async fn complete_step(
    State(ctx): State<AppContext>,
    AuthUser(claims): AuthUser,
    Path((pid, index)): Path<(String, usize)>,
    Json(b): Json<NoteBody>,
) -> Result<Response> {
    let ex0 = find_execution(&ctx, &pid).await?;
    let steps = version_steps(&mut crate::db::pool(&ctx), ex0.process_pid, ex0.version).await?;
    let step = steps.get(index).ok_or(Error::NotFound)?;
    if !is_approver(&step.person_ref, Some(&claims.sub)) {
        return Err(forbidden(
            "only the person this step is for may complete it",
        ));
    }
    if b.note.as_deref().is_some_and(|n| n.chars().count() > 500) {
        return Err(unprocessable("note is at most 500 characters"));
    }
    let mut tx = crate::db::begin(&ctx).await?;
    let ex = lock(&mut tx, ex0.pid).await?;
    if Status::is_final(&ex.status) {
        return Err(conflict("this execution is over"));
    }
    if usize::try_from(ex.current_step).ok() != Some(index) {
        return Err(conflict(
            "this is not the step the execution is on: a step runs only after the one before it completes",
        ));
    }
    if step.kind != Kind::Todo {
        return Err(unprocessable(
            "only a todo step is completed by hand: an approval is decided, a notice completes itself",
        ));
    }
    log(
        &mut tx,
        ex.pid,
        Some(index),
        "step_completed",
        Some(&claims.sub),
        b.note.as_deref(),
    )
    .await?;
    let ex_pid = ex.pid;
    let result = run_from(&mut tx, ex, &steps, index + 1, Some(&claims.sub)).await;
    if result.is_ok() {
        tx.commit().await?;
    } else {
        {
            drop(tx);
            // The completion is real even if the next step could not start: record it, then fail.
            let mut t2 = crate::db::begin(&ctx).await?;
            let ex = lock(&mut t2, ex_pid).await?;
            // Between the rollback and this lock the execution may have been cancelled or
            // finished: then the completion is not recorded a second time.
            if Status::is_final(&ex.status) || usize::try_from(ex.current_step).ok() != Some(index)
            {
                // Give the connection back before reading with another one.
                drop(t2);
                return execution_response(&ctx, ex_pid).await;
            }
            log(
                &mut t2,
                ex.pid,
                Some(index),
                "step_completed",
                Some(&claims.sub),
                b.note.as_deref(),
            )
            .await?;
            t2.commit().await?;
            advance_or_fail(&ctx, ex_pid, index + 1, &steps, Some(&claims.sub)).await?;
        }
    }
    execution_response(&ctx, ex_pid).await
}

/// `POST /api/process-executions/{pid}/cancel` — stop a running execution (who started
/// it, or an admin): a pending approval is withdrawn, every step not yet done is
/// skipped and logged.
#[debug_handler]
async fn cancel(
    State(ctx): State<AppContext>,
    AuthUser(claims): AuthUser,
    Path(pid): Path<String>,
    Json(b): Json<NoteBody>,
) -> Result<Response> {
    let ex0 = find_execution(&ctx, &pid).await?;
    if ex0.started_by != claims.sub && !is_admin(&claims) {
        return Err(forbidden(
            "only the person who started this execution, or an admin, may cancel it",
        ));
    }
    let steps = version_steps(&mut crate::db::pool(&ctx), ex0.process_pid, ex0.version).await?;
    let mut tx = crate::db::begin(&ctx).await?;
    let ex = lock(&mut tx, ex0.pid).await?;
    if Status::is_final(&ex.status) {
        return Err(conflict("this execution is already over"));
    }
    let at = usize::try_from(ex.current_step).unwrap_or(0);
    // The step it is waiting on is skipped too (it did not complete), and its approval withdrawn.
    sqlx::query(
        "UPDATE approval_requests SET status = 'withdrawn'
         WHERE process_execution_pid = $1 AND status = 'pending'",
    )
    .bind(ex.pid)
    .execute(tx.conn())
    .await?;
    let ex_pid = ex.pid;
    end_early(
        &mut tx,
        ex,
        &steps,
        Ending {
            from: at,
            include_from: true,
            status: Status::Cancelled,
            event: "execution_cancelled",
            actor: Some(&claims.sub),
            note: b.note.as_deref(),
        },
    )
    .await?;
    tx.commit().await?;
    execution_response(&ctx, ex_pid).await
}

/// What an approval's outcome does to the execution waiting on it. Called after a
/// decision (or withdrawal); safe to call again — it only acts when the execution is
/// still waiting on exactly that step.
///
/// Runs in the caller's transaction, so the decision and the step that follows commit together or not at all
/// (AU-22).
///
/// # Errors
///
/// A database failure; the caller's transaction must then not be committed.
pub(crate) async fn on_approval(tx: &mut Tx, approval: &approval_requests::Model) -> Result<()> {
    let (Some(ex_pid), Some(step)) = (approval.process_execution_pid, approval.process_step) else {
        return Ok(());
    };
    let Ok(index) = usize::try_from(step) else {
        return Ok(());
    };
    let Some(ex) = sqlx::query_as::<_, process_executions::Model>(
        "SELECT * FROM process_executions WHERE pid = $1 LIMIT 1 FOR UPDATE",
    )
    .bind(ex_pid)
    .fetch_optional(tx.conn())
    .await?
    else {
        return Ok(());
    };
    let steps = version_steps(tx, ex.process_pid, ex.version).await?;
    let actor = approval.decided_by.clone();
    if Status::is_final(&ex.status) || usize::try_from(ex.current_step).ok() != Some(index) {
        return Ok(()); // already applied, or not the step it is waiting on
    }
    match approval.status.as_str() {
        "approved" => {
            log(
                tx,
                ex.pid,
                Some(index),
                "step_completed",
                actor.as_deref(),
                approval.decision_comment.as_deref(),
            )
            .await?;
            run_from(tx, ex, &steps, index + 1, actor.as_deref()).await?;
        }
        "rejected" => {
            log(
                tx,
                ex.pid,
                Some(index),
                "step_rejected",
                actor.as_deref(),
                approval.decision_comment.as_deref(),
            )
            .await?;
            end_early(
                tx,
                ex,
                &steps,
                Ending {
                    from: index,
                    include_from: false,
                    status: Status::Rejected,
                    event: "execution_rejected",
                    actor: actor.as_deref(),
                    note: approval.decision_comment.as_deref(),
                },
            )
            .await?;
        }
        "withdrawn" => {
            end_early(
                tx,
                ex,
                &steps,
                Ending {
                    from: index,
                    include_from: true,
                    status: Status::Cancelled,
                    event: "execution_cancelled",
                    actor: Some(&approval.requested_by),
                    note: Some("the approval request was withdrawn"),
                },
            )
            .await?;
        }
        _ => {}
    }
    Ok(())
}

/// `POST /api/process-executions/{pid}/resume` — reconcile a running execution with the
/// approval it is waiting on, or start a step that never began (after a crash between
/// starting an execution and running it). A decision now commits with its step; a decided
/// approval still waiting here is from before that. Idempotent: nothing happens when it is already in step.
#[debug_handler]
async fn resume(
    State(ctx): State<AppContext>,
    AuthUser(claims): AuthUser,
    Path(pid): Path<String>,
) -> Result<Response> {
    let ex = find_execution(&ctx, &pid).await?;
    if ex.started_by != claims.sub && !is_admin(&claims) {
        return Err(forbidden(
            "only the person who started this execution, or an admin, may resume it",
        ));
    }
    if !Status::is_final(&ex.status) {
        let waiting: Option<approval_requests::Model> = sqlx::query_as(
            "SELECT * FROM approval_requests
             WHERE process_execution_pid = $1 AND process_step = $2 LIMIT 1",
        )
        .bind(ex.pid)
        .bind(ex.current_step)
        .fetch_optional(crate::db::pool(&ctx))
        .await?;
        if let Some(a) = waiting {
            let mut tx = crate::db::begin(&ctx).await?;
            on_approval(&mut tx, &a).await?;
            tx.commit().await?;
        } else {
            // Nothing is waiting and the current step has no log at all: the process stopped
            // between creating the execution and starting its first step (or the next one).
            // Run it now; a step that began is left alone.
            let from = usize::try_from(ex.current_step).unwrap_or(0);
            if !begun(&mut crate::db::pool(&ctx), ex.pid, from).await? {
                let steps =
                    version_steps(&mut crate::db::pool(&ctx), ex.process_pid, ex.version).await?;
                advance_or_fail(&ctx, ex.pid, from, &steps, Some(&claims.sub)).await?;
            }
        }
    }
    execution_response(&ctx, ex.pid).await
}

/// The process routes.
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/processes", post(create_process))
        .add("/processes", get(list_processes))
        .add("/processes/{pid}", get(get_process))
        .add("/processes/{pid}", put(update_process))
        .add("/processes/{pid}", delete(delete_process))
        .add("/processes/{pid}/start", post(start))
        .add("/process-executions", get(list_executions))
        .add("/process-executions/{pid}", get(get_execution))
        .add(
            "/process-executions/{pid}/steps/{index}/complete",
            post(complete_step),
        )
        .add("/process-executions/{pid}/cancel", post(cancel))
        .add("/process-executions/{pid}/resume", post(resume))
}
