//! The audit feed for a customer's security monitoring (SA-8), end to end with real PASETO identities: who may read it,
//! every row once and in order, a row that commits late, a place held from before a restore, and the description of its
//! rows in `operations/audit-feed.md`.
//!
//! Its **own process** (`own_process!`): `require_auth` and the policy are process-wide `OnceLock`s.
//!
//! `#[ignore]`d: needs PostgreSQL. `cargo test --test main audit_feed:: -- --ignored`.
#![cfg(feature = "paseto")]

use axa_test::prelude::*;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use ed25519_dalek::SigningKey;
use project_portfolio_management::app::App;
use project_portfolio_management::db;
use project_portfolio_management::models::audit_logs::Model as Audit;
use rusty_paseto::core::{Footer, Key, Paseto, PasetoAsymmetricPrivateKey, Payload, Public, V4};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const SEED: [u8; 32] = [58; 32];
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

type Header = (axum::http::HeaderName, axum::http::HeaderValue);

fn bearer(kid: &str, sub: &str, attrs: &[(&str, &str)]) -> Header {
    (
        axum::http::header::AUTHORIZATION,
        format!("Bearer {}", mint(kid, sub, attrs)).parse().unwrap(),
    )
}

/// One page, which must be served.
async fn page(request: &TestServer, who: &Header, after: i64, limit: u16) -> Value {
    let r = request
        .get(&format!("/api/auditor/feed?after={after}&limit={limit}"))
        .add_header(who.0.clone(), who.1.clone())
        .await;
    assert_eq!(r.status_code(), 200, "{}", r.text());
    r.json()
}

fn ids(page: &Value) -> Vec<i64> {
    page["rows"]
        .as_array()
        .expect("rows")
        .iter()
        .map(|row| row["id"].as_i64().expect("id"))
        .collect()
}

/// Read to the end, and the place then held.
async fn drain(request: &TestServer, who: &Header) -> i64 {
    let mut after = 0;
    for _ in 0..50 {
        let read = page(request, who, after, 1000).await;
        if ids(&read).is_empty() {
            return after;
        }
        after = read["next_after"].as_i64().expect("next_after");
    }
    panic!("the feed has no end");
}

async fn record(ctx: &axa::AppContext, action: &str) -> i64 {
    let row = Audit::record_on(
        db::pool(ctx),
        uuid::Uuid::new_v4(),
        action,
        Some("person:x"),
        None,
    );
    row.await.expect("audit row").id
}

/// Return once the feed has asked who is writing: from then on it waits. The question is matched from its first word, so that
/// this one, which quotes it, is not taken for it when the pool hands out another connection.
async fn the_feed_waits(beside: &sqlx::PgPool) {
    let asked = async {
        loop {
            let waits: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM pg_stat_activity
                 WHERE datname = current_database() AND query LIKE 'SELECT DISTINCT virtualtransaction%')",
            )
            .fetch_one(beside)
            .await
            .expect("activity");
            if waits {
                break;
            }
        }
    };
    tokio::time::timeout(std::time::Duration::from_secs(5), asked)
        .await
        .expect("the feed waits");
}

/// The names in the guide's schema are those that `page` has.
fn the_guide_describes(page: &Value) {
    let guide = include_str!("../../operations/audit-feed.md");
    let schema = guide
        .split("```json")
        .nth(1)
        .and_then(|s| s.split("```").next())
        .expect("the schema");
    let schema: Value = serde_json::from_str(schema).expect("JSON");
    let keys = |v: &Value| {
        v.as_object()
            .expect("object")
            .keys()
            .cloned()
            .collect::<std::collections::BTreeSet<_>>()
    };
    assert_eq!(keys(&schema["properties"]), keys(page));
    assert_eq!(
        keys(&schema["properties"]["rows"]["items"]["properties"]),
        keys(&page["rows"][0])
    );
    assert_eq!(schema["properties"]["schema"]["const"], page["schema"]);
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main audit_feed:: -- --ignored`"]
async fn a_collector_gets_every_audit_row_once_and_in_order() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    // SAFETY: `own_process!` runs this test alone in its process, so nothing races the process-wide verifier.
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS", keys.to_string());
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH", "1");
    }
    let siem = bearer(&kid, "siem", &[("audit", "feed"), ("scope", "readonly")]);
    request::<App, _, _>(|request, ctx| async move {
        // Who may read it. The collector's token does not open the trail, and can write nothing.
        for (attrs, status) in [
            (&[("access", "admin")][..], 200),
            (&[("audit", "feed")][..], 200),
            (&[("access", "write")][..], 403),
            (&[("svc", "true")][..], 403),
            (&[("scope", "readonly")][..], 403),
        ] {
            let (k, v) = bearer(&kid, "other", attrs);
            let r = request.get("/api/auditor/feed").add_header(k, v).await;
            assert_eq!(r.status_code(), status, "{attrs:?}");
        }
        assert_eq!(request.get("/api/auditor/feed").await.status_code(), 401);
        let trail = request.get("/api/auditor/trail").add_header(siem.0.clone(), siem.1.clone()).await;
        assert_eq!(trail.status_code(), 403);
        let post = request.post("/api/plans").add_header(siem.0.clone(), siem.1.clone());
        assert_eq!(post.json(&json!({ "kind": "Project", "name": "x" })).await.status_code(), 403);

        // Every row once, in order, in small pages; then the end, which reading the feed does not move.
        for n in 0..5 {
            record(&ctx, &format!("feed_test_{n}")).await;
        }
        let known: Vec<i64> = sqlx::query_scalar("SELECT id FROM audit_logs ORDER BY id")
            .fetch_all(db::pool(&ctx)).await.expect("ids");
        let (mut seen, mut after) = (Vec::new(), 0);
        while after < *known.last().expect("rows") {
            let read = page(&request, &siem, after, 2).await;
            assert!(ids(&read).len() <= 2);
            assert_eq!(read["waiting"], false);
            seen.extend(ids(&read));
            after = read["next_after"].as_i64().expect("next_after");
        }
        assert_eq!(&seen[..known.len()], &known[..]);
        let end = drain(&request, &siem).await;
        let last = page(&request, &siem, end, 10).await;
        assert_eq!((ids(&last), &last["next_after"], &last["more"]), (vec![], &json!(end), &json!(false)));
        let reads: i64 = sqlx::query_scalar("SELECT count(*) FROM audit_logs WHERE action = 'oversight_audit_feed_read' AND actor = 'siem'")
            .fetch_one(db::pool(&ctx)).await.expect("count");
        assert!(reads >= 3, "the reads are on the record: {reads}");

        // The test app has one connection, so the open transactions are on another pool.
        let beside = sqlx::PgPool::connect(&std::env::var("DB_URL").expect("DB_URL")).await.expect("connect");
        // A row whose transaction is open has its id and cannot be seen: the page stops before it and says so.
        let before = record(&ctx, "feed_before").await;
        let mut open = beside.begin().await.expect("begin");
        let late = Audit::record_on(&mut *open, uuid::Uuid::new_v4(), "feed_late", None, None).await.expect("row").id;
        let beyond = record(&ctx, "feed_beyond").await;
        assert!(before < late && late < beyond);
        let held = page(&request, &siem, end, 10).await;
        assert_eq!((ids(&held), &held["waiting"]), (vec![before], &json!(true)));
        let place = held["next_after"].as_i64().expect("next_after");
        let nothing = page(&request, &siem, place, 10).await;
        assert_eq!((ids(&nothing), &nothing["next_after"], &nothing["waiting"]), (vec![], &json!(place), &json!(true)));
        // It commits while the feed waits for it, so the same page has it.
        let (whole, ()) = tokio::join!(page(&request, &siem, place, 2), async {
                the_feed_waits(&beside).await;
            open.commit().await.expect("commit");
        });
        assert_eq!((ids(&whole), &whole["waiting"]), (vec![late, beyond], &json!(false)));

        // An id whose transaction was rolled back is never filled, and holds nothing up.
        let mut undone = beside.begin().await.expect("begin");
        let gone = Audit::record_on(&mut *undone, uuid::Uuid::new_v4(), "feed_gone", None, None).await.expect("row").id;
        undone.rollback().await.expect("rollback");
        let next = record(&ctx, "feed_next").await;
        assert!(gone < next);
        let passed = page(&request, &siem, gone - 1, 10).await;
        assert_eq!((ids(&passed), &passed["waiting"]), (vec![next], &json!(false)));

        // A place from before a restore, and questions that make no sense.
        for (query, status) in [
            ("after=9000000000", 409),
            ("after=-1", 422),
            ("limit=0", 422),
            ("limit=1001", 422),
        ] {
            let r = request.get(&format!("/api/auditor/feed?{query}")).add_header(siem.0.clone(), siem.1.clone()).await;
            assert_eq!(r.status_code(), status, "{query}");
        }

        the_guide_describes(&whole);
    })
    .await;
}
