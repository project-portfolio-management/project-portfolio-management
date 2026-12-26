//! Outbound webhook delivery — the family's `WebhookSink` contract
//! (`agents/share/event-bus.md` §12, repo `tasks.md` EV-3, this crate's
//! own `spec/13-tasks.md` T-28m). Portfolio is the first adopter; other
//! registries copy this shape when a consumer asks for it.
//!
//! ## What this is, and is not
//!
//! This is a **best-effort notification** fan-out, not a second durable
//! bus. The relay's primary sink ([`crate::relay::LoggingSink`] /
//! `crate::relay::FluvioSink`) is the at-least-once path the family
//! already depends on: a send failure there leaves the outbox row
//! unpublished so the relay ([`crate::relay::run`]) retries it. Webhook
//! delivery must never gate that — an operator's slow or unreachable
//! receiver would otherwise stall the entire outbox forever. So
//! `WebhookSink::send` never returns an error: each matching target
//! gets its own bounded retry-with-backoff on a spawned task, and a
//! target still failing once that is exhausted is recorded in the
//! [`crate::models::webhook_deliveries`] delivery log and moved past,
//! never re-blocking the row it fanned out from. Compose it with the
//! primary sink via [`crate::relay::CompositeSink`].
//!
//! ## Configuration
//!
//! `PROJECT_PORTFOLIO_MANAGEMENT_WEBHOOKS` (inline JSON) or
//! `PROJECT_PORTFOLIO_MANAGEMENT_WEBHOOKS_FILE` (a path to a JSON file;
//! takes precedence when both are set — same precedence rule as the MAC
//! key sourcing, `compliance/mac.rs`) — a JSON array of targets:
//!
//! ```json
//! [
//!   { "url": "https://ops.example.com/hook" },
//!   { "url": "https://audit.example.com/hook", "kinds": ["created", "merged"] }
//! ]
//! ```
//!
//! `kinds` omitted or `null` means every kind. This mirrors the ABAC
//! policy loader's env/file convention
//! (`agents/share/authorization-attributes.md` §5): unset ⇒ no targets
//! (the feature is off); malformed JSON ⇒ logged and treated as no
//! targets, never a boot failure — an optional feature's config typo
//! must not take the service down.
//!
//! Every target is additionally required to be `https://`, or `http://`
//! to a **loopback** host (`127.0.0.1` / `::1` / `localhost`) for local
//! dev/test — the same SEC-V1/SEC-B11 posture the PASETO key fetch and
//! the link-graph presence probe already use. A target that fails this
//! check is dropped at load time with a warning, not silently sent to
//! in plaintext.
//!
//! ## Signing
//!
//! Every delivery carries two headers:
//!
//! - `X-Mxi-Event-Id: <uuid>` — the envelope's dedup key, so a receiver
//!   can deduplicate without parsing the body (`agents/share/event-bus.md`
//!   §6: consumers must be idempotent, keyed on `event_id`).
//! - `X-Mxi-Signature: <tag>` — [`crate::compliance::mac::tag`] under
//!   [`crate::compliance::mac::Domain::Webhook`], i.e. the shared
//!   `integrity-mac` crate's `"<scheme>.<key id>:<hex>"` format,
//!   HMAC-SHA256 over the **exact request body bytes** (below), keyed by
//!   this service's `webhook`-domain subkey.
//!
//! **The pre-image is the exact bytes of the HTTP request body** — the
//! compact `serde_json::to_vec` serialization of the outbox envelope,
//! signed *before* being sent and never re-serialized afterwards, so
//! signer and sender always agree on what was signed.
//!
//! A receiver never holds this service's **root** MAC key — only the
//! `webhook`-domain subkey, which an operator derives offline (HKDF-SHA256
//! over the root key, `info` string `mxi/<service>/webhook/d1` — the
//! shared `integrity_mac` crate's scheme tag `d1`, see
//! `integrity_mac::KeyConfig::info` and the shared crate's module docs,
//! "Domain separation") and hands to the receiver as *their* configured
//! verification secret. The receiver computes HMAC-SHA256(subkey, raw
//! body bytes) and compares the hex after `d1.<key id>:`; a mismatch or
//! an unrecognized key id is a forged or corrupted delivery. Publishing
//! this pre-image format here is what makes the signature checkable at
//! all outside this codebase (repo `tasks.md` EV-3's own condition).
//!
//! No MAC key configured (`compliance::mac::is_enabled()` false) ⇒
//! [`crate::relay::spawn`] refuses to start webhook delivery at all
//! (logged `error`) when targets are configured, rather than silently
//! sending unsigned deliveries — an unsigned webhook is not a smaller
//! version of this feature, it is a different, unauthenticated one. This
//! is the "refuses to start" half of this crate's own T-28m acceptance
//! criterion.
//!
//! ## Replay protection and redelivery (BR-5)
//!
//! Each attempt also carries `X-Mxi-Timestamp: <unix seconds>` and `X-Mxi-Signature-V2: <tag>`, the same MAC over
//! `"<timestamp>." + <exact body bytes>`. A receiver should recompute that tag and **reject a delivery whose timestamp
//! is more than `REPLAY_WINDOW_SECS` from its own clock**, so a captured request cannot be played back later. The
//! timestamp is taken afresh on every attempt, so a retry after backoff is not stale. `X-Mxi-Signature` (over the body
//! alone) is still sent for one release so existing receivers keep working; new receivers should verify V2.
//! `X-Mxi-Delivery-Id` names one delivery (all its attempts); the event id stays the same on a redelivery. An
//! administrator can redeliver a logged delivery (`POST /api/webhook-deliveries/{id}/redeliver`): one attempt, to the
//! same configured target, from the event kept in the outbox.
//!
//! ## Format (NC-11)
//!
//! A target may add `"format": "cloudevents_structured"` or `"cloudevents_binary"` to receive a `CloudEvents` 1.0
//! event instead of the bare envelope (`render`). The signature is unchanged: HMAC over the exact request body
//! bytes, whatever the format. The default is `native`.
//!
//! ## Retry policy
//!
//! A `5xx` response, or a transport-level failure (no response at all —
//! connection refused, timeout, TLS failure), is **retried**: the
//! receiver or its infrastructure is presumed to be having a transient
//! problem. A `4xx` response is **not retried**: it is the receiver
//! rejecting this exact request, and resending it unchanged would just
//! repeat the rejection. `MAX_ATTEMPTS` attempts, exponential backoff
//! starting at `INITIAL_BACKOFF` and doubling.
//!
//! ## The backlog, and stopping (AG-6)
//!
//! At most `MAX_BACKLOG` deliveries are waiting or being sent at once ([`Backlog`](crate::webhooks::Backlog)). One more is refused: it is not
//! sent, `webhook_deliveries_refused_total` counts it, and the delivery log keeps it as `failed` with `0` attempts, so
//! an administrator can redeliver it. On shutdown the service waits `DRAIN_WAIT` for what is in hand
//! ([`drain`](crate::webhooks::Backlog::drain)), then gives the rest up, logs how many, and tries for `RECORD_WAIT` to record each as `failed`. One
//! given up during an attempt may have reached the receiver, which is what the event id is for. A row that cannot be
//! written in time (a database that is down or busy) is lost, and that is logged.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use axa::AppContext;
use serde::Deserialize;
use tokio::sync::{Semaphore, watch};

use crate::compliance::mac::{self, Domain};
use crate::models::webhook_deliveries::{DeliveryOutcome, Model as DeliveryLog};
use crate::relay::{EventSink, SinkError};

/// The env var holding the inline JSON target list.
pub const WEBHOOKS_ENV: &str = "PROJECT_PORTFOLIO_MANAGEMENT_WEBHOOKS";
/// The env var naming a file holding the JSON target list. Takes
/// precedence over [`WEBHOOKS_ENV`] when both are set.
pub const WEBHOOKS_FILE_ENV: &str = "PROJECT_PORTFOLIO_MANAGEMENT_WEBHOOKS_FILE";

/// The header carrying the envelope dedup id.
pub const EVENT_ID_HEADER: &str = "X-Mxi-Event-Id";
/// The header carrying the HMAC signature (`"<scheme>.<key id>:<hex>"`).
pub const SIGNATURE_HEADER: &str = "X-Mxi-Signature";

/// The header carrying the Unix time (seconds) the attempt was signed.
pub const TIMESTAMP_HEADER: &str = "X-Mxi-Timestamp";
/// The header carrying the signature over `"<timestamp>." + body`.
pub const SIGNATURE_V2_HEADER: &str = "X-Mxi-Signature-V2";
/// The header naming one delivery (all its attempts).
pub const DELIVERY_ID_HEADER: &str = "X-Mxi-Delivery-Id";
/// How far a delivery's timestamp may be from the receiver's clock before the receiver should refuse it.
pub const REPLAY_WINDOW_SECS: i64 = 300;

/// The bytes the V2 signature covers: the timestamp in decimal, a full stop, and the exact request body.
#[must_use]
pub fn signing_input_v2(timestamp: i64, body: &[u8]) -> Vec<u8> {
    let mut input = Vec::with_capacity(body.len() + 21);
    input.extend_from_slice(timestamp.to_string().as_bytes());
    input.push(b'.');
    input.extend_from_slice(body);
    input
}

/// The receiver's replay rule, stated once so it can be tested: a timestamp is acceptable when it is within
/// `REPLAY_WINDOW_SECS` of `now`, in either direction (clocks differ).
#[must_use]
pub fn timestamp_is_fresh(timestamp: i64, now: i64) -> bool {
    (now - timestamp).abs() <= REPLAY_WINDOW_SECS
}

/// Maximum HTTP attempts per target per event (the initial attempt plus
/// retries).
pub const MAX_ATTEMPTS: u32 = 4;
/// The first retry's backoff; each subsequent retry doubles it.
pub const INITIAL_BACKOFF: Duration = Duration::from_millis(500);
/// Deliveries that may be waiting or being sent at once; one more is refused.
pub const MAX_BACKLOG: u32 = 1024;
/// Deliveries that may be sending, or waiting between retries, at once.
pub const MAX_SENDING: usize = 64;
/// How long shutdown waits for the deliveries in hand.
pub const DRAIN_WAIT: Duration = Duration::from_secs(10);
/// How long shutdown then waits for the ones given up to be recorded.
const RECORD_WAIT: Duration = Duration::from_secs(2);
/// How long the relay waits for a refused delivery to be recorded: it must not stall on a busy database.
const REFUSAL_WAIT: Duration = Duration::from_secs(1);
/// The delivery log's reason for a delivery refused because the backlog was full.
pub const REFUSED: &str = "not sent: too many deliveries were waiting";
/// The delivery log's reason for a delivery given up at shutdown.
pub const STOPPED: &str = "given up: the service stopped before the delivery was confirmed";

/// One configured webhook delivery target.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct WebhookTarget {
    /// The URL delivered to.
    pub url: String,
    /// Event kinds this target receives (`created` / `updated` /
    /// `deleted` / `merged`). `None` (the field omitted, or explicit
    /// `null`) means every kind.
    #[serde(default)]
    pub kinds: Option<Vec<String>>,
    /// The shape of the request (NC-11). `native` (the default) sends the outbox envelope as it is.
    #[serde(default)]
    pub format: WebhookFormat,
}

/// How a delivery is shaped. The signature is the same in every format: HMAC over the exact request body bytes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WebhookFormat {
    /// The outbox envelope as JSON, `content-type: application/json`.
    #[default]
    Native,
    /// A `CloudEvents` 1.0 JSON event (`application/cloudevents+json`) whose `data` is the envelope.
    CloudeventsStructured,
    /// A `CloudEvents` 1.0 binary-mode event: `ce-*` headers, the envelope as the body.
    CloudeventsBinary,
}

/// A request ready to send: its `content-type`, any extra headers, and the exact body bytes that are signed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rendered {
    /// The `content-type` header.
    pub content_type: &'static str,
    /// Extra headers (the `CloudEvents` `ce-*` attributes in binary mode).
    pub headers: Vec<(String, String)>,
    /// The body bytes, signed as they are.
    pub body: Vec<u8>,
}

/// The `CloudEvents` `type` of an event: `org.project-portfolio-management.<entity>.<kind>`.
fn ce_type(entity: &str, kind: &str) -> String {
    format!("org.project-portfolio-management.{entity}.{kind}")
}

/// Shape `payload` (the outbox envelope) for `format`. `None` when it cannot be serialized.
///
/// `CloudEvents` attributes: `specversion` `1.0`; `id` the envelope's `event_id`; `source`
/// `urn:project-portfolio-management:<entity>`; `type` as `ce_type`; `subject` the record's pid; `time` only
/// when the envelope carries `occurred_at` (it does not today, and a time is never invented); `datacontenttype`
/// `application/json`. Pure, so it is unit-tested without a network.
#[must_use]
pub fn render(
    format: WebhookFormat,
    entity: &str,
    payload: &serde_json::Value,
) -> Option<Rendered> {
    let text = |key: &str| payload.get(key).and_then(|v| v.as_str());
    let id = text("event_id").unwrap_or_default();
    let kind = text("kind").unwrap_or_default();
    let source = format!("urn:project-portfolio-management:{entity}");
    match format {
        WebhookFormat::Native => Some(Rendered {
            content_type: "application/json",
            headers: Vec::new(),
            body: serde_json::to_vec(payload).ok()?,
        }),
        WebhookFormat::CloudeventsStructured => {
            let mut event = serde_json::json!({
                "specversion": "1.0",
                "id": id,
                "source": source,
                "type": ce_type(entity, kind),
                "datacontenttype": "application/json",
                "data": payload,
            });
            if let Some(pid) = text("pid") {
                event["subject"] = pid.into();
            }
            if let Some(time) = text("occurred_at") {
                event["time"] = time.into();
            }
            Some(Rendered {
                content_type: "application/cloudevents+json",
                headers: Vec::new(),
                body: serde_json::to_vec(&event).ok()?,
            })
        }
        WebhookFormat::CloudeventsBinary => {
            let mut headers = vec![
                ("ce-specversion".to_string(), "1.0".to_string()),
                ("ce-id".to_string(), id.to_string()),
                ("ce-source".to_string(), source),
                ("ce-type".to_string(), ce_type(entity, kind)),
            ];
            if let Some(pid) = text("pid") {
                headers.push(("ce-subject".to_string(), pid.to_string()));
            }
            if let Some(time) = text("occurred_at") {
                headers.push(("ce-time".to_string(), time.to_string()));
            }
            Some(Rendered {
                content_type: "application/json",
                headers,
                body: serde_json::to_vec(payload).ok()?,
            })
        }
    }
}

impl WebhookTarget {
    /// Whether this target should receive an event of `kind`.
    #[must_use]
    pub fn matches_kind(&self, kind: &str) -> bool {
        self.kinds
            .as_ref()
            .is_none_or(|kinds| kinds.iter().any(|k| k == kind))
    }
}

/// Whether a URL may be delivered to (SEC-V1/SEC-B11 posture): `https`
/// to any host, or `http` only to a **loopback** host — the same rule
/// `authentication-verifier`'s key-set fetch and the link-graph presence
/// probe apply. Pure, so it is unit-tested without network access.
#[must_use]
pub fn url_is_permitted(url: &str) -> bool {
    let Ok(parsed) = reqwest::Url::parse(url.trim()) else {
        return false;
    };
    match parsed.scheme() {
        "https" => true,
        "http" => matches!(
            parsed.host_str(),
            Some("127.0.0.1" | "::1" | "[::1]" | "localhost")
        ),
        _ => false,
    }
}

/// The environment variable that turns on strict outbound targets (RG-1).
pub const OUTBOUND_STRICT_ENV: &str = "PROJECT_PORTFOLIO_MANAGEMENT_OUTBOUND_STRICT";

/// Whether strict outbound mode is on (`on`, `true`, `yes` or `1`, checked by [`crate::settings::validate`]).
#[must_use]
pub fn outbound_strict() -> bool {
    std::env::var(OUTBOUND_STRICT_ENV).is_ok_and(|v| crate::settings::flag_is_on(&v))
}

/// Whether an **operator-configured** target may be called. Always the
/// [`url_is_permitted`] rule; in `strict` mode also the stricter rule user-supplied
/// destinations already get ([`crate::sinks::destination_url_ok`]: `https` only, a
/// public address, no credentials, no `.internal` names). Pure, so it is unit-tested
/// without touching the environment.
#[must_use]
pub fn target_allowed(url: &str, strict: bool) -> bool {
    url_is_permitted(url) && (!strict || crate::sinks::destination_url_ok(url, false))
}

/// Parse a raw `PROJECT_PORTFOLIO_MANAGEMENT_WEBHOOKS[_FILE]` JSON value
/// into usable targets: malformed JSON becomes an empty list (logged,
/// never a panic or a propagated error — an optional feature's config
/// typo must not block boot, same posture as the ABAC policy loader),
/// and a target failing [`url_is_permitted`] is dropped (logged) rather
/// than sent to in plaintext.
///
/// Pure and env-free, so it is fully unit-testable — [`targets`] is the
/// thin, untested-by-hand edge that supplies `raw` from the process
/// environment.
#[must_use]
pub fn parse_targets(raw: &str) -> Vec<WebhookTarget> {
    if raw.trim().is_empty() {
        return Vec::new();
    }
    let parsed: Vec<WebhookTarget> = match serde_json::from_str(raw) {
        Ok(targets) => targets,
        Err(err) => {
            tracing::warn!(
                error = %err,
                "failed to parse webhook targets; no webhook targets configured"
            );
            return Vec::new();
        }
    };
    let strict = outbound_strict();
    parsed
        .into_iter()
        .filter(|t| {
            let ok = target_allowed(&t.url, strict);
            if !ok {
                tracing::warn!(
                    url = %t.url,
                    strict,
                    "webhook target is not https:// (or http:// on loopback), or is not a public address in strict mode; dropped"
                );
            }
            ok
        })
        .collect()
}

/// Load the configured webhook targets from the environment:
/// [`WEBHOOKS_FILE_ENV`] (a path) takes precedence over [`WEBHOOKS_ENV`]
/// (inline JSON) when both are set; a file that fails to read is logged
/// and treated as "no targets configured", same as malformed JSON (see
/// [`parse_targets`]).
#[must_use]
pub fn targets() -> Vec<WebhookTarget> {
    let raw = std::env::var(WEBHOOKS_FILE_ENV).ok().map_or_else(
        || std::env::var(WEBHOOKS_ENV).ok(),
        |path| match std::fs::read_to_string(&path) {
            Ok(contents) => Some(contents),
            Err(err) => {
                tracing::warn!(
                    path,
                    error = %err,
                    "failed to read {WEBHOOKS_FILE_ENV}; no webhook targets configured"
                );
                None
            }
        },
    );
    raw.map_or_default(|raw| parse_targets(&raw))
}

/// Whether a failed attempt should be retried: a `5xx` is presumed
/// transient (the receiver or its infrastructure), a `4xx` is the
/// receiver's rejection of this exact request and would just repeat.
#[must_use]
pub fn should_retry_status(status: u16) -> bool {
    (500..600).contains(&status)
}

/// One delivery attempt's result, for the retry loop to act on.
enum AttemptResult {
    /// The receiver answered with a success status; no further attempt is made.
    Delivered,
    /// Retry-worthy failure: `status` is `None` on a pure transport
    /// error (no response received at all).
    Retryable {
        /// The HTTP status the receiver returned (a `5xx`), or `None` when nothing came back.
        status: Option<u16>,
        /// A short reason kept in the delivery log: `HTTP <status>`, a fixed message, or the HTTP client's own error text for a
        /// transport failure (which can name the target).
        error: String,
    },
    /// A `4xx` — stop retrying immediately.
    Rejected {
        /// The `4xx` status the receiver returned, or `0` when no request was made because strict outbound mode refused the target.
        status: u16,
        /// A short reason kept in the delivery log: `HTTP <status>`, or the fixed message for a refused target.
        error: String,
    },
}

/// The shared, **non-redirecting** HTTP client for webhook delivery
/// (SEC-B11 posture): disabling redirects means the only host ever
/// contacted is the operator-configured target — a receiver returning a
/// `3xx` cannot bounce the request to a different, attacker-chosen host.
/// Built once and reused.
///
/// # Errors
///
/// The client could not be built (not expected; the TLS provider is installed first). The message says why.
pub(crate) fn client() -> Result<&'static reqwest::Client, &'static str> {
    static CLIENT: std::sync::OnceLock<Result<reqwest::Client, String>> =
        std::sync::OnceLock::new();
    crate::tls::install_provider(); // reqwest is built with `rustls-no-provider` (idempotent).
    CLIENT
        .get_or_init(|| {
            reqwest::Client::builder()
                .timeout(Duration::from_secs(10))
                .redirect(reqwest::redirect::Policy::none())
                .build()
                .map_err(|e| format!("the webhook-delivery client could not be built: {e}"))
        })
        .as_ref()
        .map_err(String::as_str)
}

/// Resolve and validate a strict-outbound target hostname, returning the validated
/// `(host, addrs)` so the HTTP client can pin them (closing DNS rebinding).
async fn resolve_strict(url: &str) -> Result<Option<(String, Vec<std::net::SocketAddr>)>, bool> {
    if !outbound_strict() {
        return Ok(None);
    }
    let Ok(parsed) = reqwest::Url::parse(url.trim()) else {
        return Err(true);
    };
    let Some(host) = parsed.host_str() else {
        return Err(true);
    };
    if host
        .trim_matches(['[', ']'])
        .parse::<std::net::IpAddr>()
        .is_ok()
    {
        return Ok(None);
    }
    let port = parsed.port_or_known_default().unwrap_or(443);
    match tokio::net::lookup_host((host.to_string(), port)).await {
        Ok(addrs) => {
            let resolved: Vec<std::net::SocketAddr> = addrs.collect();
            let ips: Vec<std::net::IpAddr> =
                resolved.iter().map(std::net::SocketAddr::ip).collect();
            if crate::sinks::resolved_ok(&ips, false) {
                Ok(Some((host.to_string(), resolved)))
            } else {
                Err(true)
            }
        }
        Err(_) => Err(false),
    }
}

/// In strict outbound mode, resolve the target's name now and refuse it if **any** address it
/// resolves to is not public (a name that points inside the network). `Ok(())` when strict mode is off,
/// the host is an address literal (already judged by [`target_allowed`]), or every address is public;
/// `Err(true)` when it must not be called, `Err(false)` when the name could not be resolved (retry).
///
/// # Errors
///
/// See above.
pub async fn check_resolution(url: &str) -> Result<(), bool> {
    resolve_strict(url).await.map(|_| ())
}

/// One HTTP attempt: send `body` (already the signed bytes) to `url`
/// with the given headers.
async fn attempt_once(
    url: &str,
    event_id: &str,
    delivery_id: &str,
    signature: &str,
    request: &Rendered,
) -> AttemptResult {
    let pinned_client = match resolve_strict(url).await {
        Ok(Some((host, resolved))) => {
            crate::tls::install_provider();
            match reqwest::Client::builder()
                .timeout(Duration::from_secs(10))
                .redirect(reqwest::redirect::Policy::none())
                .resolve_to_addrs(&host, &resolved)
                .build()
            {
                Ok(c) => Some(c),
                Err(error) => {
                    return AttemptResult::Retryable {
                        status: None,
                        error: error.to_string(),
                    };
                }
            }
        }
        Ok(None) => None,
        Err(true) => {
            return AttemptResult::Rejected {
                status: 0,
                error: "the target resolves to a non-public address (strict outbound mode)"
                    .to_string(),
            };
        }
        Err(false) => {
            return AttemptResult::Retryable {
                status: None,
                error: "the target's name could not be resolved".to_string(),
            };
        }
    };
    let client = match pinned_client.as_ref() {
        Some(c) => c,
        None => match client() {
            Ok(client) => client,
            Err(error) => {
                return AttemptResult::Retryable {
                    status: None,
                    error: error.to_string(),
                };
            }
        },
    };
    let mut builder = client
        .post(url)
        .header("content-type", request.content_type)
        .header(EVENT_ID_HEADER, event_id)
        .header(DELIVERY_ID_HEADER, delivery_id)
        .header(SIGNATURE_HEADER, signature);
    // Signed afresh for this attempt, so a retry after backoff is not stale to a receiver that checks the age.
    let timestamp = crate::datetime::Timestamp::now().timestamp();
    if let Some(v2) = mac::tag(Domain::Webhook, &signing_input_v2(timestamp, &request.body)) {
        builder = builder
            .header(TIMESTAMP_HEADER, timestamp.to_string())
            .header(SIGNATURE_V2_HEADER, v2);
    }
    for (name, value) in &request.headers {
        builder = builder.header(name.as_str(), value.as_str());
    }
    let result = builder.body(request.body.clone()).send().await;
    match result {
        Ok(resp) => {
            let status = resp.status();
            if status.is_success() {
                AttemptResult::Delivered
            } else if should_retry_status(status.as_u16()) {
                AttemptResult::Retryable {
                    status: Some(status.as_u16()),
                    error: format!("HTTP {status}"),
                }
            } else {
                AttemptResult::Rejected {
                    status: status.as_u16(),
                    error: format!("HTTP {status}"),
                }
            }
        }
        Err(err) => AttemptResult::Retryable {
            status: None,
            error: transport_error(err),
        },
    }
}

/// A transport failure as it is stored and shown: reqwest's text **without the request URL**. A destination URL can
/// carry its secret (a chat webhook's token is in its path), and the stored error is read back by the delivery logs,
/// which would otherwise undo the destination's masking.
pub(crate) fn transport_error(err: reqwest::Error) -> String {
    err.without_url().to_string()
}

/// Deliver one event to one target, retrying `5xx`/transport failures
/// with exponential backoff up to `MAX_ATTEMPTS`, and record the final
/// outcome in the delivery log. Never panics and never propagates an
/// error — this is the fire-and-forget body a spawned task runs.
#[expect(clippy::too_many_arguments)] // one delivery: where, what, which event, which delivery, how often
pub(crate) async fn deliver_with_retry(
    ctx: &AppContext,
    target: &WebhookTarget,
    entity: &str,
    kind: &str,
    event_id: uuid::Uuid,
    delivery_id: uuid::Uuid,
    signature: &str,
    request: &Rendered,
    max_attempts: u32,
    mut stop: watch::Receiver<bool>,
) -> Option<i32> {
    let mut backoff = INITIAL_BACKOFF;
    let mut attempts = 0u32;
    let mut last_status = None;
    let (delivered, status_code, error) = loop {
        if *stop.borrow() {
            break (false, last_status, Some(STOPPED.to_string()));
        }
        attempts += 1;
        let (event, delivery) = (event_id.to_string(), delivery_id.to_string());
        let result = tokio::select! {
            result = attempt_once(&target.url, &event, &delivery, signature, request) => result,
            () = stopped(&mut stop) => break (false, last_status, Some(STOPPED.to_string())),
        };
        match result {
            AttemptResult::Delivered => break (true, None, None),
            AttemptResult::Rejected { status, error } => break (false, Some(status), Some(error)),
            AttemptResult::Retryable { status, error } => {
                if attempts >= max_attempts {
                    break (false, status, Some(error));
                }
                tracing::warn!(
                    url = %target.url,
                    attempt = attempts,
                    error = %error,
                    "webhook delivery attempt failed; retrying"
                );
                tokio::select! {
                    () = tokio::time::sleep(backoff) => {}
                    () = stopped(&mut stop) => break (false, status, Some(STOPPED.to_string())),
                }
                last_status = status.or(last_status);
                backoff *= 2;
            }
        }
    };
    if !delivered {
        tracing::warn!(
            url = %target.url,
            attempts,
            error = ?error,
            "webhook delivery given up; recorded as failed"
        );
    }
    record(
        ctx,
        &DeliveryOutcome {
            event_id,
            entity: entity.to_string(),
            kind: kind.to_string(),
            url: target.url.clone(),
            attempts,
            delivered,
            status_code,
            error,
        },
    )
    .await
}

/// Write one delivery-log row, and answer its id. A failed write is logged and never stops a delivery.
async fn record(ctx: &AppContext, outcome: &DeliveryOutcome) -> Option<i32> {
    match DeliveryLog::record(ctx, outcome).await {
        Ok(id) => Some(id),
        Err(err) => {
            tracing::warn!(error = %err, "failed to write webhook delivery-log row");
            None
        }
    }
}

/// The outbound webhook [`EventSink`]. Holds the configured targets and
/// the context, for the delivery log.
///
/// Constructing this with targets configured but no MAC key enabled is
/// a caller error — [`crate::relay::spawn`] checks
/// [`mac::is_enabled`] first and refuses to build this sink at all in
/// that case (see the module docs' "Signing" section).
pub struct WebhookSink {
    /// The configured delivery targets; each event is offered to every one whose kinds match.
    targets: Vec<WebhookTarget>,
    /// The context, used only to write one delivery-log row per delivery, so a failed write is logged and never blocks
    /// delivery.
    ctx: AppContext,
    /// Where its deliveries wait and are counted.
    backlog: Arc<Backlog>,
}

impl WebhookSink {
    /// Build a sink over the given targets, with the process's own backlog.
    #[must_use]
    pub fn new(targets: Vec<WebhookTarget>, ctx: AppContext) -> Self {
        Self::with_backlog(targets, ctx, backlog().clone())
    }

    /// Build a sink over the given targets and `backlog`.
    #[must_use]
    pub fn with_backlog(
        targets: Vec<WebhookTarget>,
        ctx: AppContext,
        backlog: Arc<Backlog>,
    ) -> Self {
        Self {
            targets,
            ctx,
            backlog,
        }
    }
}

#[async_trait::async_trait]
impl EventSink for WebhookSink {
    /// Fan out `payload` to every matching target on its own spawned
    /// task and return immediately — see the module docs for why this
    /// never blocks on a receiver or fails the caller. A delivery the
    /// backlog refuses is recorded before this returns. Always returns `Ok`.
    async fn send(
        &self,
        entity: &str,
        _key: &str,
        payload: &serde_json::Value,
    ) -> Result<(), SinkError> {
        let kind = payload.get("kind").and_then(|k| k.as_str()).unwrap_or("");
        let event_id = payload
            .get("event_id")
            .and_then(|v| v.as_str())
            .and_then(|s| uuid::Uuid::parse_str(s).ok())
            .unwrap_or_else(uuid::Uuid::nil);
        for target in &self.targets {
            if !target.matches_kind(kind) {
                continue;
            }
            let Some(request) = render(target.format, entity, payload) else {
                tracing::warn!("failed to serialize webhook payload; skipping");
                continue;
            };
            let Some(signature) = mac::tag(Domain::Webhook, &request.body) else {
                // Constructed without a key configured — refuse to send
                // unsigned deliveries rather than silently downgrade.
                tracing::error!(
                    "webhook targets are configured but no integrity-MAC key is active; \
                     skipping delivery rather than sending an unsigned request"
                );
                return Ok(());
            };
            let delivery = Delivery {
                target: target.clone(),
                entity: entity.to_string(),
                kind: kind.to_string(),
                event_id,
                signature,
                request,
            };
            self.backlog.take(&self.ctx, delivery).await;
        }
        Ok(())
    }
}

/// One signed delivery, ready to send to one target.
struct Delivery {
    /// Where it goes.
    target: WebhookTarget,
    /// The event's topic, for the delivery log.
    entity: String,
    /// The event's kind, for the delivery log.
    kind: String,
    /// The event's id.
    event_id: uuid::Uuid,
    /// The signature over the body alone.
    signature: String,
    /// What is sent.
    request: Rendered,
}

impl Delivery {
    /// Record that it was never attempted, and why.
    async fn not_sent(self, ctx: &AppContext, reason: &str) {
        let outcome = DeliveryOutcome {
            event_id: self.event_id,
            entity: self.entity,
            kind: self.kind,
            url: self.target.url,
            attempts: 0,
            delivered: false,
            status_code: None,
            error: Some(reason.to_string()),
        };
        record(ctx, &outcome).await;
    }
}

/// The deliveries in hand: bounded, so that a slow receiver under a bulk change cannot use up memory or sockets, and
/// waited for at shutdown.
pub struct Backlog {
    /// How many places there are.
    capacity: u32,
    /// One permit for each delivery waiting or being sent, held until its outcome is recorded.
    places: Arc<Semaphore>,
    /// One permit for each delivery being sent, retries and the waits between them included.
    sending: Arc<Semaphore>,
    /// Turned `true` when the deliveries still in hand are to be given up.
    stop: watch::Sender<bool>,
    /// `true` from the moment a drain starts: nothing more is taken.
    closing: AtomicBool,
}

impl Backlog {
    /// A backlog of `capacity` deliveries, `sending` of them at a time.
    #[must_use]
    pub fn new(capacity: u32, sending: usize) -> Self {
        Self {
            capacity,
            places: Arc::new(Semaphore::new(
                usize::try_from(capacity).unwrap_or(usize::MAX),
            )),
            sending: Arc::new(Semaphore::new(sending)),
            stop: watch::Sender::new(false),
            closing: AtomicBool::new(false),
        }
    }

    /// Send `delivery` on a task of its own, or, with no place left, count and record it as refused.
    async fn take(&self, ctx: &AppContext, delivery: Delivery) {
        if self.closing.load(Ordering::Relaxed) {
            refuse(ctx, delivery, STOPPED).await;
            return;
        }
        let Ok(place) = self.places.clone().try_acquire_owned() else {
            crate::metrics::Metrics::with(|m| m.webhook_deliveries_refused_total.inc());
            refuse(ctx, delivery, REFUSED).await;
            return;
        };
        let (ctx, sending, mut stop) = (ctx.clone(), self.sending.clone(), self.stop.subscribe());
        tokio::spawn(async move {
            let _place = place;
            let turn = tokio::select! {
                biased;
                () = stopped(&mut stop) => None,
                turn = sending.acquire_owned() => turn.ok(),
            };
            if turn.is_none() {
                delivery.not_sent(&ctx, STOPPED).await;
                return;
            }
            deliver_with_retry(
                &ctx,
                &delivery.target,
                &delivery.entity,
                &delivery.kind,
                delivery.event_id,
                uuid::Uuid::new_v4(),
                &delivery.signature,
                &delivery.request,
                MAX_ATTEMPTS,
                stop,
            )
            .await;
        });
    }

    /// Wait up to `wait` for the deliveries in hand, then give up the rest. Answers how many were given up.
    /// Nothing is taken from here on.
    pub async fn drain(&self, wait: Duration) -> usize {
        self.closing.store(true, Ordering::Relaxed);
        let finished = tokio::time::timeout(wait, self.places.acquire_many(self.capacity))
            .await
            .is_ok();
        if finished {
            return 0;
        }
        let capacity = usize::try_from(self.capacity).unwrap_or(usize::MAX);
        // Never more free places than places, so the difference exists.
        let left = capacity.abs_diff(self.places.available_permits());
        self.stop.send_replace(true);
        let recorded = tokio::time::timeout(RECORD_WAIT, self.places.acquire_many(self.capacity))
            .await
            .is_ok();
        if left > 0 {
            tracing::warn!(
                abandoned = left,
                finished_recording = recorded,
                "webhook deliveries given up at shutdown"
            );
        }
        left
    }
}

/// Log that `delivery` is not taken, and why, and record it if the database answers soon. The relay waits for this.
async fn refuse(ctx: &AppContext, delivery: Delivery, reason: &str) {
    let event_id = delivery.event_id;
    tracing::warn!(%event_id, reason, "webhook delivery refused");
    if tokio::time::timeout(REFUSAL_WAIT, delivery.not_sent(ctx, reason))
        .await
        .is_err()
    {
        tracing::warn!(%event_id, "the refused webhook delivery could not be recorded in time");
    }
}

/// The process's own backlog.
fn backlog() -> &'static Arc<Backlog> {
    static BACKLOG: std::sync::OnceLock<Arc<Backlog>> = std::sync::OnceLock::new();
    BACKLOG.get_or_init(|| Arc::new(Backlog::new(MAX_BACKLOG, MAX_SENDING)))
}

/// Told when the process gives up its deliveries. A redelivery passes this too, though a request is over by then: the
/// server has ended, or cut it off, before the drain starts.
pub(crate) fn stopping() -> watch::Receiver<bool> {
    backlog().stop.subscribe()
}

/// Wait up to [`DRAIN_WAIT`] for the process's deliveries, then give up the rest. Called at shutdown, after the relay
/// has stopped or run out of time.
pub async fn drain() {
    backlog().drain(DRAIN_WAIT).await;
}

/// Ready once `stop` is `true`; never, if its sender is gone.
async fn stopped(stop: &mut watch::Receiver<bool>) {
    if stop.wait_for(|stop| *stop).await.is_err() {
        std::future::pending::<()>().await;
    }
}

#[cfg(test)]
mod tests {
    /// A failed send's stored error never carries the destination URL, whose path can hold the secret.
    #[tokio::test]
    async fn a_transport_error_is_stored_without_the_url() {
        // Port 1 on loopback refuses the connection, so the send fails in transport, as a dead receiver would.
        crate::tls::install_provider(); // reqwest is built with `rustls-no-provider` (idempotent).
        let err = reqwest::Client::new()
            .post("http://127.0.0.1:1/hooks/s3cret-token")
            .send()
            .await
            .expect_err("nothing listens on port 1");
        assert!(
            err.to_string().contains("s3cret-token"),
            "reqwest's own text names the URL"
        );
        let stored = super::transport_error(err);
        assert!(!stored.contains("s3cret-token"), "{stored}");
        assert!(!stored.contains("127.0.0.1:1"), "{stored}");
    }

    #[test]
    fn the_v2_signature_covers_the_timestamp_and_the_exact_body() {
        let keys = integrity_mac::KeySet::load_with_domains(
            &crate::compliance::mac::CONFIG,
            Some("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"),
            None,
            None,
            &Domain::ALL,
        );
        let body = br#"{"event_id":"x","kind":"created"}"#;
        let tag = |ts: i64, b: &[u8]| {
            keys.tag(Domain::Webhook.as_str(), &signing_input_v2(ts, b))
                .unwrap()
        };
        let signed = tag(1_800_000_000, body);
        let verdict = |t: &str, ts: i64, b: &[u8]| {
            keys.verify(Domain::Webhook.as_str(), Some(t), &signing_input_v2(ts, b))
        };
        assert!(matches!(
            verdict(&signed, 1_800_000_000, body),
            integrity_mac::MacVerdict::Valid
        ));
        // Another timestamp, or another body, does not verify: a replay with a fresh header fails.
        assert!(matches!(
            verdict(&signed, 1_800_000_001, body),
            integrity_mac::MacVerdict::Invalid
        ));
        assert!(matches!(
            verdict(&signed, 1_800_000_000, b"{}"),
            integrity_mac::MacVerdict::Invalid
        ));
        // And the V2 tag is not the V1 tag over the body alone.
        assert_ne!(signed, keys.tag(Domain::Webhook.as_str(), body).unwrap());
        assert_eq!(signing_input_v2(7, b"ab"), b"7.ab");
    }

    #[test]
    fn a_timestamp_is_fresh_within_the_window_either_way() {
        let now = 1_800_000_000;
        assert!(timestamp_is_fresh(now, now));
        assert!(timestamp_is_fresh(now - REPLAY_WINDOW_SECS, now));
        assert!(timestamp_is_fresh(now + REPLAY_WINDOW_SECS, now));
        assert!(!timestamp_is_fresh(now - REPLAY_WINDOW_SECS - 1, now));
        assert!(!timestamp_is_fresh(now + REPLAY_WINDOW_SECS + 1, now));
    }

    #[test]
    fn strict_mode_refuses_private_metadata_and_internal_targets() {
        // Off: the operator's own choice stands.
        assert!(target_allowed("https://10.0.0.5/hook", false));
        assert!(target_allowed("https://169.254.169.254/latest", false));
        assert!(target_allowed("https://billing.internal/hook", false));
        // On: public only.
        assert!(target_allowed("https://ops.example.com/hook", true));
        assert!(!target_allowed("https://10.0.0.5/hook", true));
        assert!(!target_allowed("https://192.168.1.9/hook", true));
        assert!(!target_allowed("https://169.254.169.254/latest", true));
        assert!(!target_allowed("https://[fd00::1]/hook", true));
        assert!(!target_allowed("https://billing.internal/hook", true));
        assert!(!target_allowed(
            "https://user:pw@ops.example.com/hook",
            true
        ));
        // Loopback over http stays a development convenience only when strict is off.
        assert!(target_allowed("http://127.0.0.1:8080/hook", false));
        assert!(!target_allowed("http://127.0.0.1:8080/hook", true));
    }

    use super::{
        AttemptResult, Domain, REPLAY_WINDOW_SECS, Rendered, WebhookFormat, WebhookTarget,
        attempt_once, parse_targets, render, should_retry_status, signing_input_v2, target_allowed,
        timestamp_is_fresh, url_is_permitted,
    };

    #[tokio::test]
    async fn one_http_attempt_distinguishes_delivery_rejection_retry_and_transport_failure() {
        use axum::{Router, http::StatusCode, routing::post};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let app = Router::new()
            .route("/ok", post(|| async { StatusCode::NO_CONTENT }))
            .route("/bad", post(|| async { StatusCode::BAD_REQUEST }))
            .route("/retry", post(|| async { StatusCode::SERVICE_UNAVAILABLE }));
        let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let request = Rendered {
            content_type: "application/json",
            headers: vec![("ce-id".into(), "event".into())],
            body: br#"{"kind":"created"}"#.to_vec(),
        };
        let call = |path: &'static str| {
            let request = &request;
            async move {
                attempt_once(
                    &format!("http://{address}/{path}"),
                    "event",
                    "delivery",
                    "signature",
                    request,
                )
                .await
            }
        };
        assert!(matches!(call("ok").await, AttemptResult::Delivered));
        assert!(matches!(
            call("bad").await,
            AttemptResult::Rejected { status: 400, .. }
        ));
        assert!(matches!(
            call("retry").await,
            AttemptResult::Retryable {
                status: Some(503),
                ..
            }
        ));
        assert!(matches!(
            attempt_once(
                "http://127.0.0.1:1/unavailable",
                "event",
                "delivery",
                "signature",
                &request,
            )
            .await,
            AttemptResult::Retryable { status: None, .. }
        ));
        server.abort();
    }

    #[tokio::test]
    async fn environment_target_sources_and_strict_resolution_run_in_child_processes() {
        const NAME: &str = "webhooks::tests::environment_target_sources_and_strict_resolution_run_in_child_processes";
        if let Ok(case) = std::env::var("PPM_WEBHOOK_TEST_CASE") {
            let _ = tracing_subscriber::fmt()
                .with_max_level(tracing::Level::TRACE)
                .with_writer(std::io::sink)
                .try_init();
            tracing_core::callsite::rebuild_interest_cache();
            match case.as_str() {
                "inline" | "file" => assert_eq!(super::targets().len(), 1),
                "missing" => assert!(super::targets().is_empty()),
                "strict" => {
                    assert!(super::outbound_strict());
                    assert_eq!(super::check_resolution("not a url").await, Err(true));
                    assert_eq!(
                        super::check_resolution("https://8.8.8.8/hook").await,
                        Ok(())
                    );
                    assert!(
                        super::resolve_strict("https://8.8.8.8/hook")
                            .await
                            .unwrap()
                            .is_none()
                    );
                    // A URL with no host, a name that resolves to loopback, and a name that does not resolve.
                    assert_eq!(
                        super::check_resolution("file:///etc/hosts").await,
                        Err(true)
                    );
                    assert_eq!(
                        super::check_resolution("https://localhost/hook").await,
                        Err(true)
                    );
                    assert_eq!(
                        super::check_resolution("https://no-such-host.invalid/hook").await,
                        Err(false)
                    );
                    // Strict mode drops a target on a non-public address when the list is read.
                    assert!(
                        super::parse_targets(r#"[{"url":"https://127.0.0.1/hook"}]"#).is_empty()
                    );
                    let req = render(WebhookFormat::Native, "plan", &envelope()).unwrap();
                    assert!(matches!(
                        super::attempt_once("https://localhost/hook", "e1", "d1", "sig", &req)
                            .await,
                        AttemptResult::Rejected { status: 0, .. }
                    ));
                    assert!(matches!(
                        super::attempt_once(
                            "https://no-such-host.invalid/hook",
                            "e1",
                            "d1",
                            "sig",
                            &req
                        )
                        .await,
                        AttemptResult::Retryable { status: None, .. }
                    ));
                }
                _ => unreachable!(),
            }
            return;
        }

        let dir = tempfile::tempdir().unwrap();
        let target_file = dir.path().join("targets.json");
        let raw = r#"[{"url":"https://ops.example.com/hook"}]"#;
        std::fs::write(&target_file, raw).unwrap();
        let executable = std::env::current_exe().unwrap();
        for case in ["inline", "file", "missing", "strict"] {
            let mut child = std::process::Command::new(&executable);
            child
                .arg("--exact")
                .arg(NAME)
                .arg("--nocapture")
                .env("PPM_WEBHOOK_TEST_CASE", case)
                .env_remove(super::WEBHOOKS_ENV)
                .env_remove(super::WEBHOOKS_FILE_ENV)
                .env_remove(super::OUTBOUND_STRICT_ENV);
            match case {
                "inline" => {
                    child.env(super::WEBHOOKS_ENV, raw);
                }
                "file" => {
                    child
                        .env(super::WEBHOOKS_ENV, "not json")
                        .env(super::WEBHOOKS_FILE_ENV, &target_file);
                }
                "missing" => {
                    child.env(super::WEBHOOKS_FILE_ENV, dir.path().join("missing.json"));
                }
                "strict" => {
                    child.env(super::OUTBOUND_STRICT_ENV, "ON");
                }
                _ => unreachable!(),
            }
            assert!(child.status().unwrap().success(), "webhook child {case}");
        }
    }

    #[test]
    fn https_to_any_host_is_permitted() {
        assert!(url_is_permitted("https://ops.example.com/hook"));
    }

    #[test]
    fn http_to_a_non_loopback_host_is_refused() {
        assert!(!url_is_permitted("http://ops.example.com/hook"));
    }

    #[test]
    fn http_to_loopback_is_permitted_for_dev() {
        assert!(url_is_permitted("http://127.0.0.1:8080/hook"));
        assert!(url_is_permitted("http://localhost:8080/hook"));
    }

    #[test]
    fn an_unparseable_url_is_refused() {
        assert!(!url_is_permitted("not a url"));
    }

    #[test]
    fn a_non_http_scheme_is_refused() {
        assert!(!url_is_permitted("file:///etc/passwd"));
    }

    #[test]
    fn a_5xx_is_retried_and_a_4xx_is_not() {
        // Pins this crate's own T-28m acceptance criterion directly.
        assert!(should_retry_status(500));
        assert!(should_retry_status(503));
        assert!(should_retry_status(599));
        assert!(!should_retry_status(400));
        assert!(!should_retry_status(404));
        assert!(!should_retry_status(429));
        assert!(!should_retry_status(200));
    }

    #[test]
    fn a_target_with_no_kinds_matches_every_kind() {
        let target = WebhookTarget {
            url: "https://example.com/hook".to_string(),
            kinds: None,
            format: WebhookFormat::Native,
        };
        assert!(target.matches_kind("created"));
        assert!(target.matches_kind("merged"));
    }

    #[test]
    fn a_target_with_kinds_matches_only_those() {
        let target = WebhookTarget {
            url: "https://example.com/hook".to_string(),
            kinds: Some(vec!["created".to_string(), "merged".to_string()]),
            format: WebhookFormat::Native,
        };
        assert!(target.matches_kind("created"));
        assert!(target.matches_kind("merged"));
        assert!(!target.matches_kind("updated"));
        assert!(!target.matches_kind("deleted"));
    }

    #[test]
    fn parsing_a_target_list_reads_the_kinds_filter() {
        let json = r#"[
            {"url": "https://ops.example.com/hook"},
            {"url": "https://audit.example.com/hook", "kinds": ["created", "merged"]}
        ]"#;
        let targets: Vec<WebhookTarget> = serde_json::from_str(json).unwrap();
        assert_eq!(targets.len(), 2);
        assert_eq!(targets[0].kinds, None);
        assert_eq!(
            targets[1].kinds,
            Some(vec!["created".to_string(), "merged".to_string()])
        );
    }

    #[test]
    fn parse_targets_drops_a_non_https_entry_and_keeps_the_rest() {
        let targets = parse_targets(
            r#"[{"url": "http://not-loopback.example.com/hook"}, {"url": "https://ok.example.com/hook"}]"#,
        );
        assert_eq!(targets.len(), 1);
        assert_eq!(targets[0].url, "https://ok.example.com/hook");
    }

    /// Malformed JSON must not block boot — the config loader falls
    /// back to "no targets" rather than propagating a parse error.
    #[test]
    fn parse_targets_on_malformed_json_returns_empty_rather_than_panicking() {
        assert!(parse_targets("not json").is_empty());
    }

    /// An empty/unset value is "no targets configured", not a parse
    /// error — the common "feature not in use" case must be silent.
    #[test]
    fn parse_targets_on_blank_input_returns_empty() {
        assert!(parse_targets("").is_empty());
        assert!(parse_targets("   ").is_empty());
    }

    fn envelope() -> serde_json::Value {
        serde_json::json!({
            "event_id": "5f1d1d5e-6d7e-4a53-9b0a-0d6a2c3f2a11",
            "schema_version": 1,
            "entity": "plan",
            "kind": "created",
            "pid": "0c3f6a1e-93a4-4b1f-8f55-3a0c7e9b2d10",
            "seq": 7,
            "actor": null,
            "name": "Data warehouse"
        })
    }

    /// The `CloudEvents` 1.0 rules a receiver relies on: the four required attributes are present and
    /// non-empty strings, `specversion` is `1.0`, `source` is a URI-reference, `type` is non-empty,
    /// attribute names are lower-case `a-z0-9`, and `time`, when present, is RFC 3339.
    fn assert_valid_ce(attrs: &std::collections::BTreeMap<String, String>) {
        for required in ["specversion", "id", "source", "type"] {
            assert!(
                attrs.get(required).is_some_and(|v| !v.is_empty()),
                "{required} is required and non-empty"
            );
        }
        assert_eq!(attrs["specversion"], "1.0");
        assert!(reqwest::Url::parse(&attrs["source"]).is_ok(), "a URI");
        for name in attrs.keys() {
            assert!(
                name.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()),
                "attribute name {name}"
            );
        }
        if let Some(t) = attrs.get("time") {
            assert!(
                crate::datetime::OffsetDateTime::parse_from_rfc3339(t).is_ok(),
                "RFC 3339"
            );
        }
    }

    #[test]
    fn native_is_the_envelope_unchanged() {
        let r = render(WebhookFormat::Native, "plan", &envelope()).unwrap();
        assert_eq!(r.content_type, "application/json");
        assert!(r.headers.is_empty());
        assert_eq!(r.body, serde_json::to_vec(&envelope()).unwrap());
    }

    #[test]
    fn a_structured_cloudevent_is_valid_and_carries_the_envelope_as_data() {
        let r = render(WebhookFormat::CloudeventsStructured, "plan", &envelope()).unwrap();
        assert_eq!(r.content_type, "application/cloudevents+json");
        let event: serde_json::Value = serde_json::from_slice(&r.body).unwrap();
        let attrs = event
            .as_object()
            .unwrap()
            .iter()
            .filter(|(k, _)| k.as_str() != "data")
            .map(|(k, v)| (k.clone(), v.as_str().unwrap().to_string()))
            .collect();
        assert_valid_ce(&attrs);
        assert_eq!(attrs["id"], "5f1d1d5e-6d7e-4a53-9b0a-0d6a2c3f2a11");
        assert_eq!(
            attrs["type"],
            "org.project-portfolio-management.plan.created"
        );
        assert_eq!(attrs["subject"], "0c3f6a1e-93a4-4b1f-8f55-3a0c7e9b2d10");
        assert_eq!(event["data"], envelope());
        assert!(!attrs.contains_key("time"), "a time is never invented");
    }

    #[test]
    fn a_binary_cloudevent_is_valid_with_the_envelope_as_the_body() {
        let r = render(WebhookFormat::CloudeventsBinary, "plan", &envelope()).unwrap();
        assert_eq!(r.content_type, "application/json");
        assert_eq!(r.body, serde_json::to_vec(&envelope()).unwrap());
        let attrs = r
            .headers
            .iter()
            .map(|(k, v)| {
                (
                    k.strip_prefix("ce-").expect("ce- prefix").to_string(),
                    v.clone(),
                )
            })
            .collect();
        assert_valid_ce(&attrs);
        assert_eq!(
            attrs["type"],
            "org.project-portfolio-management.plan.created"
        );
    }

    #[test]
    fn occurred_at_becomes_the_cloudevents_time_when_the_envelope_has_one() {
        let mut e = envelope();
        e["occurred_at"] = "2026-10-25T06:00:00Z".into();
        let r = render(WebhookFormat::CloudeventsBinary, "plan", &e).unwrap();
        assert!(
            r.headers
                .contains(&("ce-time".to_string(), "2026-10-25T06:00:00Z".to_string()))
        );
        let rs = render(WebhookFormat::CloudeventsStructured, "plan", &e).unwrap();
        let ev: serde_json::Value = serde_json::from_slice(&rs.body).unwrap();
        assert_eq!(ev["time"], "2026-10-25T06:00:00Z");
    }

    #[tokio::test]
    #[expect(
        clippy::too_many_lines,
        reason = "unit test covering webhook retry and sink delivery paths"
    )]
    async fn deliver_with_retry_and_webhook_sink_paths() {
        use std::sync::{
            Arc,
            atomic::{AtomicUsize, Ordering},
        };
        use tracing::instrument::WithSubscriber;
        let subscriber = tracing_subscriber::fmt()
            .with_max_level(tracing::Level::TRACE)
            .with_writer(std::io::sink)
            .finish();
        async move {
            tracing_core::callsite::rebuild_interest_cache();

            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let addr = listener.local_addr().unwrap();
            let hits = Arc::new(AtomicUsize::new(0));
            let hits_r = Arc::clone(&hits);
            let router = axum::Router::new()
                .route(
                    "/ok",
                    axum::routing::post(|| async { axum::http::StatusCode::OK }),
                )
                .route(
                    "/bad",
                    axum::routing::post(|| async { axum::http::StatusCode::BAD_REQUEST }),
                )
                .route(
                    "/retry",
                    axum::routing::post(move || {
                        let hits = Arc::clone(&hits_r);
                        async move {
                            hits.fetch_add(1, Ordering::Relaxed);
                            axum::http::StatusCode::SERVICE_UNAVAILABLE
                        }
                    }),
                );
            let server = tokio::spawn(async move {
                let _ = axum::serve(listener, router).await;
            });

            let pool = sqlx::postgres::PgPoolOptions::new()
                .acquire_timeout(std::time::Duration::from_millis(50))
                .connect_lazy("postgres://nobody:nothing@127.0.0.1:1/none")
                .unwrap();
            let env = axa::Environment::Test;
            let cfg =
                axa::config::Config::from_env(&env, &axa::config::Defaults::default()).unwrap();
            let ctx = axa::AppContext::new(env, pool, cfg);
            let req = render(WebhookFormat::Native, "plan", &envelope()).unwrap();
            let eid = uuid::Uuid::new_v4();

            // Delivered (200) + delivery log fallback on unreachable DB.
            let t_ok = WebhookTarget {
                url: format!("http://127.0.0.1:{}/ok", addr.port()),
                kinds: None,
                format: WebhookFormat::Native,
            };
            assert_eq!(
                super::deliver_with_retry(
                    &ctx,
                    &t_ok,
                    "plan",
                    "created",
                    eid,
                    uuid::Uuid::new_v4(),
                    "sig",
                    &req,
                    1,
                    super::stopping()
                )
                .await,
                None
            );

            // Rejected (400) -> no retry.
            let t_bad = WebhookTarget {
                url: format!("http://127.0.0.1:{}/bad", addr.port()),
                kinds: None,
                format: WebhookFormat::Native,
            };
            assert_eq!(
                super::deliver_with_retry(
                    &ctx,
                    &t_bad,
                    "plan",
                    "created",
                    eid,
                    uuid::Uuid::new_v4(),
                    "sig",
                    &req,
                    2,
                    super::stopping()
                )
                .await,
                None
            );

            // Retryable (503) -> exhausts max_attempts = 2.
            let t_retry = WebhookTarget {
                url: format!("http://127.0.0.1:{}/retry", addr.port()),
                kinds: Some(vec!["only-this".to_string()]),
                format: WebhookFormat::Native,
            };
            assert_eq!(
                super::deliver_with_retry(
                    &ctx,
                    &t_retry,
                    "plan",
                    "created",
                    eid,
                    uuid::Uuid::new_v4(),
                    "sig",
                    &req,
                    2,
                    super::stopping()
                )
                .await,
                None
            );
            assert_eq!(hits.load(Ordering::Relaxed), 2);

            // WebhookSink::send skips non-matching kind and refuses unsigned delivery when no MAC key is set.
            let sink = super::WebhookSink::new(vec![t_retry, t_ok], ctx);
            super::EventSink::send(&sink, "plan", "k", &envelope())
                .await
                .unwrap();

            server.abort();
        }
        .with_subscriber(subscriber)
        .await;
    }

    #[test]
    fn the_format_is_read_from_the_target_list_and_defaults_to_native() {
        let raw = r#"[{"url":"https://a.example/h"},
                      {"url":"https://b.example/h","format":"cloudevents_structured"},
                      {"url":"https://c.example/h","format":"cloudevents_binary"}]"#;
        let formats: Vec<WebhookFormat> = parse_targets(raw).iter().map(|t| t.format).collect();
        assert_eq!(
            formats,
            vec![
                WebhookFormat::Native,
                WebhookFormat::CloudeventsStructured,
                WebhookFormat::CloudeventsBinary
            ]
        );
        assert!(parse_targets(r#"[{"url":"https://a.example/h","format":"xml"}]"#).is_empty());
    }

    #[tokio::test]
    async fn tracing_and_strict_resolution_paths_run_cleanly() {
        use tracing::instrument::WithSubscriber;
        let subscriber = tracing_subscriber::fmt()
            .with_max_level(tracing::Level::TRACE)
            .with_writer(std::io::sink)
            .finish();
        async {
            tracing_core::callsite::rebuild_interest_cache();
            // Invalid JSON and non-https target warnings with tracing enabled.
            assert!(parse_targets("{bad json").is_empty());
            assert!(parse_targets(r#"[{"url":"http://example.com/hook"}]"#).is_empty());
            // Default non-strict mode returns Ok(None).
            assert!(
                super::resolve_strict("http://127.0.0.1:9/hook")
                    .await
                    .is_ok()
            );
        }
        .with_subscriber(subscriber)
        .await;
    }
}
