//! RE-1: a private plan's public product roadmap is a `404` to a non-member, read or written, and the member sees
//! it. Real signed tokens through the real guard.
//!
//! Its **own process** (`own_process!`) (the verifier is a process-wide `OnceLock`).
//! `#[ignore]`d — needs PostgreSQL. `cargo test --test main public_roadmap_privacy:: -- --ignored`.

#![cfg(feature = "paseto")]

use axa_test::prelude::*;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use ed25519_dalek::SigningKey;
use project_portfolio_management::app::App;
use rusty_paseto::core::{Footer, Key, Paseto, PasetoAsymmetricPrivateKey, Payload, Public, V4};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const SEED: [u8; 32] = [79; 32];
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
fn mint(kid: &str, sub: &str, attrs: &serde_json::Value) -> String {
    let iat: i64 = 1_700_000_000;
    let payload = json!({
        "sub": sub,
        "email": format!("{sub}@example.com"), "name": sub,
        "iss": ISSUER, "aud": AUDIENCE,
        "exp": iat + 10_000_000_000_i64, "iat": iat,
        "sid": "test-sid", "attrs": attrs,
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

/// Every write `who` tries on the roadmap at `url` is a `404`.
async fn assert_writes_not_found(
    request: &axum_test::TestServer,
    who: &(axum::http::HeaderName, axum::http::HeaderValue),
    url: &str,
    item: &str,
) {
    for (method, path, body) in [
        ("put", url.to_string(), json!({ "published": true })),
        (
            "post",
            format!("{url}/items"),
            json!({ "title": "Planted" }),
        ),
        (
            "post",
            format!("{url}/items/{item}/move"),
            json!({ "placement": "later" }),
        ),
        (
            "put",
            format!("{url}/items/{item}/translations/cy"),
            json!({ "title": "Cudd" }),
        ),
        (
            "post",
            format!("{url}/publish"),
            json!({ "roadmap": { "published": { "base": false, "value": true } } }),
        ),
        (
            "post",
            format!("{url}/publish/preview"),
            json!({ "roadmap": { "published": { "base": false, "value": true } } }),
        ),
    ] {
        let r = if method == "put" {
            request
                .put(&path)
                .add_header(who.0.clone(), who.1.clone())
                .json(&body)
                .await
        } else {
            request
                .post(&path)
                .add_header(who.0.clone(), who.1.clone())
                .json(&body)
                .await
        };
        assert_eq!(r.status_code(), 404, "{method} {path}");
    }
}

/// Whether `GET /api/public-roadmaps/stale`, as `who`, lists the roadmap of `plan`.
async fn stale_lists(
    request: &axum_test::TestServer,
    who: &(axum::http::HeaderName, axum::http::HeaderValue),
    plan: &str,
) -> bool {
    let v: Value = request
        .get("/api/public-roadmaps/stale")
        .add_header(who.0.clone(), who.1.clone())
        .await
        .json();
    v["roadmaps"]
        .as_array()
        .unwrap()
        .iter()
        .any(|r| r["plan_pid"] == plan)
}

/// Whether `GET /api/public-roadmaps`, as `who`, lists the roadmap of `plan` on any page.
async fn editors_list(
    request: &axum_test::TestServer,
    who: &(axum::http::HeaderName, axum::http::HeaderValue),
    plan: &str,
) -> bool {
    lists(request, who, "/api/public-roadmaps", plan).await
}

/// Whether the paged list at `path`, as `who`, has a row whose `plan_pid` is `plan`, on any page.
async fn lists(
    request: &axum_test::TestServer,
    who: &(axum::http::HeaderName, axum::http::HeaderValue),
    path: &str,
    plan: &str,
) -> bool {
    let mut url = format!("{path}?limit=500");
    loop {
        let r = request
            .get(&url)
            .add_header(who.0.clone(), who.1.clone())
            .await;
        assert_eq!(r.status_code(), 200, "{url}");
        let next = r
            .maybe_header("link")
            .map(|l| l.to_str().unwrap().to_string());
        if r.json::<Vec<Value>>().iter().any(|x| x["plan_pid"] == plan) {
            return true;
        }
        match next {
            Some(l) => {
                url = l
                    .trim_start_matches('<')
                    .split_once('>')
                    .unwrap()
                    .0
                    .to_string();
            }
            None => return false,
        }
    }
}

/// A private plan as a product family: its colour is the member's to read and choose, a non-member's read and write
/// are `404` and the write does not land, and the non-member's family list leaves it out.
async fn assert_family_private(
    request: &axum_test::TestServer,
    alice: &(axum::http::HeaderName, axum::http::HeaderValue),
    bob: &(axum::http::HeaderName, axum::http::HeaderValue),
    plan: &str,
) {
    let family = format!("/api/plans/{plan}/roadmap-family");
    request
        .put(&family)
        .add_header(alice.0.clone(), alice.1.clone())
        .json(&json!({ "colour": "#325083" }))
        .await
        .assert_status_ok();
    let seen = request
        .get(&family)
        .add_header(bob.0.clone(), bob.1.clone())
        .await;
    assert_eq!(seen.status_code(), 404);
    let wrote = request
        .put(&family)
        .add_header(bob.0.clone(), bob.1.clone())
        .json(&json!({ "colour": "#ff0000" }))
        .await;
    assert_eq!(wrote.status_code(), 404);
    let mine: Value = request
        .get(&family)
        .add_header(alice.0.clone(), alice.1.clone())
        .await
        .json();
    assert_eq!(mine["colour"], "#325083", "Bob's write did not land");
    assert!(
        !lists(request, bob, "/api/roadmap-families", plan).await,
        "Bob"
    );
    assert!(
        lists(request, alice, "/api/roadmap-families", plan).await,
        "Alice"
    );
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main public_roadmap_privacy:: -- --ignored`"]
async fn a_private_plans_roadmap_is_not_found_for_a_non_member() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    // SAFETY: `own_process!` runs this test alone in its process, so nothing races the process-wide verifier.
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS", keys.to_string());
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH", "1");
    }
    let alice = auth_header(&mint(
        &kid,
        "3f2c6b7e-0000-4000-8000-0000000000a1",
        &json!({ "access": ["write"] }),
    ));
    let bob = auth_header(&mint(
        &kid,
        "3f2c6b7e-0000-4000-8000-0000000000b2",
        &json!({ "access": ["write"] }),
    ));
    request::<App, _, _>(|request, _ctx| async move {
        let tag = uuid::Uuid::new_v4().simple().to_string()[..6].to_string();
        let plan: Value = request
            .post("/api/plans")
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({ "kind": "Product", "name": format!("Secret product {tag}") }))
            .await
            .json();
        let plan = plan["pid"].as_str().unwrap().to_string();
        let url = format!("/api/plans/{plan}/roadmap");
        request
            .put(&url)
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({ "title": format!("Hidden roadmap {tag}") }))
            .await
            .assert_status_ok();
        let item: Value = request
            .post(&format!("{url}/items"))
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({ "title": "Hidden item", "placement": "now" }))
            .await
            .json();
        let item = item["pid"].as_str().unwrap().to_string();
        // Public: Bob reads it. Then private: Bob gets nothing, read or write.
        request
            .get(&url)
            .add_header(bob.0.clone(), bob.1.clone())
            .await
            .assert_status_ok();
        request
            .put(&format!("/api/plans/{plan}/access"))
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({ "private": true, "members": [] }))
            .await
            .assert_status_ok();
        let seen = request
            .get(&url)
            .add_header(bob.0.clone(), bob.1.clone())
            .await;
        assert_eq!(seen.status_code(), 404);
        assert!(!seen.text().contains("Hidden"), "{}", seen.text());
        assert_writes_not_found(&request, &bob, &url, &item).await;
        let mine: Value = request
            .get(&url)
            .add_header(alice.0.clone(), alice.1.clone())
            .await
            .json();
        assert_eq!(mine["published"], false, "Bob's write did not land");
        assert_eq!(mine["items"].as_array().unwrap().len(), 1);
        assert_eq!(mine["items"][0]["placement"], "now");
        // Published too, a private plan's roadmap is still a 404 to Bob: the 409 of RE-36 would tell him it exists.
        request
            .put(&url)
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({ "published": true }))
            .await
            .assert_status_ok();
        assert_writes_not_found(&request, &bob, &url, &item).await;
        // RE-3: the list of stale roadmaps leaves the private plan out for Bob, and keeps it for Alice.
        assert!(!stale_lists(&request, &bob, &plan).await, "Bob");
        assert!(
            stale_lists(&request, &alice, &plan).await,
            "Alice: never reviewed, so listed"
        );
        // RE-5: so does the editors' list of every roadmap.
        assert!(!editors_list(&request, &bob, &plan).await, "Bob");
        assert!(editors_list(&request, &alice, &plan).await, "Alice");
        assert_family_private(&request, &alice, &bob, &plan).await;
    })
    .await;
}
