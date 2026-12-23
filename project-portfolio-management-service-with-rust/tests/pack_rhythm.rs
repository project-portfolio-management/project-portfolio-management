//! The monthly rhythm of the director pack (DP-12), end to end with real PASETO identities:
//! a schedule that drafts the month that just ended and never issues, a sweep that cannot draft twice, a
//! draft the schedule made that needs a review before it can be issued, a hand-made draft that stops short of
//! its period marked stale, and subscribers told with a link and never the body.
//!
//! Its **own process** (`own_process!`), for the same reason `enforcement.rs` is:
//! the auth posture (`require_auth`) and the ABAC policy are process-wide
//! `OnceLock`s, read once — sharing a process with the `tests/requests/`
//! suites would race whichever test happens to boot the app first.
//!
//! `#[ignore]`d — boots the app, so it needs PostgreSQL via
//! `DB_URL`. Run with
//! `cargo test --test main pack_rhythm:: -- --ignored`.
#![cfg(feature = "paseto")]

use axa_test::prelude::*;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use ed25519_dalek::SigningKey;
use project_portfolio_management::app::App;
use rusty_paseto::core::{Footer, Key, Paseto, PasetoAsymmetricPrivateKey, Payload, Public, V4};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::Row;

const SEED: [u8; 32] = [53; 32];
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
fn mint(kid: &str, sub: &str, attrs: &[(&str, &str)]) -> String {
    let iat: i64 = 1_700_000_000;
    let payload = json!({
        "sub": sub,
        "email": format!("{sub}@example.com"), "name": sub,
        "iss": ISSUER, "aud": AUDIENCE,
        "exp": iat + 10_000_000_000_i64, "iat": iat,
        "sid": "test-sid", "attrs": attrs.iter().fold(serde_json::Map::new(), |mut m, (k, v)| { m.insert((*k).to_string(), json!([v])); m }),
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

fn bearer(
    kid: &str,
    sub: &str,
    attrs: &[(&str, &str)],
) -> (axum::http::HeaderName, axum::http::HeaderValue) {
    auth_header(&mint(kid, sub, attrs))
}

const WRITER: &str = "3f2c6b7e-0000-4000-8000-0000000000a1";
const EDITOR: &str = "3f2c6b7e-0000-4000-8000-0000000000e1";
const ISSUER_SUB: &str = "3f2c6b7e-0000-4000-8000-0000000000e2";
const READER: &str = "3f2c6b7e-0000-4000-8000-0000000000d1";
const PARTNER: &str = "3f2c6b7e-0000-4000-8000-0000000000d2";
const OTHER: &str = "3f2c6b7e-0000-4000-8000-0000000000d3";

#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main pack_rhythm:: -- --ignored`"]
#[expect(clippy::too_many_lines)]
async fn a_schedule_drafts_an_office_reviews_a_person_issues_and_subscribers_are_told() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    // SAFETY: `own_process!` runs this test alone in its process, so nothing races the process-wide verifier.
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS", keys.to_string());
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH", "1");
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_ABAC_POLICY",
            json!({ "rules": [{ "effect": "allow", "actions": ["*"], "when": { "access": ["write", "admin"] } }] }).to_string(),
        );
    }
    let writer = bearer(&kid, WRITER, &[("access", "write")]);
    let editor = bearer(
        &kid,
        EDITOR,
        &[("access", "write"), ("directorpack", "editor")],
    );
    let issuer = bearer(
        &kid,
        ISSUER_SUB,
        &[("access", "write"), ("directorpack", "issuer")],
    );
    let reader = bearer(
        &kid,
        READER,
        &[("access", "write"), ("pack_audience", "board")],
    );
    let other = bearer(
        &kid,
        OTHER,
        &[("access", "write"), ("pack_audience", "board")],
    );
    let today = project_portfolio_management::datetime::Timestamp::now().date_naive();
    let prev = {
        let first = today.with_day(1).unwrap();
        let last = first.pred_opt().unwrap();
        format!("{:04}-{:02}", last.year(), last.month())
    };
    request::<App, _, _>(|request, ctx| async move {
        macro_rules! with { ($rb:expr, $who:expr) => { $rb.add_header($who.0.clone(), $who.1.clone()) }; }
        let url = "/api/director-pack-schedules";

        // ── who may schedule ──
        assert_eq!(with!(request.post(url), writer).json(&json!({ "audience": "board", "day_of_month": 5 })).await.status_code(), 403);
        for bad in [json!({ "audience": "board", "day_of_month": 0 }), json!({ "audience": "board", "day_of_month": 29 }), json!({ "audience": "club", "day_of_month": 5 })] {
            assert_eq!(with!(request.post(url), editor).json(&bad).await.status_code(), 422, "{bad}");
        }
        let s: Value = with!(request.post(url), editor).json(&json!({ "audience": "board", "day_of_month": 5 })).await.json();
        let sid = s["pid"].as_str().unwrap().to_string();
        assert!(s["next_run_date"].as_str().unwrap() > today.to_string().as_str(), "the first run is in the future: {s}");
        assert_eq!(with!(request.post(url), editor).json(&json!({ "audience": "board", "day_of_month": 6 })).await.status_code(), 409, "one schedule per audience");

        // ── nothing is due yet; then it is ──
        let none: Value = with!(request.post(&format!("{url}/sweep")), editor).await.json();
        assert_eq!((none["drafted"].as_array().unwrap().len(), none["issued"].as_i64()), (0, Some(0)));
        sqlx::raw_sql("UPDATE director_pack_schedules SET next_run_date = current_date - 1").execute(project_portfolio_management::db::pool(&ctx)).await.unwrap();
        assert_eq!(with!(request.post(&format!("{url}/sweep")), writer).await.status_code(), 403);
        let swept: Value = with!(request.post(&format!("{url}/sweep")), editor).await.json();
        assert_eq!(swept["drafted"].as_array().unwrap().len(), 1, "{swept}");
        assert_eq!(swept["issued"], 0, "a schedule never issues");
        let again: Value = with!(request.post(&format!("{url}/sweep")), editor).await.json();
        assert_eq!(again["drafted"].as_array().unwrap().len(), 0, "the date moved first, so it does not draft twice");
        let pid = swept["drafted"][0].as_str().unwrap().to_string();

        // The draft: the month that just ended, covering all of it, made by the schedule, not yet reviewed.
        let got: Value = with!(request.get(&format!("/api/director-packs/{pid}")), editor).await.json();
        let m = &got["pack"];
        assert_eq!((m["period"].as_str(), m["status"].as_str(), m["origin"].as_str(), m["reviewed"].as_bool()), (Some(prev.as_str()), Some("draft"), Some("scheduled"), Some(false)), "{m}");
        assert_eq!((m["covers_whole_period"].as_bool(), m["stale"].as_bool()), (Some(true), Some(false)));
        let packs: Value = with!(request.get("/api/director-packs"), issuer).await.json();
        assert!(packs["packs"].as_array().unwrap().iter().all(|p| p["status"] != "issued"), "still nothing issued");
        // A due schedule with the month already drafted skips it.
        sqlx::raw_sql("UPDATE director_pack_schedules SET next_run_date = current_date - 1").execute(project_portfolio_management::db::pool(&ctx)).await.unwrap();
        let skipped: Value = with!(request.post(&format!("{url}/sweep")), editor).await.json();
        assert_eq!((skipped["drafted"].as_array().unwrap().len(), skipped["skipped"].as_i64()), (0, Some(1)));
        let listed: Value = with!(request.get(url), editor).await.json();
        assert!(listed["schedules"][0]["last_result"].as_str().unwrap().starts_with("skipped"), "{listed}");

        // ── subscribers ──
        let subs = "/api/director-pack-subscriptions";
        assert_eq!(with!(request.put(subs), reader).json(&json!({ "audience": "executive", "subscribed": true })).await.status_code(), 403, "not an audience you may read");
        assert_eq!(with!(request.put(subs), writer).json(&json!({ "audience": "board", "subscribed": true })).await.status_code(), 403);
        with!(request.put(subs), reader).json(&json!({ "audience": "board", "subscribed": true })).await.assert_status_ok();
        with!(request.put(subs), reader).json(&json!({ "audience": "board", "subscribed": true })).await.assert_status_ok(); // idempotent
        with!(request.put(subs), other).json(&json!({ "audience": "board", "subscribed": true })).await.assert_status_ok();
        with!(request.put(subs), other).json(&json!({ "audience": "board", "subscribed": false })).await.assert_status_ok(); // and left again
        assert_eq!(with!(request.put(subs), reader).json(&json!({ "audience": "board", "subscribed": true, "person": PARTNER })).await.status_code(), 403, "only an editor subscribes someone else");
        with!(request.put(subs), editor).json(&json!({ "audience": "board", "subscribed": true, "person": PARTNER })).await.assert_status_ok();
        let mine: Value = with!(request.get(subs), reader).await.json();
        assert_eq!(mine["subscribed_to"], json!(["board"]));
        let rows = sqlx::query(sqlx::AssertSqlSafe("SELECT count(*) AS n FROM director_pack_subscriptions".to_string())).fetch_all(project_portfolio_management::db::pool(&ctx)).await.unwrap();
        assert_eq!(rows[0].try_get::<i64, _>("n").unwrap(), 2, "the reader and the partner, not the one who left");

        // ── the review comes before the issue ──
        assert_eq!(with!(request.post(&format!("/api/director-packs/{pid}/issue")), issuer).await.status_code(), 409, "not reviewed");
        assert_eq!(with!(request.post(&format!("/api/director-packs/{pid}/review")), writer).await.status_code(), 403);
        with!(request.post(&format!("/api/director-packs/{pid}/review")), editor).await.assert_status_ok();
        assert_eq!(with!(request.post(&format!("/api/director-packs/{pid}/review")), editor).await.status_code(), 409, "once");
        assert_eq!(with!(request.post(&format!("/api/director-packs/{pid}/issue")), editor).await.status_code(), 403, "an editor reviews; a person with the right issues");
        with!(request.post(&format!("/api/director-packs/{pid}/issue")), issuer).await.assert_status_ok();
        assert_eq!(with!(request.post(&format!("/api/director-packs/{pid}/review")), editor).await.status_code(), 409, "an issued pack is frozen");

        // ── the notices: a link, never the body ──
        let notes = sqlx::query(sqlx::AssertSqlSafe("SELECT recipient_ref, message FROM notifications WHERE kind = 'director_pack_issued' ORDER BY id".to_string())).fetch_all(project_portfolio_management::db::pool(&ctx)).await.unwrap();
        let told: Vec<(String, String)> = notes.iter().map(|r| (r.try_get("recipient_ref").unwrap(), r.try_get("message").unwrap())).collect();
        assert_eq!(told.len(), 2, "{told:?}");
        assert!(told.iter().any(|(r, _)| r == &format!("person:{READER}")) && told.iter().any(|(r, _)| r == &format!("person:{PARTNER}")));
        assert!(!told.iter().any(|(r, _)| r.contains(&OTHER.to_string())), "the one who left is not told");
        for (_, msg) in &told {
            assert!(msg.contains(&prev) && msg.contains("board") && msg.contains(&format!("/director-packs/{pid}")), "{msg}");
            assert!(msg.len() < 220 && !msg.contains("plans_included") && !msg.contains("portfolio_map"), "a link, not the body: {msg}");
        }
        // Issuing the same pack again is refused, so nobody is told twice.
        assert_eq!(with!(request.post(&format!("/api/director-packs/{pid}/issue")), issuer).await.status_code(), 409);

        // ── a hand-made draft that stops short of its period is stale ──
        let early = {
            let first = today.with_day(1).unwrap();
            let two_back = first.checked_sub_months(project_portfolio_management::datetime::Months::new(2)).unwrap();
            two_back.checked_add_signed(project_portfolio_management::datetime::Duration::days(2)).unwrap()
        };
        let d: Value = with!(request.post("/api/director-packs"), editor)
            .json(&json!({ "period": early.format("%Y-%m").to_string(), "audience": "executive", "cut_off": format!("{early}T12:00:00Z") })).await.json();
        assert_eq!((d["stale"].as_bool(), d["covers_whole_period"].as_bool(), d["origin"].as_str()), (Some(true), Some(false), Some("manual")), "{d}");
        assert_eq!(d["reviewed"], false);
        // A hand-made draft needs no review to be issued (the review gates only what the schedule drafts).
        with!(request.post(&format!("/api/director-packs/{}/issue", d["pid"].as_str().unwrap())), issuer).await.assert_status_ok();

        // ── off means off ──
        with!(request.put(&format!("{url}/{sid}")), editor).json(&json!({ "enabled": false })).await.assert_status_ok();
        sqlx::raw_sql("UPDATE director_pack_schedules SET next_run_date = current_date - 1").execute(project_portfolio_management::db::pool(&ctx)).await.unwrap();
        let off: Value = with!(request.post(&format!("{url}/sweep")), editor).await.json();
        assert_eq!((off["drafted"].as_array().unwrap().len(), off["skipped"].as_i64()), (0, Some(0)));
        assert_eq!(with!(request.put(&format!("{url}/{sid}")), editor).json(&json!({ "day_of_month": 31 })).await.status_code(), 422);

        // ── the database ──
        for (what, sql) in [
            ("a day of 30", "UPDATE director_pack_schedules SET day_of_month = 30".to_string()),
            ("a change to an issued pack's review", format!("UPDATE director_packs SET reviewed_by = 'x' WHERE pid = '{pid}'")),
        ] {
            assert!(sqlx::raw_sql(sqlx::AssertSqlSafe(&*sql)).execute(project_portfolio_management::db::pool(&ctx)).await.is_err(), "{what}");
        }
        let trail = sqlx::query(sqlx::AssertSqlSafe("SELECT action, actor FROM audit_logs WHERE action IN ('director_pack_drafted_by_schedule','director_pack_reviewed','director_pack_issued') ORDER BY id".to_string())).fetch_all(project_portfolio_management::db::pool(&ctx)).await.unwrap();
        let trail: Vec<(String, String)> = trail.iter().map(|r| (r.try_get("action").unwrap(), r.try_get("actor").unwrap())).collect();
        assert!(trail.contains(&("director_pack_drafted_by_schedule".to_string(), "schedule".to_string())), "{trail:?}");
        assert!(trail.contains(&("director_pack_reviewed".to_string(), EDITOR.to_string())));
        assert!(trail.contains(&("director_pack_issued".to_string(), ISSUER_SUB.to_string())));
    })
    .await;
}

/// What a run logs.
#[derive(Clone, Default)]
struct Log(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);

impl std::io::Write for Log {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// The backends of the drafts that wait for the table the body is computed from, which a test holds, oldest first, once
/// there are `at_least` that many.
async fn drafts_waiting(ctx: &axa::AppContext, at_least: usize) -> Vec<i32> {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    loop {
        let pids: Vec<i32> = sqlx::query_scalar(
            "SELECT a.pid FROM pg_locks l JOIN pg_stat_activity a USING (pid)
             WHERE NOT l.granted AND l.relation = 'plan_status_cadences'::regclass ORDER BY a.query_start",
        )
        .fetch_all(project_portfolio_management::db::pool(ctx))
        .await
        .unwrap();
        if pids.len() >= at_least {
            return pids;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "{at_least} drafts under way"
        );
    }
}

/// AU-138: a draft that takes longer than its claim. A failure of it leaves the claim of the sweeper that took over
/// alone; and when it was the last attempt, given up on meanwhile, the finished pack is kept: the month has its pack.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main pack_rhythm:: -- --ignored`"]
async fn a_draft_that_outlasts_its_claim_is_kept_and_a_late_failure_changes_nothing() {
    use project_portfolio_management::controllers::pack_rhythm::run_due;
    use sqlx::Connection;
    use tracing::instrument::WithSubscriber;
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read this variable yet.
    unsafe { std::env::set_var("DB_MAX_CONNECTIONS", "8") };
    request::<App, _, _>(|_request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let today = project_portfolio_management::tz::deployment_today();
        sqlx::query(
            "INSERT INTO director_pack_schedules (pid, audience, day_of_month, next_run_date, enabled)
             VALUES ($1, 'board', 5, current_date - 1, true)",
        )
        .bind(uuid::Uuid::new_v4())
        .execute(db)
        .await
        .unwrap();
        let mut other = sqlx::PgConnection::connect(&std::env::var("DB_URL").expect("DB_URL"))
            .await
            .unwrap();
        let log = Log::default();
        let sweeper = || {
            let (ctx, log) = (ctx.clone(), log.clone());
            let subscriber = tracing_subscriber::fmt().with_writer(move || log.clone()).finish();
            tokio::spawn(async move { run_due(&ctx, today).await.unwrap() }.with_subscriber(subscriber))
        };
        let later = "UPDATE work_attempts SET next_attempt_at = now() - interval '1 second'";
        let lock = "LOCK TABLE plan_status_cadences IN ACCESS EXCLUSIVE MODE";

        // The first sweeper's claim runs out, the second takes over, and then the first one's draft fails.
        let mut keeper = other.begin().await.unwrap();
        sqlx::query(lock).execute(&mut *keeper).await.unwrap();
        let first = sweeper();
        let backend = drafts_waiting(&ctx, 1).await[0];
        // By the database's clock, to the microsecond, so hosts whose clocks differ agree on when it runs out.
        let claimed_for: String =
            sqlx::query_scalar("SELECT (next_attempt_at - created_at)::text FROM work_attempts")
                .fetch_one(db)
                .await
                .unwrap();
        assert_eq!(claimed_for, "00:05:00");
        sqlx::query(later).execute(db).await.unwrap();
        let second = sweeper();
        drafts_waiting(&ctx, 2).await;
        let claim = "SELECT attempts, next_attempt_at::text FROM work_attempts";
        let before: (i32, String) = sqlx::query_as(claim).fetch_one(db).await.unwrap();
        sqlx::query("SELECT pg_cancel_backend($1)").bind(backend).execute(db).await.unwrap();
        assert_eq!(first.await.unwrap().failed, 1);
        let after: (i32, String) = sqlx::query_as(claim).fetch_one(db).await.unwrap();
        assert_eq!((before.0, &before), (2, &after), "the second sweeper's claim is as it was");
        let said = "SELECT coalesce(last_result, '') FROM director_pack_schedules";
        let result: String = sqlx::query_scalar(said).fetch_one(db).await.unwrap();
        assert_eq!(result, "", "the second is still at it");
        let logged = String::from_utf8(log.0.lock().unwrap().clone()).unwrap();
        assert!(logged.contains("WARN") && logged.contains("director pack"), "a failed draft is logged: {logged}");

        // The second becomes the last attempt; a third sweeper gives it up while it is still at work.
        sqlx::query("UPDATE work_attempts SET attempts = 5, next_attempt_at = now() - interval '1 second'")
            .execute(db)
            .await
            .unwrap();
        assert_eq!(sweeper().await.unwrap().failed, 1);
        let result: String = sqlx::query_scalar(said).fetch_one(db).await.unwrap();
        assert!(result.ends_with("given up after 5 attempts"), "{result}");
        keeper.rollback().await.unwrap();
        assert_eq!(second.await.unwrap().drafted.len(), 1, "the finished pack is kept");
        let packs: i64 = sqlx::query_scalar("SELECT count(*) FROM director_packs WHERE origin = 'scheduled'")
            .fetch_one(db)
            .await
            .unwrap();
        assert_eq!(packs, 1);
        let result: String = sqlx::query_scalar(said).fetch_one(db).await.unwrap();
        assert!(result.starts_with("drafted "), "{result}");
        assert_eq!(run_due(&ctx, today).await.unwrap().drafted.len(), 0, "the schedule is at its next month");
    })
    .await;
}

/// AU-138: the month was given up on by an attempt that failed with an error of its own, while the one before it was
/// still at work: its finished pack is kept as well. One whose schedule a person changed meanwhile is not.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main pack_rhythm:: -- --ignored`"]
async fn a_late_draft_is_kept_whatever_the_last_attempt_said() {
    use project_portfolio_management::controllers::pack_rhythm::run_due;
    use sqlx::Connection;
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read this variable yet.
    unsafe { std::env::set_var("DB_MAX_CONNECTIONS", "8") };
    request::<App, _, _>(|_request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let today = project_portfolio_management::tz::deployment_today();
        let mut other = sqlx::PgConnection::connect(&std::env::var("DB_URL").expect("DB_URL")).await.unwrap();
        let sweeper = || {
            let ctx = ctx.clone();
            tokio::spawn(async move { run_due(&ctx, today).await.unwrap() })
        };
        // The schedule ran last month too.
        sqlx::query(
            "INSERT INTO director_pack_schedules (pid, audience, day_of_month, next_run_date, last_run_on, enabled)
             VALUES ($1, 'board', 5, current_date - 1, current_date - 32, true)",
        )
        .bind(uuid::Uuid::new_v4())
        .execute(db)
        .await
        .unwrap();
        for changed_by_a_person in [true, false] {
            let mut keeper = other.begin().await.unwrap();
            sqlx::query("LOCK TABLE plan_status_cadences IN ACCESS EXCLUSIVE MODE").execute(&mut *keeper).await.unwrap();
            let slow = sweeper();
            drafts_waiting(&ctx, 1).await;
            if changed_by_a_person {
                sqlx::query("UPDATE director_pack_schedules SET next_run_date = current_date + 9").execute(db).await.unwrap();
            } else {
                sqlx::query("UPDATE work_attempts SET attempts = 4, next_attempt_at = now() - interval '1 second'")
                    .execute(db)
                    .await
                    .unwrap();
                let last = sweeper();
                let backend = drafts_waiting(&ctx, 2).await[1];
                sqlx::query("SELECT pg_cancel_backend($1)").bind(backend).execute(db).await.unwrap();
                assert_eq!(last.await.unwrap().failed, 1);
                let said: String = sqlx::query_scalar("SELECT last_result FROM director_pack_schedules").fetch_one(db).await.unwrap();
                assert!(said.ends_with("given up after 5 attempts") && !said.contains("stopped"), "{said}");
            }
            keeper.rollback().await.unwrap();
            let drafted = slow.await.unwrap().drafted.len();
            assert_eq!(drafted, usize::from(!changed_by_a_person));
            let packs: i64 = sqlx::query_scalar("SELECT count(*) FROM director_packs").fetch_one(db).await.unwrap();
            assert_eq!(packs, i64::from(!changed_by_a_person));
            if changed_by_a_person {
                sqlx::query("UPDATE director_pack_schedules SET next_run_date = current_date - 1").execute(db).await.unwrap();
                sqlx::query("DELETE FROM work_attempts").execute(db).await.unwrap();
            }
        }
        let said: String = sqlx::query_scalar("SELECT last_result FROM director_pack_schedules").fetch_one(db).await.unwrap();
        assert!(said.starts_with("drafted "), "{said}");
    })
    .await;
}
