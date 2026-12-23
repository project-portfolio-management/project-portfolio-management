//! Per-recipient email deliveries: every email goes to one recipient at a time through the `Sender` in
//! force ([`crate::email`]), and each attempt is written to `email_deliveries`.
//!
//! * [`deliver`] claims, attempts and records one message to one recipient. Repeating it for the same message and
//!   recipient does not send twice: a delivery already `sent` stays so, and one that is `queued` is being sent;
//! * [`run_due`] retries what is waiting after a transient failure, and what a sender claimed and never finished;
//! * a claim lasts longer than a send may take ([`crate::sinks::CLAIM_SECONDS`]);
//! * `GET /api/email-deliveries` (administrators only; anyone else gets 404) lists them, newest first.

use crate::datetime::Timestamp;
use crate::prelude::*;
use axum::http::StatusCode;
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::auth::MaybeAuthUser;
use crate::email::{self, Message, SendError};
use crate::models::_entities::email_deliveries as rows;

/// The routes.
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/email-deliveries", get(list))
}

/// How a delivery attempt ended, for a caller that keeps its own record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Delivered {
    /// The transport accepted it (now, or on an earlier attempt).
    Sent,
    /// Failed for now; try again later.
    Retry(String),
    /// Failed for good.
    Failed(String),
}

/// The sender address: `PROJECT_PORTFOLIO_MANAGEMENT_EMAIL_FROM`.
#[must_use]
pub fn from_address() -> Option<String> {
    std::env::var("PROJECT_PORTFOLIO_MANAGEMENT_EMAIL_FROM")
        .ok()
        .filter(|f| !f.trim().is_empty())
}

/// Record and attempt one message to one recipient. The message is identified by `kind` and `subject_ref`:
/// asking again for the same pair and recipient updates the one row and never sends a message that was
/// already sent.
///
/// # Errors
///
/// When the database cannot be read or written; a failure to send is the returned [`Delivered`], recorded.
pub async fn deliver(
    ctx: &AppContext,
    kind: &str,
    subject_ref: Uuid,
    recipient: &str,
    subject: &str,
    text: &str,
) -> Result<Delivered> {
    let recipient = recipient.trim();
    // The claim, by the database's clock: a new row, or one that waits, has failed, or whose sender stopped. One that was sent, or that
    // another sender holds, comes back as no row.
    let claimed: Option<rows::Model> = sqlx::query_as(
        "INSERT INTO email_deliveries
             (pid, kind, subject_ref, recipient, subject, body_text, status, attempts, next_attempt_at)
         VALUES ($1, $2, $3, $4, $5, $6, 'queued', 1, now() + make_interval(secs => $7))
         ON CONFLICT (kind, subject_ref, lower(recipient)) DO UPDATE
         SET status = 'queued', attempts = email_deliveries.attempts + 1, next_attempt_at = EXCLUDED.next_attempt_at,
             updated_at = now()
         WHERE email_deliveries.status IN ('retry', 'failed')
            OR (email_deliveries.status = 'queued' AND email_deliveries.next_attempt_at <= now())
         RETURNING *",
    )
    .bind(Uuid::new_v4())
    .bind(kind)
    .bind(subject_ref)
    .bind(recipient)
    .bind(subject.replace(['\r', '\n'], " "))
    .bind(text)
    .bind(crate::sinks::CLAIM_SECONDS)
    .fetch_optional(crate::db::pool(ctx))
    .await?;
    if let Some(row) = claimed {
        return attempt(ctx, &row).await;
    }
    standing(ctx, kind, subject_ref, recipient).await
}

/// How a message stands that another sender holds or has sent.
async fn standing(
    ctx: &AppContext,
    kind: &str,
    subject_ref: Uuid,
    recipient: &str,
) -> Result<Delivered> {
    let row: Option<(String, Option<String>)> = sqlx::query_as(
        "SELECT status, last_error FROM email_deliveries
         WHERE kind = $1 AND subject_ref = $2 AND lower(recipient) = lower($3)
         LIMIT 1",
    )
    .bind(kind)
    .bind(subject_ref)
    .bind(recipient)
    .fetch_optional(crate::db::pool(ctx))
    .await?;
    Ok(match row {
        Some((status, _)) if status == "sent" => Delivered::Sent,
        Some((status, why)) if status == "failed" => Delivered::Failed(why.unwrap_or_default()),
        _ => Delivered::Retry("it is being sent by another sender".to_string()),
    })
}

/// Send one claimed row (its attempt is already counted) and record how it ended. A failure is recorded while the claim is
/// still this sender's: the row is `queued` at the same attempt. If it ran out and another sender took over, or gave up,
/// what that one recorded stays, and is the answer. A success is a fact, and is recorded also then, unless the row is
/// `sent` already or belongs to a sink's delivery that was skipped because the sink is gone.
async fn attempt(ctx: &AppContext, row: &rows::Model) -> Result<Delivered> {
    let from = from_address();
    let sender = email::sender_for(ctx);
    let result = match (&from, email::address_ok(&row.recipient)) {
        (None, _) => Err(SendError::Permanent(
            "PROJECT_PORTFOLIO_MANAGEMENT_EMAIL_FROM is not set".to_string(),
        )),
        (Some(f), _) if !email::address_ok(f) => Err(SendError::Permanent(
            "the sender address is malformed".to_string(),
        )),
        (_, false) => Err(SendError::Permanent(
            "the recipient address is malformed".to_string(),
        )),
        (Some(f), true) => {
            let message = Message {
                from: f.clone(),
                to: row.recipient.clone(),
                subject: row.subject.clone(),
                text: row.body_text.clone(),
            };
            // Shorter than the claim, so nobody else sends this one meanwhile.
            tokio::time::timeout(
                std::time::Duration::from_secs(crate::sinks::EMAIL_SEND_SECONDS),
                sender.send(&message),
            )
            .await
            .unwrap_or_else(|_| {
                Err(SendError::Transient(
                    "the mail server did not finish in time".to_string(),
                ))
            })
        }
    };
    let now = Timestamp::now();
    let after = email::after(&result, row.attempts, now);
    let error = result.err().map(|e| match e {
        SendError::Transient(m) | SendError::Permanent(m) => m,
    });
    let recorded = sqlx::query(
        "UPDATE email_deliveries
         SET status = $1, last_error = $2, sender = $3, next_attempt_at = now() + make_interval(secs => $4), sent_at = $5
         WHERE id = $6
           AND ((status = 'queued' AND attempts = $7)
                OR ($1 = 'sent' AND status <> 'sent'
                    AND NOT (kind = 'sink' AND EXISTS (SELECT 1 FROM sink_deliveries d
                                                       WHERE d.pid = subject_ref AND d.status = 'skipped'))))",
    )
    .bind(after.status)
    .bind(&error)
    .bind(sender.name())
    .bind(after.next.map(|at| at.signed_duration_since(now).num_seconds()))
    .bind((after.status == "sent").then(|| crate::datetime::OffsetDateTime::from(now)))
    .bind(row.id)
    .bind(row.attempts)
    .execute(crate::db::pool(ctx))
    .await?
    .rows_affected();
    if recorded == 0 {
        tracing::warn!(email = %row.pid, attempt = row.attempts, "an email took longer than its claim; another sender has it");
        return standing(ctx, &row.kind, row.subject_ref, &row.recipient).await;
    }
    Ok(match (after.status, error) {
        ("sent", _) => Delivered::Sent,
        ("retry", e) => Delivered::Retry(e.unwrap_or_default()),
        (_, e) => Delivered::Failed(e.unwrap_or_default()),
    })
}

/// Close the emails of these sink deliveries that wait or were left by a sender that stopped, in the transaction that
/// closes the deliveries: a sink's emails are tried again only by the sink, so nothing else would close them.
///
/// # Errors
///
/// When the statement fails.
pub(crate) async fn close_for_sink(
    tx: &mut crate::db::Tx,
    deliveries: &[Uuid],
    why: &str,
) -> Result<()> {
    sqlx::query(
        "UPDATE email_deliveries SET status = 'failed', next_attempt_at = NULL, last_error = $1
         WHERE kind = 'sink' AND subject_ref = ANY($2) AND status IN ('queued', 'retry')",
    )
    .bind(why)
    .bind(deliveries)
    .execute(tx.conn())
    .await?;
    Ok(())
}

/// Retry what is due after a transient failure (at most `limit`), and what a sender claimed and never finished,
/// except what a caller retries itself (the notification sinks keep their own schedule and call [`deliver`] again).
/// Each is claimed just before it is sent. Returns how many were sent.
///
/// # Errors
///
/// When the database cannot be read or written.
pub async fn run_due(ctx: &AppContext, limit: u64) -> Result<usize> {
    // The last attempt was claimed and its sender stopped before it recorded the result: no more attempts.
    sqlx::query(
        "UPDATE email_deliveries
         SET status = 'failed', next_attempt_at = NULL, last_error = $2
         WHERE status = 'queued' AND kind <> 'sink' AND next_attempt_at <= now() AND attempts >= $1",
    )
    .bind(email::MAX_ATTEMPTS)
    .bind(crate::sinks::STOPPED)
    .execute(crate::db::pool(ctx))
    .await?;
    let mut sent = 0;
    let mut after = 0;
    for _ in 0..limit {
        let claimed: Option<rows::Model> = sqlx::query_as(
            "UPDATE email_deliveries
             SET status = 'queued', attempts = attempts + 1, next_attempt_at = now() + make_interval(secs => $1),
                 updated_at = now()
             WHERE id = (
                 SELECT id FROM email_deliveries
                 WHERE status IN ('queued', 'retry') AND kind <> 'sink' AND next_attempt_at <= now() AND id > $2
                   AND attempts < $3
                 ORDER BY id
                 LIMIT 1
                 FOR UPDATE SKIP LOCKED
             )
             RETURNING *",
        )
        .bind(crate::sinks::CLAIM_SECONDS)
        .bind(after)
        .bind(email::MAX_ATTEMPTS)
        .fetch_optional(crate::db::pool(ctx))
        .await?;
        let Some(row) = claimed else {
            break;
        };
        after = row.id;
        if attempt(ctx, &row).await? == Delivered::Sent {
            sent += 1;
        }
    }
    Ok(sent)
}

/// Query of `GET /api/email-deliveries`.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct ListQuery {
    /// Filter by `queued`, `retry`, `sent` or `failed`; absent lists all.
    #[serde(default)]
    status: Option<String>,
    /// Most rows returned, newest first; 1 to 500, default 100.
    #[serde(default)]
    limit: Option<u64>,
}

/// `GET /api/email-deliveries[?status=][&limit=]` — administrators only; anyone else gets 404.
#[debug_handler]
async fn list(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Query(q): Query<ListQuery>,
) -> Result<Response> {
    let admin = caller.holds_or_open(|c| crate::auth::has_attr(c, "access", "admin"));
    if !admin {
        return Err(Error::NotFound);
    }
    let limit = super::within(q.limit, "limit", (1, 500), 100)?;
    let mut find = sqlx::QueryBuilder::new("SELECT * FROM email_deliveries");
    if let Some(s) = &q.status {
        if !["queued", "retry", "sent", "failed"].contains(&s.as_str()) {
            return Err(Error::CustomError(
                StatusCode::UNPROCESSABLE_ENTITY,
                axa::error::ErrorDetail::new(
                    "unprocessable_entity",
                    "status must be queued, retry, sent or failed",
                ),
            ));
        }
        find.push(" WHERE status = ").push_bind(s.as_str());
    }
    find.push(" ORDER BY id DESC LIMIT ")
        .push_bind(i64::try_from(limit).unwrap_or(i64::MAX));
    let list: Vec<rows::Model> = find
        .build_query_as()
        .fetch_all(crate::db::pool(&ctx))
        .await?;
    let count = |s: &str| {
        let ctx = ctx.clone();
        let s = s.to_string();
        async move {
            sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM email_deliveries WHERE status = $1")
                .bind(s)
                .fetch_one(crate::db::pool(&ctx))
                .await
                .unwrap_or(0)
        }
    };
    format::json(json!({
        "deliveries": list.iter().map(|d| json!({
            "pid": d.pid, "kind": d.kind, "subject_ref": d.subject_ref, "recipient": d.recipient,
            "subject": d.subject, "status": d.status, "attempts": d.attempts, "last_error": d.last_error,
            "sender": d.sender, "next_attempt_at": d.next_attempt_at, "sent_at": d.sent_at,
        })).collect::<Vec<_>>(),
        "counts": { "retry": count("retry").await, "sent": count("sent").await, "failed": count("failed").await },
    }))
}
