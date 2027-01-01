//! RE-4: the public reader of public product roadmaps, with no token, through the real login guard. It serves only
//! a published roadmap of a live plan that is neither private nor marked above the lowest level; every other case is
//! the same `404`; it carries an `ETag` and caching; an unpublish shows on the next read; and it is off unless turned
//! on.
//!
//! Its **own process** (`own_process!`) (the verifier and the mark scheme are process-wide). `#[ignore]`d: needs PostgreSQL.
//! `cargo test --features paseto --test main public_reader:: -- --ignored`.

#![cfg(feature = "paseto")]

use axa_test::prelude::*;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use ed25519_dalek::SigningKey;
use project_portfolio_management::app::App;
use rusty_paseto::core::{Footer, Key, Paseto, PasetoAsymmetricPrivateKey, Payload, Public, V4};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const SEED: [u8; 32] = [89; 32];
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

/// The settings of a deployment with the reader on and two handling marks, and a lead cleared for both.
fn configured() -> (axum::http::HeaderName, axum::http::HeaderValue) {
    let (keys, kid) = keys_and_kid();
    // SAFETY: `own_process!` runs this test alone in its process, so nothing races the process-wide settings.
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS", keys.to_string());
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH", "1");
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_ABAC_POLICY",
            json!({ "rules": [{ "effect": "allow", "actions": ["*"], "when": { "access": ["write", "admin"] } }] }).to_string(),
        );
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_HANDLING_MARKS",
            r#"["Public","Internal"]"#,
        );
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_PUBLIC_ROADMAPS", "on");
    }
    bearer(
        &kid,
        "3f2c6b7e-0000-4000-8000-0000000000e1",
        &[("access", "write"), ("clearance", "Internal")],
    )
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main public_reader:: -- --ignored`"]
#[expect(
    clippy::too_many_lines,
    reason = "one linear end-to-end story of the reader"
)]
async fn the_public_reader_serves_only_what_was_published_from_an_open_plan() {
    axa_test::own_process!();
    let lead = configured();
    request::<App, _, _>(|request, _ctx| async move {
        let tag = uuid::Uuid::new_v4().simple().to_string()[..6].to_string();
        let as_lead = |r: axum_test::TestRequest| r.add_header(lead.0.clone(), lead.1.clone());
        // A product with a published roadmap, an unplaced item and a removed one; and a Welsh translation.
        let product = |name: String| {
            let request = &request;
            let lead = lead.clone();
            async move {
                let p: Value = request.post("/api/plans?force=true").add_header(lead.0, lead.1)
                    .json(&json!({ "kind": "Product", "name": name })).await.json();
                p["pid"].as_str().unwrap().to_string()
            }
        };
        let open = product(format!("Open product {tag}")).await;
        let url = format!("/api/plans/{open}/roadmap");
        as_lead(request.put(&url)).json(&json!({ "title": format!("Open roadmap {tag}"), "vision": "Shown" }))
            .await.assert_status_ok();
        let org: Value = as_lead(request.post("/api/organizations"))
            .json(&json!({ "name": format!("Board {tag}"), "kind": "partner", "code": format!("B{tag}"),
                           "short_name": "Board", "translations": { "cy": { "name": format!("Bwrdd {tag}") } } })).await.json();
        let shown: Value = as_lead(request.post(&format!("{url}/items")))
            .json(&json!({ "title": "Shown item", "placement": "now", "organization_pids": [org["pid"]] })).await.json();
        as_lead(request.post(&format!("{url}/items"))).json(&json!({ "title": "Unplaced item" })).await.assert_status_ok();
        let gone: Value = as_lead(request.post(&format!("{url}/items")))
            .json(&json!({ "title": "Removed item", "placement": "next" })).await.json();
        as_lead(request.post(&format!("{url}/items/{}/delete", gone["pid"].as_str().unwrap()))).await.assert_status_ok();
        as_lead(request.put(&format!("{url}/items/{}/translations/cy", shown["pid"].as_str().unwrap())))
            .json(&json!({ "title": "Eitem a ddangosir" })).await.assert_status_ok();
        let slug = format!("open-roadmap-{tag}");
        let public = format!("/api/public/roadmaps/{slug}");

        // Unpublished: the same 404 as one that does not exist.
        let unpublished = request.get(&public).await;
        assert_eq!(unpublished.status_code(), 404);
        let missing = request.get(&format!("/api/public/roadmaps/no-such-{tag}")).await;
        assert_eq!(missing.status_code(), 404);
        assert_eq!(unpublished.text(), missing.text(), "the two misses look the same");

        as_lead(request.put(&url)).json(&json!({ "published": true })).await.assert_status_ok();
        // Published: readable with no token at all.
        let r = request.get(&public).await;
        r.assert_status_ok();
        assert_eq!(r.header("cache-control"), "public, max-age=60");
        let etag = r.header("etag").to_str().unwrap().to_string();
        let body: Value = r.json();
        assert_eq!(body["title"], format!("Open roadmap {tag}"));
        let titles: Vec<&str> = body["items"].as_array().unwrap().iter().map(|i| i["title"].as_str().unwrap()).collect();
        assert_eq!(titles, ["Shown item"], "no unplaced and no removed item");
        assert_eq!(body["items"][0]["organizations"], json!([{ "code": format!("B{tag}"), "name": format!("Board {tag}"), "national": false,
            "short_name": "Board", "translations": { "cy": { "name": format!("Bwrdd {tag}") } } }]));
        assert_eq!(body["items"][0]["translations"]["cy"]["title"]["value"], "Eitem a ddangosir");
        let text = body.to_string();
        for internal in [open.as_str(), shown["pid"].as_str().unwrap(), "plan_pid", "\"pid\"", "created_at", "source", "published"] {
            assert!(!text.contains(internal), "the reader serves {internal}: {text}");
        }
        let same = request.get(&public).add_header(axum::http::header::IF_NONE_MATCH, etag.parse::<axum::http::HeaderValue>().unwrap()).await;
        assert_eq!(same.status_code(), 304);
        let listed: Value = request.get("/api/public/roadmaps").await.json();
        assert!(listed["roadmaps"].as_array().unwrap().iter().any(|r| r["slug"] == slug.as_str()));

        // RE-36: no direct write changes a published roadmap, so none reaches the reader without a publish.
        let before = request.get(&public).await.text();
        let stored: Value = as_lead(request.get(&url)).await.json();
        let at = format!("{url}/items/{}", shown["pid"].as_str().unwrap());
        let mut answers = Vec::new();
        for (path, body) in [
            (url.clone(), json!({ "title": "Not published" })),
            (url.clone(), json!({ "published": true, "vision": "Not published" })),
            (format!("{url}/translations/cy"), json!({ "title": "Heb ei gyhoeddi" })),
            (format!("{at}/translations/cy"), json!({ "title": "Heb ei gyhoeddi" })),
            (at.clone(), json!({ "title": "Not published" })),
        ] {
            let r = as_lead(request.put(&path)).json(&body).await;
            answers.push((path, r.status_code(), r.json::<Value>()));
        }
        for (path, body) in [
            (format!("{url}/items"), json!({ "title": "Not published", "placement": "now" })),
            (format!("{at}/move"), json!({ "placement": "later" })),
            (format!("{at}/delete"), json!({})),
        ] {
            let r = as_lead(request.post(&path)).json(&body).await;
            answers.push((path, r.status_code(), r.json::<Value>()));
        }
        assert_eq!(request.get(&public).await.text(), before, "a direct write reached the reader");
        for (path, status, body) in answers {
            assert_eq!(status, 409, "{path}");
            assert_eq!(body["code"], "roadmap_published", "{path}: {body}");
        }
        let now: Value = as_lead(request.get(&url)).await.json();
        assert_eq!(now, stored, "nothing was written");
        // A review changes no text, so it stays direct; and the same change through a publish is served.
        as_lead(request.put(&format!("{url}/reviewed"))).json(&json!({ "today": true })).await.assert_status_ok();
        as_lead(request.post(&format!("{url}/publish")))
            .json(&json!({ "roadmap": { "vision": { "base": "Shown", "value": "Published on purpose" } } }))
            .await
            .assert_status_ok();
        assert_eq!(request.get(&public).await.json::<Value>()["vision"], "Published on purpose");

        // A private plan's roadmap and a marked plan's roadmap are not served, though published.
        let private = product(format!("Private product {tag}")).await;
        as_lead(request.put(&format!("/api/plans/{private}/roadmap")))
            .json(&json!({ "title": format!("Private roadmap {tag}"), "published": true })).await.assert_status_ok();
        as_lead(request.put(&format!("/api/plans/{private}/access")))
            .json(&json!({ "private": true, "members": [] })).await.assert_status_ok();
        let marked = product(format!("Marked product {tag}")).await;
        as_lead(request.put(&format!("/api/plans/{marked}/roadmap")))
            .json(&json!({ "title": format!("Marked roadmap {tag}"), "published": true })).await.assert_status_ok();
        as_lead(request.put(&format!("/api/plans/{marked}/handling-mark")))
            .json(&json!({ "mark": "Internal" })).await.assert_status_ok();
        for s in [format!("private-roadmap-{tag}"), format!("marked-roadmap-{tag}")] {
            let r = request.get(&format!("/api/public/roadmaps/{s}")).await;
            assert_eq!(r.status_code(), 404, "{s}");
            assert_eq!(r.text(), missing.text(), "{s} looks like a miss");
        }
        let listed: Value = request.get("/api/public/roadmaps").await.json();
        let slugs: Vec<&str> = listed["roadmaps"].as_array().unwrap().iter().map(|r| r["slug"].as_str().unwrap()).collect();
        assert!(!slugs.iter().any(|s| s.contains(&format!("private-roadmap-{tag}")) || s.contains(&format!("marked-roadmap-{tag}"))));

        // RE-8: a new slug keeps the old one as a redirect, and no other roadmap may take the old one.
        let publish = format!("{url}/publish");
        as_lead(request.post(&publish))
            .json(&json!({ "roadmap": { "slug": { "base": slug, "value": format!("open-{tag}") } } })).await.assert_status_ok();
        let old = request.get(&public).await;
        assert_eq!(old.status_code(), 301);
        assert_eq!(old.header("location"), format!("/api/public/roadmaps/open-{tag}").as_str());
        request.get(&format!("/api/public/roadmaps/open-{tag}")).await.assert_status_ok();
        let other = product(format!("Another product {tag}")).await;
        let taken = as_lead(request.put(&format!("/api/plans/{other}/roadmap")))
            .json(&json!({ "title": "Another", "slug": slug })).await;
        assert_eq!(taken.status_code(), 409, "an old slug is never given to another roadmap");
        // The roadmap may take its own old slug back.
        as_lead(request.post(&publish))
            .json(&json!({ "roadmap": { "slug": { "base": format!("open-{tag}"), "value": slug } } })).await.assert_status_ok();
        request.get(&public).await.assert_status_ok();
        assert_eq!(request.get(&format!("/api/public/roadmaps/open-{tag}")).await.status_code(), 301);
        // A redirect never points at a roadmap that is not served.
        as_lead(request.post(&format!("/api/plans/{private}/roadmap/publish")))
            .json(&json!({ "roadmap": { "slug": { "base": format!("private-roadmap-{tag}"), "value": format!("private-new-{tag}") } } }))
            .await.assert_status_ok();
        assert_eq!(request.get(&format!("/api/public/roadmaps/private-roadmap-{tag}")).await.status_code(), 404);

        // Unpublished again: gone on the next read. And the reader can be turned off.
        // Also cover category lookup, multi-item placement sorting, and NOINDEX header.
        let cat: Value = as_lead(request.post("/api/roadmap-categories"))
            .json(&json!({ "name": format!("Core {tag}") }))
            .await
            .json();
        as_lead(request.post(&publish))
            .json(&json!({ "roadmap": { "category_pid": { "base": null, "value": cat["pid"] } },
                           "new": [{ "title": "Later item", "placement": "later" }] }))
            .await
            .assert_status_ok();
        // SAFETY: own_process!() test; no other thread mutates this env var.
        unsafe { std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_PUBLIC_ROADMAPS_NOINDEX", "on") };
        let with_cat = request.get(&public).await;
        with_cat.assert_status_ok();
        assert_eq!(with_cat.header("x-robots-tag"), "noindex");
        let cat_body: Value = with_cat.json();
        assert_eq!(cat_body["category"]["name"], format!("Core {tag}"));
        assert_eq!(cat_body["items"].as_array().unwrap().len(), 2);
        // SAFETY: as above.
        unsafe { std::env::remove_var("PROJECT_PORTFOLIO_MANAGEMENT_PUBLIC_ROADMAPS_NOINDEX") };

        as_lead(request.put(&url)).json(&json!({ "published": false, "vision": "Private again" })).await.assert_status_ok();
        assert_eq!(request.get(&public).await.status_code(), 404);
        assert_eq!(as_lead(request.get(&url)).await.json::<Value>()["vision"], "Private again");
        as_lead(request.put(&url)).json(&json!({ "published": true })).await.assert_status_ok();
        // SAFETY: as above.
        unsafe { std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_PUBLIC_ROADMAPS", "off") };
        assert_eq!(request.get(&public).await.status_code(), 404);
        assert_eq!(request.get("/api/public/roadmaps").await.status_code(), 404);
        // The editor's routes still need a token.
        assert_eq!(request.get(&url).await.status_code(), 401);
    })
    .await;
}

/// RE-42: a private or marked plan may hold a published roadmap, which the reader does not serve. The write that would
/// open the plan is refused, and changes nothing, until it says it knows.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main public_reader:: -- --ignored`"]
async fn opening_a_plan_with_a_published_roadmap_is_confirmed_first() {
    axa_test::own_process!();
    let lead = configured();
    request::<App, _, _>(|request, ctx| async move {
        let tag = uuid::Uuid::new_v4().simple().to_string()[..6].to_string();
        let put = async |path: &str, body: Value| {
            let r = request
                .put(path)
                .add_header(lead.0.clone(), lead.1.clone())
                .json(&body)
                .await;
            (r.status_code().as_u16(), r.json::<Value>())
        };
        let plan: Value = request
            .post("/api/plans?force=true")
            .add_header(lead.0.clone(), lead.1.clone())
            .json(&json!({ "kind": "Product", "name": format!("Quiet product {tag}") }))
            .await
            .json();
        let plan = plan["pid"].as_str().unwrap().to_string();
        let (roadmap, access, mark) = (
            format!("/api/plans/{plan}/roadmap"),
            format!("/api/plans/{plan}/access"),
            format!("/api/plans/{plan}/handling-mark"),
        );
        let served = async || {
            let r = request
                .get(&format!("/api/public/roadmaps/quiet-{tag}"))
                .await;
            r.status_code().as_u16()
        };
        let refused = |(status, body): (u16, Value)| {
            assert_eq!(status, 409, "{body}");
            assert_eq!(body["code"], "roadmap_becomes_public", "{body}");
            assert!(body.to_string().contains("Quiet roadmap"), "it names the roadmap: {body}");
        };

        // ---- private, with a roadmap that is not published: opening asks nothing
        assert_eq!(put(&roadmap, json!({ "title": "Quiet roadmap", "slug": format!("quiet-{tag}") })).await.0, 200);
        assert_eq!(put(&access, json!({ "private": true })).await.0, 200);
        assert_eq!(put(&access, json!({ "private": false })).await.0, 200);

        // ---- published behind a private plan: opening is refused, and the plan stays private
        assert_eq!(put(&access, json!({ "private": true })).await.0, 200);
        assert_eq!(put(&roadmap, json!({ "published": true })).await.0, 200);
        assert_eq!(put(&access, json!({ "private": true, "members": [] })).await.0, 200, "still private");
        refused(put(&access, json!({ "private": false })).await);
        assert_eq!(served().await, 404);
        let now: Value = request.get(&access).add_header(lead.0.clone(), lead.1.clone()).await.json();
        assert_eq!(now["private"], true, "nothing was written");
        assert_eq!(put(&access, json!({ "private": false, "confirm_roadmap_public": true })).await.0, 200);
        assert_eq!(served().await, 200);
        assert_eq!(put(&access, json!({ "private": false })).await.0, 200, "already public");

        // ---- private and marked: the first of the two to go opens nothing, so only the second is asked about
        assert_eq!(put(&mark, json!({ "mark": "Internal" })).await.0, 200);
        assert_eq!(put(&access, json!({ "private": true })).await.0, 200);
        assert_eq!(put(&access, json!({ "private": false })).await.0, 200, "the mark still hides it");
        assert_eq!(served().await, 404);
        refused(put(&mark, json!({ "mark": null })).await);
        refused(put(&mark, json!({ "mark": "Public" })).await);
        assert_eq!(served().await, 404);
        assert_eq!(put(&mark, json!({ "mark": "Public", "confirm_roadmap_public": true })).await.0, 200);
        assert_eq!(served().await, 200);

        // ---- each opening is in the audit log as one
        let opened: Vec<String> = sqlx::query_scalar(
            "SELECT action FROM audit_logs WHERE entity_pid = $1 AND snapshot->>'roadmap_made_public' = 'true' ORDER BY id",
        )
        .bind(uuid::Uuid::parse_str(&plan).unwrap())
        .fetch_all(project_portfolio_management::db::pool(&ctx))
        .await
        .unwrap();
        assert_eq!(opened, ["plan_access_changed", "handling_mark_set"]);
    })
    .await;
}
