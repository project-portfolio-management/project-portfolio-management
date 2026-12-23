//! Feeds (LT-7 iCalendar, RM-6 Atom), end to end with real PASETO
//! identities and enforcement ON: the feed paths authenticate by token alone
//! while every other route still needs a bearer; revocation is immediate.
//!
//! Its **own process** (`own_process!`), for the same reason `enforcement.rs` is:
//! the auth posture (`require_auth`) and the ABAC policy are process-wide
//! `OnceLock`s, read once — sharing a process with the `tests/requests/`
//! suites would race whichever test happens to boot the app first.
//!
//! `#[ignore]`d — boots the app, so it needs PostgreSQL via
//! `DB_URL`. Run with
//! `cargo test --test main feeds:: -- --ignored`.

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
fn mint(kid: &str, sub: &str) -> String {
    let iat: i64 = 1_700_000_000;
    let payload = json!({
        "sub": sub,
        "email": format!("{sub}@example.com"), "name": sub,
        "iss": ISSUER, "aud": AUDIENCE,
        "exp": iat + 10_000_000_000_i64, "iat": iat,
        "sid": "test-sid", "attrs": { "access": ["write"] },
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

const ALICE: &str = "3f2c6b7e-0000-4000-8000-00000000000a";
const BOB: &str = "3f2c6b7e-0000-4000-8000-00000000000b";

/// LT-7 / RM-6 acceptance.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main feeds:: -- --ignored`"]
async fn feeds_authenticate_by_token_are_stable_and_revocable() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    // SAFETY: `own_process!` runs this test alone in its process, so no other test races these
    // process-wide `OnceLock`s (verifier + enforcement flag).
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS", keys.to_string());
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH", "true");
    }
    let (ak, av) = auth_header(&mint(&kid, ALICE));
    let (bk, bv) = auth_header(&mint(&kid, BOB));

    request::<App, _, _>(|request, ctx| async move {
        // With enforcement on, an ordinary route needs a bearer ...
        assert_eq!(request.get("/api/plans").await.status_code(), 401);
        // ... and a feed path does not get that far without a token either.
        assert_eq!(
            request
                .get("/api/feeds/calendar.ics?token=nope")
                .await
                .status_code(),
            401,
            "a malformed token is rejected by the feed, not by the bearer guard"
        );

        let plan: Value = request
            .post("/api/plans")
            .add_header(ak.clone(), av.clone())
            .json(&json!({ "kind": "Project", "name": "Apollo" }))
            .await
            .json();
        let p = plan["pid"].as_str().expect("plan pid").to_string();
        let mk = |title: &str, who: &str, due: Option<&str>| {
            let mut body = json!({ "title": title, "assignee_ref": who });
            if let Some(d) = due {
                body["due_date"] = json!(d);
            }
            body
        };
        let alice = format!("person:{ALICE}");
        let bob = format!("person:{BOB}");
        let mut alice_task = String::new();
        for (body, mine) in [
            (mk("Ship, the thing", &alice, Some("2026-10-10")), true),
            (mk("Undated", &alice, None), false),
            (mk("Bob's secret", &bob, Some("2026-10-11")), false),
        ] {
            let t: Value = request
                .post(&format!("/api/plans/{p}/tasks"))
                .add_header(ak.clone(), av.clone())
                .json(&body)
                .await
                .json();
            if mine {
                alice_task = t["pid"].as_str().expect("task pid").to_string();
            }
        }
        request
            .post(&format!("/api/plans/{p}/milestones"))
            .add_header(ak.clone(), av.clone())
            .json(&json!({ "name": "Beta", "due": "2026-10-20" }))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/plans/{p}/sprints"))
            .add_header(ak.clone(), av.clone())
            .json(&json!({ "name": "S1", "starts_on": "2026-10-05", "ends_on": "2026-10-16" }))
            .await
            .assert_status_ok();

        // Mint a token; it is shown once and only its hash is stored.
        let issued: Value = request
            .post("/api/me/feed-token")
            .add_header(ak.clone(), av.clone())
            .await
            .json();
        let token = issued["token"].as_str().expect("token").to_string();
        assert_eq!(token.len(), 64);
        let stored = sqlx::query_as::<
            _,
            project_portfolio_management::models::_entities::feed_tokens::Model,
        >("SELECT * FROM feed_tokens")
        .fetch_all(project_portfolio_management::db::pool(&ctx))
        .await
        .expect("tokens");
        assert_eq!(stored.len(), 1);
        assert_ne!(stored[0].token_hash, token, "never stored in the clear");

        // iCalendar: no bearer needed; the owner's own items only.
        let cal = request
            .get(&format!("/api/feeds/calendar.ics?token={token}"))
            .await;
        cal.assert_status_ok();
        assert!(
            cal.headers()
                .get("content-type")
                .is_some_and(|v| v.to_str().unwrap().starts_with("text/calendar"))
        );
        let text = cal.text();
        assert!(text.starts_with("BEGIN:VCALENDAR\r\n"));
        assert!(text.contains(&format!("UID:task-{alice_task}@ppm")));
        assert!(text.contains("DTSTART;VALUE=DATE:20261010"));
        assert!(
            text.contains("SUMMARY:Ship\\, the thing"),
            "escaped: {text}"
        );
        assert!(text.contains("Milestone: Beta") && text.contains("Sprint starts: S1"));
        assert!(
            !text.contains("Bob's secret"),
            "another person's task never appears"
        );
        assert!(
            !text.contains("Undated"),
            "an undated task has no day to show"
        );
        assert!(
            text.replace("\r\n", "").find('\n').is_none(),
            "CRLF line ends only"
        );
        // Stable UIDs across fetches.
        let uids = |t: &str| {
            t.lines()
                .filter(|l| l.starts_with("UID:"))
                .map(str::to_string)
                .collect::<Vec<_>>()
        };
        let again = request
            .get(&format!("/api/feeds/calendar.ics?token={token}"))
            .await
            .text();
        assert_eq!(uids(&text), uids(&again));

        // Atom + conditional GET.
        let a1 = request
            .get(&format!("/api/feeds/me.atom?token={token}"))
            .await;
        a1.assert_status_ok();
        let etag = a1.headers().get("etag").expect("etag").clone();
        let cond = request
            .get(&format!("/api/feeds/me.atom?token={token}"))
            .add_header(axum::http::header::IF_NONE_MATCH, etag.clone())
            .await;
        assert_eq!(cond.status_code(), 304, "unchanged feed ⇒ 304");
        // A new notification changes the feed.
        request
            .post(&format!("/api/plans/{p}/tasks/{alice_task}/assign"))
            .add_header(bk.clone(), bv.clone())
            .json(&json!({ "assignee_ref": alice }))
            .await
            .assert_status_ok();
        let a2 = request
            .get(&format!("/api/feeds/me.atom?token={token}"))
            .add_header(axum::http::header::IF_NONE_MATCH, etag)
            .await;
        a2.assert_status_ok();
        assert!(a2.text().contains("You were assigned"));

        // Revocation is immediate, and one user cannot revoke another's.
        request
            .post("/api/me/feed-token/revoke")
            .add_header(bk, bv)
            .await
            .assert_status_ok();
        request
            .get(&format!("/api/feeds/calendar.ics?token={token}"))
            .await
            .assert_status_ok();
        request
            .post("/api/me/feed-token/revoke")
            .add_header(ak.clone(), av.clone())
            .await
            .assert_status_ok();
        assert_eq!(
            request
                .get(&format!("/api/feeds/calendar.ics?token={token}"))
                .await
                .status_code(),
            401
        );
        assert_eq!(
            request
                .get(&format!("/api/feeds/me.atom?token={token}"))
                .await
                .status_code(),
            401
        );

        // Issuing a new token revokes the earlier one (rotation), and a token expires after a year.
        let mint_token = || async {
            let v: Value = request
                .post("/api/me/feed-token")
                .add_header(ak.clone(), av.clone())
                .await
                .json();
            v["token"].as_str().expect("token").to_string()
        };
        let first = mint_token().await;
        let second = mint_token().await;
        let status = |t: String| {
            let request = &request;
            async move {
                request
                    .get(&format!("/api/feeds/calendar.ics?token={t}"))
                    .await
                    .status_code()
            }
        };
        assert_eq!(
            status(first).await,
            401,
            "an earlier token stops on rotation"
        );
        assert_eq!(status(second.clone()).await, 200);
        sqlx::query("UPDATE feed_tokens SET created_at = $1 WHERE token_hash = $2")
            .bind(
                project_portfolio_management::datetime::Timestamp::now()
                    .checked_sub_signed(project_portfolio_management::datetime::Duration::days(366))
                    .unwrap(),
            )
            .bind(project_portfolio_management::feeds::hash_token(&second))
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .expect("age the token");
        assert_eq!(
            status(second).await,
            401,
            "a token older than a year is refused"
        );
    })
    .await;
}

/// AU-174: two requests for a feed token at the same moment leave one that works.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main feeds:: -- --ignored`"]
async fn two_feed_tokens_asked_for_at_once_leave_one_live() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read these variables yet.
    unsafe {
        std::env::set_var("DB_MAX_CONNECTIONS", "8");
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS", keys.to_string());
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH", "true");
    }
    let (name, value) = auth_header(&mint(&kid, ALICE));
    request::<App, _, _>(|request, ctx| async move {
        let mut holder = project_portfolio_management::db::begin(&ctx).await.expect("begin");
        for sql in [
            "SELECT pg_advisory_xact_lock(hashtext('feed-token:' || $1))",
            "INSERT INTO feed_tokens (pid, sub, token_hash) VALUES (gen_random_uuid(), $1, 'other')",
        ] {
            sqlx::query(sql).bind(ALICE).execute(holder.conn()).await.expect("other request");
        }
        let issue = async { request.post("/api/me/feed-token").add_header(name, value).await };
        let (answer, _) = crate::reparent_lock::release(holder, issue).await;
        answer.assert_status_ok();
        let live: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM feed_tokens WHERE sub = $1 AND revoked_at IS NULL")
                .bind(ALICE)
                .fetch_one(project_portfolio_management::db::pool(&ctx))
                .await
                .expect("tokens");
        assert_eq!(live, 1);
    })
    .await;
}
