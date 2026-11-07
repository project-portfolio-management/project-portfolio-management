//! NFR-14: a bucket is named by the verified subject, else by the client address, and never by a
//! bearer value, which the caller writes. Real signed tokens through the real verifier.
//!
//! Its **own test binary** (the verifier is a process-wide `OnceLock`). The tests that build a
//! small router around the limiter need no database and answer `200` to whatever the limiter lets
//! through, which is what a request the guard does not refuse looks like from the limiter. The
//! `#[ignore]`d ones boot the real router, so they need `PostgreSQL` via `DATABASE_URL`: run them
//! with `cargo test --test rate_limit_subject -- --ignored --test-threads=1`.

#![cfg(feature = "paseto")]

use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

use axa::testing::prelude::*;
use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{HeaderName, HeaderValue, Request, StatusCode, header::AUTHORIZATION};
use axum::routing::get;
use axum::{Router, middleware};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use ed25519_dalek::SigningKey;
use project_portfolio_management::app::App;
use project_portfolio_management::rate_limit::{Limit, RateLimiter, rate_limit_mw};
use project_portfolio_management::trusted_proxy::TrustedProxies;
use rusty_paseto::core::{Footer, Key, Paseto, PasetoAsymmetricPrivateKey, Payload, Public, V4};
use serde_json::{Value, json};
use serial_test::serial;
use sha2::{Digest, Sha256};
use tower::ServiceExt;

const SEED: [u8; 32] = [73; 32];
const ISSUER: &str = "authentication-service";
const AUDIENCE: &str = "main-x-service";
const ALICE: &str = "3f2c6b7e-0000-4000-8000-00000000a11c";
const BOB: &str = "3f2c6b7e-0000-4000-8000-000000000b0b";
const PEER: &str = "203.0.113.9";
const PUBLIC_PATH: &str = "/api/feeds/calendar.ics";
const EXPENSIVE_PATH: &str = "/api/plans/p/cpm";

/// The published Ed25519 key set plus its `kid`, derived the way the verifier derives it.
fn keys_and_kid() -> (Value, String) {
    let public = SigningKey::from_bytes(&SEED).verifying_key().to_bytes();
    let kid = URL_SAFE_NO_PAD.encode(Sha256::digest(public));
    let keys = json!({
        "keys": [{ "kty": "OKP", "crv": "Ed25519", "use": "sig",
                   "kid": kid, "x": URL_SAFE_NO_PAD.encode(public) }]
    });
    (keys, kid)
}

/// Point the process at the test key set with enforcement on. Safe: `#[serial]`, and the values
/// never change, so a later call changes nothing the verifier read.
fn enforce() {
    unsafe {
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS",
            keys_and_kid().0.to_string(),
        );
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH", "1");
    }
}

/// A fresh token for `sub`: every call signs a different `iat`, so no two are the same text.
fn mint(sub: &str, attrs: &Value) -> String {
    static NEXT: AtomicI64 = AtomicI64::new(1_700_000_000);
    let iat = NEXT.fetch_add(1, Ordering::Relaxed);
    let payload = json!({
        "sub": sub,
        "email": format!("{sub}@example.com"), "name": sub,
        "iss": ISSUER, "aud": AUDIENCE,
        "exp": iat + 10_000_000_000_i64, "iat": iat,
        "sid": "test-sid", "attrs": attrs,
    })
    .to_string();
    let key = Key::<64>::from(SigningKey::from_bytes(&SEED).to_keypair_bytes());
    let private = PasetoAsymmetricPrivateKey::<V4, Public>::from(&key);
    let footer = format!(r#"{{"kid":"{}"}}"#, keys_and_kid().1);
    let mut builder = Paseto::<V4, Public>::builder();
    builder.set_payload(Payload::from(payload.as_str()));
    builder.set_footer(Footer::from(footer.as_str()));
    builder.try_sign(&private).expect("sign")
}

/// A token for `sub` that reads whatever a signed-in caller may.
fn token(sub: &str) -> String {
    mint(sub, &json!({}))
}

/// A bearer value of the kind anyone can make up: the right shape, and no signature behind it.
fn invented(n: usize) -> String {
    format!("v4.public.invented-{n}")
}

fn auth_header(token: &str) -> (HeaderName, HeaderValue) {
    (AUTHORIZATION, format!("Bearer {token}").parse().unwrap())
}

/// A limit of `burst` requests: a refill of one a minute will not arrive during a test.
fn burst(burst: u32) -> Limit {
    Limit::per_minute(1, burst)
}

/// The limiter around routes that accept everything.
fn accepting(general: u32, expensive: u32, failures: u32) -> Router {
    let limiter = RateLimiter::new(
        true,
        burst(general),
        burst(expensive),
        burst(failures),
        TrustedProxies::none(),
    );
    Router::new()
        .route("/api/x", get(|| async { "ok" }))
        .route(EXPENSIVE_PATH, get(|| async { "ok" }))
        .route(PUBLIC_PATH, get(|| async { "ok" }))
        .layer(middleware::from_fn_with_state(
            Arc::new(limiter),
            rate_limit_mw,
        ))
}

/// What `app` answers `path` for a caller at `peer` presenting `bearer`.
async fn answer(app: &Router, path: &str, peer: &str, bearer: Option<&str>) -> StatusCode {
    let mut request = Request::get(path);
    if let Some(bearer) = bearer {
        request = request.header(AUTHORIZATION, format!("Bearer {bearer}"));
    }
    let mut request = request.body(Body::empty()).unwrap();
    let peer = SocketAddr::new(peer.parse().unwrap(), 4000);
    request.extensions_mut().insert(ConnectInfo(peer));
    app.clone().oneshot(request).await.unwrap().status()
}

#[tokio::test]
#[serial]
async fn invented_bearers_share_one_bucket_on_a_public_path() {
    enforce();
    let app = accepting(3, 50, 50);
    for n in 0..3 {
        let bearer = invented(n);
        let status = answer(&app, PUBLIC_PATH, PEER, Some(&bearer)).await;
        assert_eq!(status, StatusCode::OK);
    }
    let bearer = invented(3);
    assert_eq!(
        answer(&app, PUBLIC_PATH, PEER, Some(&bearer)).await,
        StatusCode::TOO_MANY_REQUESTS,
    );
    // Another address has its own.
    assert_eq!(
        answer(&app, PUBLIC_PATH, "198.51.100.1", Some(&bearer)).await,
        StatusCode::OK,
    );
}

#[tokio::test]
#[serial]
async fn invented_bearers_share_one_bucket_on_an_expensive_route() {
    enforce();
    let app = accepting(50, 2, 50);
    for n in 0..2 {
        let bearer = invented(n);
        let status = answer(&app, EXPENSIVE_PATH, PEER, Some(&bearer)).await;
        assert_eq!(status, StatusCode::OK);
    }
    let bearer = invented(2);
    assert_eq!(
        answer(&app, EXPENSIVE_PATH, PEER, Some(&bearer)).await,
        StatusCode::TOO_MANY_REQUESTS,
    );
}

/// A genuine token altered in transit is as invented as a made-up string.
#[tokio::test]
#[serial]
async fn a_token_that_does_not_verify_names_no_bucket() {
    enforce();
    let app = accepting(1, 50, 50);
    let genuine = token(ALICE);
    let tampered = format!("{}x", &genuine[..genuine.len() - 1]);
    assert_ne!(genuine, tampered);
    assert_eq!(
        answer(&app, "/api/x", PEER, Some(&tampered)).await,
        StatusCode::OK
    );
    assert_eq!(
        answer(&app, "/api/x", PEER, Some(&invented(0))).await,
        StatusCode::TOO_MANY_REQUESTS,
    );
    // The subject the tampered token named has spent nothing.
    assert_eq!(
        answer(&app, "/api/x", PEER, Some(&genuine)).await,
        StatusCode::OK
    );
}

#[tokio::test]
#[serial]
async fn two_tokens_for_one_subject_share_a_bucket() {
    enforce();
    let app = accepting(2, 50, 50);
    let (first, second, third) = (token(ALICE), token(ALICE), token(ALICE));
    assert_ne!(first, second);
    for bearer in [&first, &second] {
        let status = answer(&app, "/api/x", PEER, Some(bearer)).await;
        assert_eq!(status, StatusCode::OK);
    }
    assert_eq!(
        answer(&app, "/api/x", PEER, Some(&third)).await,
        StatusCode::TOO_MANY_REQUESTS,
    );
}

#[tokio::test]
#[serial]
async fn two_tokens_for_one_subject_share_the_expensive_bucket() {
    enforce();
    let app = accepting(50, 1, 50);
    let status = answer(&app, EXPENSIVE_PATH, PEER, Some(&token(ALICE))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        answer(&app, EXPENSIVE_PATH, PEER, Some(&token(ALICE))).await,
        StatusCode::TOO_MANY_REQUESTS,
    );
}

#[tokio::test]
#[serial]
async fn two_subjects_at_one_address_do_not_share() {
    enforce();
    let app = accepting(1, 50, 50);
    let status = answer(&app, "/api/x", PEER, Some(&token(ALICE))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        answer(&app, "/api/x", PEER, Some(&token(ALICE))).await,
        StatusCode::TOO_MANY_REQUESTS,
    );
    assert_eq!(
        answer(&app, "/api/x", PEER, Some(&token(BOB))).await,
        StatusCode::OK
    );
    // Nor with the address itself, which an unsigned caller there counts under.
    assert_eq!(answer(&app, "/api/x", PEER, None).await, StatusCode::OK);
}

#[tokio::test]
#[serial]
async fn a_subject_has_one_budget_wherever_it_calls_from() {
    enforce();
    let app = accepting(1, 50, 50);
    let status = answer(&app, "/api/x", PEER, Some(&token(ALICE))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        answer(&app, "/api/x", "198.51.100.1", Some(&token(ALICE))).await,
        StatusCode::TOO_MANY_REQUESTS,
    );
}

/// A capture or guest token is its holder's, not a caller of its own: its `sub` is the person's, so
/// the scope or role narrows what it may do and buys no second budget.
#[tokio::test]
#[serial]
async fn a_narrowed_token_spends_its_holders_budget() {
    enforce();
    let app = accepting(3, 50, 50);
    let plain = token(ALICE);
    let capture = mint(ALICE, &json!({ "scope": ["capture"] }));
    let guest = mint(ALICE, &json!({ "role": ["guest"] }));
    for bearer in [&plain, &capture, &guest] {
        let status = answer(&app, "/api/x", PEER, Some(bearer)).await;
        assert_eq!(status, StatusCode::OK);
    }
    assert_eq!(
        answer(&app, "/api/x", PEER, Some(&capture)).await,
        StatusCode::TOO_MANY_REQUESTS,
    );
}

/// The guard asks nothing of a public path, so the limiter verifies nothing there: a genuine token
/// counts by address as an invented one does, and a client out of budget costs no verification.
#[tokio::test]
#[serial]
async fn a_public_path_counts_every_caller_by_address() {
    enforce();
    let app = accepting(2, 50, 50);
    for sub in [ALICE, BOB] {
        let status = answer(&app, PUBLIC_PATH, PEER, Some(&token(sub))).await;
        assert_eq!(status, StatusCode::OK);
    }
    assert_eq!(
        answer(&app, PUBLIC_PATH, PEER, None).await,
        StatusCode::TOO_MANY_REQUESTS,
    );
}

/// A bad token is charged once, however it is answered: here nothing behind the limiter refuses it.
#[tokio::test]
#[serial]
async fn a_token_that_fails_is_a_failure_whatever_it_is_answered() {
    enforce();
    let app = accepting(50, 50, 2);
    for n in 0..2 {
        let bearer = invented(n);
        let status = answer(&app, "/api/x", PEER, Some(&bearer)).await;
        assert_eq!(status, StatusCode::OK);
    }
    // Over the limit, even a good token from there is refused before it costs a verification.
    assert_eq!(
        answer(&app, "/api/x", PEER, Some(&token(ALICE))).await,
        StatusCode::TOO_MANY_REQUESTS,
    );
    assert_eq!(
        answer(&app, "/api/x", "198.51.100.1", Some(&token(ALICE))).await,
        StatusCode::OK,
    );
}

/// No credential presented is not a failed one, unless the guard says so.
#[tokio::test]
#[serial]
async fn no_token_at_all_is_not_a_failure_here() {
    enforce();
    let app = accepting(50, 50, 1);
    for _ in 0..3 {
        assert_eq!(answer(&app, "/api/x", PEER, None).await, StatusCode::OK);
    }
}

/// The real router's limits, read from the environment at boot. Safe: `#[serial]`.
fn boot_with(general: &str, expensive: &str, failures: &str) {
    enforce();
    for (name, value) in [
        ("RATE_LIMIT", "on"),
        ("RATE_LIMIT_GENERAL_BURST", general),
        ("RATE_LIMIT_GENERAL_PER_MINUTE", "1"),
        ("RATE_LIMIT_EXPENSIVE_BURST", expensive),
        ("RATE_LIMIT_EXPENSIVE_PER_MINUTE", "1"),
        ("RATE_LIMIT_FAILURES_BURST", failures),
        ("RATE_LIMIT_FAILURES_PER_MINUTE", "1"),
    ] {
        unsafe {
            std::env::set_var(format!("PROJECT_PORTFOLIO_MANAGEMENT_{name}"), value);
        }
    }
}

/// The spec file is public, so the guard never answers it `401` and no failure is ever charged.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test --test rate_limit_subject -- --ignored`"]
async fn the_real_router_gives_invented_bearers_one_bucket_on_a_public_path() {
    boot_with("3", "50", "50");
    request::<App, _, _>(|request, _ctx| async move {
        for n in 0..3 {
            let (name, value) = auth_header(&invented(n));
            request
                .get("/api-docs/openapi.json")
                .add_header(name, value)
                .await
                .assert_status_ok();
        }
        let (name, value) = auth_header(&invented(3));
        request
            .get("/api-docs/openapi.json")
            .add_header(name, value)
            .await
            .assert_status(StatusCode::TOO_MANY_REQUESTS);
    })
    .await;
}

/// The guard refuses each with the words it would use alone, and the expensive bucket counts them.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test --test rate_limit_subject -- --ignored`"]
async fn the_real_router_gives_invented_bearers_one_expensive_bucket() {
    boot_with("50", "2", "50");
    let path = "/api/plans/3f2c6b7e-0000-4000-8000-000000000001/cpm";
    request::<App, _, _>(|request, _ctx| async move {
        for n in 0..2 {
            let bearer = invented(n);
            let (name, value) = auth_header(&bearer);
            let refused = request
                .get(path)
                .add_header(name.clone(), value.clone())
                .await;
            refused.assert_status(StatusCode::UNAUTHORIZED);
            let mut headers = axum::http::HeaderMap::new();
            headers.insert(name, value);
            let alone = project_portfolio_management::auth::request_claims(&headers)
                .await
                .expect_err("an invented token does not verify");
            assert_eq!(refused.text(), alone.1);
        }
        let (name, value) = auth_header(&invented(2));
        request
            .get(path)
            .add_header(name, value)
            .await
            .assert_status(StatusCode::TOO_MANY_REQUESTS);
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test --test rate_limit_subject -- --ignored`"]
async fn the_real_router_counts_a_subject_and_passes_it_through_the_guard() {
    boot_with("2", "50", "50");
    let (first, second, third) = (token(ALICE), token(ALICE), token(ALICE));
    let bob = token(BOB);
    request::<App, _, _>(|request, _ctx| async move {
        for bearer in [&first, &second] {
            let (name, value) = auth_header(bearer);
            request
                .get("/api/plans")
                .add_header(name, value)
                .await
                .assert_status_ok();
        }
        let (name, value) = auth_header(&third);
        request
            .get("/api/plans")
            .add_header(name, value)
            .await
            .assert_status(StatusCode::TOO_MANY_REQUESTS);
        let (name, value) = auth_header(&bob);
        request
            .get("/api/plans")
            .add_header(name, value)
            .await
            .assert_status_ok();
    })
    .await;
}

/// The version layer refuses before the guard, so nothing answers `401`, and a verification with no
/// charge would be free to repeat.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test --test rate_limit_subject -- --ignored`"]
async fn the_real_router_charges_a_bad_token_the_version_layer_refused() {
    boot_with("50", "50", "2");
    request::<App, _, _>(|request, _ctx| async move {
        for n in 0..2 {
            let (name, value) = auth_header(&invented(n));
            request
                .get("/api/plans")
                .add_header(name, value)
                .add_header("accepts-version", "9.9")
                .await
                .assert_status(StatusCode::NOT_ACCEPTABLE);
        }
        let (name, value) = auth_header(&invented(2));
        request
            .get("/api/plans")
            .add_header(name, value)
            .add_header("accepts-version", "9.9")
            .await
            .assert_status(StatusCode::TOO_MANY_REQUESTS);
    })
    .await;
}

/// The failures bucket still does what it did: one charge a refused token, and then the address is out.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test --test rate_limit_subject -- --ignored`"]
async fn the_real_router_charges_a_refused_token_once() {
    boot_with("50", "50", "2");
    request::<App, _, _>(|request, _ctx| async move {
        for n in 0..2 {
            let (name, value) = auth_header(&invented(n));
            request
                .get("/api/plans")
                .add_header(name, value)
                .await
                .assert_status(StatusCode::UNAUTHORIZED);
        }
        let (name, value) = auth_header(&invented(2));
        request
            .get("/api/plans")
            .add_header(name, value)
            .await
            .assert_status(StatusCode::TOO_MANY_REQUESTS);
    })
    .await;
}
