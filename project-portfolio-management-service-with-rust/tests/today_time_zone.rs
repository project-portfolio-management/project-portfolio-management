//! The administrator's "today" time zone, end to end with real PASETO identities: anyone signed in can
//! read it, it starts as UTC, only an administrator can change it (`403` otherwise, `422` for a name that
//! is not an IANA zone), a change is audited with the before and after, and an instance that missed the
//! change converges on the stored value when it next refreshes.
//!
//! Its **own process** (`own_process!`) (the verifier is a process-wide `OnceLock`). `#[ignore]`d: needs PostgreSQL.
//! Run with `cargo test --test main today_time_zone:: -- --ignored`.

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
const ADMIN: &str = "3f2c6b7e-0000-4000-8000-0000000000ad";

#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main today_time_zone:: -- --ignored`"]
async fn an_administrator_sets_the_zone_that_defines_today() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    // SAFETY: `own_process!` runs this test alone in its process, so nothing races the process-wide verifier or these settings.
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS", keys.to_string());
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH", "1");
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_ABAC_POLICY",
            json!({ "rules": [{ "effect": "allow", "actions": ["*"], "when": { "access": ["write", "admin"] } }] }).to_string(),
        );
    }
    let writer = bearer(&kid, WRITER, &[("access", "write")]);
    let admin = bearer(&kid, ADMIN, &[("access", "admin")]);
    request::<App, _, _>(|request, ctx| async move {
        let url = "/api/settings/today-time-zone";
        // Start from nothing stored, whatever an earlier run left.
        sqlx::raw_sql("DELETE FROM deployment_settings WHERE key = 'today_time_zone'").execute(project_portfolio_management::db::pool(&ctx))
            .await
            .unwrap();
        project_portfolio_management::controllers::settings::refresh(&ctx).await.unwrap();

        // Default: UTC, and it says so.
        let got = request.get(url).add_header(writer.0.clone(), writer.1.clone()).await;
        got.assert_status_ok();
        let v: Value = got.json();
        assert_eq!((v["time_zone"].as_str(), v["source"].as_str()), (Some("UTC"), Some("default")));
        assert_eq!(v["today"], project_portfolio_management::datetime::Timestamp::now().date_naive().to_string());

        // A writer who is not an administrator cannot change it.
        let r = request.put(url).add_header(writer.0.clone(), writer.1.clone()).json(&json!({ "time_zone": "Pacific/Auckland" })).await;
        assert_eq!(r.status_code(), 403, "{}", r.text());
        let r = request.delete(url).add_header(writer.0.clone(), writer.1.clone()).await;
        assert_eq!(r.status_code(), 403, "{}", r.text());

        // An administrator cannot set a fixed offset, an abbreviation or nonsense.
        for bad in ["+02:00", "PST", "Mars/Olympus", ""] {
            let r = request.put(url).add_header(admin.0.clone(), admin.1.clone()).json(&json!({ "time_zone": bad })).await;
            assert_eq!(r.status_code(), 422, "{bad:?}: {}", r.text());
        }
        assert_eq!(request.get(url).add_header(admin.0.clone(), admin.1.clone()).await.json::<Value>()["time_zone"], "UTC");

        // An administrator sets Honolulu (UTC-10, no daylight saving): "today" follows it.
        let r = request.put(url).add_header(admin.0.clone(), admin.1.clone()).json(&json!({ "time_zone": "Pacific/Honolulu" })).await;
        r.assert_status_ok();
        let v: Value = r.json();
        assert_eq!((v["time_zone"].as_str(), v["source"].as_str(), v["updated_by"].as_str()), (Some("Pacific/Honolulu"), Some("admin"), Some(ADMIN)));
        let honolulu: project_portfolio_management::datetime::Tz = "Pacific/Honolulu".parse().unwrap();
        assert_eq!(v["today"], project_portfolio_management::datetime::Timestamp::now().with_timezone(&honolulu).date_naive().to_string());

        // The change is audited with the before and after.
        let row = sqlx::query("SELECT snapshot::text AS s FROM audit_logs WHERE action = 'today_time_zone_changed' ORDER BY id DESC LIMIT 1").fetch_optional(project_portfolio_management::db::pool(&ctx)).await.unwrap().expect("an audit row");
        let snap: Value = serde_json::from_str(&row.try_get::<String, _>("s").unwrap()).unwrap();
        assert_eq!((snap["before"].as_str(), snap["after"].as_str()), (Some("UTC"), Some("Pacific/Honolulu")));

        // Another instance that missed the change picks it up from the table on its next refresh.
        project_portfolio_management::tz::set_today_zone(project_portfolio_management::datetime::Tz::UTC);
        project_portfolio_management::controllers::settings::refresh(&ctx).await.unwrap();
        assert_eq!(project_portfolio_management::tz::today_zone(), honolulu);

        // Back to the default.
        let r = request.delete(url).add_header(admin.0.clone(), admin.1.clone()).await;
        r.assert_status_ok();
        let v: Value = r.json();
        assert_eq!((v["time_zone"].as_str(), v["source"].as_str()), (Some("UTC"), Some("default")));
        project_portfolio_management::controllers::settings::refresh(&ctx).await.unwrap();
        assert_eq!(project_portfolio_management::tz::today_zone(), project_portfolio_management::datetime::Tz::UTC);
    })
    .await;
}

/// AU-178: a stored instant is dated in the zone that defines "today", like the day it is compared with. Each figure here
/// read the UTC date, so what was done in the morning in Auckland counted for the day before, and on the first of a month for
/// the month before.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main today_time_zone:: -- --ignored`"]
#[expect(clippy::too_many_lines)]
async fn what_was_done_is_dated_in_the_zone_that_defines_today() {
    use project_portfolio_management::datetime::{Duration, Timestamp, Tz};
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process, so nothing races these settings.
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH", "0");
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_SEARCH_BOOT_REINDEX", "0");
    }
    request::<App, _, _>(|request, ctx| async move {
        let auckland: Tz = "Pacific/Auckland".parse().unwrap();
        // Stored, not only set: the refresher that starts with the service reads the table.
        sqlx::raw_sql(
            "INSERT INTO deployment_settings (key, value, updated_at) VALUES ('today_time_zone', 'Pacific/Auckland', now())
             ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value",
        )
        .execute(project_portfolio_management::db::pool(&ctx))
        .await
        .unwrap();
        project_portfolio_management::controllers::settings::refresh(&ctx)
            .await
            .unwrap();
        assert_eq!(project_portfolio_management::tz::today_zone(), auckland);
        let run = async |sql: &'static str, pid: &str, at: Timestamp| {
            sqlx::query(sql)
                .bind(pid)
                .bind(at)
                .execute(project_portfolio_management::db::pool(&ctx))
                .await
                .unwrap_or_else(|e| panic!("{sql}: {e}"));
        };
        let make = async |path: String, body: Value| {
            let r = request.post(&path).json(&body).await;
            assert!(r.status_code().is_success(), "{path}: {}", r.text());
            r.json::<Value>()["pid"]
                .as_str()
                .expect("a pid")
                .to_string()
        };
        // Eight in the evening of 30 June in UTC is eight in the morning of 1 July in Auckland.
        let morning = Timestamp::with_ymd_and_hms(2026, 6, 30, 20, 0, 0).unwrap();
        let plan = make(
            "/api/plans".into(),
            json!({ "kind": "Program", "name": "Antipodes" }),
        )
        .await;
        let plans = format!("/api/plans/{plan}");

        let milestone = make(
            format!("{plans}/milestones"),
            json!({ "name": "Opened", "due": "2026-07-01" }),
        )
        .await;
        request
            .post(&format!("{plans}/milestones/{milestone}/complete"))
            .await
            .assert_status_ok();
        run(
            "UPDATE milestones SET done_at = $2 WHERE pid = $1::uuid",
            &milestone,
            morning,
        )
        .await;
        let v: Value = request
            .get(&format!("/api/milestones/{milestone}"))
            .await
            .json();
        assert_eq!(v["achieved_on"], "2026-07-01", "{v}");

        let sprint = make(
            format!("{plans}/sprints"),
            json!({ "name": "S", "starts_on": "2026-06-29", "ends_on": "2026-07-03" }),
        )
        .await;
        let task = make(
            format!("{plans}/tasks"),
            json!({ "title": "Paint", "sprint_pid": sprint }),
        )
        .await;
        run(
            "UPDATE tasks SET status = 'done', done_at = $2 WHERE pid = $1::uuid",
            &task,
            morning,
        )
        .await;
        let v: Value = request
            .get(&format!("{plans}/burndown?sprint={sprint}"))
            .await
            .json();
        let remaining: Vec<i64> = v["points"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p["remaining"].as_i64().unwrap())
            .collect();
        assert_eq!(remaining, [1, 1, 0, 0, 0], "{v}");
        let v: Value = request
            .get(&format!("{plans}/schedule-health?as_of=2026-06-30"))
            .await
            .json();
        let invalid = v["checks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["key"] == "invalid_dates")
            .unwrap_or_else(|| panic!("{v}"));
        assert_eq!(
            invalid["count"], 1,
            "done the day after the status date: {invalid}"
        );

        // The pack: the first hours of this month in Auckland, which are the last of the month before in UTC.
        let first = Timestamp::now()
            .with_timezone(&auckland)
            .date_naive()
            .with_day(1)
            .unwrap();
        let start = auckland
            .from_local_datetime(&first.and_hms_opt(0, 0, 0).unwrap())
            .earliest()
            .unwrap();
        let after = |seconds| {
            start
                .checked_add_signed(Duration::seconds(seconds))
                .unwrap()
        };
        let period = first.format("%Y-%m").to_string();
        let review = make(
            format!("{plans}/gate-reviews"),
            json!({ "gate": "g0_concept", "decision": "approved" }),
        )
        .await;
        run(
            "UPDATE gate_reviews SET decided_at = $2 WHERE pid = $1::uuid",
            &review,
            after(1),
        )
        .await;
        let cut_off = after(2);
        let pack = make(
            "/api/director-packs".into(),
            json!({ "period": period, "audience": "executive", "cut_off": cut_off }),
        )
        .await;
        let v: Value = request
            .get(&format!("/api/director-packs/{pack}"))
            .await
            .json();
        let body = &v["body"];
        assert_eq!(
            body["capacity_heatmap"]["months"][0],
            period.as_str(),
            "{body}"
        );
        let passed = body["gate_decisions"]["passed"]
            .as_array()
            .unwrap_or_else(|| panic!("{body}"));
        let mine = passed
            .iter()
            .find(|g| g["plan_pid"] == plan.as_str())
            .unwrap_or_else(|| panic!("{passed:?}"));
        assert_eq!(mine["decided_on"], first.to_string());

        // The schedule's pack ends with the last second of its month, there.
        sqlx::raw_sql("DELETE FROM director_pack_schedules")
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .unwrap();
        make(
            "/api/director-pack-schedules".into(),
            json!({ "audience": "partner", "day_of_month": 5 }),
        )
        .await;
        sqlx::raw_sql("UPDATE director_pack_schedules SET next_run_date = current_date - 1")
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .unwrap();
        let swept: Value = request
            .post("/api/director-pack-schedules/sweep")
            .await
            .json();
        let pack = swept["drafted"][0]
            .as_str()
            .unwrap_or_else(|| panic!("{swept}"));
        let v: Value = request
            .get(&format!("/api/director-packs/{pack}"))
            .await
            .json();
        let ends: Timestamp = serde_json::from_value(v["pack"]["cut_off"].clone()).unwrap();
        assert_eq!(ends, after(-1), "{}", v["pack"]);
        assert_eq!(v["pack"]["covers_whole_period"], true);
        sqlx::raw_sql("DELETE FROM deployment_settings WHERE key = 'today_time_zone'")
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .unwrap();
    })
    .await;
}

/// AU-138: a scheduled action that failed keeps its count of tries when the zone that defines "today" changes.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main today_time_zone:: -- --ignored`"]
async fn a_change_of_zone_gives_a_failed_action_no_more_tries() {
    use project_portfolio_management::controllers::automation::sweep_due;
    axa_test::own_process!();
    request::<App, _, _>(|_request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let pid = uuid::Uuid::new_v4();
        sqlx::raw_sql(
            "DROP TRIGGER IF EXISTS zone_refuse ON notifications;
             CREATE OR REPLACE FUNCTION zone_refuse() RETURNS trigger LANGUAGE plpgsql AS
               $$ BEGIN RAISE EXCEPTION 'refused by the test'; END $$;
             CREATE TRIGGER zone_refuse BEFORE INSERT ON notifications FOR EACH ROW
               WHEN (NEW.recipient_ref = 'person:zone-refused') EXECUTE FUNCTION zone_refuse()",
        )
        .execute(db)
        .await
        .unwrap();
        // Five in the morning in UTC; the evening before in Honolulu.
        sqlx::query(
            "INSERT INTO scheduled_actions (pid, subject_kind, subject_pid, action_kind, payload, due_at)
             VALUES ($1, 'plan', $1, 'notify', '{\"recipient_ref\": \"person:zone-refused\"}', '2026-01-05T05:00:00Z')",
        )
        .bind(pid)
        .execute(db)
        .await
        .unwrap();
        let mut tries = Vec::new();
        for zone in ["UTC", "Pacific/Honolulu"] {
            // Stored, not only set: the refresher that starts with the service reads the table.
            sqlx::query(
                "INSERT INTO deployment_settings (key, value, updated_at) VALUES ('today_time_zone', $1, now())
                 ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value",
            )
            .bind(zone)
            .execute(db)
            .await
            .unwrap();
            project_portfolio_management::controllers::settings::refresh(&ctx)
                .await
                .unwrap();
            sweep_due(&ctx).await.unwrap();
            sqlx::query("UPDATE work_attempts SET next_attempt_at = now() - interval '1 second' WHERE subject_pid = $1")
                .bind(pid)
                .execute(db)
                .await
                .unwrap();
            tries.push(
                sqlx::query_scalar::<_, i32>("SELECT attempts FROM work_attempts WHERE subject_pid = $1 ORDER BY due")
                    .bind(pid)
                    .fetch_all(db)
                    .await
                    .unwrap(),
            );
        }
        sqlx::raw_sql("DROP TRIGGER zone_refuse ON notifications; DROP FUNCTION zone_refuse();
             DELETE FROM deployment_settings WHERE key = 'today_time_zone'")
            .execute(db)
            .await
            .unwrap();
        for table in ["work_attempts WHERE subject_pid", "scheduled_actions WHERE pid"] {
            sqlx::query(sqlx::AssertSqlSafe(format!("DELETE FROM {table} = $1")))
                .bind(pid)
                .execute(db)
                .await
                .unwrap();
        }
        assert_eq!(tries, [vec![1], vec![2]]);
    })
    .await;
}
