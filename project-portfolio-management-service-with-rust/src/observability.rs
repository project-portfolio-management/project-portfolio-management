//! Observability bootstrap: structured logging **and real OpenTelemetry
//! OTLP export** (repo `tasks.md` PRO-H12, slice 7 of 7 — the last).
//!
//! Ported from [`case-service`]'s `src/observability.rs` (slice 6) —
//! itself a port of [`care-pathway-service`]'s (slice 5), itself
//! [`organization-service`]'s (slice 4), itself [`course-service`]'s,
//! itself [`person-service`]'s, itself [`link-graph-service`]'s, the
//! family's first working OTLP pipeline
//! (`agents/share/rust-tracing-opentelemetry-stack.md`). This crate
//! carried **no** `src/observability` module at all before this change,
//! and is the **fourth and last of the four conventional registries**
//! (organization, care-pathway, case, portfolio — `src/controllers/`,
//! not `src/api/rest/`) to carry it: the other three each found exactly
//! one router-construction surface, and that shape is confirmed here
//! too, not assumed (see "What differs from the person-style ports"
//! below) — the last of PRO-H12's seven slices.
//!
//! [`case-service`]: https://github.com/sixarm/main-x-service/tree/main/case/case-service-with-axum
//! [`care-pathway-service`]: https://github.com/sixarm/main-x-service/tree/main/care-pathway/care-pathway-service-with-axum
//! [`organization-service`]: https://github.com/sixarm/main-x-service/tree/main/organization/organization-service-with-axum
//! [`course-service`]: https://github.com/sixarm/main-x-service/tree/main/course/course-service-with-axum
//! [`person-service`]: https://github.com/sixarm/main-x-service/tree/main/person/person-service-with-axum
//! [`link-graph-service`]: https://github.com/sixarm/main-x-service/tree/main/link/link-graph-service-with-axum
//!
//! ## What it installs
//!
//! `init` builds one `Resource` (`service.name` + `service.version`,
//! plus whatever the SDK's own detectors add) and hangs three things off it:
//!
//! 1. a `tracing-subscriber` **fmt layer** in the format axa's own config
//!    asks for, filtered by axa's own `EnvFilter` policy (so `RUST_LOG`
//!    and the `logger:` config block keep working exactly as before);
//! 2. a [`tracing_opentelemetry`] **bridge layer** over an OTLP/gRPC
//!    `SdkTracerProvider`, so every `tracing` span becomes an exported
//!    `OTel` span;
//! 3. an OTLP/gRPC `SdkMeterProvider` set as the global meter provider,
//!    read periodically, feeding `http_metrics`.
//!
//! Local logs and remote export are **both** active — not either/or.
//!
//! ## Configuration
//!
//! | Variable | Default | Effect |
//! |---|---|---|
//! | `RUST_LOG` | axa's whitelist at the configured level | `EnvFilter` directive |
//! | `OTLP_SERVICE_NAME` | `project-portfolio-management-service` | `service.name` resource attribute |
//! | `OTLP_ENDPOINT` | `http://localhost:4317` | OTLP/gRPC collector endpoint |
//!
//! These three variables are **deliberately not
//! `PROJECT_PORTFOLIO_MANAGEMENT_`-prefixed**, matching every other
//! crate that carries this pipeline and
//! `agents/share/rust-tracing-opentelemetry-stack.md`'s "Configuration"
//! table verbatim — unlike the per-service `<ENTITY>_REQUIRE_AUTH`
//! activation-flag convention, OTLP export has no such flag (see below)
//! and the shared doc fixes one family-wide variable name rather than a
//! `<ENTITY>_`-prefixed one per crate.
//!
//! The defaults are the shared doc's, which means export is **on by
//! default** — there is no `<ENTITY>_…`-style activation flag, deliberately.
//! Setting `OTLP_ENDPOINT` to the **empty string** disables export and
//! leaves only local logging; that is the one escape hatch, and it is a
//! value of the documented variable rather than a new one.
//!
//! `RUST_LOG` is **not** only a log-verbosity knob once the bridge layer is
//! installed: the filter sits above both sinks, so it also decides what is
//! exported. axa's default is a module whitelist, which keeps the trace
//! stream to this service's own spans; a blanket `RUST_LOG=trace` would ship
//! every internal `h2` / `hyper` / `sqlx` span to the collector as well.
//! That is a volume problem, not a correctness one, but it is worth knowing
//! before turning the dial during an incident.
//!
//! ## Why booting without a collector is safe
//!
//! Verified against the SDK version pinned here, not assumed:
//!
//! - the tonic channel is built with `connect_lazy()`, so **nothing dials
//!   the collector during boot** — `build_span_exporter` cannot block or
//!   fail on an unreachable endpoint;
//! - the batch span processor and the periodic metric reader each own a
//!   dedicated OS thread, so a stalled export never occupies a Tokio worker;
//! - a full span queue **drops**, it does not block the emitting request.
//!
//! A service with no collector therefore starts, serves, and shuts down
//! identically — it just logs an export error every batch interval **while
//! it is actually producing spans**, which is the honest signal for
//! "someone configured an endpoint that is not there".
//!
//! ## What differs from the person-style ports
//!
//! person/worker/event/course/place/thing each carry **two**
//! router-construction surfaces (an axa-native one plus a hand-rolled
//! `create_router` used only by their own DB-gated integration tests), so
//! `trace_mw` is layered on both. This crate (conventional,
//! `src/controllers/`) has exactly **one** — `App::routes` +
//! `App::after_routes` in `src/app.rs` — confirmed by grepping `src/` and
//! `tests/` for a second `Router::new()`/`create_router`: the one hit
//! (`src/auth.rs`) is a unit test for the auth middleware itself, not an
//! app-level router, and the request-level test suites boot the real
//! `App` via axa's own testing harness rather than a second hand-rolled
//! router. `trace_mw` is therefore layered once, in `after_routes`, same
//! as organization's, care-pathway's, and case's. This crate also
//! declares no `tonic` dependency of its own (no gRPC stub —
//! `agents/share/overview.md`'s capability matrix), so the in-process
//! OTLP collector tests below need no `package = "…"` rename, exactly as
//! the other three conventional ports did not. Unlike care-pathway and
//! case, this crate carries no IEC 62304 SOUP register, so this port
//! needed no `compliance/soup.tsv` bookkeeping step.

use std::env;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use axum::{
    extract::Request,
    http::{HeaderName, HeaderValue},
    middleware::Next,
    response::Response,
};
use opentelemetry::metrics::Histogram;
use opentelemetry::trace::{TraceContextExt, TracerProvider as _};
use opentelemetry::{KeyValue, global};
use opentelemetry_otlp::{MetricExporter, SpanExporter, WithExportConfig};
use opentelemetry_sdk::Resource;
use opentelemetry_sdk::metrics::SdkMeterProvider;
use opentelemetry_sdk::trace::SdkTracerProvider;
use tracing::Instrument as _;
use tracing_opentelemetry::OpenTelemetrySpanExt;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

/// The default OTLP/gRPC collector endpoint
/// (`agents/share/rust-tracing-opentelemetry-stack.md`).
pub const DEFAULT_OTLP_ENDPOINT: &str = "http://localhost:4317";

/// The `service.name` used when `OTLP_SERVICE_NAME` is unset.
pub const DEFAULT_SERVICE_NAME: &str = "project-portfolio-management-service";

/// The boxed formatting layer type axa's
/// [`init_layer`](axa::logger::init_layer) returns, accepted by
/// `init` so the log format a deployment configured is reused verbatim
/// rather than re-derived here.
pub type FmtLayer =
    Box<dyn tracing_subscriber::Layer<tracing_subscriber::Registry> + Send + Sync + 'static>;

/// Response header carrying the W3C trace context of the request that
/// produced it, so an operator can jump straight from a response to its
/// trace ("every response carries a `traceparent` header when an OTLP
/// endpoint is configured" — the shared doc's *Where to look first*).
const TRACEPARENT: HeaderName = HeaderName::from_static("traceparent");

/// Resolved telemetry configuration (see the module docs' table).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TelemetryConfig {
    /// `service.name` resource attribute (`OTLP_SERVICE_NAME`).
    pub service_name: String,
    /// OTLP/gRPC collector endpoint (`OTLP_ENDPOINT`). `None` when the
    /// variable is set to the empty string, which disables export.
    pub endpoint: Option<String>,
}

impl TelemetryConfig {
    /// Read the configuration from the process environment.
    ///
    /// An **unset** `OTLP_ENDPOINT` means the documented default
    /// (`http://localhost:4317`), i.e. export on. An `OTLP_ENDPOINT` set to
    /// the empty string means export off — the deliberate escape hatch for
    /// a deployment (or a developer) with no collector, expressed as a
    /// value of the documented variable rather than as a second flag.
    #[must_use]
    pub fn from_env() -> Self {
        Self::resolve(
            env::var("OTLP_SERVICE_NAME").ok().as_deref(),
            env::var("OTLP_ENDPOINT").ok().as_deref(),
        )
    }

    /// The pure half of [`from_env`](Self::from_env): the same rules over
    /// explicit values.
    ///
    /// Split out so the precedence can be unit-tested without mutating the
    /// process environment — this crate is `#![forbid(unsafe_code)]`, and
    /// since Rust 2024 `env::set_var` is `unsafe`, so a test that reached
    /// for the environment could not compile here at all. That is a better
    /// constraint than it sounds: the rules are now testable in parallel,
    /// with no shared global to serialize on.
    #[must_use]
    pub fn resolve(service_name: Option<&str>, endpoint: Option<&str>) -> Self {
        let service_name = service_name
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .unwrap_or(DEFAULT_SERVICE_NAME)
            .to_string();
        let endpoint = match endpoint.map(str::trim) {
            // Set-but-empty is the documented "export off" escape hatch.
            Some("") => None,
            Some(value) => Some(value.to_string()),
            None => Some(DEFAULT_OTLP_ENDPOINT.to_string()),
        };
        Self {
            service_name,
            endpoint,
        }
    }

    /// Whether OTLP export is enabled for this configuration.
    #[must_use]
    pub fn export_enabled(&self) -> bool {
        self.endpoint.is_some()
    }

    /// The `OTel` `Resource` describing this process.
    ///
    /// Deliberately minimal: `service.name` and `service.version` on top
    /// of the SDK's default detectors (which supply the `telemetry.sdk.*`
    /// attributes and merge `OTEL_RESOURCE_ATTRIBUTES`).
    /// `service.instance.id` is **not** set —
    /// a per-boot random id would make every restart look like a new
    /// instance forever, and a collector or a deployment that genuinely
    /// needs one can supply it through `OTEL_RESOURCE_ATTRIBUTES`, which
    /// the SDK's default detectors already merge in.
    #[must_use]
    pub fn resource(&self) -> Resource {
        Resource::builder()
            .with_service_name(self.service_name.clone())
            .with_attributes([KeyValue::new(
                opentelemetry_semantic_conventions::resource::SERVICE_VERSION,
                env!("CARGO_PKG_VERSION"),
            )])
            .build()
    }
}

/// Build the OTLP/gRPC **span** exporter for `endpoint`.
///
/// Non-blocking: the tonic channel underneath is created with
/// `connect_lazy()`, so this returns successfully whether or not a
/// collector is listening. That property is what makes export-on-by-default
/// safe, and it is pinned by a unit test.
///
/// # Errors
///
/// Returns the exporter builder's error if `endpoint` is not a usable URI.
pub fn build_span_exporter(
    endpoint: &str,
) -> Result<SpanExporter, opentelemetry_otlp::ExporterBuildError> {
    SpanExporter::builder()
        .with_tonic()
        .with_endpoint(endpoint)
        .with_timeout(Duration::from_secs(10))
        .build()
}

/// Build the OTLP/gRPC **metric** exporter for `endpoint`. Same laziness
/// guarantee as `build_span_exporter`.
///
/// # Errors
///
/// Returns the exporter builder's error if `endpoint` is not a usable URI.
pub fn build_metric_exporter(
    endpoint: &str,
) -> Result<MetricExporter, opentelemetry_otlp::ExporterBuildError> {
    MetricExporter::builder()
        .with_tonic()
        .with_endpoint(endpoint)
        .with_timeout(Duration::from_secs(10))
        .build()
}

/// Build a batch-exporting `SdkTracerProvider` for `config`.
///
/// Exposed (rather than kept private to `init`) so a test can drive the
/// whole pipeline — bridge layer, protobuf encoding, gRPC — against an
/// in-process collector **without** touching the global subscriber, which
/// can only be installed once per process.
///
/// # Errors
///
/// Propagates an exporter build failure.
pub fn build_tracer_provider(
    config: &TelemetryConfig,
) -> Result<Option<SdkTracerProvider>, opentelemetry_otlp::ExporterBuildError> {
    let Some(endpoint) = config.endpoint.as_deref() else {
        return Ok(None);
    };
    let exporter = build_span_exporter(endpoint)?;
    Ok(Some(
        SdkTracerProvider::builder()
            .with_resource(config.resource())
            .with_batch_exporter(exporter)
            .build(),
    ))
}

/// Build a periodically-exporting `SdkMeterProvider` for `config`.
///
/// # Errors
///
/// Propagates an exporter build failure.
pub fn build_meter_provider(
    config: &TelemetryConfig,
) -> Result<Option<SdkMeterProvider>, opentelemetry_otlp::ExporterBuildError> {
    let Some(endpoint) = config.endpoint.as_deref() else {
        return Ok(None);
    };
    let exporter = build_metric_exporter(endpoint)?;
    Ok(Some(
        SdkMeterProvider::builder()
            .with_resource(config.resource())
            .with_periodic_exporter(exporter)
            .build(),
    ))
}

/// The installed providers, held so shutdown can flush them.
///
/// Dropping this without calling [`Telemetry::shutdown`] loses whatever is
/// still queued, which is why [`crate::app::App`] holds it in a `OnceLock`
/// and shuts it down from axa's `on_shutdown` hook.
#[derive(Debug, Default)]
pub struct Telemetry {
    /// Trace exporter provider; None when OTLP export is not configured.
    tracer_provider: Option<SdkTracerProvider>,
    /// Metric exporter provider; None when OTLP export is not configured.
    meter_provider: Option<SdkMeterProvider>,
}

impl Telemetry {
    /// Whether OTLP export is actually running.
    #[must_use]
    pub fn exporting(&self) -> bool {
        self.tracer_provider.is_some()
    }

    /// Flush anything queued, without tearing the providers down.
    pub fn force_flush(&self) {
        if let Some(provider) = &self.tracer_provider {
            let _ = provider.force_flush();
        }
        if let Some(provider) = &self.meter_provider {
            let _ = provider.force_flush();
        }
    }

    /// Flush and tear down both providers. Call once, during graceful
    /// shutdown — a batch processor holds up to one scheduled delay's worth
    /// of spans, so exiting without this silently loses the last few
    /// seconds of a trace, which is exactly the window an operator looking
    /// at a crash cares about.
    pub fn shutdown(&self) {
        if let Some(provider) = &self.tracer_provider
            && let Err(error) = provider.shutdown()
        {
            tracing::warn!(%error, "tracer provider shutdown failed");
        }
        if let Some(provider) = &self.meter_provider
            && let Err(error) = provider.shutdown()
        {
            tracing::warn!(%error, "meter provider shutdown failed");
        }
    }
}

/// The `OpenTelemetry` crates whose own diagnostics report a failing export.
const EXPORTER_DIAGNOSTIC_TARGETS: [&str; 3] =
    ["opentelemetry", "opentelemetry_sdk", "opentelemetry-otlp"];

/// Widen `filter` so the exporter's own `warn`/`error` diagnostics are not
/// swallowed.
///
/// Found the hard way in link-graph-service, by booting that service with
/// no collector and watching **nothing** appear in the log: axa's default
/// filter is a fixed module whitelist, and `opentelemetry*` is not on it,
/// so every failed export was invisible. A silent exporter is worse than
/// no exporter — it looks like it is working.
///
/// Only applied when the filter came from that built-in whitelist. If an
/// operator set `RUST_LOG` or `logger.override_filter`, their directives are
/// left exactly as written: overriding an explicit choice to quiet these
/// targets would be the same class of surprise in the other direction.
#[must_use]
pub fn with_exporter_diagnostics(
    filter: tracing_subscriber::EnvFilter,
    operator_supplied: bool,
) -> tracing_subscriber::EnvFilter {
    if operator_supplied {
        return filter;
    }
    EXPORTER_DIAGNOSTIC_TARGETS
        .iter()
        .fold(filter, |filter, target| {
            match format!("{target}=warn").parse() {
                Ok(directive) => filter.add_directive(directive),
                Err(_) => filter,
            }
        })
}

/// Install process-wide logging plus OTLP export.
///
/// `env_filter` and `fmt_layer` come from axa (`logger::init_env_filter`
/// and `logger::init_layer`), so overriding axa's logger does not quietly
/// change the filter policy or the log format a deployment already
/// configured — the *only* difference from axa's own `logger::init` is the
/// extra OpenTelemetry layer.
///
/// Must be called exactly once: the global `tracing` subscriber can only be
/// set a single time per process.
///
/// # Errors
///
/// Returns an error if an exporter cannot be built. A collector being
/// unreachable is **not** such an error — see the module docs.
pub fn init(
    config: &TelemetryConfig,
    env_filter: tracing_subscriber::EnvFilter,
    fmt_layer: Option<FmtLayer>,
) -> Result<Telemetry, opentelemetry_otlp::ExporterBuildError> {
    let tracer_provider = build_tracer_provider(config)?;
    let meter_provider = build_meter_provider(config)?;

    let otel_layer = tracer_provider.as_ref().map(|provider| {
        tracing_opentelemetry::layer().with_tracer(provider.tracer(config.service_name.clone()))
    });

    // Layer order matches axa's own `logger::init`: sinks first, the
    // `EnvFilter` last, so it filters everything beneath it.
    tracing_subscriber::registry()
        .with(fmt_layer)
        .with(otel_layer)
        .with(env_filter)
        .init();

    if let Some(provider) = &tracer_provider {
        global::set_tracer_provider(provider.clone());
    }
    if let Some(provider) = &meter_provider {
        global::set_meter_provider(provider.clone());
    }

    Ok(Telemetry {
        tracer_provider,
        meter_provider,
    })
}

/// The HTTP server instruments, registered against the global meter
/// provider on first use.
struct HttpMetrics {
    /// Inbound request duration histogram, recorded in seconds (`http.server.request.duration`).
    duration: Histogram<f64>,
}

/// Lazily register and return the process-wide HTTP instruments; the first call binds them to whichever meter provider is then global.
fn http_metrics() -> &'static HttpMetrics {
    static METRICS: OnceLock<HttpMetrics> = OnceLock::new();
    METRICS.get_or_init(|| {
        let meter = global::meter("project-portfolio-management-service");
        HttpMetrics {
            duration: meter
                .f64_histogram("http.server.request.duration")
                .with_description("Duration of inbound HTTP requests.")
                .with_unit("s")
                .build(),
        }
    })
}

/// Per-request tracing + metrics middleware.
///
/// Opens one `tracing` span per request (which the bridge layer turns into
/// an exported `OTel` span), records the request duration on the
/// `http.server.request.duration` histogram, and stamps the W3C
/// `traceparent` of the request's span onto the response.
///
/// The route is **not** used as a metric attribute: this service's paths
/// embed record UUIDs (`/api/plans/{pid}`, `/api/plans/{pid}/tasks/{t_pid}`,
/// …), so a per-path label would be unbounded cardinality — the same
/// reasoning link-graph-service applied to its own `EntityRef`-shaped
/// paths, here for plain UUID path segments instead.
///
/// Wired onto `crate::app::App::after_routes` — this crate's **only**
/// router-construction surface (see the module docs' "What differs from
/// the person-style ports"), unlike the person-style crates' two.
pub async fn trace_mw(req: Request, next: Next) -> Response {
    let method = req.method().clone();
    let path = req.uri().path().to_string();
    // A fixed span name, not the semconv-preferred `{method} {route}`: a
    // `from_fn` layer runs outside routing, so no `MatchedPath` is available
    // yet, and the raw path is not usable as a name here — this service's
    // paths embed record UUIDs.
    let span = tracing::info_span!(
        "http.server.request",
        otel.kind = "server",
        http.request.method = %method,
        // Declared empty so it can be recorded once the response is known;
        // an undeclared field would be silently dropped.
        http.response.status_code = tracing::field::Empty,
    );
    // The span is attached to the request's future, never entered with `Span::enter`: a guard held across the
    // `.await` would stay entered on whichever worker thread the task left, stacking other requests' spans and
    // breaking the registry's reference counts, which panics in the connection task and drops the connection
    // (tests/trace_span_concurrency.rs).
    let started = Instant::now();
    let mut response = next.run(req).instrument(span.clone()).await;
    let elapsed = started.elapsed().as_secs_f64();

    let status = response.status();
    span.record("http.response.status_code", u64::from(status.as_u16()));

    http_metrics().duration.record(
        elapsed,
        &[
            KeyValue::new("http.request.method", method.to_string()),
            KeyValue::new("http.response.status_code", i64::from(status.as_u16())),
        ],
    );

    // OA-8: every answer is counted, a refusal (`401`, `403`, `429`) included, so an alert can see a rise in them. The
    // labels carry no token, address or record id: the method from a fixed list and the path's area (see
    // [`path_area`]), both bounded whatever a caller sends.
    crate::metrics::Metrics::with(|m| {
        m.http_requests_total
            .with_label_values(&[
                method_label(&method),
                &path_area(&path, status.as_u16()),
                status.as_str(),
            ])
            .inc();
    });

    if let Some(value) = traceparent(&span) {
        response.headers_mut().insert(TRACEPARENT, value);
    }
    response
}

/// The method as a metric label: one of the standard methods, else `OTHER`, so a caller cannot add label values.
fn method_label(method: &axum::http::Method) -> &'static str {
    use axum::http::Method;
    match *method {
        Method::GET => "GET",
        Method::POST => "POST",
        Method::PUT => "PUT",
        Method::PATCH => "PATCH",
        Method::DELETE => "DELETE",
        Method::HEAD => "HEAD",
        Method::OPTIONS => "OPTIONS",
        _ => "OTHER",
    }
}

/// The path as a metric label: its first two segments (`/api/plans` for `/api/plans/{pid}/tasks`), which name the
/// area and never a record. A refused or unmatched request (`401`, `403`, `404`, `405`, `429`) may carry any path a
/// caller makes up, so it is labelled `-`: a path label is kept only for a request that reached a route, and so the
/// label values stay bounded by the routes the service mounts. A segment that is not plain (letters, digits, `-`,
/// `_`, `.`) is replaced too.
fn path_area(path: &str, status: u16) -> String {
    if matches!(status, 401 | 403 | 404 | 405 | 429) {
        return "-".to_string();
    }
    let plain = |s: &&str| {
        !s.is_empty()
            && s.len() <= 40
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
    };
    let segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).take(2).collect();
    if segments.is_empty() {
        return "/".to_string();
    }
    if !segments.iter().all(plain) {
        return "-".to_string();
    }
    format!("/{}", segments.join("/"))
}

/// The W3C `traceparent` value for `span`, or `None` when the span carries
/// no valid `OTel` context (which is the case whenever export is disabled,
/// since no bridge layer is installed).
fn traceparent(span: &tracing::Span) -> Option<HeaderValue> {
    let context = span.context();
    let span_ref = context.span();
    let sc = span_ref.span_context();
    if !sc.is_valid() {
        return None;
    }
    let value = format!(
        "00-{}-{}-{:02x}",
        sc.trace_id(),
        sc.span_id(),
        sc.trace_flags().to_u8()
    );
    HeaderValue::from_str(&value).ok()
}

#[cfg(test)]
mod tests {
    use opentelemetry::trace::Tracer as _;

    use super::*;

    #[test]
    fn the_request_count_labels_name_an_area_never_a_record_or_a_made_up_path() {
        let pid = "/api/plans/3f2c6b7e-0000-4000-8000-0000000000a1/tasks";
        assert_eq!(path_area(pid, 200), "/api/plans");
        assert_eq!(path_area("/metrics.prom", 200), "/metrics.prom");
        assert_eq!(path_area("/", 200), "/");
        assert_eq!(path_area("/api/plans", 500), "/api/plans");
        for refused in [401, 403, 404, 405, 429] {
            assert_eq!(path_area("/api/anything-a-caller-likes", refused), "-");
        }
        assert_eq!(path_area("/api/%7Bweird%7D", 200), "-");
        assert_eq!(path_area(&format!("/api/{}", "x".repeat(41)), 200), "-");
        assert_eq!(method_label(&axum::http::Method::GET), "GET");
        assert_eq!(
            method_label(&axum::http::Method::from_bytes(b"BREW").unwrap()),
            "OTHER"
        );
    }

    #[tokio::test]
    async fn every_answer_is_counted_a_refusal_included() {
        use axum::{Router, body::Body, http::StatusCode, routing::get};
        use tower::ServiceExt as _;
        let router = Router::new()
            .route("/api/counted", get(|| async { StatusCode::UNAUTHORIZED }))
            .layer(axum::middleware::from_fn(trace_mw));
        let count = || {
            crate::metrics::Metrics::global().map_or(0, |m| {
                m.http_requests_total
                    .with_label_values(&["GET", "-", "401"])
                    .get()
            })
        };
        let before = count();
        let response = router
            .oneshot(
                Request::builder()
                    .uri("/api/counted")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        assert!(count() > before, "the refusal was counted");
    }

    fn dead_end() -> TelemetryConfig {
        // Port 1 on the loopback: nothing answers, which export must survive.
        TelemetryConfig {
            service_name: "ppm-test".to_string(),
            endpoint: Some("http://127.0.0.1:1".to_string()),
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn telemetry_flushes_and_shuts_down_with_or_without_export() {
        // Export off: nothing to flush, nothing to shut down, and it says it is not exporting.
        let off = Telemetry::default();
        assert!(!off.exporting());
        off.force_flush();
        off.shutdown();

        // Export on, to a collector that is not there: flush and shutdown return rather than hang.
        let config = dead_end();
        let on = Telemetry {
            tracer_provider: build_tracer_provider(&config).unwrap(),
            meter_provider: build_meter_provider(&config).unwrap(),
        };
        assert!(on.exporting());
        on.force_flush();
        on.shutdown();
        // A second shutdown is refused by the SDK; that is logged, not a panic.
        on.shutdown();
    }

    const INIT_TEST: &str = "observability::tests::init_installs_the_subscriber_once_per_process";

    #[test]
    fn init_installs_the_subscriber_once_per_process() {
        // `init` sets the process-wide subscriber, so it runs in a child process of its own.
        if let Ok(case) = std::env::var("PPM_OBSERVABILITY_INIT_CASE") {
            let runtime = tokio::runtime::Runtime::new().unwrap();
            runtime.block_on(async {
                let config = if case == "export" {
                    dead_end()
                } else {
                    TelemetryConfig {
                        service_name: "ppm-test".to_string(),
                        endpoint: None,
                    }
                };
                let telemetry =
                    init(&config, tracing_subscriber::EnvFilter::new("info"), None).expect("init");
                assert_eq!(telemetry.exporting(), case == "export");
                tracing::info!("a span-less event through the installed subscriber");
                telemetry.shutdown();
            });
            return;
        }
        let executable = std::env::current_exe().unwrap();
        for case in ["off", "export"] {
            let status = std::process::Command::new(&executable)
                .args(["--exact", INIT_TEST, "--nocapture"])
                .env("PPM_OBSERVABILITY_INIT_CASE", case)
                .status()
                .unwrap();
            assert!(status.success(), "the {case} child failed");
        }
    }

    #[test]
    fn defaults_enable_export_at_the_documented_endpoint() {
        let config = TelemetryConfig::resolve(None, None);
        assert_eq!(config.service_name, DEFAULT_SERVICE_NAME);
        assert_eq!(config.endpoint.as_deref(), Some(DEFAULT_OTLP_ENDPOINT));
        assert!(config.export_enabled());
    }

    #[test]
    fn empty_endpoint_disables_export() {
        let config = TelemetryConfig::resolve(None, Some(""));
        assert!(!config.export_enabled());
        assert!(build_tracer_provider(&config).expect("build").is_none());
        assert!(build_meter_provider(&config).expect("build").is_none());
    }

    /// axa's whitelist has no `opentelemetry*` entry, so a failed export
    /// is invisible until the filter is widened. Pinned with the concrete
    /// symptom: an SDK error event must pass the filter.
    #[test]
    fn exporter_diagnostics_are_added_to_a_default_filter() {
        // axa's whitelist, standing in for what `init_env_filter` builds.
        let base = || tracing_subscriber::EnvFilter::new("project_portfolio_management=info");

        assert!(
            !sdk_error_is_recorded(base()),
            "precondition: axa's whitelist really does swallow SDK errors"
        );
        assert!(
            sdk_error_is_recorded(with_exporter_diagnostics(base(), false)),
            "a failing export would still be silent"
        );
    }

    /// Emit an `opentelemetry_sdk` error under `filter` and report whether
    /// anything reached a layer — i.e. whether an operator would ever see a
    /// failing export.
    fn sdk_error_is_recorded(filter: tracing_subscriber::EnvFilter) -> bool {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicBool, Ordering};
        use tracing_subscriber::Layer;

        #[derive(Clone)]
        struct Spy(Arc<AtomicBool>);
        impl<S: tracing::Subscriber> Layer<S> for Spy {
            fn on_event(
                &self,
                event: &tracing::Event<'_>,
                _ctx: tracing_subscriber::layer::Context<'_, S>,
            ) {
                if event.metadata().target().starts_with("opentelemetry") {
                    self.0.store(true, Ordering::SeqCst);
                }
            }
        }

        let seen = Arc::new(AtomicBool::new(false));
        let subscriber = tracing_subscriber::registry()
            .with(Spy(seen.clone()))
            .with(filter);
        tracing::subscriber::with_default(subscriber, || {
            tracing::error!(target: "opentelemetry_sdk", "BatchSpanProcessor.ExportError");
        });
        seen.load(Ordering::SeqCst)
    }

    /// An operator who wrote their own filter keeps it verbatim; quietly
    /// re-enabling targets they silenced would be the mirror-image surprise.
    #[test]
    fn an_operator_supplied_filter_is_left_alone() {
        let base = tracing_subscriber::EnvFilter::new("project_portfolio_management=info");
        let untouched = with_exporter_diagnostics(base, true);
        assert_eq!(untouched.to_string(), "project_portfolio_management=info");
    }

    #[test]
    fn blank_service_name_falls_back_to_the_default() {
        let config = TelemetryConfig::resolve(Some("   "), None);
        assert_eq!(config.service_name, DEFAULT_SERVICE_NAME);
    }

    #[test]
    fn explicit_service_name_and_endpoint_are_honoured() {
        let config = TelemetryConfig::resolve(
            Some("project-portfolio-management-service-canary"),
            Some("http://collector.internal:4317"),
        );
        assert_eq!(
            config.service_name,
            "project-portfolio-management-service-canary"
        );
        assert_eq!(
            config.endpoint.as_deref(),
            Some("http://collector.internal:4317")
        );
    }

    /// The load-bearing property for export-on-by-default: building the
    /// exporter must not dial the collector. Port 1 on localhost has
    /// nothing listening; if the builder connected eagerly this would fail
    /// or hang. (`tests/otlp_export.rs` proves the same end to end.)
    #[tokio::test]
    async fn building_an_exporter_does_not_require_a_live_collector() {
        let config = TelemetryConfig {
            service_name: "project-portfolio-management-service".to_string(),
            endpoint: Some("http://127.0.0.1:1".to_string()),
        };
        let provider = build_tracer_provider(&config)
            .expect("exporter build must not fail on an unreachable endpoint")
            .expect("export is enabled");
        // Emitting through it must not block or panic either; the span is
        // queued and the export attempt fails in the background.
        provider
            .tracer("test")
            .in_span("unreachable-collector", |_| {});
        provider.shutdown().ok();
    }

    #[test]
    fn resource_carries_service_name_and_version() {
        let config = TelemetryConfig {
            service_name: "project-portfolio-management-service".to_string(),
            endpoint: None,
        };
        let resource = config.resource();
        let name = resource
            .get(&opentelemetry::Key::from_static_str("service.name"))
            .expect("service.name");
        assert_eq!(name.as_str(), "project-portfolio-management-service");
        let version = resource
            .get(&opentelemetry::Key::from_static_str("service.version"))
            .expect("service.version");
        assert_eq!(version.as_str(), env!("CARGO_PKG_VERSION"));
    }
}
