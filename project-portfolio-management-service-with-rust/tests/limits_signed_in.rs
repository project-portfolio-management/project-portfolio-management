//! AU-132, for the answers that belong to a signed-in person: each is stored at its fixed limit, where it says nothing was
//! left out, and one past it, where it says so. `tests/requests/limits_after_filters.rs` has the others, and
//! `tests/fixed_limits.rs` the list of every limit.
//!
//! Its **own process** (`own_process!`), for the same reason `enforcement.rs` is.
//! `#[ignore]`d: needs PostgreSQL; run with `cargo test --test main limits_signed_in:: -- --ignored`.
#![cfg(feature = "paseto")]

use axa_test::prelude::*;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use ed25519_dalek::SigningKey;
use project_portfolio_management::app::App;
use rusty_paseto::core::{Footer, Key, Paseto, PasetoAsymmetricPrivateKey, Payload, Public, V4};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const SEED: [u8; 32] = [97; 32];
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

const ALICE: &str = "3f2c6b7e-0000-4000-8000-0000000000a1";
const BOB: &str = "3f2c6b7e-0000-4000-8000-0000000000b1";

#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main limits_signed_in:: -- --ignored`"]
#[expect(
    clippy::too_many_lines,
    reason = "request-level test: one table of answers"
)]
async fn what_belongs_to_a_person_says_when_it_was_cut() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    // SAFETY: `own_process!` runs this test alone in its process, so nothing races the process-wide verifier.
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS", keys.to_string());
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH", "1");
    }
    let alice = bearer(&kid, ALICE, &[("access", "write")]);
    let bob = bearer(&kid, BOB, &[("access", "write")]);
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        macro_rules! with {
            ($request:expr, $who:expr) => {
                $request.add_header($who.0.clone(), $who.1.clone())
            };
        }
        // `$1` is how many rows, `$2` the person.
        let store = |sql: &'static str, rows: i32| async move {
            sqlx::query(sql)
                .bind(rows)
                .bind(ALICE)
                .execute(db)
                .await
                .unwrap_or_else(|e| panic!("{sql}: {e}"));
        };

        store(
            "INSERT INTO notification_sinks (pid, sub, kind, destination, settings, enabled)
             SELECT '3f2c6b7e-0000-4000-8000-0000000000f1', $2, 'webhook', 'https://hooks.example.com/x', '{}', false
             WHERE $1 = 1",
            1,
        )
        .await;
        for (path, limit, sql) in [
            (
                "/api/approvals",
                500,
                "INSERT INTO approval_requests (pid, subject_kind, subject_pid, requested_by, approver_ref, status)
                 SELECT gen_random_uuid(), 'plan', gen_random_uuid(), $2, 'person:' || $2, 'withdrawn'
                 FROM generate_series(1, $1)",
            ),
            (
                "/api/me/notification-sinks/3f2c6b7e-0000-4000-8000-0000000000f1/deliveries",
                50,
                "INSERT INTO sink_deliveries (pid, sink_pid, notification_pid, status, attempts)
                 SELECT gen_random_uuid(), '3f2c6b7e-0000-4000-8000-0000000000f1', gen_random_uuid(), 'failed', 1
                 FROM generate_series(1, $1) WHERE $2 <> ''",
            ),
        ] {
            for (rows, cut) in [(limit, false), (1, true)] {
                store(sql, rows).await;
                let answer = with!(request.get(path), alice).await;
                answer.assert_status_ok();
                assert_eq!(answer.headers().contains_key("x-list-truncated"), cut, "{path}");
                let listed: Value = answer.json();
                assert_eq!(listed.as_array().map(Vec::len), usize::try_from(limit).ok(), "{path}");
            }
        }
        for (path, limit, sql) in [
            (
                "/api/me/inbox?tz=Europe/London",
                500,
                "INSERT INTO notifications (pid, recipient_ref, subject_kind, subject_pid, kind, message)
                 SELECT gen_random_uuid(), 'person:' || $2, 'plan', gen_random_uuid(), 'mention', 'Look'
                 FROM generate_series(1, $1)",
            ),
            (
                "/api/me/watching",
                500,
                "INSERT INTO watchers (pid, subject_kind, subject_pid, sub)
                 SELECT gen_random_uuid(), 'plan', gen_random_uuid(), $2 FROM generate_series(1, $1)",
            ),
            (
                "/api/me/plan?day=2026-01-05&tz=Europe/London",
                500,
                "INSERT INTO planned_slots (pid, sub, task_pid, starts_at, ends_at)
                 SELECT gen_random_uuid(), $2, gen_random_uuid(), '2026-01-05T09:00Z', '2026-01-05T10:00Z'
                 FROM generate_series(1, $1)",
            ),
            (
                "/api/break-glass",
                500,
                "INSERT INTO break_glass_grants (pid, plan_pid, sub, reason, notify_ref, expires_at)
                 SELECT gen_random_uuid(), gen_random_uuid(), $2, 'An old reason of some length', 'person:' || $2, now() + interval '1 hour'
                 FROM generate_series(1, $1)",
            ),
        ] {
            for (rows, cut) in [(limit, false), (1, true)] {
                store(sql, rows).await;
                let answer = with!(request.get(path), alice).await;
                answer.assert_status_ok();
                let v: Value = answer.json();
                assert_eq!(v["truncated"], cut, "{path}");
            }
        }

        // The calendar: more of her tasks than it holds are in a plan that she may not see. They take no place in it, and
        // nothing says that there are any.
        let hidden: Value = with!(request.post("/api/plans"), bob)
            .json(&json!({ "kind": "Project", "name": "Bob's own" }))
            .await
            .json();
        let hidden = hidden["pid"].as_str().expect("a pid").to_string();
        let open: Value = with!(request.post("/api/plans"), bob)
            .json(&json!({ "kind": "Project", "name": "Shared" }))
            .await
            .json();
        let open = open["pid"].as_str().expect("a pid").to_string();
        with!(request.put(&format!("/api/plans/{hidden}/access")), bob)
            .json(&json!({ "private": true, "members": [BOB] }))
            .await
            .assert_status_ok();
        let tasks = |plan: String, rows: i32, title: &'static str| async move {
            sqlx::query(
                "INSERT INTO tasks (pid, plan_pid, title, assignee_ref, due_date)
                 SELECT gen_random_uuid(), $1::uuid, $2 || n, 'person:' || $3, '2026-01-05' FROM generate_series(1, $4) AS n",
            )
            .bind(plan)
            .bind(title)
            .bind(ALICE)
            .bind(rows)
            .execute(db)
            .await
            .expect("tasks");
        };
        let issued: Value = with!(request.post("/api/me/feed-token"), alice).await.json();
        let feed = format!(
            "/api/feeds/calendar.ics?token={}",
            issued["token"].as_str().expect("a token")
        );
        tasks(hidden, 2001, "Hidden ").await;
        for (rows, cut) in [(2000, false), (1, true)] {
            tasks(open.clone(), rows, "Shared ").await;
            let calendar = request.get(&feed).await;
            calendar.assert_status_ok();
            assert_eq!(calendar.headers().contains_key("x-list-truncated"), cut);
            let text = calendar.text();
            assert_eq!(text.matches("SUMMARY:Shared ").count(), 2000);
            assert_eq!(text.matches("SUMMARY:Hidden ").count(), 0);
        }
    })
    .await;
}
