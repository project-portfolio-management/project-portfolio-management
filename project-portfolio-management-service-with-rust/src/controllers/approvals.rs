//! Approval requests (PL-1): ask a named person to approve a plan, task,
//! risk, proposal, idea, canvas item, budget line or scenario, and record
//! their decision. Pure rules in [`crate::approvals`].
//!
//! Only the **named approver** may decide, a decision is final, a rejection
//! must say why, and only the requester may withdraw. The subject's owning
//! plan's record-level read check applies to every call. The approver is
//! told (`approval_requested`) and the requester is told of the outcome
//! (`approval_decided`), both honouring notification preferences.

use super::unprocessable;
use super::{conflict, forbidden};
use crate::prelude::*;
use serde::Deserialize;
use uuid::Uuid;

use super::discussion::resolve_subject;
use super::governance::valid_ref;
use crate::approvals::{self as rules, Decision};
use crate::auth::{AuthUser, MaybeAuthUser};
use crate::discussion as discussion_rules;
use crate::models::_entities::approval_requests;
use crate::models::audit_logs::Model as AuditModel;
use crate::models::capabilities as cap_models;

/// The most requests one answer lists.
const LISTED: usize = 500;

/// SQL: the plan (`plan_pid`, null for a record of no plan) of the record that the request `a` asks about, or no row when
/// that record is gone. The plan of each kind is found as `discussion::resolve_subject` finds it.
macro_rules! subject_plan {
    () => {
        "             SELECT p.pid AS plan_pid FROM plans p
              WHERE a.subject_kind = 'plan' AND p.pid = a.subject_pid AND p.deleted_at IS NULL
             UNION ALL SELECT t.plan_pid FROM tasks t
              WHERE a.subject_kind = 'task' AND t.pid = a.subject_pid AND t.deleted_at IS NULL
             UNION ALL SELECT r.plan_pid FROM risks r
              WHERE a.subject_kind = 'risk' AND r.pid = a.subject_pid AND r.deleted_at IS NULL
             UNION ALL SELECT o.promoted_plan_pid FROM proposals o
              WHERE a.subject_kind = 'proposal' AND o.pid = a.subject_pid AND o.deleted_at IS NULL
             UNION ALL SELECT NULL::uuid FROM ideas i
              WHERE a.subject_kind = 'idea' AND i.pid = a.subject_pid AND i.deleted_at IS NULL
             UNION ALL SELECT c.plan_pid FROM canvas_items ci JOIN canvases c ON c.pid = ci.canvas_pid
              WHERE a.subject_kind = 'canvas_item' AND ci.pid = a.subject_pid AND ci.deleted_at IS NULL
             UNION ALL SELECT b.plan_pid FROM budget_lines b
              WHERE a.subject_kind = 'budget_line' AND b.pid = a.subject_pid AND b.deleted_at IS NULL
             UNION ALL SELECT NULL::uuid FROM scenarios z
              WHERE a.subject_kind = 'scenario' AND z.pid = a.subject_pid AND z.deleted_at IS NULL
             UNION ALL SELECT d.plan_pid FROM document_versions v JOIN controlled_documents d ON d.pid = v.document_pid
              WHERE a.subject_kind = 'document_version' AND v.pid = a.subject_pid AND d.deleted_at IS NULL
"
    };
}
pub(crate) use subject_plan;

/// Whether a record is there and not in a deleted plan, so that it can still be approved. Its plan then stays until the
/// transaction ends: deleting one waits for the lock. `resolve_subject` lets a live task of a deleted plan through, as it
/// may still be moved out. Take the lock of a process execution first, where there is one.
///
/// # Errors
///
/// A database failure.
pub(crate) async fn can_still_be_approved(
    tx: &mut crate::db::Tx,
    subject_kind: &str,
    subject_pid: Uuid,
) -> Result<bool> {
    // The wait for the lock may let the record be moved or deleted: then look again, at the plan it is in now.
    for _ in 0..3 {
        let found = plan_of_subject(tx, subject_kind, subject_pid).await?;
        let Some(plan) = found else { return Ok(false) };
        let Some(plan) = plan else { return Ok(true) };
        let there =
            sqlx::query("SELECT 1 FROM plans WHERE pid = $1 AND deleted_at IS NULL FOR SHARE")
                .bind(plan)
                .fetch_optional(tx.conn())
                .await?
                .is_some();
        if plan_of_subject(tx, subject_kind, subject_pid).await? == found {
            return Ok(there);
        }
    }
    Err(conflict("the record is being moved: try again"))
}

/// The plan of a record, as [`subject_plan`] finds it: `None` when the record is gone, `Some(None)` when it has no plan.
async fn plan_of_subject(
    tx: &mut crate::db::Tx,
    subject_kind: &str,
    subject_pid: Uuid,
) -> Result<Option<Option<Uuid>>> {
    Ok(sqlx::query_scalar(concat!(
        "SELECT s.plan_pid FROM (SELECT $1::text AS subject_kind, $2::uuid AS subject_pid) a JOIN LATERAL (",
        subject_plan!(),
        ") s ON TRUE"
    ))
    .bind(subject_kind)
    .bind(subject_pid)
    .fetch_optional(tx.conn())
    .await?)
}

/// Loads an approval request by public id, `NotFound` when unknown.
async fn find(ctx: &AppContext, pid: &str) -> Result<approval_requests::Model> {
    let pid = super::parse_pid(pid)?;
    sqlx::query_as("SELECT * FROM approval_requests WHERE pid = $1 LIMIT 1")
        .bind(pid)
        .fetch_optional(crate::db::pool(ctx))
        .await?
        .ok_or(Error::NotFound)
}

/// `POST /api/approvals` body.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct RequestPayload {
    /// Kind of the subject to be approved.
    subject_kind: String,
    /// Public id of the subject, as text; checked against a live subject by the handler.
    subject_pid: String,
    /// The one person asked: a `person:` / `worker:` URN.
    approver_ref: String,
    #[serde(default)]
    /// Optional note to the approver; absent means none.
    message: Option<String>,
}

/// `POST /api/approvals` — ask someone to approve a subject.
#[debug_handler]
async fn request_approval(
    State(ctx): State<AppContext>,
    AuthUser(claims): AuthUser,
    Json(p): Json<RequestPayload>,
) -> Result<Response> {
    if !discussion_rules::is_token(discussion_rules::SUBJECT_KINDS, &p.subject_kind) {
        return Err(unprocessable(&format!(
            "unknown subject_kind (allowed: {:?})",
            discussion_rules::SUBJECT_KINDS
        )));
    }
    if !valid_ref(&p.approver_ref, &["person", "worker"]) {
        return Err(unprocessable("approver_ref must be a person:/worker: URN"));
    }
    if p.message
        .as_deref()
        .is_some_and(|m| m.chars().count() > rules::MAX_TEXT)
    {
        return Err(unprocessable("message: too long"));
    }
    let caller = MaybeAuthUser(Some(claims.clone()));
    let subject = resolve_subject(&ctx, &caller, &p.subject_kind, &p.subject_pid).await?;
    let mut tx = crate::db::begin(&ctx).await?;
    if !can_still_be_approved(&mut tx, &p.subject_kind, subject.pid).await? {
        return Err(Error::NotFound);
    }
    let row: approval_requests::Model = sqlx::query_as(
        "INSERT INTO approval_requests
             (pid, subject_kind, subject_pid, requested_by, approver_ref, message, status,
              decision_comment, decided_by, decided_at)
         VALUES ($1, $2, $3, $4, $5, $6, 'pending', NULL, NULL, NULL)
         RETURNING *",
    )
    .bind(Uuid::new_v4())
    .bind(&p.subject_kind)
    .bind(subject.pid)
    .bind(&claims.sub)
    .bind(&p.approver_ref)
    .bind(&p.message)
    .fetch_one(tx.conn())
    .await?;
    AuditModel::record_on(
        tx.conn(),
        row.pid,
        "approval_requested",
        Some(&claims.sub),
        None,
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    cap_models::notify_on(
        &mut crate::db::pool(&ctx),
        &p.approver_ref,
        &p.subject_kind,
        subject.pid,
        "approval_requested",
        "Your approval has been requested",
    )
    .await
    .ok();
    format::json(row)
}

/// `GET /api/approvals` query.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct ListParams {
    /// `approver` (waiting on me) or `requester` (I asked); absent = both.
    #[serde(default)]
    mine: Option<String>,
    #[serde(default)]
    /// Filter by request status; absent means all statuses.
    status: Option<String>,
    #[serde(default)]
    /// Filter by subject kind, used together with `subject_pid`.
    subject_kind: Option<String>,
    #[serde(default)]
    /// Filter by subject pid, used together with `subject_kind`.
    subject_pid: Option<String>,
}

/// `GET /api/approvals` — requests involving the caller (as approver or
/// requester) or, narrowed by `subject_*`, attached to one subject the
/// caller can read. An open one whose record or plan was deleted is left out.
#[debug_handler]
async fn list(
    State(ctx): State<AppContext>,
    AuthUser(claims): AuthUser,
    Query(p): Query<ListParams>,
) -> Result<Response> {
    let mut q =
        sqlx::QueryBuilder::<sqlx::Postgres>::new("SELECT * FROM approval_requests a WHERE ");
    if let (Some(kind), Some(pid)) = (p.subject_kind.as_deref(), p.subject_pid.as_deref()) {
        let caller = MaybeAuthUser(Some(claims.clone()));
        let subject = resolve_subject(&ctx, &caller, kind, pid).await?;
        q.push("subject_kind = ")
            .push_bind(kind.to_string())
            .push(" AND subject_pid = ")
            .push_bind(subject.pid);
    } else {
        let me = Uuid::parse_str(&claims.sub).ok();
        let refs: Vec<String> =
            me.map_or_default(|u| vec![format!("person:{u}"), format!("worker:{u}")]);
        match p.mine.as_deref() {
            Some("approver") => {
                q.push("approver_ref = ANY(").push_bind(refs).push(")");
            }
            Some("requester") => {
                q.push("requested_by = ").push_bind(claims.sub.clone());
            }
            None => {
                q.push("(approver_ref = ANY(")
                    .push_bind(refs)
                    .push(") OR requested_by = ")
                    .push_bind(claims.sub.clone())
                    .push(")");
            }
            Some(_) => return Err(unprocessable("mine must be approver or requester")),
        }
    }
    if let Some(status) = p.status {
        if !rules::STATUSES.contains(&status.as_str()) {
            return Err(unprocessable(&format!(
                "status must be one of {:?}",
                rules::STATUSES
            )));
        }
        q.push(" AND status = ").push_bind(status);
    }
    // An open request whose record or plan is gone cannot be decided, so nobody is asked for it. A decided one is history.
    q.push(concat!(
        " AND (status <> 'pending' OR EXISTS (SELECT 1 FROM (",
        subject_plan!(),
        ") s LEFT JOIN plans held ON held.pid = s.plan_pid
              WHERE s.plan_pid IS NULL OR held.deleted_at IS NULL))"
    ));
    q.push(" ORDER BY id DESC LIMIT ")
        .push_bind(super::one_more(LISTED));
    let mut rows: Vec<approval_requests::Model> =
        q.build_query_as().fetch_all(crate::db::pool(&ctx)).await?;
    let truncated = super::cut(&mut rows, LISTED);
    Ok(super::say_cut(format::json(rows)?, truncated))
}

/// `POST /api/approvals/{pid}/decide` body.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct DecidePayload {
    /// `approved` | `rejected`.
    decision: String,
    #[serde(default)]
    /// Optional comment recorded with the decision; absent means none.
    comment: Option<String>,
}

/// `POST /api/approvals/{pid}/decide` — the named approver decides.
#[debug_handler]
async fn decide(
    State(ctx): State<AppContext>,
    AuthUser(claims): AuthUser,
    Path(pid): Path<String>,
    Json(p): Json<DecidePayload>,
) -> Result<Response> {
    let row = find(&ctx, &pid).await?;
    // Check subject readability first so an unreadable/private plan answers 404, never 403.
    let caller = MaybeAuthUser(Some(claims.clone()));
    resolve_subject(
        &ctx,
        &caller,
        &row.subject_kind,
        &row.subject_pid.to_string(),
    )
    .await?;
    if !rules::is_approver(&row.approver_ref, Some(&claims.sub)) {
        return Err(forbidden("only the named approver may decide this request"));
    }
    let decision = Decision::parse(&p.decision)
        .ok_or_else(|| unprocessable("decision must be approved or rejected"))?;
    let status =
        rules::decide(&row.status, decision, p.comment.as_deref()).map_err(|r| match r {
            rules::Refusal::NotPending(_) => conflict(&r.message()),
            _ => unprocessable(&r.message()),
        })?;
    let (request_pid, requester, subject_kind, subject_pid) = (
        row.pid,
        row.requested_by.clone(),
        row.subject_kind.clone(),
        row.subject_pid,
    );
    let mut tx = crate::db::begin(&ctx).await?;
    lock_execution(&mut tx, row.process_execution_pid).await?;
    if !can_still_be_approved(&mut tx, &subject_kind, subject_pid).await? {
        return Err(Error::NotFound);
    }
    let updated = settle(
        &mut tx,
        request_pid,
        status,
        p.comment.as_ref().map(|c| c.trim().to_string()),
        Some(claims.sub.clone()),
    )
    .await?;
    AuditModel::record_on(
        tx.conn(),
        request_pid,
        &format!("approval_{status}"),
        Some(&claims.sub),
        Some(serde_json::json!({
            "subject_kind": subject_kind,
            "subject_pid": subject_pid,
            "comment": p.comment,
        })),
    )
    .await
    .map_err(super::audit_failed)?;
    apply_outcome(&mut tx, &updated).await?;
    tx.commit().await?;
    if let Some(target) = discussion_rules::sub_as_recipient(&requester) {
        cap_models::notify_on(
            &mut crate::db::pool(&ctx),
            &target,
            &subject_kind,
            subject_pid,
            "approval_decided",
            &format!("Your approval request was {status}"),
        )
        .await
        .ok();
    }
    format::json(updated)
}

/// `POST /api/approvals/{pid}/withdraw` — the requester withdraws a
/// pending request. A decision is not touched.
#[debug_handler]
async fn withdraw(
    State(ctx): State<AppContext>,
    AuthUser(claims): AuthUser,
    Path(pid): Path<String>,
) -> Result<Response> {
    let row = find(&ctx, &pid).await?;
    // Check subject readability first so an unreadable/private plan answers 404, never 403.
    let caller = MaybeAuthUser(Some(claims.clone()));
    resolve_subject(
        &ctx,
        &caller,
        &row.subject_kind,
        &row.subject_pid.to_string(),
    )
    .await?;
    if row.requested_by != claims.sub {
        return Err(forbidden("only the requester may withdraw this request"));
    }
    let status = rules::withdraw(&row.status).map_err(|r| conflict(&r.message()))?;
    let request_pid = row.pid;
    let mut tx = crate::db::begin(&ctx).await?;
    lock_execution(&mut tx, row.process_execution_pid).await?;
    let updated = settle(&mut tx, request_pid, status, None, None).await?;
    AuditModel::record_on(
        tx.conn(),
        request_pid,
        "approval_withdrawn",
        Some(&claims.sub),
        None,
    )
    .await
    .map_err(super::audit_failed)?;
    apply_outcome(&mut tx, &updated).await?;
    tx.commit().await?;
    format::json(updated)
}

/// Lock the process execution a request belongs to before the request itself: `cancel` takes them in that order, and
/// taking them the other way round here could deadlock with it.
async fn lock_execution(tx: &mut crate::db::Tx, execution: Option<Uuid>) -> Result<()> {
    if let Some(pid) = execution {
        sqlx::query("SELECT 1 FROM process_executions WHERE pid = $1 FOR UPDATE")
            .bind(pid)
            .execute(tx.conn())
            .await?;
    }
    Ok(())
}

/// Apply a settled request to what hangs off it (a process step, a document version), in the same transaction as the
/// settling, so neither is recorded without the other (AU-22). Safe to call again.
///
/// # Errors
///
/// A database failure; the transaction must then not be committed.
pub(crate) async fn apply_outcome(
    tx: &mut crate::db::Tx,
    approval: &approval_requests::Model,
) -> Result<()> {
    super::processes::on_approval(tx, approval).await?;
    super::controlled_documents::on_approval(tx, approval).await
}

/// Move a request out of `pending`, and only out of `pending`: the write itself carries
/// the condition, so of two racing decisions (or a decision and a withdrawal) exactly one
/// lands and the other is a 409 — never a last-write-wins that leaves what hangs off the
/// request (a process step, a document version) disagreeing with it.
async fn settle(
    tx: &mut crate::db::Tx,
    pid: Uuid,
    status: &str,
    comment: Option<String>,
    decided_by: Option<String>,
) -> Result<approval_requests::Model> {
    let done = if decided_by.is_some() {
        sqlx::query(
            "UPDATE approval_requests
             SET status = $1, decision_comment = $2, decided_by = $3, decided_at = $4
             WHERE pid = $5 AND status = 'pending'",
        )
        .bind(status)
        .bind(comment)
        .bind(decided_by)
        .bind(crate::datetime::Timestamp::now().fixed_offset())
        .bind(pid)
        .execute(tx.conn())
        .await?
    } else {
        sqlx::query(
            "UPDATE approval_requests SET status = $1 WHERE pid = $2 AND status = 'pending'",
        )
        .bind(status)
        .bind(pid)
        .execute(tx.conn())
        .await?
    };
    if done.rows_affected() != 1 {
        return Err(conflict("this request was already decided or withdrawn"));
    }
    sqlx::query_as("SELECT * FROM approval_requests WHERE pid = $1 LIMIT 1")
        .bind(pid)
        .fetch_optional(tx.conn())
        .await?
        .ok_or(Error::NotFound)
}

/// The approval routes.
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/approvals", post(request_approval))
        .add("/approvals", get(list))
        .add("/approvals/{pid}/decide", post(decide))
        .add("/approvals/{pid}/withdraw", post(withdraw))
}
