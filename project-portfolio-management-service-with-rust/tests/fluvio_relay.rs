//! Round-trip the durable-bus relay against a **real** Fluvio broker
//! (BUS-3, following BUS-1's case-service reference;
//! `agents/share/event-bus.md` §10 "Fluvio-gated" tests).
//!
//! The whole file is gated on the `fluvio` cargo feature (`#![cfg(...)]`)
//! so a default build — and the family CI, which does not pass
//! `--features fluvio` to this crate today — compiles a file with zero
//! tests rather than skipping a feature-locked one. On top of that, the
//! single test is `#[ignore]`d: it needs both Postgres and a live Fluvio
//! broker, neither of which any automated run in this repo stands up
//! today. Run it against `compose.fluvio.yaml`:
//!
//! ```sh
//! podman compose -f compose.fluvio.yaml up -d
//! PROJECT_PORTFOLIO_MANAGEMENT_FLUVIO_ENDPOINT=127.0.0.1:9103 \
//!   cargo test --features fluvio --test main fluvio_relay:: -- --ignored
//! podman compose -f compose.fluvio.yaml down -v
//! ```
//!
//! This test exists because everything else about `FluvioSink` is
//! verified only by the compiler (`cargo build --features fluvio`
//! confirms the real `fluvio` 0.50 API is used correctly, but not that a
//! `send` actually reaches a topic). Saying "the Fluvio sink is tested"
//! on the strength of the compile check alone would be false — same
//! posture as person's `s3_round_trip_against_a_live_endpoint`
//! (`person/person-service-with-axum/src/bulk/store.rs`, BLK-4) and
//! case's `fluvio_relay_publishes_an_outbox_row_to_a_real_topic`
//! (`case/case-service-with-axum/tests/fluvio_relay.rs`, BUS-1).
#![cfg(feature = "fluvio")]

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use project_portfolio_management::relay::{self, FluvioSink};
use project_portfolio_management::streaming;
use project_portfolio_management_matcher::Plan;
use serial_test::serial;
use std::sync::Arc;

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL AND a live Fluvio broker; see this file's module docs"]
async fn fluvio_relay_publishes_an_outbox_row_to_a_real_topic() {
    axa_test::own_process!();
    let endpoint = std::env::var("PROJECT_PORTFOLIO_MANAGEMENT_FLUVIO_ENDPOINT").expect(
        "set PROJECT_PORTFOLIO_MANAGEMENT_FLUVIO_ENDPOINT to the broker's SC address (e.g. 127.0.0.1:9103)",
    );

    // Durable transport, so `create_and_emit` writes an outbox row.
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_EVENT_TRANSPORT", "outbox");
    }

    request::<App, _, _>(|_request, ctx| async move {
        let wi = Plan::new("Fluvio Relay Round Trip");
        let model = streaming::create_and_emit(&ctx, &wi, None)
            .await
            .expect("create_and_emit under outbox transport");

        let sink = FluvioSink::connect(
            &endpoint,
            "mxi.plan.events.test",
            relay::fluvio_tls(|name| std::env::var(name).ok(), false)
                .expect("the broker's TLS settings (PROJECT_PORTFOLIO_MANAGEMENT_FLUVIO_TLS…)"),
        )
        .await
        .expect("connect FluvioSink to the live broker");

        let outbox =
            axa::outbox::Outbox::connect_existing(&ctx.config.database.uri, relay::options())
                .await
                .expect("connect to the outbox");
        let (stop, stopped) = tokio::sync::watch::channel(false);
        let running = tokio::spawn(relay::run(outbox, Arc::new(sink), stopped));
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        loop {
            let status: String = sqlx::query_scalar(
                "SELECT a.outcome FROM axa_outbox_attempts a JOIN axa_outbox_events e \
                 ON e.event_id = a.event_id WHERE e.key = $1 ORDER BY a.id DESC LIMIT 1",
            )
            .bind(model.pid.to_string())
            .fetch_one(project_portfolio_management::db::pool(&ctx))
            .await
            .expect("the row exists");
            if status == "delivered" {
                break;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "a send the real broker acknowledged must mark the row sent"
            );
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
        let _ = stop.send(true);
        running.await.expect("the relay stops when told");
    })
    .await;
}
