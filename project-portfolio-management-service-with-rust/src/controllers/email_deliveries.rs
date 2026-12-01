//! Per-recipient email deliveries: every email goes to one recipient at a time through the `Sender` in
//! force ([`crate::email`]), and each attempt is written to `email_deliveries`.
//!
//! * [`deliver`] records and attempts one message to one recipient. Repeating it for the same message and
//!   recipient does not send twice (a delivery already `sent` stays so);
//! * [`run_due`] retries what is waiting after a transient failure;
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
    let existing: Option<rows::Model> = sqlx::query_as(
        "SELECT * FROM email_deliveries
         WHERE kind = $1 AND subject_ref = $2 AND lower(recipient) = lower($3)
         LIMIT 1",
    )
    .bind(kind)
    .bind(subject_ref)
    .bind(recipient)
    .fetch_optional(crate::db::pool(ctx))
    .await?;
    if existing.as_ref().is_some_and(|e| e.status == "sent") {
        return Ok(Delivered::Sent);
    }
    let attempts = existing.as_ref().map_or(0, |e| e.attempts) + 1;
    let from = from_address();
    let sender = email::sender_for(ctx);
    let result = match (&from, email::address_ok(recipient)) {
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
            sender
                .send(&Message {
                    from: f.clone(),
                    to: recipient.to_string(),
                    subject: subject.replace(['\r', '\n'], " "),
                    text: text.to_string(),
                })
                .await
        }
    };
    let now = Timestamp::now();
    let after = email::after(&result, attempts, now);
    let error = result.as_ref().err().map(|e| match e {
        SendError::Transient(m) | SendError::Permanent(m) => m.clone(),
    });
    let next_attempt_at = after.next.map(crate::datetime::OffsetDateTime::from);
    let sent_at = (after.status == "sent").then(|| crate::datetime::OffsetDateTime::from(now));
    match existing {
        Some(e) => {
            // By id, as the update of the row read above was before SQ-1; no row back is an error, as it was.
            sqlx::query_scalar::<_, i64>(
                "UPDATE email_deliveries
                 SET status = $1, attempts = $2, last_error = $3, sender = $4, next_attempt_at = $5, sent_at = $6
                 WHERE id = $7
                 RETURNING id",
            )
            .bind(after.status)
            .bind(attempts)
            .bind(&error)
            .bind(sender.name())
            .bind(next_attempt_at)
            .bind(sent_at)
            .bind(e.id)
            .fetch_one(crate::db::pool(ctx))
            .await?;
        }
        None => {
            sqlx::query(
                "INSERT INTO email_deliveries
                     (pid, kind, subject_ref, recipient, subject, body_text, status, attempts, last_error, sender,
                      next_attempt_at, sent_at)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)",
            )
            .bind(Uuid::new_v4())
            .bind(kind)
            .bind(subject_ref)
            .bind(recipient)
            .bind(subject.replace(['\r', '\n'], " "))
            .bind(text)
            .bind(after.status)
            .bind(attempts)
            .bind(&error)
            .bind(sender.name())
            .bind(next_attempt_at)
            .bind(sent_at)
            .execute(crate::db::pool(ctx))
            .await?;
        }
    }
    Ok(match (after.status, error) {
        ("sent", _) => Delivered::Sent,
        ("retry", e) => Delivered::Retry(e.unwrap_or_default()),
        (_, e) => Delivered::Failed(e.unwrap_or_default()),
    })
}

/// Retry what is due after a transient failure (at most `limit`), except what a caller retries itself (the
/// notification sinks keep their own schedule and call [`deliver`] again). Returns how many were sent.
///
/// # Errors
///
/// When a database read fails.
pub async fn run_due(ctx: &AppContext, limit: u64) -> Result<usize> {
    let now = Timestamp::now();
    // Claim due retries with SKIP LOCKED and a 60s lease so multiple replicas cannot double-send.
    let lease_until = now
        .checked_add_signed(crate::datetime::Duration::seconds(60))
        .unwrap_or(now);
    let mut claim_tx = crate::db::begin(ctx).await?;
    let due: Vec<rows::Model> = sqlx::query_as(
        "SELECT * FROM email_deliveries
         WHERE status = 'retry' AND kind <> 'sink' AND next_attempt_at <= $1
         ORDER BY id
         LIMIT $2
         FOR UPDATE SKIP LOCKED",
    )
    .bind(now)
    .bind(i64::try_from(limit).unwrap_or(i64::MAX))
    .fetch_all(claim_tx.conn())
    .await?;
    if !due.is_empty() {
        let ids: Vec<i64> = due.iter().map(|d| d.id).collect();
        sqlx::query("UPDATE email_deliveries SET next_attempt_at = $1 WHERE id = ANY($2)")
            .bind(crate::datetime::OffsetDateTime::from(lease_until))
            .bind(&ids)
            .execute(claim_tx.conn())
            .await?;
    }
    claim_tx.commit().await?;
    let mut sent = 0;
    for d in due {
        if deliver(
            ctx,
            &d.kind,
            d.subject_ref,
            &d.recipient,
            &d.subject,
            &d.body_text,
        )
        .await?
            == Delivered::Sent
        {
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
