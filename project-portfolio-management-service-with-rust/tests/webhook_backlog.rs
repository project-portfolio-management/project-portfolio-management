//! AG-6: webhook deliveries wait in a bounded backlog. One too many is refused, counted and recorded; shutdown waits for
//! the rest, then gives them up and records each, so that an administrator can redeliver them.
//!
//! Its **own process** (`own_process!`): the integrity key is read from the process environment.
//! `#[ignore]`d — needs PostgreSQL. `cargo test --test main webhook_backlog:: -- --ignored`.

use std::sync::Arc;
use std::time::Duration;

use axa_test::prelude::*;
use axum::{Router, routing::post};
use project_portfolio_management::app::App;
use project_portfolio_management::metrics::Metrics;
use project_portfolio_management::models::_entities::webhook_deliveries::Model;
use project_portfolio_management::relay::EventSink;
use project_portfolio_management::webhooks::{
    Backlog, REFUSED, STOPPED, WebhookSink, WebhookTarget,
};
use serde_json::json;
use uuid::Uuid;

#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main webhook_backlog:: -- --ignored`"]
async fn the_backlog_is_bounded_and_drained_at_shutdown() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process, so nothing races the environment.
    unsafe {
        std::env::set_var(
            "PORTFOLIO_INTEGRITY_MAC_KEY",
            "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
        );
    }
    let arrived = Arc::new(tokio::sync::Notify::new());
    let at_receiver = arrived.clone();
    let app = Router::new()
        .route("/ok", post(|| async { "ok" }))
        .route(
            "/busy",
            post(|| async { axum::http::StatusCode::SERVICE_UNAVAILABLE }),
        )
        .route(
            "/never",
            post(move || {
                at_receiver.notify_one();
                std::future::pending::<&'static str>()
            }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move { axum::serve(listener, app).await.ok() });

    request::<App, _, _>(|_request, ctx| async move {
        let sink = |path: &str, backlog: &Arc<Backlog>| {
            let target: WebhookTarget =
                serde_json::from_value(json!({ "url": format!("http://127.0.0.1:{port}/{path}") }))
                    .unwrap();
            WebhookSink::with_backlog(vec![target], ctx.clone(), backlog.clone())
        };
        let send = async |sink: &WebhookSink| {
            let event_id = Uuid::new_v4();
            let event = json!({ "event_id": event_id, "kind": "created" });
            sink.send("plan", "k", &event).await.unwrap();
            event_id
        };
        let logged = async |event_id: Uuid| {
            let row: Model = sqlx::query_as("SELECT * FROM webhook_deliveries WHERE event_id = $1")
                .bind(event_id)
                .fetch_one(project_portfolio_management::db::pool(&ctx))
                .await
                .expect("one row in the delivery log");
            (row.status, row.attempts, row.error)
        };
        let failed =
            |attempts: i32, why: &str| ("failed".to_string(), attempts, Some(why.to_string()));
        let refused = || {
            Metrics::global()
                .expect("metrics")
                .webhook_deliveries_refused_total
                .get()
        };

        // ---- a receiver that answers: shutdown waits for it, and nothing is given up
        let quick = Arc::new(Backlog::new(2, 1));
        let answered = send(&sink("ok", &quick)).await;
        assert_eq!(quick.drain(Duration::from_secs(10)).await, 0);
        assert_eq!(logged(answered).await, ("delivered".to_string(), 1, None));

        // ---- nothing is taken once a drain has begun, and that is not counted as a full backlog
        let before = refused();
        let late = send(&sink("ok", &quick)).await;
        assert_eq!(logged(late).await, failed(0, STOPPED));
        assert!((refused() - before).abs() < f64::EPSILON);

        // ---- given up between retries: the status the receiver last gave is kept
        let busy = Arc::new(Backlog::new(2, 1));
        let retried = send(&sink("busy", &busy)).await;
        assert_eq!(busy.drain(Duration::from_millis(900)).await, 1);
        let status: Option<i32> =
            sqlx::query_scalar("SELECT status_code FROM webhook_deliveries WHERE event_id = $1")
                .bind(retried)
                .fetch_one(project_portfolio_management::db::pool(&ctx))
                .await
                .unwrap();
        assert_eq!(status, Some(503));
        assert_eq!(logged(retried).await.2.as_deref(), Some(STOPPED));

        // ---- a receiver that never answers: one being sent, one waiting, and the third has no place
        let stuck = Arc::new(Backlog::new(2, 1));
        let to_stuck = sink("never", &stuck);
        let before = refused();
        let sending = send(&to_stuck).await;
        tokio::time::timeout(Duration::from_secs(10), arrived.notified())
            .await
            .expect("the first delivery reaches the receiver");
        let waiting = send(&to_stuck).await;
        assert!(
            (refused() - before).abs() < f64::EPSILON,
            "both have a place"
        );
        let extra = send(&to_stuck).await;
        assert!(
            (refused() - before - 1.0).abs() < f64::EPSILON,
            "one is refused"
        );
        assert_eq!(logged(extra).await, failed(0, REFUSED));

        // ---- shutdown gives up the two in hand, says so, and records both
        assert_eq!(stuck.drain(Duration::from_millis(200)).await, 2);
        assert_eq!(logged(sending).await, failed(1, STOPPED));
        assert_eq!(logged(waiting).await, failed(0, STOPPED));
    })
    .await;
}
