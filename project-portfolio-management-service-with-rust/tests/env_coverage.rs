//! Isolated-process (`own_process!()`) tests for environment-gated runtime paths:
//! outbox transport + relay + webhook delivery, deprecated proxy configuration,
//! snapshot overflow, and bulk/report env overrides.

#![expect(
    clippy::too_many_lines,
    reason = "isolated-process environment coverage tests combine related env-gated paths"
)]

use std::sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering},
};
use std::time::Duration;

use axa::Environment;
use axa_test::prelude::*;
use axum::Router;
use axum::body::Bytes;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use project_portfolio_management::app::App;
use serde_json::{Value, json};
use sqlx::Executor as _;
use tokio::sync::Notify;
use uuid::Uuid;

#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main env_coverage:: -- --ignored`"]
async fn outbox_relay_webhooks_and_env_overrides() {
    axa_test::own_process!();
    let _ = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_writer(std::io::sink)
        .try_init();
    tracing_core::callsite::rebuild_interest_cache();

    let seen: Arc<Mutex<Vec<Vec<u8>>>> = Arc::default();
    let notify = Arc::new(Notify::new());
    let sink = seen.clone();
    let wake = notify.clone();
    let app = Router::new()
        .route(
            "/hook",
            post(move |_headers: HeaderMap, body: Bytes| {
                let sink = sink.clone();
                let wake = wake.clone();
                async move {
                    sink.lock().unwrap().push(body.to_vec());
                    wake.notify_waiters();
                    "ok"
                }
            }),
        )
        .route("/bad", post(|| async { StatusCode::BAD_REQUEST }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move { axum::serve(listener, app).await.ok() });
    let url = format!("http://127.0.0.1:{port}/hook");

    // SAFETY: `own_process!()` runs this test alone in its process.
    unsafe {
        std::env::set_var(
            "PORTFOLIO_INTEGRITY_MAC_KEY",
            "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
        );
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_EVENT_TRANSPORT", "outbox");
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_EVENT_RELAY", "1");
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_SINKS_ALLOW_LOOPBACK", "1");
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_SINKS_TICK_SECS", "0");
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_EVENT_OUTBOX_RETENTION_DAYS",
            "30",
        );
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_WEBHOOKS",
            json!([{ "url": url }]).to_string(),
        );
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_BULK_MAX_BYTES", "128");
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_BULK_TTL_HOURS", "12");
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_REPORT_ARTIFACT_TTL_DAYS", "7");
        std::env::remove_var("TRUSTED_PROXIES");
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_TRUSTED_PROXIES",
            "not-a-valid-cidr",
        );
    }

    request::<App, _, _>(|request, ctx| async move {
        // Calling spawn a second time exercises the already-started guard cleanly.
        project_portfolio_management::relay::spawn(&ctx);
        // Overflowing SNAPSHOT_HOURS stays off cleanly (set after boot since boot validates 0..=8760).
        // SAFETY: `own_process!()` runs this test alone in its process.
        unsafe {
            std::env::set_var(
                "PROJECT_PORTFOLIO_MANAGEMENT_SNAPSHOT_HOURS",
                "18446744073709551615",
            );
        }
        project_portfolio_management::snapshots::spawn(ctx.clone());

        // Create and update a plan via the HTTP API so outbox create + update + webhook relay fire.
        let created: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Env Relay Coverage Plan" }))
            .await
            .json();
        let pid = created["pid"].as_str().unwrap();
        request
            .put(&format!("/api/plans/{pid}"))
            .json(&json!({ "kind": "Project", "name": "Env Relay Coverage Plan Updated" }))
            .await
            .assert_status_ok();

        // OutboxPublisher::recent via streaming::recent_events.
        let recent = project_portfolio_management::streaming::recent_events(&ctx, 10)
            .await
            .unwrap();
        assert!(!recent.is_empty());

        // Wait reactively for at least one webhook delivery from the relay.
        let _ = tokio::time::timeout(Duration::from_secs(5), async {
            while seen.lock().unwrap().is_empty() {
                notify.notified().await;
            }
        })
        .await;

        // Bulk import exceeding the 128-byte env limit is rejected with 422.
        let oversized = format!("kind,name\nProject,{}\n", "X".repeat(200));
        let over_res = request
            .post("/api/plans/import")
            .add_header("content-type", "text/csv")
            .text(oversized)
            .await;
        assert_eq!(over_res.status_code(), 422);

        // streaming::create_in_tx / update_in_tx under outbox transport (streaming.rs L459-465, L506-512).
        let wi = project_portfolio_management_matcher::Plan::new("InTx Outbox Plan");
        let mut tx = project_portfolio_management::db::begin(&ctx).await.unwrap();
        let m = project_portfolio_management::streaming::create_in_tx(&mut tx, &wi, Some("tester"))
            .await
            .unwrap();
        tx.commit().await.unwrap();
        project_portfolio_management::streaming::after_create_commit(&m, &wi, Some("tester")).await;
        let wi2 = project_portfolio_management_matcher::Plan::new("InTx Outbox Plan Updated");
        let mut tx = project_portfolio_management::db::begin(&ctx).await.unwrap();
        let m2 = project_portfolio_management::streaming::update_in_tx(
            &mut tx,
            m,
            &wi2,
            Some("tester"),
        )
        .await
        .unwrap();
        tx.commit().await.unwrap();
        project_portfolio_management::streaming::after_update_commit(&m2, &wi2, Some("tester"))
            .await;

        // db::Pool::prepare_with (db.rs L42-51).
        let _ = project_portfolio_management::db::pool(&ctx)
            .prepare_with(sqlx::SqlStr::from_static("SELECT $1::int"), &[])
            .await
            .unwrap();

        // Sinks dispatch edges: hostname pinning + MAC signature + HTTP 400 (L111-128, L142, L157, L164, L290),
        // transport retry exhaustion (L165, L285), disallowed destination (L103), bad kind render (L139),
        // DNS failure (L132), and missing notification skip (L257-259).
        let sub = format!("sub-{}", Uuid::new_v4());
        let notif_pid = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO notifications (pid, recipient_ref, subject_kind, subject_pid, kind, message)
             VALUES ($1, $2, 'plan', $3, 'automation', 'Sink test')",
        )
        .bind(notif_pid)
        .bind(format!("person:{sub}"))
        .bind(m2.pid)
        .execute(project_portfolio_management::db::pool(&ctx))
        .await
        .unwrap();
        let sink_cases = [
            ("webhook", format!("http://localhost:{port}/bad"), 0_i32, notif_pid),
            ("webhook", "http://127.0.0.1:1/unreachable".to_string(), 4_i32, notif_pid),
            ("webhook", "http://example.com/disallowed".to_string(), 0_i32, notif_pid),
            ("telegram", format!("http://127.0.0.1:{port}/hook"), 0_i32, notif_pid),
            ("webhook", "https://no-such-host.invalid/hook".to_string(), 0_i32, notif_pid),
            ("webhook", format!("http://127.0.0.1:{port}/hook"), 0_i32, Uuid::new_v4()),
        ];
        for (kind, dest, attempts, npid) in sink_cases {
            let spid = Uuid::new_v4();
            sqlx::query(
                "INSERT INTO notification_sinks (pid, sub, kind, destination, settings, enabled)
                 VALUES ($1, $2, $3, $4, '{}'::jsonb, true)",
            )
            .bind(spid)
            .bind(&sub)
            .bind(kind)
            .bind(&dest)
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .unwrap();
            sqlx::query(
                "INSERT INTO sink_deliveries (pid, sink_pid, notification_pid, status, attempts, next_attempt_at)
                 VALUES ($1, $2, $3, 'pending', $4, NOW() - INTERVAL '1 minute')",
            )
            .bind(Uuid::new_v4())
            .bind(spid)
            .bind(npid)
            .bind(attempts)
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .unwrap();
        }
        let dispatched = project_portfolio_management::controllers::sinks::run_due(&ctx, 50)
            .await
            .unwrap();
        assert!(dispatched.failed >= 4, "{dispatched:?}");
        assert!(dispatched.skipped >= 1, "{dispatched:?}");

        // Clean shutdown of relay.
        project_portfolio_management::relay::stop_and_wait().await;
        App::on_shutdown();
    })
    .await;
}

#[tokio::test]
async fn paseto_keys_url_refresh_strict_outbound_and_workers_client_edges() {
    axa_test::own_process!();
    let _ = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_writer(std::io::sink)
        .try_init();
    tracing_core::callsite::rebuild_interest_cache();

    let hits = Arc::new(AtomicUsize::new(0));
    let notify = Arc::new(Notify::new());
    let hits_k = hits.clone();
    let wake = notify.clone();
    let app = Router::new()
        .route(
            "/keys",
            get(move || {
                let hits = hits_k.clone();
                let wake = wake.clone();
                async move {
                    let n = hits.fetch_add(1, Ordering::SeqCst) + 1;
                    wake.notify_waiters();
                    if n <= 2 {
                        (StatusCode::OK, r#"{"keys":[]}"#)
                    } else {
                        (StatusCode::INTERNAL_SERVER_ERROR, "down")
                    }
                }
            }),
        )
        .route(
            "/api/workers/{pid}/skills",
            get(|| async { (StatusCode::OK, "not-json") }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move { axum::serve(listener, app).await.ok() });
    let keys_url = format!("http://127.0.0.1:{port}/keys");
    let worker_base = format!("http://127.0.0.1:{port}");

    // SAFETY: `own_process!()` runs this test alone in its process.
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS_URL", &keys_url);
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS_REFRESH_SECS", "1");
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_WORKER_SKILLS_CACHE_TTL_SECONDS",
            "0",
        );
    }

    // Boot init fetches over HTTP (L63, L66-71, L206-207).
    project_portfolio_management::auth::init().await;
    // Background refresh hits both Ok (2nd request) and Err (3rd request) reactively (L165-189).
    project_portfolio_management::auth::spawn_key_refresh();
    let _ = tokio::time::timeout(Duration::from_secs(5), async {
        while hits.load(Ordering::SeqCst) < 3 {
            notify.notified().await;
        }
    })
    .await;
    assert!(hits.load(Ordering::SeqCst) >= 3);

    // fetch_or fallback path (L215).
    let fallback = authentication_verifier::Verifier::from_paseto_keys_value(
        &json!({ "keys": [] }),
        "iss",
        "aud",
    )
    .unwrap();
    let _ = project_portfolio_management::auth::fetch_or(
        "http://127.0.0.1:1/keys",
        "iss",
        "aud",
        fallback,
    )
    .await;

    // workers_client edges: disallowed URL (L139-142), unparseable JSON (L174), and TTL=0 cache miss (L70, L84).
    let wref = format!("worker:{}", Uuid::new_v4());
    assert!(
        project_portfolio_management::workers_client::resolve_skills(
            Some("http://example.com"),
            &wref
        )
        .await
        .is_err()
    );
    let wref2 = format!("worker:{}", Uuid::new_v4());
    assert!(
        project_portfolio_management::workers_client::resolve_skills(Some(&worker_base), &wref2)
            .await
            .is_err()
    );
    // Immediate second call with TTL=0 expires the cached entry (L84).
    assert!(
        project_portfolio_management::workers_client::resolve_skills(Some(&worker_base), &wref2)
            .await
            .is_err()
    );

    // Strict outbound mode + RefuseNoFluvio (relay.rs L517-523, workers_client.rs L147-152).
    // SAFETY: `own_process!()` runs this test alone in its process.
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_OUTBOUND_STRICT", "1");
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_EVENT_TRANSPORT", "outbox");
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_EVENT_RELAY", "1");
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_FLUVIO_ENDPOINT",
            "127.0.0.1:9003",
        );
    }
    let wref3 = format!("worker:{}", Uuid::new_v4());
    assert!(
        project_portfolio_management::workers_client::resolve_skills(
            Some("https://localhost"),
            &wref3
        )
        .await
        .is_err()
    );
    let wref4 = format!("worker:{}", Uuid::new_v4());
    assert!(
        project_portfolio_management::workers_client::resolve_skills(
            Some("https://no-such-host.invalid"),
            &wref4
        )
        .await
        .is_err()
    );
    let pool = sqlx::postgres::PgPoolOptions::new()
        .acquire_timeout(Duration::from_millis(50))
        .connect_lazy("postgres://nobody:nothing@127.0.0.1:1/none")
        .unwrap();
    let cfg = axa::config::Config::from_env(&Environment::Test, &axa::config::Defaults::default())
        .unwrap();
    let ctx = axa::AppContext::new(Environment::Test, pool, cfg);
    project_portfolio_management::relay::spawn(&ctx);

    // Watch a real temporary ABAC policy file (auth/policy.rs L43-55).
    let policy_dir = tempfile::tempdir().unwrap();
    let policy_file = policy_dir.path().join("policy.json");
    std::fs::write(&policy_file, r#"{"rules":[]}"#).unwrap();
    // SAFETY: `own_process!()` runs this test alone in its process.
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_POLICY_PATH", &policy_file);
    }
    project_portfolio_management::auth::spawn_policy_watcher();

    // Exercise wpm_bridge strict-mode DNS rejection, missing bearer, empty months, and invalid JSON (wpm_bridge.rs L375, L377, L453, L527-530, L760).
    let pool_pid = Uuid::new_v4();
    let month = project_portfolio_management::datetime::Date::from_ymd_opt(2026, 6, 1).unwrap();
    // Strict mode is active here (OUTBOUND_ALLOW_LOCALHOST is unset): localhost -> non-public (L375), .invalid -> unresolvable (L377).
    // SAFETY: `own_process!()` runs this test alone in its process.
    unsafe {
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_WORKER_SERVICE_URL",
            "http://localhost:9",
        );
    }
    let strict_local = project_portfolio_management::wpm_bridge::supply_for(
        &[(pool_pid, "peer-pool".to_string())],
        &[month],
        &project_portfolio_management::wpm_bridge::SupplyRead::live(
            Some("user-1"),
            Some("tok".to_string()),
        ),
    )
    .await;
    assert_eq!(strict_local.len(), 1);
    // SAFETY: `own_process!()` runs this test alone in its process.
    unsafe {
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_WORKER_SERVICE_URL",
            "http://no-such-host.invalid:9",
        );
    }
    let strict_unres = project_portfolio_management::wpm_bridge::people_impact(
        pool_pid,
        None,
        Some(3),
        Some("tok"),
    )
    .await;
    assert_eq!(strict_unres["status"], "unknown");
    // Missing bearer (L527-529) & empty months (L530).
    // SAFETY: `own_process!()` runs this test alone in its process.
    unsafe {
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_WORKER_SERVICE_URL",
            "http://127.0.0.1:1",
        );
    }
    let no_bearer = project_portfolio_management::wpm_bridge::supply_for(
        &[(pool_pid, "peer-pool".to_string())],
        &[month],
        &project_portfolio_management::wpm_bridge::SupplyRead::live(Some("user-1"), None),
    )
    .await;
    assert_eq!(no_bearer.len(), 1);
    let empty_months = project_portfolio_management::wpm_bridge::supply_for(
        &[(pool_pid, "peer-pool".to_string())],
        &[],
        &project_portfolio_management::wpm_bridge::SupplyRead::live(
            Some("user-1"),
            Some("tok".to_string()),
        ),
    )
    .await;
    assert!(empty_months[&pool_pid].is_empty());

    // Local server returning 200 with invalid JSON hits wpm_bridge JSON decode error paths (L453, L760).
    let bad_app = Router::new()
        .route(
            "/api/capacity/peer-supply",
            get(|| async { (axum::http::StatusCode::OK, "not-json") }),
        )
        .route(
            "/api/people-impact",
            get(|| async { (axum::http::StatusCode::OK, "not-json") }),
        );
    let bad_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let bad_addr = bad_listener.local_addr().unwrap();
    let bad_srv = tokio::spawn(async move {
        let _ = axum::serve(bad_listener, bad_app).await;
    });
    let bad_base = format!("http://{bad_addr}");
    // SAFETY: `own_process!()` runs this test alone in its process.
    unsafe {
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_WORKER_SERVICE_ALLOW_LOOPBACK",
            "1",
        );
        std::env::set_var("OUTBOUND_ALLOW_LOCALHOST", "true");
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_WORKER_SERVICE_URL", &bad_base);
    }
    let _ = project_portfolio_management::wpm_bridge::supply_for(
        &[(pool_pid, "peer-pool".to_string())],
        &[month],
        &project_portfolio_management::wpm_bridge::SupplyRead::live(
            Some("user-1"),
            Some("tok".to_string()),
        ),
    )
    .await;
    let bad_impact = project_portfolio_management::wpm_bridge::people_impact(
        pool_pid,
        None,
        Some(3),
        Some("tok"),
    )
    .await;
    assert_eq!(bad_impact["status"], "unknown");
    bad_srv.abort();
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main env_coverage:: -- --ignored`"]
async fn webhook_redeliver_503_strict_sinks_and_scheduled_jobs() {
    axa_test::own_process!();
    let _ = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_writer(std::io::sink)
        .try_init();
    tracing_core::callsite::rebuild_interest_cache();

    // SAFETY: `own_process!()` runs this test alone in its process.
    let bad_index_dir = tempfile::tempdir().unwrap();
    let bad_index_file = bad_index_dir.path().join("not-a-directory");
    std::fs::write(&bad_index_file, "blocker").unwrap();
    unsafe {
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_SEARCH_INDEX_PATH",
            &bad_index_file,
        );
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_SEARCH_BOOT_REINDEX", "0");
        std::env::remove_var("PORTFOLIO_INTEGRITY_MAC_KEY");
        std::env::remove_var("TRUSTED_PROXIES");
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_TRUSTED_PROXIES", "10.0.0.0/8");
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_WEBHOOKS",
            r#"[{"url":"http://127.0.0.1:9/hook"}]"#,
        );
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_SCHEDULED_JOBS",
            "no_such_job,exception_breaches",
        );
        std::env::remove_var("PROJECT_PORTFOLIO_MANAGEMENT_SINKS_ALLOW_LOOPBACK");
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_SINKS_TICK_SECS", "0");
    }

    request::<App, _, _>(|request, ctx| async move {
        // 1. Webhook redeliver with configured target but no MAC key -> 503 signing_unavailable (webhook_deliveries.rs L115-123).
        let plan: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Env Wave8 Plan" }))
            .await
            .json();
        let pid = plan["pid"].as_str().unwrap();
        let ev_id = Uuid::new_v4();
        let mut tx = project_portfolio_management::db::begin(&ctx).await.unwrap();
        tx.write_outbox(&axa::outbox::Event {
            event_id: ev_id,
            ..axa::outbox::Event::new(
                "plan",
                "created",
                pid.to_string(),
                json!({ "event_id": ev_id, "kind": "created", "name": "Env Wave8 Plan" }),
            )
        })
        .await
        .unwrap();
        tx.commit().await.unwrap();
        let del_id: i32 = sqlx::query_scalar(
            "INSERT INTO webhook_deliveries (event_id, entity, kind, url, attempts, status, status_code, error)
             VALUES ($1, 'plan', 'created', 'http://127.0.0.1:9/hook', 1, 'failed', 503, 'HTTP 503')
             RETURNING id",
        )
        .bind(ev_id)
        .fetch_one(project_portfolio_management::db::pool(&ctx))
        .await
        .unwrap();
        assert_eq!(
            request
                .post(&format!("/api/webhook-deliveries/{del_id}/redeliver"))
                .await
                .status_code(),
            503
        );

        // 2. Scheduled jobs with an unknown job name + exception_breaches (scheduled_jobs.rs L101, L275-281).
        project_portfolio_management::scheduled_jobs::run_enabled(&ctx).await;

        // 3. Sink DNS non-public rejection when allow_loopback is off (sinks.rs L111-120).
        let spid = Uuid::new_v4();
        let npid = Uuid::new_v4();
        let pid_uuid: Uuid = pid.parse().unwrap();
        sqlx::query(
            "INSERT INTO notifications (pid, recipient_ref, subject_kind, subject_pid, kind, message)
             VALUES ($1, 'person:u1', 'plan', $2, 'automation', 'Strict sink')",
        )
        .bind(npid)
        .bind(pid_uuid)
        .execute(project_portfolio_management::db::pool(&ctx))
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO notification_sinks (pid, sub, kind, destination, settings, enabled)
             VALUES ($1, 'u1', 'webhook', 'https://localhost/hook', '{}'::jsonb, true)",
        )
        .bind(spid)
        .execute(project_portfolio_management::db::pool(&ctx))
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO sink_deliveries (pid, sink_pid, notification_pid, status, attempts, next_attempt_at)
             VALUES ($1, $2, $3, 'pending', 0, NOW() - INTERVAL '1 minute')",
        )
        .bind(Uuid::new_v4())
        .bind(spid)
        .bind(npid)
        .execute(project_portfolio_management::db::pool(&ctx))
        .await
        .unwrap();
        let res = project_portfolio_management::controllers::sinks::run_due(&ctx, 10)
            .await
            .unwrap();
        assert!(res.failed >= 1, "{res:?}");

        // 4. Drum buffer days & prioritization env overrides (drum.rs L30-32, prioritization.rs L77-82, L92-93).
        // SAFETY: `own_process!()` runs this test alone in its process.
        unsafe {
            std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_DRUM_BUFFER_DAYS", "14");
            std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_SMART_SCORE_WEIGHTS", "not-valid");
            std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_STALL_DAYS", "30");
        }
        request.get("/api/portfolio-pipeline").await.assert_status_ok();
        // SAFETY: `own_process!()` runs this test alone in its process.
        unsafe {
            std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_DRUM_BUFFER_DAYS", "bogus");
        }
        request.get("/api/portfolio-pipeline").await.assert_status_ok();
        request.get("/api/prioritization").await.assert_status_ok();
        request.get("/api/lifecycle").await.assert_status_ok();

        // 5. Flow distribution env intent, resource buffer days, and flow_metrics::spawn (distribution L38-44, L87, L122; buffers L25-27, L111-113; flow_metrics L182-188).
        request
            .post(&format!("/api/plans/{pid}/risks"))
            .json(&json!({ "title": "Tech Debt Risk", "category": "tech_debt", "probability": 3, "impact": 3 }))
            .await
            .assert_status_ok();
        // SAFETY: `own_process!()` runs this test alone in its process.
        unsafe {
            std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_FLOW_INTENT", "feature=6000,debt=2000");
            std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_RESOURCE_BUFFER_DAYS", "5");
        }
        request
            .get(&format!("/api/plans/{pid}/flow-distribution?days=30"))
            .await
            .assert_status_ok();
        request
            .get(&format!("/api/plans/{pid}/critical-chain-buffers"))
            .await
            .assert_status_ok();
        // SAFETY: `own_process!()` runs this test alone in its process.
        unsafe {
            std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_FLOW_INTENT", "not-valid");
            std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_RESOURCE_BUFFER_DAYS", "999");
            std::env::remove_var("PROJECT_PORTFOLIO_MANAGEMENT_FLOW_METRICS_SECS");
        }
        request
            .get(&format!("/api/plans/{pid}/flow-distribution?days=30"))
            .await
            .assert_status_ok();
        request
            .get(&format!("/api/plans/{pid}/critical-chain-buffers"))
            .await
            .assert_status_ok();
        project_portfolio_management::flow_metrics::spawn(&ctx);
        // SAFETY: `own_process!()` runs this test alone in its process.
        unsafe {
            std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_FLOW_METRICS_SECS", "3600");
        }
        project_portfolio_management::flow_metrics::spawn(&ctx);

        // 6. Search unavailable (503) for both search and check-duplicates (plans.rs L755-758, L844-850).
        assert_eq!(
            request.get("/api/plans/search?q=Wave8").await.status_code(),
            503
        );
        assert_eq!(
            request
                .post("/api/plans/check-duplicates")
                .json(&json!({ "kind": "Project", "name": "Wave8" }))
                .await
                .status_code(),
            503
        );
    })
    .await;
}

#[tokio::test]
async fn cursor_fallback_and_otlp_env_paths() {
    use project_portfolio_management_domain::{buffers, ccpm_estimates, deescalation, fever};
    axa_test::own_process!();
    // Exercise Cursors::of fallback when AppContext has no booted cursor key (both init and cached).
    let pool = sqlx::postgres::PgPoolOptions::new()
        .acquire_timeout(Duration::from_millis(50))
        .connect_lazy("postgres://nobody:nothing@127.0.0.1:1/none")
        .unwrap();
    let cfg = axa::config::Config::from_env(&Environment::Test, &axa::config::Defaults::default())
        .unwrap();
    let ctx = axa::AppContext::new(Environment::Test, pool, cfg);
    let first = project_portfolio_management::cursor::Cursors::of(&ctx).unwrap();
    let second = project_portfolio_management::cursor::Cursors::of(&ctx).unwrap();
    assert!(Arc::ptr_eq(&first, &second));

    // Exercise OTLP init + shutdown path with an unreachable local endpoint (lazy connect).
    // SAFETY: `own_process!()` runs this test alone in its process.
    unsafe {
        std::env::set_var("OTEL_EXPORTER_OTLP_ENDPOINT", "http://127.0.0.1:1");
    }
    let _ = App::init_logger(&ctx);
    App::on_shutdown();

    // Exercise domain & controller env-var parsers in this isolated process (buffers, ccpm_estimates, fever, deescalation).
    // SAFETY: `own_process!()` runs this test alone in its process.
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_BUFFER_RULE", "cut_and_paste");
        assert_eq!(
            buffers::configured_rule(),
            (buffers::SizeRule::CutAndPaste, false)
        );
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_BUFFER_RULE",
            "root_sum_squares",
        );
        assert_eq!(
            buffers::configured_rule(),
            (buffers::SizeRule::RootSumSquares, false)
        );
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_BUFFER_RULE", "bogus");
        assert_eq!(
            buffers::configured_rule(),
            (buffers::SizeRule::CutAndPaste, true)
        );

        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_CCPM_ESTIMATE_RULE",
            "explicit_only",
        );
        assert_eq!(
            ccpm_estimates::configured_rule(),
            (ccpm_estimates::Rule::ExplicitOnly, false)
        );
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_CCPM_ESTIMATE_RULE",
            "half_of_safe",
        );
        assert_eq!(
            ccpm_estimates::configured_rule(),
            (ccpm_estimates::Rule::HalfOfSafe, false)
        );
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_CCPM_ESTIMATE_RULE", "bogus");
        assert_eq!(
            ccpm_estimates::configured_rule(),
            (ccpm_estimates::Rule::ExplicitOnly, true)
        );

        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_FEVER_LINES",
            r#"{"green_amber":{"at_start":20,"at_end":70},"amber_red":{"at_start":40,"at_end":90}}"#,
        );
        assert!(!fever::configured_lines().1);
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_FEVER_LINES", "not-json");
        assert!(fever::configured_lines().1);

        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_DEESCALATION_QUARTERS", "4");
        assert_eq!(deescalation::required_quarters(), (4, false));
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_DEESCALATION_QUARTERS", "99");
        assert_eq!(deescalation::required_quarters(), (2, true));

        // snapshots::spawn & scheduler::spawn env edge paths (snapshots.rs L86, L90-96; scheduler.rs L52-53, L61).
        let trace_sub = tracing_subscriber::fmt()
            .with_max_level(tracing::Level::TRACE)
            .with_writer(std::io::sink)
            .finish();
        let _guard = tracing::subscriber::set_default(trace_sub);
        tracing_core::callsite::rebuild_interest_cache();
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_SNAPSHOT_HOURS",
            "99999999999999999",
        );
        project_portfolio_management::snapshots::spawn(ctx.clone());
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_SNAPSHOT_HOURS", "1");
        project_portfolio_management::snapshots::spawn(ctx.clone());
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_SCHEDULER_MINUTES",
            "not-a-num",
        );
        project_portfolio_management::scheduler::spawn(ctx.clone());
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_SCHEDULER_MINUTES",
            "99999999999999999",
        );
        project_portfolio_management::scheduler::spawn(ctx.clone());
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_SCHEDULED_JOBS_ENABLED",
            "true",
        );
        project_portfolio_management::scheduled_jobs::run_enabled(&ctx).await;
    }
}

/// AU-178: `on` switches the scheduled retention on, as it does every other on/off setting. It stayed a dry run.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn scheduled_retention_is_switched_on_by_the_word_on() {
    use project_portfolio_management::scheduled_jobs::{Job, RETENTION_APPLY_ENV, run_job};
    axa_test::own_process!();
    // SAFETY: `own_process!()` runs this test alone in its process.
    unsafe {
        std::env::set_var(RETENTION_APPLY_ENV, "on");
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_SEARCH_BOOT_REINDEX", "0");
    }
    request::<App, _, _>(|_request, ctx| async move {
        sqlx::raw_sql("DELETE FROM scheduled_job_runs WHERE job = 'retention_purge'")
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .unwrap();
        let now = project_portfolio_management::datetime::Timestamp::now();
        let ran = run_job(&ctx, Job::RetentionPurge, now).await.unwrap();
        assert!(format!("{ran:?}").contains("applied"), "{ran:?}");
    })
    .await;
}
