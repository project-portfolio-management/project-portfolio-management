//! Notification sinks (LT-6, RM-11), end to end with real PASETO identities
//! and a real local HTTP receiver: enqueue-then-send, retries, per-channel
//! preferences, privacy between users, masked secrets, SSRF refusal, email.
//!
//! Its **own process** (`own_process!`), for the same reason `enforcement.rs` is:
//! the auth posture (`require_auth`) and the ABAC policy are process-wide
//! `OnceLock`s, read once — sharing a process with the `tests/requests/`
//! suites would race whichever test happens to boot the app first.
//!
//! `#[ignore]`d — boots the app, so it needs PostgreSQL via
//! `DB_URL`. Run with
//! `cargo test --test main sinks:: -- --ignored`.

#![expect(
    clippy::too_many_lines,
    reason = "request-level test: long, linear, short names; recorded under CQ-14"
)]
#![cfg(feature = "paseto")]

use axa_test::prelude::*;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use ed25519_dalek::SigningKey;
use project_portfolio_management::app::App;
use rusty_paseto::core::{Footer, Key, Paseto, PasetoAsymmetricPrivateKey, Payload, Public, V4};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const SEED: [u8; 32] = [31; 32];
const ISSUER: &str = "authentication-service";
const AUDIENCE: &str = "main-x-service";

/// The published Ed25519 key set plus its `kid`, derived the way the
/// verifier derives it (SHA-256 of the public key, base64url).
fn keys_and_kid() -> (Value, String) {
    let public = SigningKey::from_bytes(&SEED).verifying_key().to_bytes();
    let kid = URL_SAFE_NO_PAD.encode(Sha256::digest(public));
    let keys = json!({
        "keys": [{ "kty": "OKP", "crv": "Ed25519", "use": "sig",
                   "kid": kid, "x": URL_SAFE_NO_PAD.encode(public) }]
    });
    (keys, kid)
}

/// Mint a `v4.public` token for `sub`.
fn mint(kid: &str, sub: &str, access: &[&str]) -> String {
    let iat: i64 = 1_700_000_000;
    let payload = json!({
        "sub": sub,
        "email": format!("{sub}@example.com"), "name": sub,
        "iss": ISSUER, "aud": AUDIENCE,
        "exp": iat + 10_000_000_000_i64, "iat": iat,
        "sid": "test-sid", "attrs": { "access": access },
    })
    .to_string();
    let keypair = SigningKey::from_bytes(&SEED).to_keypair_bytes();
    let key = Key::<64>::from(keypair);
    let private = PasetoAsymmetricPrivateKey::<V4, Public>::from(&key);
    let footer = format!(r#"{{"kid":"{kid}"}}"#);
    let mut builder = Paseto::<V4, Public>::builder();
    builder.set_payload(Payload::from(payload.as_str()));
    builder.set_footer(Footer::from(footer.as_str()));
    builder.try_sign(&private).expect("sign")
}

fn auth_header(token: &str) -> (axum::http::HeaderName, axum::http::HeaderValue) {
    (
        axum::http::header::AUTHORIZATION,
        format!("Bearer {token}").parse().unwrap(),
    )
}

use std::sync::atomic::{AtomicU16, Ordering};
use std::sync::{Arc, Mutex};

const ALICE: &str = "3f2c6b7e-0000-4000-8000-00000000000a";
const BOB: &str = "3f2c6b7e-0000-4000-8000-00000000000b";

type Seen = Arc<Mutex<Vec<(String, axum::http::HeaderMap, String)>>>;

/// A local receiver: records `(path, headers, body)` and answers with whatever
/// status the test currently sets.
async fn receiver(status: Arc<AtomicU16>) -> (String, Seen) {
    let seen: Seen = Arc::new(Mutex::new(Vec::new()));
    let sink = seen.clone();
    let app = axum::Router::new().fallback(move |req: axum::extract::Request| {
        let (sink, status) = (sink.clone(), status.clone());
        async move {
            let path = req.uri().path().to_string();
            let headers = req.headers().clone();
            let body = axum::body::to_bytes(req.into_body(), 1 << 20)
                .await
                .unwrap_or_default();
            sink.lock()
                .unwrap()
                .push((path, headers, String::from_utf8_lossy(&body).to_string()));
            axum::http::StatusCode::from_u16(status.load(Ordering::SeqCst)).unwrap()
        }
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.ok() });
    (base, seen)
}

/// LT-6 / RM-11 acceptance.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main sinks:: -- --ignored`"]
async fn deliveries_are_enqueued_sent_retried_filtered_and_private() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    let status = Arc::new(AtomicU16::new(200));
    let (base, seen) = receiver(status.clone()).await;
    // SAFETY: `own_process!` runs this test alone in its process, so no other test races the
    // process-wide verifier `OnceLock` or these variables.
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS", keys.to_string());
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_SINKS_ALLOW_LOOPBACK", "1");
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_SINKS_TICK_SECS", "0");
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_EMAIL_FROM",
            "noreply@ppm.example.com",
        );
    }
    let (ak, av) = auth_header(&mint(&kid, ALICE, &["write"]));
    let (bk, bv) = auth_header(&mint(&kid, BOB, &["write"]));
    let (ck, cv) = auth_header(&mint(&kid, "carol", &["write"]));

    request::<App, _, _>(|request, ctx| async move {
        let plan: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Apollo" }))
            .await
            .json();
        let p = plan["pid"].as_str().expect("plan pid").to_string();
        let assign_to = |who: &str| {
            let (request, p) = (&request, p.clone());
            let body = json!({ "assignee_ref": format!("person:{who}") });
            async move {
                let t: Value = request.post(&format!("/api/plans/{p}/tasks")).json(&json!({ "title": "Ship" })).await.json();
                let t = t["pid"].as_str().unwrap().to_string();
                request.post(&format!("/api/plans/{p}/tasks/{t}/assign")).json(&body).await.assert_status_ok();
            }
        };
        let add = |k: axum::http::HeaderName, v: axum::http::HeaderValue, body: Value| {
            let request = &request;
            async move { request.post("/api/me/notification-sinks").add_header(k, v).json(&body).await }
        };

        // Refusals: an internal address, a plain-http public host, a name that
        // is internal, telegram without a chat id, and an identity with no user id.
        for bad in [
            json!({ "kind": "slack", "destination": "https://10.0.0.5/hook" }),
            json!({ "kind": "slack", "destination": "https://169.254.169.254/latest" }),
            json!({ "kind": "webhook", "destination": "http://hooks.example.com/x" }),
            json!({ "kind": "slack", "destination": "https://db.internal/x" }),
            json!({ "kind": "telegram", "destination": "https://api.telegram.org/bot1:x/sendMessage" }),
            json!({ "kind": "email", "destination": "a@example.com\r\nBcc: x@y.z" }),
            json!({ "kind": "fax", "destination": "x" }),
        ] {
            assert_eq!(add(ak.clone(), av.clone(), bad.clone()).await.status_code(), 422, "{bad}");
        }
        assert_eq!(add(ck.clone(), cv.clone(), json!({ "kind": "email", "destination": "c@example.com" })).await.status_code(), 422, "non-UUID sub");
        assert_eq!(request.post("/api/me/notification-sinks").json(&json!({})).await.status_code(), 401);

        // Register a webhook, a slack sink and (for Bob) a webhook of his own.
        let hook: Value = add(ak.clone(), av.clone(), json!({ "kind": "webhook", "destination": format!("{base}/hook") })).await.json();
        let slack: Value = add(ak.clone(), av.clone(), json!({ "kind": "slack", "destination": format!("{base}/slack/SECRET9999") })).await.json();
        add(bk.clone(), bv.clone(), json!({ "kind": "webhook", "destination": format!("{base}/bobs-hook") })).await.assert_status_ok();
        assert!(slack["destination"].as_str().unwrap().ends_with("…9999"), "masked: {slack}");
        assert!(!slack["destination"].as_str().unwrap().contains("SECRET"), "never the full secret");
        let listed: Value = request.get("/api/me/notification-sinks").add_header(ak.clone(), av.clone()).await.json();
        assert_eq!(listed.as_array().unwrap().len(), 2, "only Alice's own");
        assert!(!format!("{listed}").contains("SECRET"));

        // A notification ENQUEUES; nothing is sent in its path.
        assign_to(ALICE).await;
        assert!(seen.lock().unwrap().is_empty(), "no delivery happened inside the notification");
        let sent = ctx_run(&ctx).await;
        assert_eq!(sent.sent, 2, "webhook + slack");
        {
            let log = seen.lock().unwrap();
            assert_eq!(log.len(), 2);
            let hook_req = log.iter().find(|(path, _, _)| path == "/hook").expect("webhook");
            assert!(hook_req.1.get("x-mxi-event-id").is_some());
            let body: Value = serde_json::from_str(&hook_req.2).unwrap();
            assert_eq!(body["kind"], "task_assigned");
            let slack_req = log.iter().find(|(path, _, _)| path.starts_with("/slack")).expect("slack");
            assert!(slack_req.2.starts_with(r#"{"text":"You were assigned"#), "{}", slack_req.2);
            assert!(!log.iter().any(|(path, _, _)| path == "/bobs-hook"), "Bob's sink got none of Alice's notifications");
        }

        // A failing destination is retried with backoff and never lost.
        seen.lock().unwrap().clear();
        status.store(500, Ordering::SeqCst);
        assign_to(ALICE).await;
        let r = ctx_run(&ctx).await;
        assert_eq!((r.sent, r.retrying), (0, 2));
        let sid = hook["pid"].as_str().unwrap();
        let deliveries: Value = request
            .get(&format!("/api/me/notification-sinks/{sid}/deliveries"))
            .add_header(ak.clone(), av.clone())
            .await
            .json();
        assert_eq!(deliveries[0]["status"], "pending");
        assert_eq!(deliveries[0]["attempts"], 1);
        assert!(deliveries[0]["last_error"].as_str().unwrap().starts_with("HTTP 500"));
        // Not due yet: another pass sends nothing.
        assert_eq!(ctx_run(&ctx).await.retrying + ctx_run(&ctx).await.sent, 0);
        // Make them due, recover the destination, and they go through.
        {
            sqlx::query("UPDATE sink_deliveries SET next_attempt_at = $1 WHERE status = $2")
                .bind(project_portfolio_management::datetime::Timestamp::now().checked_sub_signed(project_portfolio_management::datetime::Duration::minutes(1)).unwrap())
                .bind("pending")
                .execute(project_portfolio_management::db::pool(&ctx))
                .await
                .unwrap();
        }
        status.store(200, Ordering::SeqCst);
        assert_eq!(ctx_run(&ctx).await.sent, 2, "delivered on the retry");

        // Per-channel preferences: chat switched off for this kind ⇒ only the webhook.
        seen.lock().unwrap().clear();
        request
            .put("/api/me/notification-prefs")
            .add_header(ak.clone(), av.clone())
            .json(&json!({ "kind": "task_assigned", "channel": "chat", "enabled": false }))
            .await
            .assert_status_ok();
        assign_to(ALICE).await;
        assert_eq!(ctx_run(&ctx).await.sent, 1);
        assert!(seen.lock().unwrap().iter().all(|(path, _, _)| path == "/hook"), "no chat message");

        // Email: delivered through the mailer when configured, and carries only the text.
        let before = ctx.shared_store.get::<project_portfolio_management::email::Mailer>().expect("a stub mailer in test").deliveries().count;
        add(ak.clone(), av.clone(), json!({ "kind": "email", "destination": "alice@example.com" })).await.assert_status_ok();
        assign_to(ALICE).await;
        let r = ctx_run(&ctx).await;
        assert!(r.sent >= 2, "webhook + email: {r:?}");
        let after = ctx.shared_store.get::<project_portfolio_management::email::Mailer>().unwrap().deliveries();
        assert_eq!(after.count, before + 1);
        assert!(after.messages.last().unwrap().contains("You were assigned"));

        // Removing a sink (POST twin) stops its deliveries; Bob cannot remove Alice's.
        assert_eq!(
            request.post(&format!("/api/me/notification-sinks/{sid}/delete")).add_header(bk.clone(), bv.clone()).await.status_code(),
            404
        );
        request.post(&format!("/api/me/notification-sinks/{sid}/delete")).add_header(ak.clone(), av.clone()).await.assert_status_ok();
        seen.lock().unwrap().clear();
        assign_to(ALICE).await;
        ctx_run(&ctx).await;
        assert!(seen.lock().unwrap().iter().all(|(path, _, _)| path != "/hook"), "the removed webhook gets nothing");
    })
    .await;
}

/// A receiver that keeps the first request waiting until `release` is notified, and answers every later one at once.
/// Returns its address, the paths it was sent, and a signal that the first request has arrived.
async fn slow_receiver(
    release: Arc<tokio::sync::Notify>,
) -> (String, Arc<Mutex<Vec<String>>>, Arc<tokio::sync::Notify>) {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let arrived = Arc::new(tokio::sync::Notify::new());
    let (log, first) = (seen.clone(), arrived.clone());
    let app = axum::Router::new().fallback(move |req: axum::extract::Request| {
        let (log, first, release) = (log.clone(), first.clone(), release.clone());
        async move {
            let slow = {
                let mut log = log.lock().unwrap();
                log.push(req.uri().path().to_string());
                log.len() == 1
            };
            if slow {
                first.notify_one();
                release.notified().await;
            }
            axum::http::StatusCode::OK
        }
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.ok() });
    (base, seen, arrived)
}

/// AU-133: a sender claims each delivery just before it sends it, so a slow target does not let the claims on the
/// deliveries behind it run out, for a second sender to send them too.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main sinks:: -- --ignored`"]
async fn two_senders_and_a_slow_target_deliver_each_notification_once() {
    axa_test::own_process!();
    let release = Arc::new(tokio::sync::Notify::new());
    let (base, seen, arrived) = slow_receiver(release.clone()).await;
    // SAFETY: `own_process!` runs this test alone in its process.
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_SINKS_ALLOW_LOOPBACK", "1");
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_SINKS_TICK_SECS", "0");
    }
    request::<App, _, _>(|_request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let note = uuid::Uuid::new_v4();
        sqlx::query(
            "INSERT INTO notifications (pid, recipient_ref, subject_kind, subject_pid, kind, message)
             VALUES ($1, $2, 'task', $1, 'task_assigned', 'You were assigned')",
        )
        .bind(note)
        .bind(format!("person:{ALICE}"))
        .execute(db)
        .await
        .unwrap();
        for path in ["/one", "/two", "/three"] {
            let sink = uuid::Uuid::new_v4();
            sqlx::query(
                "INSERT INTO notification_sinks (pid, sub, kind, destination, settings, enabled)
                 VALUES ($1, $2, 'webhook', $3, '{}', true)",
            )
            .bind(sink)
            .bind(ALICE)
            .bind(format!("{base}{path}"))
            .execute(db)
            .await
            .unwrap();
            sqlx::query(
                "INSERT INTO sink_deliveries (pid, sink_pid, notification_pid, status, attempts, next_attempt_at)
                 VALUES ($1, $2, $3, 'pending', 0, now() - interval '1 hour')",
            )
            .bind(uuid::Uuid::new_v4())
            .bind(sink)
            .bind(note)
            .execute(db)
            .await
            .unwrap();
        }
        let first = {
            let ctx = ctx.clone();
            tokio::spawn(async move { ctx_run(&ctx).await })
        };
        arrived.notified().await;
        // As if the first target had taken 61 seconds so far.
        sqlx::query("UPDATE sink_deliveries SET next_attempt_at = next_attempt_at - interval '61 seconds'")
            .execute(db)
            .await
            .unwrap();
        let second = ctx_run(&ctx).await;
        release.notify_one();
        let first = first.await.unwrap();
        let mut paths = seen.lock().unwrap().clone();
        paths.sort();
        assert_eq!(paths, ["/one", "/three", "/two"], "each target is sent the notification once");
        assert_eq!((first.sent, second.sent), (1, 2));
    })
    .await;
}

/// What a receiver does with each request: it says that one has arrived, then waits for the status to answer.
type Held = tokio::sync::mpsc::UnboundedSender<tokio::sync::oneshot::Sender<u16>>;

/// A receiver whose every request is answered by the test, through the channel it gets.
async fn held_receiver(held: Held) -> String {
    let app = axum::Router::new().fallback(move || {
        let held = held.clone();
        async move {
            let (answer, answered) = tokio::sync::oneshot::channel();
            held.send(answer).unwrap();
            axum::http::StatusCode::from_u16(answered.await.unwrap_or(500)).unwrap()
        }
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.ok() });
    base
}

/// One notification to Alice with one due delivery to a new sink of hers. Returns the sink's and the delivery's pids.
async fn one_delivery(
    ctx: &axa::AppContext,
    kind: &str,
    destination: &str,
) -> (uuid::Uuid, uuid::Uuid) {
    let db = project_portfolio_management::db::pool(ctx);
    let (note, sink, delivery) = (
        uuid::Uuid::new_v4(),
        uuid::Uuid::new_v4(),
        uuid::Uuid::new_v4(),
    );
    sqlx::query(
        "INSERT INTO notifications (pid, recipient_ref, subject_kind, subject_pid, kind, message)
         VALUES ($1, $2, 'task', $1, 'task_assigned', 'You were assigned')",
    )
    .bind(note)
    .bind(format!("person:{ALICE}"))
    .execute(db)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO notification_sinks (pid, sub, kind, destination, settings, enabled)
         VALUES ($1, $2, $3, $4, '{}', true)",
    )
    .bind(sink)
    .bind(ALICE)
    .bind(kind)
    .bind(destination)
    .execute(db)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO sink_deliveries (pid, sink_pid, notification_pid, status, attempts, next_attempt_at)
         VALUES ($1, $2, $3, 'pending', 0, now() - interval '1 hour')",
    )
    .bind(delivery)
    .bind(sink)
    .bind(note)
    .execute(db)
    .await
    .unwrap();
    (sink, delivery)
}

/// Lets every claim and every wait run out.
async fn later(ctx: &axa::AppContext) {
    sqlx::raw_sql(
        "UPDATE sink_deliveries SET next_attempt_at = now() - interval '1 second' WHERE next_attempt_at IS NOT NULL;
         UPDATE email_deliveries SET next_attempt_at = now() - interval '1 second' WHERE next_attempt_at IS NOT NULL",
    )
    .execute(project_portfolio_management::db::pool(ctx))
    .await
    .unwrap();
}

/// A delivery's status, attempts and last error.
async fn state(ctx: &axa::AppContext, delivery: uuid::Uuid) -> (String, i32, String) {
    sqlx::query_as(
        "SELECT status, attempts, coalesce(last_error, '') FROM sink_deliveries WHERE pid = $1",
    )
    .bind(delivery)
    .fetch_one(project_portfolio_management::db::pool(ctx))
    .await
    .unwrap()
}

/// AU-133: a sender whose claim ran out does not write over what the sender that took over recorded, and an attempt
/// is counted when it is claimed, so a delivery whose sender stops in the send is not tried for ever.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main sinks:: -- --ignored`"]
async fn a_lost_claim_records_nothing_and_a_stopped_sender_has_used_an_attempt() {
    axa_test::own_process!();
    let (held, mut arrived) = tokio::sync::mpsc::unbounded_channel();
    let base = held_receiver(held).await;
    // SAFETY: `own_process!` runs this test alone in its process.
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_SINKS_ALLOW_LOOPBACK", "1");
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_SINKS_TICK_SECS", "0");
    }
    request::<App, _, _>(|_request, ctx| async move {
        let sender = || {
            let ctx = ctx.clone();
            tokio::spawn(async move { ctx_run(&ctx).await })
        };
        // The first sender's claim runs out while its target is slow; the second delivers; then the first hears of a
        // failure.
        let (_, delivery) = one_delivery(&ctx, "webhook", &format!("{base}/a")).await;
        let first = sender();
        let slow = arrived.recv().await.unwrap();
        // By the database's clock, to the microsecond, so hosts whose clocks differ agree on when it runs out.
        let lasts =
            "SELECT (next_attempt_at - updated_at)::text FROM sink_deliveries WHERE pid = $1";
        let db = project_portfolio_management::db::pool(&ctx);
        let claimed_for: String = sqlx::query_scalar(lasts)
            .bind(delivery)
            .fetch_one(db)
            .await
            .unwrap();
        assert_eq!(claimed_for, "00:05:00");
        later(&ctx).await;
        let second = sender();
        arrived.recv().await.unwrap().send(200).unwrap();
        assert_eq!(second.await.unwrap().sent, 1);
        slow.send(500).unwrap();
        let first = first.await.unwrap();
        assert_eq!(
            state(&ctx, delivery).await,
            ("sent".into(), 2, String::new())
        );
        assert_eq!(
            (first.sent, first.retrying, first.failed),
            (0, 0, 0),
            "nothing of its own to count"
        );
        later(&ctx).await;
        assert_eq!(ctx_run(&ctx).await.sent, 0, "not sent again");

        // Five senders that stop in the send: five attempts, and then it is given up on.
        let (_, delivery) = one_delivery(&ctx, "webhook", &format!("{base}/b")).await;
        for attempt in 1..=5 {
            let stopped = sender();
            let _unanswered = arrived.recv().await.unwrap();
            stopped.abort();
            assert!(stopped.await.is_err());
            assert_eq!(
                state(&ctx, delivery).await.1,
                attempt,
                "counted when claimed"
            );
            later(&ctx).await;
        }
        let last = sender();
        let again = tokio::time::timeout(std::time::Duration::from_secs(20), last).await;
        assert_eq!(again.expect("nothing is sent").unwrap().failed, 1);
        let (status, attempts, why) = state(&ctx, delivery).await;
        assert_eq!((status.as_str(), attempts), ("failed", 5));
        assert!(
            why.contains("stopped before its result was recorded"),
            "{why}"
        );
    })
    .await;
}

/// A mail server that never answers; it says when a message has arrived.
struct SilentServer(tokio::sync::Notify);

#[async_trait::async_trait]
impl project_portfolio_management::email::Sender for SilentServer {
    fn name(&self) -> &'static str {
        "silent"
    }

    async fn send(
        &self,
        _message: &project_portfolio_management::email::Message,
    ) -> Result<(), project_portfolio_management::email::SendError> {
        self.0.notify_one();
        std::future::pending().await
    }
}

/// AU-133: when a sink's delivery is closed, the email it was sending is closed too: its owner removed the sink, or the
/// last attempt stopped. The email retry pass leaves a sink's emails to the sink, so nothing else would close them.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main sinks:: -- --ignored`"]
async fn an_email_left_by_a_stopped_sender_is_closed_with_its_delivery() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process.
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_SINKS_TICK_SECS", "0");
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_EMAIL_FROM",
            "noreply@ppm.example.com",
        );
    }
    let server = Arc::new(SilentServer(tokio::sync::Notify::new()));
    project_portfolio_management::email::override_sender(Some(server.clone()));
    request::<App, _, _>(|_request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let email = |delivery: uuid::Uuid| async move {
            sqlx::query_as::<_, (String, bool, String)>(
                "SELECT status, next_attempt_at IS NULL, coalesce(last_error, '') FROM email_deliveries
                 WHERE kind = 'sink' AND subject_ref = $1",
            )
            .bind(delivery)
            .fetch_one(db)
            .await
            .unwrap()
        };
        for removed in [true, false] {
            let (sink, delivery) = one_delivery(&ctx, "email", "alice@example.com").await;
            for _ in 0..if removed { 1 } else { 5 } {
                let stopped = tokio::spawn({
                    let ctx = ctx.clone();
                    async move { ctx_run(&ctx).await }
                });
                server.0.notified().await;
                stopped.abort();
                assert!(stopped.await.is_err());
                later(&ctx).await;
            }
            assert_eq!(email(delivery).await.0, "queued");
            if removed {
                sqlx::query("UPDATE notification_sinks SET deleted_at = now() WHERE pid = $1")
                    .bind(sink)
                    .execute(db)
                    .await
                    .unwrap();
            }
            let run = tokio::time::timeout(std::time::Duration::from_secs(20), ctx_run(&ctx)).await;
            let run = run.expect("nothing is sent");
            assert_eq!((run.skipped, run.failed), if removed { (1, 0) } else { (0, 1) });
            let (status, never_again, why) = email(delivery).await;
            assert_eq!((status.as_str(), never_again), ("failed", true), "{why}");
            assert!(!why.is_empty());
        }
    })
    .await;
}

/// AU-133: a delivery that was made is recorded as made, though its sender's claim ran out: over a failure of the next
/// sender, and over a giving up; not over a delivery that was skipped because its sink is gone.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main sinks:: -- --ignored`"]
async fn a_late_success_is_recorded_unless_the_sink_is_gone() {
    axa_test::own_process!();
    let (held, mut arrived) = tokio::sync::mpsc::unbounded_channel();
    let base = held_receiver(held).await;
    // SAFETY: `own_process!` runs this test alone in its process.
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_SINKS_ALLOW_LOOPBACK", "1");
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_SINKS_TICK_SECS", "0");
    }
    request::<App, _, _>(|_request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let sender = || {
            let ctx = ctx.clone();
            tokio::spawn(async move { ctx_run(&ctx).await })
        };
        // What the next sender answers, what stands meanwhile, and what stands once the first has succeeded.
        for (case, meanwhile, at_the_end) in [
            ("fails for now", "pending", "sent"),
            ("fails for good", "failed", "sent"),
            ("gives up", "failed", "sent"),
            ("finds no sink", "skipped", "skipped"),
        ] {
            let (sink, delivery) = one_delivery(&ctx, "webhook", &format!("{base}/a")).await;
            let first = sender();
            let slow = arrived.recv().await.unwrap();
            later(&ctx).await;
            match case {
                "gives up" => {
                    sqlx::query("UPDATE sink_deliveries SET attempts = 5 WHERE pid = $1")
                        .bind(delivery)
                        .execute(db)
                        .await
                        .unwrap();
                }
                "finds no sink" => {
                    sqlx::query("UPDATE notification_sinks SET deleted_at = now() WHERE pid = $1")
                        .bind(sink)
                        .execute(db)
                        .await
                        .unwrap();
                }
                _ => {}
            }
            let second = sender();
            if case.starts_with("fails") {
                let code = if meanwhile == "pending" { 500 } else { 400 };
                arrived.recv().await.unwrap().send(code).unwrap();
            }
            second.await.unwrap();
            assert_eq!(state(&ctx, delivery).await.0, meanwhile, "{case}");
            slow.send(200).unwrap();
            let sent = first.await.unwrap().sent;
            assert_eq!(sent, usize::from(at_the_end == "sent"), "{case}");
            let (status, _, why) = state(&ctx, delivery).await;
            assert_eq!(
                (status.as_str(), why.as_str()),
                (at_the_end, ""),
                "{case}: {why}"
            );
            later(&ctx).await;
            let again = tokio::time::timeout(std::time::Duration::from_secs(20), sender()).await;
            assert_eq!(again.expect("nothing is sent").unwrap().sent, 0, "{case}");
        }
    })
    .await;
}

/// AU-133: the same for a sink's email: sent late, it and its delivery are `sent`, unless the sink is gone.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main sinks:: -- --ignored`"]
async fn an_email_sent_late_is_recorded_with_its_delivery() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process.
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_SINKS_TICK_SECS", "0");
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_EMAIL_FROM",
            "noreply@ppm.example.com",
        );
    }
    let server = Arc::new(HeldServer::default());
    project_portfolio_management::email::override_sender(Some(server.clone()));
    request::<App, _, _>(|_request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        for (removed, at_the_end) in [(false, ("sent", "sent")), (true, ("skipped", "failed"))] {
            let (sink, delivery) = one_delivery(&ctx, "email", "alice@example.com").await;
            let first = tokio::spawn({
                let ctx = ctx.clone();
                async move { ctx_run(&ctx).await }
            });
            server.arrived.notified().await;
            later(&ctx).await;
            let closing = if removed {
                "UPDATE notification_sinks SET deleted_at = now() WHERE pid = $1"
            } else {
                "UPDATE sink_deliveries SET attempts = 5 WHERE sink_pid = $1"
            };
            sqlx::query(closing).bind(sink).execute(db).await.unwrap();
            ctx_run(&ctx).await;
            let row = || async move {
                sqlx::query_as::<_, (String, String)>(
                    "SELECT d.status, e.status FROM sink_deliveries d JOIN email_deliveries e ON e.subject_ref = d.pid
                     WHERE d.pid = $1 AND e.kind = 'sink'",
                )
                .bind(delivery)
                .fetch_one(db)
                .await
                .unwrap()
            };
            assert_eq!(row().await.1, "failed", "closed with its delivery");
            server.release.notify_one();
            first.await.unwrap();
            let (of_sink, of_email) = row().await;
            assert_eq!((of_sink.as_str(), of_email.as_str()), at_the_end);
        }
    })
    .await;
}

/// A mail server that takes a message when the test lets it.
#[derive(Default)]
struct HeldServer {
    /// A message has arrived.
    arrived: tokio::sync::Notify,
    /// Lets it go.
    release: tokio::sync::Notify,
}

#[async_trait::async_trait]
impl project_portfolio_management::email::Sender for HeldServer {
    fn name(&self) -> &'static str {
        "held"
    }

    async fn send(
        &self,
        _message: &project_portfolio_management::email::Message,
    ) -> Result<(), project_portfolio_management::email::SendError> {
        self.arrived.notify_one();
        self.release.notified().await;
        Ok(())
    }
}

async fn ctx_run(
    ctx: &axa::AppContext,
) -> project_portfolio_management::controllers::sinks::Dispatched {
    project_portfolio_management::controllers::sinks::run_due(ctx, 100)
        .await
        .expect("dispatch")
}
