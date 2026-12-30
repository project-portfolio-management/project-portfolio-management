//! Durable event bus **Phase 3** — the outbox relay, on `axa-outbox`.
//!
//! Phase 2 ([`crate::streaming`]) writes each event into `axa-outbox`'s record
//! (`axa_outbox_events` and `axa_outbox_payloads`) inside the entity mutation's
//! transaction. Phase 3 is the **relay**: [`axa::outbox::Outbox::run`] claims
//! events oldest first, hands each to an [`EventSink`], and records it
//! `delivered` only once the sink answers `Ok`. The crate keeps one record's
//! events in order (by topic and key, the record pid), takes back the claims of
//! a relay that died, and retries an event with a doubling wait. Every event and
//! every attempt is kept: the record's tables refuse `UPDATE`, `DELETE` and
//! `TRUNCATE`, and nothing is swept (owner decision, 9 November 2026). Delivery
//! is **at-least-once**, so sinks and consumers dedupe on the envelope
//! `event_id` (see `agents/share/event-bus.md` §6).
//!
//! The relay applies no policy before an event goes ([`decide::deliver_all`])
//! and writes no audit row of its own for an outcome ([`record::nothing`]): the
//! attempts table is the record of what went out and when.
//!
//! Every sink error counts as the broker being unavailable: no event is charged
//! an attempt, the relay waits longer each time, and the event it was trying
//! waits before the next try, so one bad record holds back its own key and no
//! other. The error's text goes to the log, and the attempt keeps only the code
//! `sink_unavailable`, as a broker's error can quote what it was sent. A sink
//! that panics has rejected that event, which after ten attempts is left
//! `failed` for an operator (`task outbox_retry_failed`).
//!
//! The default [`LoggingSink`] ships every event to the tracing log: it is
//! the **no-broker** dev/CI sink, and it marks every row sent that it logs.
//! `FluvioSink` (BUS-3, only compiled under this crate's `fluvio` cargo
//! feature, off by default) is the real-broker `impl EventSink`, and answers
//! `Ok` once the broker has acknowledged the record.
//!
//! Activation: the relay only runs when the transport is `outbox`
//! (`PROJECT_PORTFOLIO_MANAGEMENT_EVENT_TRANSPORT=outbox`) **and** `PROJECT_PORTFOLIO_MANAGEMENT_EVENT_RELAY`
//! is truthy — so it is a no-op by default. With those on, `spawn`
//! additionally selects `FluvioSink` over [`LoggingSink`] when
//! `PROJECT_PORTFOLIO_MANAGEMENT_FLUVIO_ENDPOINT` (§7) is configured — see
//! `spawn`'s and `build_sink`'s doc comments in this file for the "no
//! silent fallback" rule that governs an endpoint configured without the
//! `fluvio` feature.

use std::sync::{Arc, OnceLock};
use std::time::Duration;

use axa::outbox::{Failure, Outbox, OutboxOptions, decide, record};
use tokio::sync::watch;

/// A boxed, thread-safe error from a sink send (a bus/broker failure).
pub type SinkError = Box<dyn std::error::Error + Send + Sync>;

/// A durable-bus sink: ships one outbox event to the stream. The relay
/// calls [`EventSink::send`] once per unpublished row; a returned `Err`
/// leaves the row unpublished (it retries next tick). Delivery is
/// at-least-once, so real sinks/consumers dedupe on the envelope
/// `event_id` carried in `payload`.
#[async_trait::async_trait]
pub trait EventSink: Send + Sync {
    /// Ship one event: `entity` selects the topic (`mxi.<entity>.events`),
    /// `key` is the partition key (the record `pid`), `payload` is the full
    /// canonical envelope.
    ///
    /// # Errors
    ///
    /// When the underlying bus/broker send fails.
    async fn send(
        &self,
        entity: &str,
        key: &str,
        payload: &serde_json::Value,
    ) -> Result<(), SinkError>;
}

/// A sink that fans out to a **primary** sink plus zero or more
/// **secondary** ones — e.g. [`LoggingSink`]/`FluvioSink` as primary,
/// [`crate::webhooks::WebhookSink`] as a secondary (`agents/share/event-bus.md`
/// §12, repo `tasks.md` EV-3).
///
/// The **primary**'s result governs the relay's at-least-once
/// retry, exactly as a single sink would: its failure leaves the row
/// unpublished. Every **secondary** sink is delivered to only after the
/// primary succeeds, and its own failure is **swallowed** (logged, never
/// propagated) — an optional secondary (a misconfigured or unreachable
/// webhook target) must never re-block the durable bus the primary sink
/// represents. In practice `WebhookSink::send` already never returns
/// `Err` (it fans its own delivery attempts out to spawned tasks), but
/// this stays defensive for any future secondary sink that does send
/// synchronously.
pub struct CompositeSink {
    /// The durable sink whose failure is returned to the caller.
    primary: Box<dyn EventSink>,
    /// Best-effort sinks, such as webhooks; their errors never propagate.
    secondary: Vec<Box<dyn EventSink>>,
}

impl CompositeSink {
    /// Build a composite over one primary sink and its secondaries.
    #[must_use]
    pub fn new(primary: Box<dyn EventSink>, secondary: Vec<Box<dyn EventSink>>) -> Self {
        Self { primary, secondary }
    }
}

#[async_trait::async_trait]
impl EventSink for CompositeSink {
    async fn send(
        &self,
        entity: &str,
        key: &str,
        payload: &serde_json::Value,
    ) -> Result<(), SinkError> {
        self.primary.send(entity, key, payload).await?;
        for sink in &self.secondary {
            if let Err(err) = sink.send(entity, key, payload).await {
                tracing::warn!(
                    error = %err,
                    "secondary relay sink failed; outbox row is unaffected (already \
                     published by the primary sink)"
                );
            }
        }
        Ok(())
    }
}

/// The default **no-broker** sink: log each event at `INFO`. Used in dev /
/// CI and as an observability tap; the relay drains + acks exactly as it
/// would against a real broker. Never fails.
pub struct LoggingSink;

#[async_trait::async_trait]
impl EventSink for LoggingSink {
    async fn send(
        &self,
        entity: &str,
        key: &str,
        payload: &serde_json::Value,
    ) -> Result<(), SinkError> {
        let event_type = payload
            .get("event_type")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("unknown");
        tracing::info!(
            topic = format!("mxi.{entity}.events"),
            key,
            event_type,
            "relay: published outbox event"
        );
        Ok(())
    }
}

/// The real-broker sink (BUS-3, following BUS-1's case-service reference;
/// behind the `fluvio` cargo feature): ships each event to a
/// [Fluvio](https://www.fluvio.io/) topic, partitioned by record `pid`
/// per `agents/share/event-bus.md` §7. One producer per topic, held for
/// the sink's lifetime — `TopicProducerPool` is designed to be built once
/// and reused across sends rather than reconnected per event.
#[cfg(feature = "fluvio")]
pub struct FluvioSink {
    /// The connected producer for this sink's topic.
    producer: fluvio::TopicProducerPool,
}

#[cfg(feature = "fluvio")]
impl FluvioSink {
    /// Connect to the Fluvio cluster at `endpoint` over `tls` and open a producer for
    /// `topic`.
    ///
    /// # Errors
    ///
    /// When the cluster connection or the producer handshake fails.
    pub async fn connect(endpoint: &str, topic: &str, tls: FluvioTls) -> Result<Self, SinkError> {
        let config = fluvio::FluvioConfig::new(endpoint).with_tls(tls);
        let client = fluvio::Fluvio::connect_with_config(&config).await?;
        let producer = client.topic_producer(topic).await?;
        Ok(Self { producer })
    }
}

#[cfg(feature = "fluvio")]
#[async_trait::async_trait]
impl EventSink for FluvioSink {
    async fn send(
        &self,
        _entity: &str,
        key: &str,
        payload: &serde_json::Value,
    ) -> Result<(), SinkError> {
        // `_entity` selects the *topic*, which this sink is already
        // connected to (one FluvioSink per topic, per `spawn` below); the
        // partition key is the record `pid`, per §7.
        let bytes = serde_json::to_vec(payload)?;
        // Wait for the broker's acknowledgement: only then is the row sent.
        self.producer
            .send(key.to_string(), bytes)
            .await?
            .wait()
            .await?;
        Ok(())
    }
}

/// Whether the relay background loop should run: `PROJECT_PORTFOLIO_MANAGEMENT_EVENT_RELAY`
/// truthy (`1`/`true`/`yes`/`on`). Off by default.
#[must_use]
pub fn relay_enabled() -> bool {
    std::env::var("PROJECT_PORTFOLIO_MANAGEMENT_EVENT_RELAY")
        .is_ok_and(|v| crate::settings::flag_is_on(&v))
}

/// Relay poll interval in seconds (`PROJECT_PORTFOLIO_MANAGEMENT_EVENT_RELAY_INTERVAL_SECS`,
/// default 5, floored at 1).
#[must_use]
pub fn interval_secs() -> u64 {
    std::env::var("PROJECT_PORTFOLIO_MANAGEMENT_EVENT_RELAY_INTERVAL_SECS")
        .ok()
        .and_then(|v| v.trim().parse::<u64>().ok())
        .unwrap_or(5)
        .max(1)
}

/// The setting that used to delete sent events after a number of calendar days. Events are now kept as a record, so
/// it does nothing; [`spawn`] warns when it is set, so that a deployment relying on it hears so.
pub const RETIRED_RETENTION_SETTING: &str = "PROJECT_PORTFOLIO_MANAGEMENT_EVENT_RETENTION_DAYS";

/// Whether the retired retention setting is set, to anything.
#[must_use]
pub fn retired_retention_is_set() -> bool {
    std::env::var_os(RETIRED_RETENTION_SETTING).is_some()
}

/// Fluvio broker endpoint (`PROJECT_PORTFOLIO_MANAGEMENT_FLUVIO_ENDPOINT`,
/// §7). Unset/blank ⇒ no broker configured, so the relay uses
/// [`LoggingSink`] — the documented no-broker dev/CI sink — even under
/// the `outbox` transport.
#[must_use]
pub fn fluvio_endpoint() -> Option<String> {
    std::env::var("PROJECT_PORTFOLIO_MANAGEMENT_FLUVIO_ENDPOINT")
        .ok()
        .filter(|s| !s.trim().is_empty())
}

/// The setting that says how the relay reaches its Fluvio broker (spec PQC-12): `verified`, `anonymous` or `off`.
pub const FLUVIO_TLS_ENV: &str = "PROJECT_PORTFOLIO_MANAGEMENT_FLUVIO_TLS";
/// With `verified`: the name the broker's certificate must carry.
pub const FLUVIO_TLS_DOMAIN_ENV: &str = "PROJECT_PORTFOLIO_MANAGEMENT_FLUVIO_TLS_DOMAIN";
/// With `verified`: the file of the authority that signed the broker's certificate.
pub const FLUVIO_TLS_CA_CERT_ENV: &str = "PROJECT_PORTFOLIO_MANAGEMENT_FLUVIO_TLS_CA_CERT";
/// With `verified`: the file of this service's client certificate (Fluvio's verified mode is mutual).
pub const FLUVIO_TLS_CERT_ENV: &str = "PROJECT_PORTFOLIO_MANAGEMENT_FLUVIO_TLS_CERT";
/// With `verified`: the file of this service's client key.
pub const FLUVIO_TLS_KEY_ENV: &str = "PROJECT_PORTFOLIO_MANAGEMENT_FLUVIO_TLS_KEY";
/// Outside development, a plaintext broker is refused unless this is on.
pub const FLUVIO_ALLOW_PLAINTEXT_ENV: &str = "PROJECT_PORTFOLIO_MANAGEMENT_FLUVIO_ALLOW_PLAINTEXT";

/// How the relay reaches its Fluvio broker (spec PQC-12). The TLS is rustls on `aws-lc-rs` with the hybrid preferred,
/// as the `fluvio` crate's default features choose.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FluvioTls {
    /// Plaintext: development, or a deployment that said so.
    Off,
    /// TLS without a certificate check: the link is encrypted, the broker is not authenticated.
    Anonymous,
    /// TLS with the broker's certificate checked against `ca_cert` for `domain`, and this service's own certificate.
    Verified {
        /// The name the broker's certificate must carry.
        domain: String,
        /// The certificate authority's file.
        ca_cert: std::path::PathBuf,
        /// This service's certificate file.
        cert: std::path::PathBuf,
        /// This service's key file.
        key: std::path::PathBuf,
    },
}

/// The broker's TLS from the settings `get` reads. `guarded` is false only in development, test and `container-dev`
/// (`crate::app::opts_out_of_guards`). Unset means `off` there and is refused elsewhere, as is `off` itself unless
/// [`FLUVIO_ALLOW_PLAINTEXT_ENV`] is on.
///
/// # Errors
///
/// A message naming the setting to fix: an unknown value, a missing `verified` file setting, or plaintext refused.
pub fn fluvio_tls(
    get: impl Fn(&str) -> Option<String>,
    guarded: bool,
) -> Result<FluvioTls, String> {
    let read = |name: &str| {
        get(name)
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
    };
    let plaintext = || {
        if !guarded
            || read(FLUVIO_ALLOW_PLAINTEXT_ENV).is_some_and(|v| crate::settings::flag_is_on(&v))
        {
            Ok(FluvioTls::Off)
        } else {
            Err(format!(
                "the Fluvio broker would be reached in plaintext: set {FLUVIO_TLS_ENV} to `verified` (or `anonymous`), \
                 or {FLUVIO_ALLOW_PLAINTEXT_ENV}=1 to allow it"
            ))
        }
    };
    match read(FLUVIO_TLS_ENV)
        .map(|v| v.to_ascii_lowercase())
        .as_deref()
    {
        None | Some("off") => plaintext(),
        Some("anonymous") => Ok(FluvioTls::Anonymous),
        Some("verified") => {
            let need = |name: &str| {
                read(name).ok_or_else(|| format!("{FLUVIO_TLS_ENV}=verified needs {name}"))
            };
            Ok(FluvioTls::Verified {
                domain: need(FLUVIO_TLS_DOMAIN_ENV)?,
                ca_cert: need(FLUVIO_TLS_CA_CERT_ENV)?.into(),
                cert: need(FLUVIO_TLS_CERT_ENV)?.into(),
                key: need(FLUVIO_TLS_KEY_ENV)?.into(),
            })
        }
        Some(other) => Err(format!(
            "{FLUVIO_TLS_ENV}={other} is not one of `verified`, `anonymous` or `off`"
        )),
    }
}

#[cfg(feature = "fluvio")]
impl From<FluvioTls> for fluvio::config::TlsPolicy {
    fn from(tls: FluvioTls) -> Self {
        match tls {
            FluvioTls::Off => Self::Disabled,
            FluvioTls::Anonymous => Self::Anonymous,
            FluvioTls::Verified {
                domain,
                ca_cert,
                cert,
                key,
            } => fluvio::config::TlsPaths {
                domain,
                key,
                cert,
                ca_cert,
            }
            .into(),
        }
    }
}

/// The topic events publish to
/// (`PROJECT_PORTFOLIO_MANAGEMENT_EVENT_TOPIC`, default `mxi.plan.events`
/// per §7's `mxi.<entity>.events` convention).
#[must_use]
pub fn event_topic() -> String {
    std::env::var("PROJECT_PORTFOLIO_MANAGEMENT_EVENT_TOPIC")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "mxi.plan.events".to_string())
}

/// Seconds between retries while the initial Fluvio connection is down.
#[cfg(feature = "fluvio")]
const RECONNECT_BACKOFF_SECS: u64 = 5;

/// Build the relay's sink for this run.
///
/// [`FluvioSink`] when an endpoint is configured — `spawn` has already
/// refused to start if an endpoint was set without this feature compiled
/// in, so reaching a `None` endpoint here always means [`LoggingSink`] is
/// the intended sink. The initial connection is **retried indefinitely**
/// rather than falling back to [`LoggingSink`]: a fallback here would
/// silently start stamping outbox rows `published_at` without ever
/// reaching the broker the operator explicitly asked for — the same
/// silent-data-loss shape the family's artifact-store "no fallback on an
/// explicit backend choice" rule exists to prevent
/// (`agents/share/bulk-import-export.md` §12).
#[cfg(feature = "fluvio")]
async fn build_sink(
    endpoint: Option<&str>,
    tls: FluvioTls,
    stopped: &mut watch::Receiver<bool>,
) -> Option<Box<dyn EventSink>> {
    if *stopped.borrow() {
        return None;
    }
    let Some(endpoint) = endpoint else {
        return Some(Box::new(LoggingSink));
    };
    let topic = event_topic();
    loop {
        if *stopped.borrow() {
            return None;
        }
        match FluvioSink::connect(endpoint, &topic, tls.clone()).await {
            Ok(sink) => {
                tracing::info!(endpoint, topic, "relay: connected FluvioSink");
                return Some(Box::new(sink));
            }
            Err(err) => {
                tracing::warn!(endpoint, error = %err, "relay: FluvioSink connect failed; retrying");
                tokio::select! {
                    () = tokio::time::sleep(Duration::from_secs(RECONNECT_BACKOFF_SECS)) => {}
                    _ = stopped.wait_for(|stop| *stop) => return None,
                }
            }
        }
    }
}

/// Without the `fluvio` feature, `spawn` has already refused to start
/// when an endpoint is configured, so the only reachable case is
/// [`LoggingSink`]. Stays `async` (with nothing to await) so both cfg
/// variants share one call site in `spawn`.
#[cfg(not(feature = "fluvio"))]
#[expect(clippy::unused_async)]
async fn build_sink(
    _endpoint: Option<&str>,
    _tls: FluvioTls,
    stopped: &mut watch::Receiver<bool>,
) -> Option<Box<dyn EventSink>> {
    if *stopped.borrow() {
        return None;
    }
    Some(Box::new(LoggingSink))
}

/// The relay's settings: poll every [`interval_secs`], and the crate's defaults for the rest (100 events a claim, ten
/// attempts, a 30-second publish limit, a claim lost after five minutes, every topic in order per key).
#[must_use]
pub fn options() -> OutboxOptions {
    OutboxOptions {
        poll_interval: Duration::from_secs(interval_secs()),
        ..OutboxOptions::default()
    }
}

/// The code an attempt keeps when a sink fails. The sink's own text goes to the log only.
pub const SINK_UNAVAILABLE: &str = "sink_unavailable";

/// Publish one claimed event through `sink`. Every sink error is an outage (see the module docs).
async fn publish(sink: Arc<dyn EventSink>, event: axa::outbox::Claimed) -> Result<(), Failure> {
    sink.send(&event.topic, &event.key, &event.payload)
        .await
        .map_err(|err| {
            tracing::warn!(error = %err, event_id = %event.event_id, topic = %event.topic, "relay: the sink failed");
            Failure::unavailable(SINK_UNAVAILABLE)
        })
}

/// Tells a running relay to stop: it finishes the publish in hand and puts the rest of its batch back.
static STOP: OnceLock<watch::Sender<bool>> = OnceLock::new();

/// Join handle of the spawned relay task so shutdown can await a clean drain.
static HANDLE: OnceLock<std::sync::Mutex<Option<tokio::task::JoinHandle<()>>>> = OnceLock::new();

/// Stop the relay, if one was started. Called on shutdown.
pub fn stop() {
    if let Some(stop) = STOP.get() {
        let _ = stop.send(true);
    }
}

/// Signal the relay to stop and wait (up to 10 seconds) for the in-flight publish to drain cleanly.
pub async fn stop_and_wait() {
    stop();
    let handle = HANDLE
        .get()
        .and_then(|slot| slot.lock().ok().and_then(|mut g| g.take()));
    if let Some(handle) = handle
        && tokio::time::timeout(Duration::from_secs(10), handle)
            .await
            .is_err()
    {
        tracing::warn!("relay: shutdown drain timed out after 10s");
    }
}

/// Relay `outbox` through `sink` until `stopped` turns `true`.
pub async fn run(outbox: Outbox, sink: Arc<dyn EventSink>, stopped: watch::Receiver<bool>) {
    let counting = tokio::spawn(count(outbox.clone(), stopped.clone(), STATS_EVERY));
    outbox
        .run(
            decide::deliver_all,
            move |event| publish(sink.clone(), event),
            record::nothing,
            stopped,
        )
        .await;
    let _ = counting.await;
}

/// How often a running relay reads the outbox's counts into `/metrics.prom`.
pub const STATS_EVERY: Duration = Duration::from_secs(30);

/// Read the outbox's counts every `every` and publish them ([`crate::metrics::Metrics::publish_outbox`]), until
/// stopped. A failed read is logged and skipped, so the last refresh goes stale and says so.
pub async fn count(outbox: Outbox, mut stopped: watch::Receiver<bool>, every: Duration) {
    loop {
        match outbox.stats().await {
            Ok(stats) => crate::metrics::Metrics::with(|m| {
                m.publish_outbox(
                    crate::metrics::OutboxCounts {
                        pending: stats.pending,
                        claimed: stats.claimed,
                        held: stats.held,
                        failed: stats.failed,
                        tampered: stats.tampered,
                        oldest_owed_seconds: stats.oldest.map(|d| d.as_secs_f64()),
                    },
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map_or(0.0, |d| d.as_secs_f64()),
                );
            }),
            Err(err) => tracing::warn!(error = %err, "relay: cannot read the outbox's counts"),
        }
        tokio::select! {
            () = tokio::time::sleep(every) => {}
            _ = stopped.wait_for(|stop| *stop) => return,
        }
    }
}

/// Connect to the outbox's record, which the migrations made, retrying while the database is down until stopped.
async fn connect(uri: &str, stopped: &mut watch::Receiver<bool>) -> Option<Outbox> {
    loop {
        if *stopped.borrow() {
            return None;
        }
        match Outbox::connect_existing(uri, options()).await {
            Ok(outbox) => return Some(outbox),
            Err(err) => {
                tracing::warn!(error = %err, "relay: cannot reach the outbox; retrying");
                tokio::select! {
                    () = tokio::time::sleep(Duration::from_secs(5)) => {}
                    _ = stopped.wait_for(|stop| *stop) => return None,
                }
            }
        }
    }
}

/// Whether [`spawn`] starts the relay.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Start {
    /// The transport is not `outbox`, or the relay is turned off: nothing to do.
    Off,
    /// A Fluvio endpoint is set but this binary has no `fluvio` feature: refuse rather than mark rows published to a
    /// logging sink.
    RefuseNoFluvio,
    /// Start it.
    Run,
}

/// The decision behind [`spawn`], from what it reads: the transport, the relay switch, the Fluvio endpoint (if set) and
/// whether the binary was built with `fluvio`.
#[must_use]
pub const fn start_decision(
    outbox_transport: bool,
    enabled: bool,
    fluvio_endpoint: Option<&str>,
    fluvio_built: bool,
) -> Start {
    if !outbox_transport || !enabled {
        Start::Off
    } else if fluvio_endpoint.is_some() && !fluvio_built {
        Start::RefuseNoFluvio
    } else {
        Start::Run
    }
}

/// `primary`, with webhook delivery beside it when `targets` names any. Webhooks are signed, so with no integrity-MAC
/// key (`mac_enabled` false) they do not start, which is logged at `error`, and the primary runs alone. `webhooks`
/// builds the webhook sink from the targets.
pub fn with_webhooks(
    primary: Box<dyn EventSink>,
    targets: Vec<crate::webhooks::WebhookTarget>,
    mac_enabled: bool,
    webhooks: impl FnOnce(Vec<crate::webhooks::WebhookTarget>) -> Box<dyn EventSink>,
) -> Box<dyn EventSink> {
    if targets.is_empty() {
        primary
    } else if mac_enabled {
        Box::new(CompositeSink::new(primary, vec![webhooks(targets)]))
    } else {
        tracing::error!(
            targets = targets.len(),
            "{} names webhook target(s) but no integrity-MAC key is configured \
             ({}/{}); webhook delivery will NOT start (an unsigned webhook is a \
             different, unauthenticated feature — see agents/share/event-bus.md §12); \
             the primary relay sink is unaffected",
            crate::webhooks::WEBHOOKS_ENV,
            crate::compliance::mac::KEY_ENV,
            crate::compliance::mac::KEY_FILE_ENV,
        );
        primary
    }
}

/// Spawn the background relay loop if (and only if) the transport is
/// `outbox` and [`relay_enabled`]. A no-op otherwise — so with the default
/// `memory` transport this never starts, keeping behaviour unchanged.
///
/// Sink selection: no `PROJECT_PORTFOLIO_MANAGEMENT_FLUVIO_ENDPOINT` ⇒
/// [`LoggingSink`]. An endpoint configured **without** the `fluvio` cargo
/// feature is a clean refusal to start the relay at all (logged at
/// `error`) rather than a silent `LoggingSink` fallback — see
/// `build_sink`'s doc comment in this file for why a fallback here would
/// be worse than not running.
///
/// **Webhook fan-out** ([`crate::webhooks`], §12): when
/// `PROJECT_PORTFOLIO_MANAGEMENT_WEBHOOKS[_FILE]` names at least one
/// target, the primary sink above is wrapped in a [`CompositeSink`] with
/// a [`crate::webhooks::WebhookSink`] secondary — unless no integrity-MAC
/// key is configured, in which case webhook delivery refuses to start
/// (logged `error`) rather than send unsigned deliveries; the primary
/// relay still starts either way.
pub fn spawn(ctx: &axa::AppContext) {
    let endpoint = fluvio_endpoint();
    match start_decision(
        crate::streaming::transport().is_outbox(),
        relay_enabled(),
        endpoint.as_deref(),
        cfg!(feature = "fluvio"),
    ) {
        Start::Off => return,
        Start::Run => {}
        Start::RefuseNoFluvio => {
            tracing::error!(
                "PROJECT_PORTFOLIO_MANAGEMENT_FLUVIO_ENDPOINT is set but this binary was built \
             without the `fluvio` cargo feature; the relay will NOT start — rebuild with \
             `--features fluvio` (falling back to the logging sink would mark outbox rows \
             published without ever reaching a real broker)"
            );
            return;
        }
    }
    // Only a configured broker is reached, so only then is its TLS decided (spec PQC-12).
    let tls = match endpoint {
        None => FluvioTls::Off,
        Some(_) => match fluvio_tls(
            |name| std::env::var(name).ok(),
            !crate::app::opts_out_of_guards(&ctx.environment),
        ) {
            Ok(tls) => tls,
            Err(reason) => {
                tracing::error!("{reason}; the relay will NOT start");
                return;
            }
        },
    };
    if tls == FluvioTls::Anonymous {
        tracing::warn!(
            "the Fluvio broker is reached over TLS without checking its certificate ({FLUVIO_TLS_ENV}=anonymous)"
        );
    }
    let interval = interval_secs();
    if retired_retention_is_set() {
        tracing::warn!(
            setting = RETIRED_RETENTION_SETTING,
            "this setting no longer deletes anything: every event is kept as a record (axa-outbox 0.2); unset it"
        );
    }
    let webhook_targets = crate::webhooks::targets();
    tracing::info!(
        interval_secs = interval,
        fluvio_endpoint = endpoint.as_deref().unwrap_or("(none — LoggingSink)"),
        webhook_targets = webhook_targets.len(),
        "starting the outbox relay"
    );
    let (stop, mut stopped) = watch::channel(false);
    if STOP.set(stop).is_err() {
        tracing::error!("the event-outbox relay was already started; not starting a second");
        return;
    }
    let uri = ctx.config.database.uri.clone();
    let ctx = ctx.clone();
    let handle = tokio::spawn(async move {
        let Some(outbox) = connect(&uri, &mut stopped).await else {
            return;
        };
        let Some(primary) = build_sink(endpoint.as_deref(), tls, &mut stopped).await else {
            return;
        };
        let sink = with_webhooks(
            primary,
            webhook_targets,
            crate::compliance::mac::is_enabled(),
            |targets| Box::new(crate::webhooks::WebhookSink::new(targets, ctx)),
        );
        run(outbox, Arc::from(sink), stopped).await;
    });
    let _ = HANDLE.set(std::sync::Mutex::new(Some(handle)));
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    fn settings<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
        move |name| {
            pairs
                .iter()
                .find(|(k, _)| *k == name)
                .map(|(_, v)| (*v).to_string())
        }
    }

    #[test]
    fn a_plaintext_broker_is_refused_outside_development_unless_allowed() {
        assert_eq!(fluvio_tls(settings(&[]), false), Ok(FluvioTls::Off));
        assert_eq!(
            fluvio_tls(settings(&[(FLUVIO_TLS_ENV, "off")]), false),
            Ok(FluvioTls::Off)
        );
        for set in [
            &[][..],
            &[(FLUVIO_TLS_ENV, "off")][..],
            &[(FLUVIO_ALLOW_PLAINTEXT_ENV, "0")][..],
        ] {
            let refused =
                fluvio_tls(settings(set), true).expect_err("plaintext outside development");
            assert!(refused.contains(FLUVIO_ALLOW_PLAINTEXT_ENV), "{refused}");
        }
        assert_eq!(
            fluvio_tls(settings(&[(FLUVIO_ALLOW_PLAINTEXT_ENV, "1")]), true),
            Ok(FluvioTls::Off)
        );
    }

    #[test]
    fn verified_tls_names_each_missing_file_and_anonymous_needs_none() {
        assert_eq!(
            fluvio_tls(settings(&[(FLUVIO_TLS_ENV, " Anonymous ")]), true),
            Ok(FluvioTls::Anonymous)
        );
        let all = [
            (FLUVIO_TLS_ENV, "verified"),
            (FLUVIO_TLS_DOMAIN_ENV, "broker.example"),
            (FLUVIO_TLS_CA_CERT_ENV, "/tls/ca.pem"),
            (FLUVIO_TLS_CERT_ENV, "/tls/client.pem"),
            (FLUVIO_TLS_KEY_ENV, "/tls/client.key"),
        ];
        assert_eq!(
            fluvio_tls(settings(&all), true),
            Ok(FluvioTls::Verified {
                domain: "broker.example".into(),
                ca_cert: "/tls/ca.pem".into(),
                cert: "/tls/client.pem".into(),
                key: "/tls/client.key".into(),
            })
        );
        for missing in 1..all.len() {
            let some: Vec<_> = all
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != missing)
                .map(|(_, p)| *p)
                .collect();
            let refused = fluvio_tls(settings(&some), true).expect_err("a missing file setting");
            assert!(refused.contains(all[missing].0), "{refused}");
        }
        let unknown = fluvio_tls(settings(&[(FLUVIO_TLS_ENV, "yes")]), false).expect_err("unknown");
        assert!(unknown.contains("verified"), "{unknown}");
    }

    /// A capturing sink for tests: records every `(entity, key)` sent.
    struct CapturingSink(Mutex<Vec<(String, String)>>);

    struct FailingSink;

    #[async_trait::async_trait]
    impl EventSink for FailingSink {
        async fn send(
            &self,
            _entity: &str,
            _key: &str,
            _payload: &serde_json::Value,
        ) -> Result<(), SinkError> {
            Err(std::io::Error::other("sink failed").into())
        }
    }

    #[async_trait::async_trait]
    impl EventSink for CapturingSink {
        async fn send(
            &self,
            entity: &str,
            key: &str,
            _payload: &serde_json::Value,
        ) -> Result<(), SinkError> {
            self.0
                .lock()
                .unwrap()
                .push((entity.to_string(), key.to_string()));
            Ok(())
        }
    }

    #[test]
    fn the_relay_starts_only_on_the_outbox_transport_when_enabled_and_buildable() {
        assert_eq!(start_decision(false, true, None, true), Start::Off);
        assert_eq!(
            start_decision(true, false, Some("fluvio:9003"), false),
            Start::Off
        );
        assert_eq!(start_decision(true, true, None, false), Start::Run);
        assert_eq!(
            start_decision(true, true, Some("fluvio:9003"), true),
            Start::Run
        );
        assert_eq!(
            start_decision(true, true, Some("fluvio:9003"), false),
            Start::RefuseNoFluvio
        );
    }

    #[tokio::test]
    async fn webhooks_join_the_primary_only_when_named_and_signed() {
        let target: crate::webhooks::WebhookTarget =
            serde_json::from_value(serde_json::json!({"url": "https://example.invalid/hook"}))
                .unwrap();
        let primary = Arc::new(Mutex::new(Vec::new()));
        let secondary = Arc::new(Mutex::new(Vec::new()));
        let capture = |into: &Arc<Mutex<Vec<(String, String)>>>| -> Box<dyn EventSink> {
            Box::new(Shared(into.clone()))
        };
        let sent = |sink: Box<dyn EventSink>| async move {
            sink.send("plan", "p-1", &serde_json::json!({}))
                .await
                .unwrap();
        };

        // No targets: the primary alone, and the webhook sink is never built.
        sent(with_webhooks(
            capture(&primary),
            vec![],
            true,
            |_| unreachable!(),
        ))
        .await;
        // Targets but no MAC key: still the primary alone.
        sent(with_webhooks(
            capture(&primary),
            vec![target.clone()],
            false,
            |_| unreachable!(),
        ))
        .await;
        assert_eq!(primary.lock().unwrap().len(), 2);
        assert!(secondary.lock().unwrap().is_empty());

        // Targets and a key: both sinks get the event, and the builder is handed the targets.
        let sink = with_webhooks(capture(&primary), vec![target.clone()], true, |targets| {
            assert_eq!(targets, vec![target.clone()]);
            capture(&secondary)
        });
        sent(sink).await;
        assert_eq!(primary.lock().unwrap().len(), 3);
        assert_eq!(secondary.lock().unwrap().len(), 1);
    }

    /// A sink that records into a shared list, so a test can read it after the sink is moved.
    struct Shared(Arc<Mutex<Vec<(String, String)>>>);

    #[async_trait::async_trait]
    impl EventSink for Shared {
        async fn send(
            &self,
            entity: &str,
            key: &str,
            _payload: &serde_json::Value,
        ) -> Result<(), SinkError> {
            self.0
                .lock()
                .unwrap()
                .push((entity.to_string(), key.to_string()));
            Ok(())
        }
    }

    /// The logging sink never fails (async smoke over a tiny runtime).
    #[test]
    fn logging_sink_sends_ok() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        let out = rt.block_on(async {
            LoggingSink
                .send("plan", "pid-1", &serde_json::json!({"kind": "created"}))
                .await
        });
        assert!(out.is_ok());
    }

    /// A capturing sink records what it is handed (pins the send contract
    /// the DB-gated drain test relies on).
    #[test]
    fn capturing_sink_records_entity_and_key() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        let sink = CapturingSink(Mutex::new(Vec::new()));
        rt.block_on(async {
            sink.send("plan", "pid-9", &serde_json::json!({}))
                .await
                .unwrap();
        });
        assert_eq!(
            sink.0.lock().unwrap().as_slice(),
            &[("plan".to_string(), "pid-9".to_string())]
        );
    }

    /// Config parsers: relay off by default; interval floors at 1 (env-independent defaults, since env may be unset).
    #[test]
    fn config_defaults_are_safe() {
        // These read process env; with the vars unset (the CI default) the
        // documented defaults apply.
        if std::env::var("PROJECT_PORTFOLIO_MANAGEMENT_EVENT_RELAY").is_err() {
            assert!(!relay_enabled());
        }
        if std::env::var("PROJECT_PORTFOLIO_MANAGEMENT_EVENT_RELAY_INTERVAL_SECS").is_err() {
            assert_eq!(interval_secs(), 5);
        }
        if std::env::var_os(RETIRED_RETENTION_SETTING).is_none() {
            assert!(!retired_retention_is_set());
        }
    }

    #[tokio::test]
    async fn composite_requires_the_primary_but_ignores_secondary_failures() {
        struct SharedCapture(Arc<Mutex<Vec<(String, String)>>>);
        #[async_trait::async_trait]
        impl EventSink for SharedCapture {
            async fn send(
                &self,
                entity: &str,
                key: &str,
                _: &serde_json::Value,
            ) -> Result<(), SinkError> {
                self.0
                    .lock()
                    .unwrap()
                    .push((entity.to_string(), key.to_string()));
                Ok(())
            }
        }

        let captured = Arc::new(Mutex::new(Vec::new()));
        let sink = CompositeSink::new(
            Box::new(SharedCapture(captured.clone())),
            vec![Box::new(FailingSink), Box::new(LoggingSink)],
        );
        sink.send("plan", "p-1", &serde_json::json!({"kind":"updated"}))
            .await
            .unwrap();
        assert_eq!(captured.lock().unwrap().len(), 1);

        let failed = CompositeSink::new(
            Box::new(FailingSink),
            vec![Box::new(SharedCapture(captured.clone()))],
        );
        assert!(
            failed
                .send("plan", "p-2", &serde_json::json!({}))
                .await
                .is_err()
        );
        assert_eq!(
            captured.lock().unwrap().len(),
            1,
            "a secondary is not called after primary failure"
        );
    }

    #[tokio::test]
    async fn no_fluvio_build_uses_the_logging_sink_and_options_keep_the_defaults() {
        let (_tx, mut stopped) = watch::channel(false);
        let sink = build_sink(None, FluvioTls::Off, &mut stopped)
            .await
            .unwrap();
        sink.send("plan", "p", &serde_json::json!({}))
            .await
            .unwrap();
        let (_tx_stopped, mut already_stopped) = watch::channel(true);
        assert!(
            build_sink(None, FluvioTls::Off, &mut already_stopped)
                .await
                .is_none()
        );
        let configured = options();
        assert!(configured.poll_interval >= Duration::from_secs(1));
    }

    #[test]
    fn environment_selectors_are_exercised_in_child_processes() {
        const NAME: &str = "relay::tests::environment_selectors_are_exercised_in_child_processes";
        if let Ok(case) = std::env::var("PPM_RELAY_TEST_CASE") {
            match case.as_str() {
                "truthy" => {
                    assert!(relay_enabled());
                    assert_eq!(interval_secs(), 1);
                    assert!(retired_retention_is_set());
                    assert_eq!(fluvio_endpoint().as_deref(), Some("broker:9003"));
                    assert_eq!(event_topic(), "custom.events");
                }
                "invalid" => {
                    assert!(!relay_enabled());
                    assert_eq!(interval_secs(), 5);
                    assert_eq!(fluvio_endpoint(), None);
                    assert_eq!(event_topic(), "mxi.plan.events");
                }
                _ => unreachable!(),
            }
            return;
        }

        let executable = std::env::current_exe().unwrap();
        for case in ["truthy", "invalid"] {
            let mut child = std::process::Command::new(&executable);
            child
                .arg("--exact")
                .arg(NAME)
                .arg("--nocapture")
                .env("PPM_RELAY_TEST_CASE", case)
                .env_remove("PROJECT_PORTFOLIO_MANAGEMENT_EVENT_RELAY")
                .env_remove("PROJECT_PORTFOLIO_MANAGEMENT_EVENT_RELAY_INTERVAL_SECS")
                .env_remove(RETIRED_RETENTION_SETTING)
                .env_remove("PROJECT_PORTFOLIO_MANAGEMENT_FLUVIO_ENDPOINT")
                .env_remove("PROJECT_PORTFOLIO_MANAGEMENT_EVENT_TOPIC");
            if case == "truthy" {
                child
                    .env("PROJECT_PORTFOLIO_MANAGEMENT_EVENT_RELAY", " YES ")
                    .env(
                        "PROJECT_PORTFOLIO_MANAGEMENT_EVENT_RELAY_INTERVAL_SECS",
                        "0",
                    )
                    .env(RETIRED_RETENTION_SETTING, "30")
                    .env(
                        "PROJECT_PORTFOLIO_MANAGEMENT_FLUVIO_ENDPOINT",
                        "broker:9003",
                    )
                    .env("PROJECT_PORTFOLIO_MANAGEMENT_EVENT_TOPIC", "custom.events");
            } else {
                child
                    .env("PROJECT_PORTFOLIO_MANAGEMENT_EVENT_RELAY", "maybe")
                    .env(
                        "PROJECT_PORTFOLIO_MANAGEMENT_EVENT_RELAY_INTERVAL_SECS",
                        "bad",
                    )
                    .env("PROJECT_PORTFOLIO_MANAGEMENT_FLUVIO_ENDPOINT", "  ")
                    .env("PROJECT_PORTFOLIO_MANAGEMENT_EVENT_TOPIC", " ");
            }
            assert!(child.status().unwrap().success(), "relay child {case}");
        }
    }

    #[tokio::test]
    async fn webhook_wrapping_refuses_unsigned_and_run_stops_cleanly() {
        let targets = vec![crate::webhooks::WebhookTarget {
            url: "https://example.com/hook".to_string(),
            kinds: None,
            format: crate::webhooks::WebhookFormat::Native,
        }];
        let sink = with_webhooks(Box::new(LoggingSink), targets, false, |_| {
            panic!("must not build unsigned webhook sink")
        });
        sink.send("plan", "k", &serde_json::json!({}))
            .await
            .unwrap();

        let pool = sqlx::postgres::PgPoolOptions::new()
            .acquire_timeout(Duration::from_millis(50))
            .connect_lazy("postgres://nobody:nothing@127.0.0.1:1/none")
            .unwrap();
        let env = axa::Environment::Test;
        let cfg = axa::config::Config::from_env(&env, &axa::config::Defaults::default()).unwrap();
        let ctx = axa::AppContext::new(env, pool, cfg);
        spawn(&ctx);
        stop();
        stop_and_wait().await;
        let (_tx, mut stopped) = watch::channel(true);
        assert!(
            connect("postgres://nobody:nothing@127.0.0.1:1/none", &mut stopped)
                .await
                .is_none()
        );
    }

    #[tokio::test]
    async fn publish_forwards_to_sink_and_maps_errors_to_sink_unavailable() {
        struct PayloadCapture(Arc<Mutex<Vec<(String, String, serde_json::Value)>>>);
        #[async_trait::async_trait]
        impl EventSink for PayloadCapture {
            async fn send(
                &self,
                entity: &str,
                key: &str,
                payload: &serde_json::Value,
            ) -> Result<(), SinkError> {
                self.0
                    .lock()
                    .unwrap()
                    .push((entity.to_string(), key.to_string(), payload.clone()));
                Ok(())
            }
        }

        let captured = Arc::new(Mutex::new(Vec::new()));
        let expected_payload = serde_json::json!({"event_type": "plan.created"});
        let event = axa::outbox::Claimed {
            id: 7,
            attempts: 1,
            event_id: uuid::Uuid::new_v4(),
            topic: "plan".to_string(),
            kind: "plan.created".to_string(),
            key: "plan-123".to_string(),
            tenant: None,
            payload: expected_payload.clone(),
            relay: uuid::Uuid::new_v4(),
            claim: uuid::Uuid::new_v4(),
        };
        publish(Arc::new(PayloadCapture(captured.clone())), event)
            .await
            .unwrap();
        assert_eq!(
            captured.lock().unwrap().as_slice(),
            &[("plan".to_string(), "plan-123".to_string(), expected_payload)]
        );

        let failing_event = axa::outbox::Claimed {
            id: 8,
            attempts: 1,
            event_id: uuid::Uuid::new_v4(),
            topic: "plan".to_string(),
            kind: "plan.updated".to_string(),
            key: "plan-456".to_string(),
            tenant: None,
            payload: serde_json::json!({"event_type": "plan.updated"}),
            relay: uuid::Uuid::new_v4(),
            claim: uuid::Uuid::new_v4(),
        };
        let err = publish(Arc::new(FailingSink), failing_event)
            .await
            .expect_err("sink failure must map to Failure::unavailable");
        let debug = format!("{err:?}");
        assert!(debug.contains("Unavailable"), "{debug}");
        assert!(debug.contains(SINK_UNAVAILABLE), "{debug}");
        assert!(
            !debug.contains("sink failed"),
            "broker error text must not leak into attempt reason: {debug}"
        );
    }

    #[tokio::test]
    async fn spawn_paths_are_exercised_in_fresh_child_processes() {
        const NAME: &str = "relay::tests::spawn_paths_are_exercised_in_fresh_child_processes";
        if let Ok(case) = std::env::var("PPM_RELAY_SPAWN_CASE") {
            let dead_uri = "postgres://nobody:nothing@127.0.0.1:1/none";
            let pool = sqlx::postgres::PgPoolOptions::new()
                .acquire_timeout(Duration::from_millis(50))
                .connect_lazy(dead_uri)
                .unwrap();
            let env = axa::Environment::Test;
            let mut cfg =
                axa::config::Config::from_env(&env, &axa::config::Defaults::default()).unwrap();
            // Invalid URI fails `Outbox::connect_existing` immediately without touching any DB or waiting 30s on sqlx.
            cfg.database.uri = "not-a-postgres-uri".to_string();
            let ctx = axa::AppContext::new(env, pool, cfg);
            match case.as_str() {
                "refuse_no_fluvio" => {
                    spawn(&ctx);
                    if cfg!(feature = "fluvio") {
                        assert!(
                            STOP.get().is_some(),
                            "relay with fluvio feature starts when endpoint is set"
                        );
                        stop_and_wait().await;
                        assert_eq!(STOP.get().unwrap().receiver_count(), 0);
                    } else {
                        assert!(
                            STOP.get().is_none(),
                            "relay must refuse to start without fluvio feature"
                        );
                        stop_and_wait().await;
                    }
                }
                "start_and_drain" => {
                    spawn(&ctx);
                    let tx = STOP.get().expect("relay should register stop channel");
                    assert_eq!(tx.receiver_count(), 1);
                    // A second spawn must refuse to start a duplicate relay.
                    spawn(&ctx);
                    assert_eq!(
                        tx.receiver_count(),
                        1,
                        "duplicate spawn must not register a second receiver"
                    );
                    tokio::task::yield_now().await;
                    stop_and_wait().await;
                    assert_eq!(
                        tx.receiver_count(),
                        0,
                        "stop_and_wait must wait until the spawned relay task exits"
                    );
                    assert!(
                        HANDLE
                            .get()
                            .is_some_and(|slot| slot.lock().is_ok_and(|g| g.is_none())),
                        "stop_and_wait must take the task handle"
                    );
                }
                _ => unreachable!(),
            }
            return;
        }

        let executable = std::env::current_exe().unwrap();
        for case in ["refuse_no_fluvio", "start_and_drain"] {
            let mut child = std::process::Command::new(&executable);
            child
                .arg("--exact")
                .arg(NAME)
                .arg("--nocapture")
                .env("PPM_RELAY_SPAWN_CASE", case)
                .env("PROJECT_PORTFOLIO_MANAGEMENT_EVENT_TRANSPORT", "outbox")
                .env("PROJECT_PORTFOLIO_MANAGEMENT_EVENT_RELAY", "1")
                .env_remove("DB_URL")
                .env_remove("DB_URL_FILE")
                .env_remove("PROJECT_PORTFOLIO_MANAGEMENT_FLUVIO_ENDPOINT")
                .env_remove("PROJECT_PORTFOLIO_MANAGEMENT_EVENT_RELAY_INTERVAL_SECS")
                .env_remove("PROJECT_PORTFOLIO_MANAGEMENT_WEBHOOKS")
                .env_remove("PROJECT_PORTFOLIO_MANAGEMENT_WEBHOOKS_FILE")
                .env_remove(FLUVIO_TLS_ENV)
                .env_remove(FLUVIO_ALLOW_PLAINTEXT_ENV)
                .env_remove(RETIRED_RETENTION_SETTING);
            if case == "refuse_no_fluvio" {
                child.env(
                    "PROJECT_PORTFOLIO_MANAGEMENT_FLUVIO_ENDPOINT",
                    "127.0.0.1:9003",
                );
            } else {
                child.env(RETIRED_RETENTION_SETTING, "30");
            }
            assert!(
                child.status().unwrap().success(),
                "relay spawn child {case}"
            );
        }
    }
}
