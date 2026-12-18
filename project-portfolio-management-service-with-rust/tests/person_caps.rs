//! Two creates at once do not pass a person's cap on notification sinks or report schedules (AG-5): both are held at
//! the person's lock and let go together.
//!
//! Its **own process** (`own_process!`): the auth posture is process-wide, and it sets a pool of more than one connection.
//!
//! `#[ignore]`d — needs PostgreSQL via `DB_URL`. Run with `cargo test --test main person_caps:: -- --ignored`.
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

const ALICE: &str = "3f2c6b7e-0000-4000-8000-00000000000a";

/// Send `one` twice while the person's lock for `scope` is held, let both go once they wait, and give their statuses.
async fn two_at_once(ctx: &axa::AppContext, scope: &str, one: impl AsyncFn() -> u16) -> Vec<u16> {
    let db = project_portfolio_management::db::pool(ctx);
    let mut holder = project_portfolio_management::db::begin(ctx)
        .await
        .expect("begin");
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
        .bind(format!("{scope}:{ALICE}"))
        .execute(holder.conn())
        .await
        .expect("lock");
    let release = async move {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        let mut waiting = 0_i64;
        while waiting < 2 && std::time::Instant::now() < deadline {
            waiting = sqlx::query_scalar(
                "SELECT COUNT(*) FROM pg_stat_activity
                 WHERE datname = current_database() AND wait_event_type = 'Lock'",
            )
            .fetch_one(db)
            .await
            .expect("activity");
        }
        holder.commit().await.expect("commit");
    };
    let ((), a, b) = tokio::join!(release, one(), one());
    let mut statuses = vec![a, b];
    statuses.sort_unstable();
    statuses
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main person_caps:: -- --ignored`"]
async fn two_creates_at_once_do_not_pass_a_persons_cap() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    // SAFETY: `own_process!` runs this test alone in its process, so nothing races these variables.
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS", keys.to_string());
        std::env::set_var("DB_MAX_CONNECTIONS", "8");
    }
    let (k, v) = auth_header(&mint(&kid, ALICE, &["write"]));
    request::<App, _, _>(|request, ctx| async move {
        let post = async |url: &str, body: &Value| {
            request
                .post(url)
                .add_header(k.clone(), v.clone())
                .json(body)
                .await
        };
        let report: Value = post(
            "/api/reports",
            &json!({ "name": "All", "collection": "", "fields": ["name"] }),
        )
        .await
        .json();
        let schedules = format!(
            "/api/reports/{}/schedule",
            report["pid"].as_str().expect("report")
        );
        let sink = json!({ "kind": "webhook", "destination": "https://example.com/hook" });
        let weekly = json!({ "cadence": "weekly" });
        for (scope, url, body, cap) in [
            (
                "notification_sinks",
                "/api/me/notification-sinks",
                &sink,
                project_portfolio_management::sinks::MAX_PER_PERSON,
            ),
            (
                "report_schedules",
                schedules.as_str(),
                &weekly,
                usize::try_from(project_portfolio_management::report_schedules::MAX_PER_PERSON)
                    .expect("cap"),
            ),
        ] {
            for _ in 1..cap {
                post(url, body).await.assert_status_ok();
            }
            let statuses = two_at_once(&ctx, scope, async || {
                post(url, body).await.status_code().as_u16()
            })
            .await;
            assert_eq!(statuses, [200, 422], "{scope}: one place was left");
        }
    })
    .await;
}
