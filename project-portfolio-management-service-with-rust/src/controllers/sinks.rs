//! Notification delivery sinks (LT-6, RM-11): a person registers destinations
//! for **their own** notifications — a signed webhook, a chat webhook (Slack,
//! Mattermost, Discord, Telegram) or an email address. Pure rules and
//! renderers in [`crate::sinks`].
//!
//! **Never in the notification's path.** `enqueue_on` only writes a delivery
//! row; [`run_due`] (the ticker, an admin trigger, tests) sends it later with
//! bounded retries and growing backoff, so a slow or dead destination can
//! neither delay nor fail the notification. A failed delivery keeps its last
//! error and is given up on after [`crate::sinks::MAX_ATTEMPTS`]. Each delivery is claimed just before it is sent,
//! for longer than a send may take, so slow destinations and several replicas do not send one twice. A sender that
//! stops between a send and its record leaves the delivery to be sent again (at least once, not exactly once).
//!
//! **Safe by construction.** A destination is validated on the way in (https to
//! a public host; never a private, link-local, metadata or internal address),
//! its name is resolved again at send time and refused if any answer is
//! private, redirects are not followed, and the secret is never returned in
//! full. A signed webhook carries the family's `X-Mxi-Signature` over the exact
//! body. A person's notification-channel preferences (`webhook` / `chat` /
//! `email`) are honoured per kind.

use super::unprocessable;
use std::net::IpAddr;
use std::time::Duration;

use crate::datetime::Timestamp;
use crate::prelude::*;
use axa::error::ErrorDetail;
use axum::http::StatusCode;
use serde::Deserialize;
use uuid::Uuid;

use crate::auth::AuthUser;
use crate::models::_entities::{notification_sinks, notifications, sink_deliveries};
use crate::notification_prefs::recipient_sub;
use crate::sinks::{self as rules, Note};

/// Whether loopback destinations are allowed, set by the presence of `PROJECT_PORTFOLIO_MANAGEMENT_SINKS_ALLOW_LOOPBACK`; meant for local testing only.
fn allow_loopback() -> bool {
    std::env::var("PROJECT_PORTFOLIO_MANAGEMENT_SINKS_ALLOW_LOOPBACK").is_ok()
}

/// Enqueue a delivery of `note` to each of its recipient's enabled sinks,
/// honouring their per-channel preferences, in a transaction or on the pool ([`crate::db::Session`]).
///
/// # Errors
///
/// When a statement fails; the notification has already been written, so it is for the caller to say whether that
/// undoes it.
pub(crate) async fn enqueue_on(
    db: &mut impl crate::db::Session,
    note: &notifications::Model,
) -> Result<()> {
    let Some(sub) = recipient_sub(&note.recipient_ref) else {
        return Ok(());
    };
    let sinks: Vec<notification_sinks::Model> = sqlx::query_as(
        "SELECT * FROM notification_sinks WHERE sub = $1 AND enabled = true AND deleted_at IS NULL",
    )
    .bind(sub.as_str())
    .fetch_all(db.ex())
    .await?;
    for sink in sinks {
        let channel = rules::channel_of(&sink.kind);
        let opted_out = sqlx::query(
            "SELECT 1 FROM notification_prefs
             WHERE sub = $1 AND kind = $2 AND channel = $3 AND enabled = false
             LIMIT 1",
        )
        .bind(sub.as_str())
        .bind(note.kind.as_str())
        .bind(channel)
        .fetch_optional(db.ex())
        .await?
        .is_some();
        if opted_out {
            continue;
        }
        sqlx::query(
            "INSERT INTO sink_deliveries
                 (pid, sink_pid, notification_pid, status, attempts, next_attempt_at, last_error, delivered_at)
             VALUES ($1, $2, $3, 'pending', 0, $4, NULL, NULL)",
        )
        .bind(Uuid::new_v4())
        .bind(sink.pid)
        .bind(note.pid)
        .bind(crate::datetime::OffsetDateTime::from(Timestamp::now()))
        .execute(db.ex())
        .await?;
    }
    Ok(())
}

/// Result of one delivery attempt.
enum Outcome {
    /// Delivered.
    Sent,
    /// Try again later (carries the reason).
    Retry(String),
    /// Never going to work (carries the reason).
    Failed(String),
}

/// Delivers a note to a webhook-style sink. The destination is re-validated and, for a hostname, re-resolved at send time so a name that now points at a non-public address is refused.
async fn send_http(sink: &notification_sinks::Model, note: &Note<'_>) -> Outcome {
    let loop_ok = allow_loopback();
    if !rules::destination_url_ok(&sink.destination, loop_ok) {
        return Outcome::Failed("the destination is no longer permitted".to_string());
    }
    // DNS, again, at send time: resolve, check every address, and pin those validated
    // addresses on the HTTP client so DNS rebinding cannot redirect the connection.
    let pinned_client = if let Ok(url) = reqwest::Url::parse(&sink.destination)
        && let Some(host) = url.host_str()
        && host.trim_matches(['[', ']']).parse::<IpAddr>().is_err()
    {
        let port = url.port_or_known_default().unwrap_or(443);
        match tokio::net::lookup_host((host.to_string(), port)).await {
            Ok(addrs) => {
                let resolved: Vec<std::net::SocketAddr> = addrs.collect();
                let ips: Vec<IpAddr> = resolved.iter().map(std::net::SocketAddr::ip).collect();
                if !rules::resolved_ok(&ips, loop_ok) {
                    return Outcome::Failed(
                        "the destination resolves to a non-public address".to_string(),
                    );
                }
                crate::tls::install_provider();
                match reqwest::Client::builder()
                    .timeout(Duration::from_secs(10))
                    .redirect(reqwest::redirect::Policy::none())
                    .resolve_to_addrs(host, &resolved)
                    .build()
                {
                    Ok(c) => Some(c),
                    Err(error) => return Outcome::Retry(error.to_string()),
                }
            }
            Err(e) => return Outcome::Retry(format!("dns: {e}")),
        }
    } else {
        None
    };
    let (body, ctype) = match rules::render(&sink.kind, note, &sink.settings) {
        Ok(b) => b,
        Err(e) => return Outcome::Failed(e),
    };
    let client = match pinned_client.as_ref() {
        Some(c) => c,
        None => match crate::webhooks::client() {
            Ok(client) => client,
            Err(error) => return Outcome::Retry(error.to_string()),
        },
    };
    let mut req = client
        .post(&sink.destination)
        .timeout(Duration::from_secs(10))
        .header("content-type", ctype)
        .header(crate::webhooks::EVENT_ID_HEADER, note.pid.to_string());
    if sink.kind == "webhook"
        && let Some(sig) =
            crate::compliance::mac::tag(crate::compliance::mac::Domain::Webhook, body.as_bytes())
    {
        req = req.header(crate::webhooks::SIGNATURE_HEADER, sig);
    }
    match req.body(body).send().await {
        Ok(r) if r.status().is_success() => Outcome::Sent,
        Ok(r) if crate::webhooks::should_retry_status(r.status().as_u16()) => {
            Outcome::Retry(format!("HTTP {}", r.status()))
        }
        Ok(r) => Outcome::Failed(format!("HTTP {}", r.status())),
        Err(e) => Outcome::Retry(crate::webhooks::transport_error(e)),
    }
}

/// Delivers a note by email through the shared email delivery path, mapping its result to an outcome; a sender error is retried, not failed.
async fn send_email(
    ctx: &AppContext,
    sink: &notification_sinks::Model,
    note: &Note<'_>,
    delivery: Uuid,
) -> Outcome {
    let (subject, text) = rules::render_email(note);
    // Through the sender in force, one row per recipient (email_deliveries); the sink keeps its own schedule.
    match super::email_deliveries::deliver(
        ctx,
        "sink",
        delivery,
        &sink.destination,
        &subject,
        &text,
    )
    .await
    {
        Ok(super::email_deliveries::Delivered::Sent) => Outcome::Sent,
        Ok(super::email_deliveries::Delivered::Retry(why)) => Outcome::Retry(why),
        Ok(super::email_deliveries::Delivered::Failed(why)) => Outcome::Failed(why),
        Err(e) => Outcome::Retry(e.to_string()),
    }
}

/// Deliveries attempted by one [`run_due`] pass, by outcome.
#[derive(Debug, Default, serde::Serialize)]
pub struct Dispatched {
    /// Delivered.
    pub sent: usize,
    /// Failed and will be retried.
    pub retrying: usize,
    /// Given up on (permanent failure or attempts exhausted).
    pub failed: usize,
    /// Skipped (the sink was removed or disabled, or the notification is gone).
    pub skipped: usize,
}

/// Claim the first due delivery after `after` (an id), if there is one: its next attempt moves to the end of the claim
/// in one statement, so no other sender takes it while it is being sent.
async fn claim_next(ctx: &AppContext, after: i64) -> Result<Option<sink_deliveries::Model>> {
    let now = Timestamp::now();
    Ok(sqlx::query_as(
        "UPDATE sink_deliveries SET next_attempt_at = $1
         WHERE id = (
             SELECT id FROM sink_deliveries
             WHERE status = 'pending' AND next_attempt_at <= $2 AND id > $3
             ORDER BY id
             LIMIT 1
             FOR UPDATE SKIP LOCKED
         )
         RETURNING *",
    )
    .bind(rules::claim_until(now))
    .bind(now)
    .bind(after)
    .fetch_optional(crate::db::pool(ctx))
    .await?)
}

/// Send every delivery that is due (at most `limit`), each claimed just before it is sent.
///
/// # Errors
///
/// Propagates database errors; a delivery's own failure is recorded on it.
pub async fn run_due(ctx: &AppContext, limit: u64) -> Result<Dispatched> {
    let mut out = Dispatched::default();
    let mut after = 0;
    for _ in 0..limit {
        let Some(d) = claim_next(ctx, after).await? else {
            break;
        };
        after = d.id;
        let sink: Option<notification_sinks::Model> = sqlx::query_as(
            "SELECT * FROM notification_sinks
             WHERE pid = $1 AND deleted_at IS NULL AND enabled = true
             LIMIT 1",
        )
        .bind(d.sink_pid)
        .fetch_optional(crate::db::pool(ctx))
        .await?;
        let note_row: Option<notifications::Model> =
            sqlx::query_as("SELECT * FROM notifications WHERE pid = $1 LIMIT 1")
                .bind(d.notification_pid)
                .fetch_optional(crate::db::pool(ctx))
                .await?;
        let (Some(sink), Some(n)) = (sink, note_row) else {
            mark(ctx, d, "skipped", None, None, None).await?;
            out.skipped += 1;
            continue;
        };
        let note = Note {
            pid: n.pid,
            kind: &n.kind,
            subject_kind: &n.subject_kind,
            subject_pid: n.subject_pid,
            message: &n.message,
            created_at: n.created_at.to_utc(),
        };
        let outcome = if sink.kind == "email" {
            send_email(ctx, &sink, &note, d.pid).await
        } else {
            // The HTTP client has its own limit; this one covers the name lookup too.
            tokio::time::timeout(
                Duration::from_secs(rules::HTTP_SEND_SECONDS),
                send_http(&sink, &note),
            )
            .await
            .unwrap_or_else(|_| Outcome::Retry("no answer in time".to_string()))
        };
        let attempts = d.attempts + 1;
        match outcome {
            Outcome::Sent => {
                mark(ctx, d, "sent", Some(attempts), None, None).await?;
                out.sent += 1;
            }
            Outcome::Retry(why) => {
                if let Some(when) = rules::next_attempt(Timestamp::now(), attempts) {
                    mark(ctx, d, "pending", Some(attempts), Some(why), Some(when)).await?;
                    out.retrying += 1;
                } else {
                    mark(ctx, d, "failed", Some(attempts), Some(why), None).await?;
                    out.failed += 1;
                }
            }
            Outcome::Failed(why) => {
                mark(ctx, d, "failed", Some(attempts), Some(why), None).await?;
                out.failed += 1;
            }
        }
    }
    Ok(out)
}

/// Records a delivery's new status, optionally its attempt count, last error and next attempt time, stamping the delivery time only when it is `sent`.
async fn mark(
    ctx: &AppContext,
    d: sink_deliveries::Model,
    status: &str,
    attempts: Option<i32>,
    error: Option<String>,
    next: Option<crate::datetime::Timestamp>,
) -> Result<()> {
    // The columns the update named before SQ-1: `attempts` only when given, `delivered_at` only when sent.
    let mut q = sqlx::QueryBuilder::<sqlx::Postgres>::new("UPDATE sink_deliveries SET status = ");
    q.push_bind(status);
    if let Some(n) = attempts {
        q.push(", attempts = ").push_bind(n);
    }
    q.push(", last_error = ").push_bind(error);
    q.push(", next_attempt_at = ")
        .push_bind(next.map(crate::datetime::OffsetDateTime::from));
    if status == "sent" {
        q.push(", delivered_at = ")
            .push_bind(crate::datetime::OffsetDateTime::from(Timestamp::now()));
    }
    q.push(", updated_at = ")
        .push_bind(crate::datetime::OffsetDateTime::from(Timestamp::now()));
    // `fetch_one`: an update that finds no row is an error, as before SQ-1.
    q.push(" WHERE id = ").push_bind(d.id).push(" RETURNING id");
    q.build_query_scalar::<i64>()
        .fetch_one(crate::db::pool(ctx))
        .await?;
    Ok(())
}

/// Start the dispatcher ticker: every few seconds it sends what is due.
/// Env-gated off with `PROJECT_PORTFOLIO_MANAGEMENT_SINKS_TICK_SECS=0`.
pub fn spawn(ctx: &AppContext) {
    let secs = std::env::var("PROJECT_PORTFOLIO_MANAGEMENT_SINKS_TICK_SECS")
        .ok()
        .and_then(|v| v.trim().parse::<u64>().ok())
        .unwrap_or(5);
    if secs == 0 {
        return;
    }
    let ctx = ctx.clone();
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_secs(secs)).await;
            if let Err(e) = run_due(&ctx, 100).await {
                tracing::warn!(error = %e, "sink dispatch pass failed");
            }
            if let Err(e) = super::email_deliveries::run_due(&ctx, 100).await {
                tracing::warn!(error = %e, "email retry pass failed");
            }
        }
    });
}

// ───────────────────────────── endpoints ─────────────────────────────

/// `POST /api/me/notification-sinks` body.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct SinkBody {
    /// Sink kind (webhook, email and so on); decides the channel and how the destination is validated.
    kind: String,
    /// Where to deliver; treated as a secret and only ever returned masked.
    destination: String,
    #[serde(default)]
    /// Optional kind-specific settings; absent is stored as an empty object.
    settings: Option<serde_json::Value>,
}

/// Public view of a sink: id, kind, enabled flag, channel and a masked destination.
fn view(s: &notification_sinks::Model) -> serde_json::Value {
    serde_json::json!({
        "pid": s.pid, "kind": s.kind, "enabled": s.enabled,
        "channel": rules::channel_of(&s.kind),
        // The destination is a secret: only a masked form is ever returned.
        "destination": rules::mask_destination(&s.kind, &s.destination),
    })
}

/// Turns the token subject into the user id used to key sinks; a subject that is not a UUID cannot receive person-addressed notifications and is refused.
fn user_id(sub: &str) -> Result<String> {
    Uuid::parse_str(sub).map(|u| u.to_string()).map_err(|_| {
        unprocessable(
            "sub_not_addressable: this identity cannot receive person-addressed notifications",
        )
    })
}

/// `POST /api/me/notification-sinks` — register a destination.
#[debug_handler]
async fn add_sink(
    State(ctx): State<AppContext>,
    AuthUser(claims): AuthUser,
    Json(b): Json<SinkBody>,
) -> Result<Response> {
    let sub = user_id(&claims.sub)?;
    let settings = b.settings.clone().unwrap_or_else(|| serde_json::json!({}));
    let problems = rules::problems(&b.kind, &b.destination, &settings, allow_loopback());
    if !problems.is_empty() {
        return Err(unprocessable(&problems.join("; ")));
    }
    // One create at a time for a person, so two at once cannot both find room under the cap (AG-5).
    let mut tx = crate::db::begin(&ctx).await?;
    super::advisory_lock_on(&mut tx, "notification_sinks", &sub).await?;
    let held: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM notification_sinks WHERE sub = $1 AND deleted_at IS NULL",
    )
    .bind(sub.as_str())
    .fetch_one(tx.conn())
    .await?;
    if held >= i64::try_from(rules::MAX_PER_PERSON).unwrap_or(i64::MAX) {
        return Err(unprocessable(&format!(
            "at most {} sinks per person",
            rules::MAX_PER_PERSON
        )));
    }
    let row: notification_sinks::Model = sqlx::query_as(
        "INSERT INTO notification_sinks (pid, sub, kind, destination, settings, enabled, deleted_at)
         VALUES ($1, $2, $3, $4, $5, true, NULL)
         RETURNING *",
    )
    .bind(Uuid::new_v4())
    .bind(&sub)
    .bind(b.kind.as_str())
    .bind(b.destination.trim())
    .bind(settings)
    .fetch_one(tx.conn())
    .await?;
    crate::models::audit_logs::Model::record_on(
        tx.conn(),
        row.pid,
        "notification_sink_created",
        Some(&claims.sub),
        Some(serde_json::json!({ "kind": row.kind })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(view(&row))
}

/// `GET /api/me/notification-sinks` — the caller's own sinks, masked.
#[debug_handler]
async fn list_sinks(State(ctx): State<AppContext>, AuthUser(claims): AuthUser) -> Result<Response> {
    let sub = user_id(&claims.sub)?;
    let rows: Vec<notification_sinks::Model> = sqlx::query_as(
        "SELECT * FROM notification_sinks WHERE sub = $1 AND deleted_at IS NULL ORDER BY id",
    )
    .bind(sub)
    .fetch_all(crate::db::pool(&ctx))
    .await?;
    format::json(rows.iter().map(view).collect::<Vec<_>>())
}

/// Loads one of the caller's own live sinks; another user's sink is `NotFound`, not forbidden, so ids do not leak.
async fn own_sink(ctx: &AppContext, sub: &str, pid: &str) -> Result<notification_sinks::Model> {
    let pid = super::parse_pid(pid)?;
    sqlx::query_as(
        "SELECT * FROM notification_sinks
         WHERE pid = $1 AND sub = $2 AND deleted_at IS NULL
         LIMIT 1",
    )
    .bind(pid)
    .bind(sub)
    .fetch_optional(crate::db::pool(ctx))
    .await?
    .ok_or(Error::NotFound)
}

/// `POST /api/me/notification-sinks/{pid}/delete` (and `DELETE`) — remove one
/// of the caller's own sinks. Another person's is `404`, identically.
#[debug_handler]
async fn delete_sink(
    State(ctx): State<AppContext>,
    AuthUser(claims): AuthUser,
    Path(pid): Path<String>,
) -> Result<Response> {
    let sub = user_id(&claims.sub)?;
    let row = own_sink(&ctx, &sub, &pid).await?;
    let mut tx = crate::db::begin(&ctx).await?;
    // `fetch_one`: an update that finds no row is an error, as before SQ-1.
    sqlx::query_scalar::<_, i64>(
        "UPDATE notification_sinks SET deleted_at = $1 WHERE id = $2 RETURNING id",
    )
    .bind(crate::datetime::OffsetDateTime::from(Timestamp::now()))
    .bind(row.id)
    .fetch_one(tx.conn())
    .await?;
    crate::models::audit_logs::Model::record_on(
        tx.conn(),
        row.pid,
        "notification_sink_deleted",
        Some(&claims.sub),
        None,
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::empty_json()
}

/// `GET /api/me/notification-sinks/{pid}/deliveries` — the recent deliveries of
/// one of the caller's own sinks, with attempts and the last error.
#[debug_handler]
async fn sink_log(
    State(ctx): State<AppContext>,
    AuthUser(claims): AuthUser,
    Path(pid): Path<String>,
) -> Result<Response> {
    let sub = user_id(&claims.sub)?;
    let sink = own_sink(&ctx, &sub, &pid).await?;
    let rows: Vec<sink_deliveries::Model> = sqlx::query_as(
        "SELECT * FROM sink_deliveries WHERE sink_pid = $1 ORDER BY id DESC LIMIT 50",
    )
    .bind(sink.pid)
    .fetch_all(crate::db::pool(&ctx))
    .await?;
    format::json(
        rows.iter()
            .map(|d| {
                serde_json::json!({ "notification_pid": d.notification_pid, "status": d.status,
                    "attempts": d.attempts, "last_error": d.last_error,
                    "next_attempt_at": d.next_attempt_at, "delivered_at": d.delivered_at })
            })
            .collect::<Vec<_>>(),
    )
}

/// `POST /api/notification-sinks/dispatch` — send what is due now. Admin only
/// (the ticker does this on its own; this is for operators and tests).
#[debug_handler]
async fn dispatch(State(ctx): State<AppContext>, AuthUser(claims): AuthUser) -> Result<Response> {
    if !claims
        .attrs
        .get("access")
        .is_some_and(|v| v.iter().any(|a| a == "admin"))
    {
        return Err(Error::CustomError(
            StatusCode::FORBIDDEN,
            ErrorDetail::new("forbidden", "dispatching needs the admin attribute"),
        ));
    }
    format::json(run_due(&ctx, 500).await?)
}

/// The sink routes.
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/me/notification-sinks", post(add_sink))
        .add("/me/notification-sinks", get(list_sinks))
        .add("/me/notification-sinks/{pid}", delete(delete_sink))
        .add("/me/notification-sinks/{pid}/delete", post(delete_sink))
        .add("/me/notification-sinks/{pid}/deliveries", get(sink_log))
        .add("/notification-sinks/dispatch", post(dispatch))
}
