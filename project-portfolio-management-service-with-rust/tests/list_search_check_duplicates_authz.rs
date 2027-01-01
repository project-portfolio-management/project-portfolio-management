//! End-to-end proof of SEC-PPM-1: `list`, `search`, and `check-duplicates`
//! now run the same record-level ABAC decision `GET /{pid}` always has.
//!
//! `get_one`/`get_export` already call
//! [`crate::auth::authorize_record`](project_portfolio_management::auth::authorize_record)
//! per plan (keyed on `resource.stage`, PPM-3); before this change
//! `list`/`search`/`check_duplicates` did not, so a policy that
//! **denies** read past some gate still let those plans' pid + name
//! leak through the collection endpoints even though the direct
//! `GET /{pid}` would `403` — a collection read disclosing more than
//! the equivalent single read (`agents/share/security.md` invariant 5).
//!
//! Its **own process** (`own_process!`), same reason as `tests/masking.rs`:
//! `require_auth`/`policy`/`verifier` are process-wide `OnceLock`s.
//! `#[ignore]`d — boots the app, so it needs PostgreSQL via
//! `DB_URL`. Run with
//! `cargo test --test main list_search_check_duplicates_authz:: -- --ignored`.
#![cfg(feature = "paseto")]

use axa_test::prelude::*;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use ed25519_dalek::SigningKey;
use project_portfolio_management::app::App;
use project_portfolio_management::controllers::plans::CHECK_DUPLICATES_CANDIDATE_LIMIT;
use project_portfolio_management_matcher::Plan;
use rusty_paseto::core::{Footer, Key, Paseto, PasetoAsymmetricPrivateKey, Payload, Public, V4};
use serde_json::{Value, json};
use serial_test::serial;
use sha2::{Digest, Sha256};

const SEED: [u8; 32] = [41; 32];
const ISSUER: &str = "authentication-service";
const AUDIENCE: &str = "main-x-service";

fn keys_and_kid() -> (Value, String) {
    let public = SigningKey::from_bytes(&SEED).verifying_key().to_bytes();
    let kid = URL_SAFE_NO_PAD.encode(Sha256::digest(public));
    let keys = json!({
        "keys": [{ "kty": "OKP", "crv": "Ed25519", "use": "sig",
                   "kid": kid, "x": URL_SAFE_NO_PAD.encode(public) }]
    });
    (keys, kid)
}

fn mint(kid: &str, attrs: &[(&str, &[&str])]) -> String {
    let attrs_map: serde_json::Map<String, Value> = attrs
        .iter()
        .map(|(k, vs)| {
            (
                (*k).to_string(),
                Value::Array(vs.iter().map(|v| Value::String((*v).to_string())).collect()),
            )
        })
        .collect();
    let iat: i64 = 1_700_000_000;
    let payload = json!({
        "sub": "11111111-1111-1111-1111-111111111111",
        "email": "alice@example.com", "name": "Alice",
        "iss": ISSUER, "aud": AUDIENCE,
        "exp": iat + 10_000_000_000_i64, "iat": iat,
        "sid": "test-sid", "attrs": attrs_map,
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

fn gated_plan() -> Value {
    json!({
        "kind": "Project",
        "name": "Confidential Restructuring Program",
        "code": "PROJ-GATED-01"
    })
}

fn ordinary_plan() -> Value {
    json!({
        "kind": "Project",
        "name": "Ordinary Website Refresh Program",
        "code": "PROJ-ORDINARY-01"
    })
}

/// A `dept=outsider` caller reading `list`/`search`/`check-duplicates`
/// never sees the plan a `deny` rule blocks their direct `GET` on (once
/// it has passed gate 0) — but does see an ungated plan, and an
/// unrestricted caller sees both everywhere. Proves the omission is
/// scoped to the denied caller/record pair, not a blanket collapse of
/// the endpoints.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main list_search_check_duplicates_authz:: -- --ignored`"]
async fn denied_reader_never_sees_the_plan_via_list_search_or_check_duplicates() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    // `dept=outsider` may not read a plan that has passed gate 0 at all
    // (a `deny`, not a `mask` obligation — first-match-wins per
    // `agents/share/authorization-attributes.md` §4). Everyone else
    // reads under the default (read ⇒ allow); `access=write` may
    // create and advance gates.
    let policy = json!({
        "rules": [
            { "effect": "deny", "actions": ["read"],
              "when": { "dept": ["outsider"], "resource.stage": ["g0_concept"] } },
            { "effect": "allow", "actions": ["write"], "when": { "access": ["write"] } }
        ]
    });
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH", "1");
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS", keys.to_string());
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_ABAC_POLICY",
            policy.to_string(),
        );
        // Keep this test's Tantivy index out of the working directory
        // and its boot rebuild out of the way (see tests/requests/mod.rs).
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_SEARCH_INDEX_PATH",
            std::env::temp_dir().join(format!(
                "ppm-list-search-authz-index-{}",
                std::process::id()
            )),
        );
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_SEARCH_BOOT_REINDEX", "0");
    }

    request::<App, _, _>(|request, _ctx| async move {
        // `access=write` clears the blanket guard's Write gate on the
        // create/gate-review/check-duplicates POSTs.
        let (wk, wv) = auth_header(&mint(&kid, &[("access", &["write"])]));
        let gated = request
            .post("/api/plans")
            .add_header(wk.clone(), wv.clone())
            .json(&gated_plan())
            .await;
        assert_eq!(gated.status_code(), 200);
        let gated_pid = gated.json::<Value>()["pid"].as_str().unwrap().to_string();
        let ordinary = request
            .post("/api/plans")
            .add_header(wk.clone(), wv.clone())
            .json(&ordinary_plan())
            .await;
        assert_eq!(ordinary.status_code(), 200);
        let ordinary_pid = ordinary.json::<Value>()["pid"]
            .as_str()
            .unwrap()
            .to_string();

        // Advance the gated plan through gate 0 — this is what puts
        // `resource.stage = "g0_concept"` on it. The ordinary plan is
        // left untouched (`stage: None`), so it carries no `stage`
        // attribute at all and the deny rule never matches it.
        let review = request
            .post(&format!("/api/plans/{gated_pid}/gate-reviews"))
            .add_header(wk, wv)
            .json(&json!({ "gate": "g0_concept", "decision": "approved" }))
            .await;
        assert_eq!(review.status_code(), 200, "{}", review.text());

        // `access=write` again, purely to clear the blanket guard's
        // Write gate on `POST /check-duplicates` (`derive_action`
        // classifies it `Write`, not `Read`); the `dept=outsider` +
        // `resource.stage` deny rule is a separate, record-level
        // decision evaluated inside the handler, and is what this test
        // is actually proving.
        let (out_k, out_v) = auth_header(&mint(
            &kid,
            &[("dept", &["outsider"]), ("access", &["write"])],
        ));

        // Control: the direct read is denied, confirming the policy
        // actually bites before trusting what the collection endpoints
        // omit.
        let direct = request
            .get(&format!("/api/plans/{gated_pid}"))
            .add_header(out_k.clone(), out_v.clone())
            .await;
        assert_eq!(direct.status_code(), 403, "direct read is denied");

        // `list` omits the gated plan for the denied caller, but keeps
        // the ordinary one.
        let listed: Vec<Value> = request
            .get("/api/plans")
            .add_header(out_k.clone(), out_v.clone())
            .await
            .json();
        let listed_pids: Vec<&str> = listed.iter().map(|r| r["pid"].as_str().unwrap()).collect();
        assert!(
            !listed_pids.contains(&gated_pid.as_str()),
            "list must not disclose a plan the caller's direct read is denied on: {listed:?}"
        );
        assert!(
            listed_pids.contains(&ordinary_pid.as_str()),
            "list must still surface a plan the policy does not deny: {listed:?}"
        );

        // `search` applies the identical filter.
        let searched: Vec<Value> = request
            .get("/api/plans/search?q=Program")
            .add_header(out_k.clone(), out_v.clone())
            .await
            .json();
        let searched_pids: Vec<&str> = searched
            .iter()
            .map(|r| r["pid"].as_str().unwrap())
            .collect();
        assert!(
            !searched_pids.contains(&gated_pid.as_str()),
            "search must not disclose a denied plan: {searched:?}"
        );
        assert!(
            searched_pids.contains(&ordinary_pid.as_str()),
            "search must still surface an allowed plan: {searched:?}"
        );

        // `check-duplicates` filters the same way: querying with the
        // gated plan's own fields would otherwise return itself as a
        // near-perfect match.
        let dup_hits: Vec<Value> = request
            .post("/api/plans/check-duplicates")
            .add_header(out_k.clone(), out_v.clone())
            .json(&gated_plan())
            .await
            .json();
        assert!(
            dup_hits.is_empty(),
            "check-duplicates must not surface a denied plan even as a duplicate hit: {dup_hits:?}"
        );

        // The unrestricted caller sees both everywhere — the omission is
        // scoped to the denied caller, not a blanket regression.
        let (ok_k, ok_v) = auth_header(&mint(&kid, &[]));
        let listed_ok: Vec<Value> = request
            .get("/api/plans")
            .add_header(ok_k.clone(), ok_v.clone())
            .await
            .json();
        let listed_ok_pids: Vec<&str> = listed_ok
            .iter()
            .map(|r| r["pid"].as_str().unwrap())
            .collect();
        assert!(listed_ok_pids.contains(&gated_pid.as_str()));
        assert!(listed_ok_pids.contains(&ordinary_pid.as_str()));

        // `access=write` again, purely to clear the blanket guard's
        // Write gate on the POST — unrelated to the record-level
        // decision under test.
        let (ok_write_k, ok_write_v) = auth_header(&mint(&kid, &[("access", &["write"])]));
        let dup_hits_ok: Vec<Value> = request
            .post("/api/plans/check-duplicates")
            .add_header(ok_write_k, ok_write_v)
            .json(&gated_plan())
            .await
            .json();
        assert!(
            dup_hits_ok.iter().any(|h| h["pid"] == gated_pid),
            "an unrestricted caller must still find the real duplicate: {dup_hits_ok:?}"
        );
    })
    .await;

    unsafe {
        std::env::remove_var("PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH");
        std::env::remove_var("PROJECT_PORTFOLIO_MANAGEMENT_ABAC_POLICY");
        std::env::remove_var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS");
    }
}

/// AU-58: candidates the caller cannot see take none of the places a duplicate check scores. More private plans than
/// the candidate limit, each ranking above the one visible duplicate, must not stop it being found.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main list_search_check_duplicates_authz:: -- --ignored`"]
async fn hidden_candidates_take_no_place_from_a_visible_duplicate() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH", "1");
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS", keys.to_string());
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_ABAC_POLICY",
            json!({ "rules": [{ "effect": "allow", "actions": ["write"], "when": { "access": ["write"] } }] })
                .to_string(),
        );
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_SEARCH_INDEX_PATH",
            std::env::temp_dir().join(format!(
                "ppm-hidden-candidates-index-{}",
                std::process::id()
            )),
        );
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_SEARCH_BOOT_REINDEX", "0");
    }

    request::<App, _, _>(|request, ctx| async move {
        let (k, v) = auth_header(&mint(&kid, &[("access", &["write"])]));
        let create = |body: Value| {
            let (request, k, v) = (&request, k.clone(), v.clone());
            async move {
                let r = request.post("/api/plans").add_header(k, v).json(&body).await;
                assert_eq!(r.status_code(), 200, "{}", r.text());
                r.json::<Value>()["pid"].as_str().expect("pid").to_string()
            }
        };
        // A name no other test's plan shares.
        let name = format!("Quillwort Ledger {}", std::process::id());
        // The name twice ranks these above the visible plan.
        let mut hidden = Vec::new();
        for _ in 0..=CHECK_DUPLICATES_CANDIDATE_LIMIT {
            hidden.push(
                create(json!({ "name": name, "code": "QUILL-1", "alternate_names": [name] })).await,
            );
        }
        let visible = create(json!({ "name": name, "code": "QUILL-1" })).await;
        for pid in &hidden {
            sqlx::query("INSERT INTO plan_access_settings (pid, plan_pid, private, members, created_at, updated_at) VALUES (gen_random_uuid(), $1::uuid, true, '[]', now(), now())")
                .bind(pid)
                .execute(project_portfolio_management::db::pool(&ctx))
                .await
                .expect("make private");
        }

        // The case under test: the index alone ranks the visible plan behind the limit.
        let query: Plan = serde_json::from_value(json!({ "name": name, "code": "QUILL-1" })).expect("query");
        let first = project_portfolio_management::search::engine()
            .expect("the index")
            .candidates(&query, CHECK_DUPLICATES_CANDIDATE_LIMIT)
            .expect("candidates");
        assert_eq!(first.len(), CHECK_DUPLICATES_CANDIDATE_LIMIT);
        assert!(!first.contains(&visible), "the setup no longer ranks it behind");

        let r = request
            .post("/api/plans/check-duplicates")
            .add_header(k.clone(), v.clone())
            .json(&json!({ "name": name, "code": "QUILL-1" }))
            .await;
        assert_eq!(r.status_code(), 200, "{}", r.text());
        let found: Vec<String> = r
            .json::<Vec<Value>>()
            .iter()
            .map(|h| h["pid"].as_str().expect("pid").to_string())
            .collect();
        assert_eq!(found, [visible]);
    })
    .await;
}

/// AU-70: a bulk import's duplicate check has the same rule. More private plans than the import's candidate limit, each
/// ranking above the one visible duplicate, must not let a keyless row be created beside it.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main list_search_check_duplicates_authz:: -- --ignored`"]
async fn hidden_candidates_take_no_place_from_a_visible_duplicate_in_an_import() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    let dir = tempfile::tempdir().expect("tempdir");
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH", "1");
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS", keys.to_string());
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_ABAC_POLICY",
            json!({ "rules": [{ "effect": "allow", "actions": ["*"], "when": { "access": ["write"] } }] }).to_string(),
        );
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_SEARCH_INDEX_PATH",
            std::env::temp_dir().join(format!("ppm-hidden-import-index-{}", std::process::id())),
        );
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_SEARCH_BOOT_REINDEX", "0");
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR", dir.path());
    }

    request::<App, _, _>(|request, ctx| async move {
        let (k, v) = auth_header(&mint(&kid, &[("access", &["write"])]));
        let create = |body: Value| {
            let (request, k, v) = (&request, k.clone(), v.clone());
            async move {
                let r = request.post("/api/plans").add_header(k, v).json(&body).await;
                assert_eq!(r.status_code(), 200, "{}", r.text());
                r.json::<Value>()["pid"].as_str().expect("pid").to_string()
            }
        };
        let name = format!("Stonecrop Register {}", std::process::id());
        // The import looks at its 50 best candidates; one more than that ranks above the visible plan.
        let mut hidden = Vec::new();
        for _ in 0..=50 {
            hidden.push(create(json!({ "name": name, "code": "STONE-1", "alternate_names": [name] })).await);
        }
        let visible = create(json!({ "name": name, "code": "STONE-1" })).await;
        for pid in &hidden {
            sqlx::query("INSERT INTO plan_access_settings (pid, plan_pid, private, members, created_at, updated_at) VALUES (gen_random_uuid(), $1::uuid, true, '[]', now(), now())")
                .bind(pid)
                .execute(project_portfolio_management::db::pool(&ctx))
                .await
                .expect("make private");
        }
        let query: Plan = serde_json::from_value(json!({ "name": name, "code": "STONE-1" })).expect("query");
        let first = project_portfolio_management::search::engine()
            .expect("the index")
            .candidates(&query, 50)
            .expect("candidates");
        assert!(!first.contains(&visible), "the setup no longer ranks it behind");

        let row = json!({ "name": name, "code": "STONE-1" }).to_string();
        let queued = request
            .post("/api/plans/import?format=jsonl&on_keyless=review")
            .add_header(k.clone(), v.clone())
            .content_type("text/plain")
            .bytes(axum::body::Bytes::from(row));
        let queued = queued.await;
        assert_eq!(queued.status_code(), 202, "{}", queued.text());
        let id = queued.json::<Value>()["job_id"].as_str().expect("job").to_string();
        let job: Value = request
            .get(&format!("/api/plans/import/{id}"))
            .add_header(k, v)
            .await
            .json();
        assert_eq!((job["counts"]["queued_for_review"].as_i64(), job["counts"]["created"].as_i64()), (Some(1), Some(0)), "{job}");
    })
    .await;
}

/// A name with no space, in a script written so.
const UNSPACED: &str = "北京市朝阳区老旧小区供水管网更新改造工程项目";

/// Write access for all, a private index, and the authentication on: for one test in a process of its own.
fn writers_with_private_plans(index: &str, artifacts: &std::path::Path, keys: &Value) {
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH", "1");
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS", keys.to_string());
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_ABAC_POLICY",
            json!({ "rules": [{ "effect": "allow", "actions": ["*"], "when": { "access": ["write"] } }] }).to_string(),
        );
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_SEARCH_INDEX_PATH",
            std::env::temp_dir().join(format!("ppm-{index}-index-{}", std::process::id())),
        );
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_SEARCH_BOOT_REINDEX", "0");
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR", artifacts);
    }
}

/// Create `body` as a plan `count` times; the pids.
async fn create_plans(
    request: &axum_test::TestServer,
    kid: &str,
    count: usize,
    body: impl Fn(usize) -> Value,
) -> Vec<String> {
    let mut pids = Vec::with_capacity(count);
    for i in 0..count {
        let (k, v) = auth_header(&mint(kid, &[("access", &["write"])]));
        let r = request
            .post("/api/plans")
            .add_header(k, v)
            .json(&body(i))
            .await;
        assert_eq!(r.status_code(), 200, "{}", r.text());
        pids.push(r.json::<Value>()["pid"].as_str().expect("pid").to_string());
    }
    pids
}

async fn make_private(ctx: &axa::AppContext, pids: &[String]) {
    for pid in pids {
        sqlx::query("INSERT INTO plan_access_settings (pid, plan_pid, private, members, created_at, updated_at) VALUES (gen_random_uuid(), $1::uuid, true, '[]', now(), now())")
            .bind(pid)
            .execute(project_portfolio_management::db::pool(ctx))
            .await
            .expect("make private");
    }
}

/// Import `row` without a key; the pids that it was held for review against.
async fn held_against(
    request: &axum_test::TestServer,
    ctx: &axa::AppContext,
    kid: &str,
    row: &Value,
) -> Vec<String> {
    let (k, v) = auth_header(&mint(kid, &[("access", &["write"])]));
    let queued = request
        .post("/api/plans/import?format=jsonl&on_keyless=review")
        .add_header(k, v)
        .content_type("text/plain")
        .bytes(axum::body::Bytes::from(row.to_string()))
        .await;
    assert_eq!(queued.status_code(), 202, "{}", queued.text());
    let job = queued.json::<Value>()["job_id"]
        .as_str()
        .expect("job")
        .to_string();
    let matches: Vec<Value> =
        sqlx::query_scalar("SELECT matches FROM review_queue_items WHERE job_pid = $1::uuid")
            .bind(job)
            .fetch_all(project_portfolio_management::db::pool(ctx))
            .await
            .expect("the queue");
    matches
        .iter()
        .flat_map(|list| list.as_array().into_iter().flatten())
        .filter_map(|hit| hit["pid"].as_str().map(str::to_owned))
        .collect()
}

/// The pids that check-duplicates answers with.
async fn duplicates_of(request: &axum_test::TestServer, kid: &str, query: &Value) -> Vec<String> {
    let (k, v) = auth_header(&mint(kid, &[("access", &["write"])]));
    let r = request
        .post("/api/plans/check-duplicates")
        .add_header(k, v)
        .json(query)
        .await;
    assert_eq!(r.status_code(), 200, "{}", r.text());
    r.json::<Vec<Value>>()
        .iter()
        .map(|hit| hit["pid"].as_str().expect("pid").to_string())
        .collect()
}

/// AU-253 with AU-58 and AU-70: a hidden plan takes no place of the character pairs. The words routes are full, and more
/// hidden plans than the pairs have places rank above the one visible near-duplicate that only its pairs find.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main list_search_check_duplicates_authz:: -- --ignored`"]
async fn hidden_pair_hits_take_no_place_from_a_visible_near_duplicate() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    let dir = tempfile::tempdir().expect("tempdir");
    writers_with_private_plans("hidden-pairs", dir.path(), &keys);

    request::<App, _, _>(|request, ctx| async move {
        let tag = std::process::id();
        let word = format!("Gromwell{tag}");
        create_plans(
            &request,
            &kid,
            200,
            |i| json!({ "name": format!("{word} filler{i:03}") }),
        )
        .await;
        let hidden = create_plans(
            &request,
            &kid,
            70,
            |_| json!({ "name": format!("{UNSPACED}补充工程") }),
        )
        .await;
        make_private(&ctx, &hidden).await;
        let near = create_plans(
            &request,
            &kid,
            1,
            |_| json!({ "name": "北京市朝阳区老旧小区供水管网更新改造二期工程建设项目" }),
        )
        .await
        .remove(0);
        let query = json!({ "name": UNSPACED, "alternate_names": [word] });
        let found = duplicates_of(&request, &kid, &query).await;
        assert!(found.contains(&near), "check-duplicates: {found:?}");
        let held = held_against(&request, &ctx, &kid, &query).await;
        assert!(held.contains(&near), "import: {held:?}");
    })
    .await;
}

/// AU-253 with AU-70: a hidden plan takes no place of the words or the identifier route either. The hidden plans hold the
/// query's identifier and rank above the one visible duplicate that only its words find, there are as many of them as
/// check-duplicates has places, and the pairs have enough plans to fill what is left.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main list_search_check_duplicates_authz:: -- --ignored`"]
async fn hidden_word_hits_take_no_place_from_a_visible_duplicate_in_an_import() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    let dir = tempfile::tempdir().expect("tempdir");
    writers_with_private_plans("hidden-words", dir.path(), &keys);

    request::<App, _, _>(|request, ctx| async move {
        let tag = std::process::id();
        let name = format!("Toadflax Ledger {tag}");
        // Not a scheme that is an import key, so the row stays keyless.
        let identifiers = json!([{ "scheme": "Code", "value": format!("TOAD-ID-{tag}") }]);
        // The name twice ranks these above the visible plan.
        let hidden = create_plans(
            &request,
            &kid,
            200,
            |_| json!({ "name": name, "code": "TOAD-1", "alternate_names": [name], "identifiers": identifiers }),
        )
        .await;
        make_private(&ctx, &hidden).await;
        create_plans(
            &request,
            &kid,
            60,
            |_| json!({ "name": format!("{UNSPACED}补充工程") }),
        )
        .await;
        // Not the very same name, which the import would find without the index.
        let visible = create_plans(
            &request,
            &kid,
            1,
            |_| json!({ "name": format!("Toadflax Ledgers {tag}"), "code": "TOAD-1" }),
        )
        .await
        .remove(0);
        let query = json!({ "name": name, "code": "TOAD-1", "alternate_names": [UNSPACED], "identifiers": identifiers });
        let found = duplicates_of(&request, &kid, &query).await;
        assert!(found.contains(&visible), "check-duplicates: {found:?}");
        let held = held_against(&request, &ctx, &kid, &query).await;
        assert!(held.contains(&visible), "import: {held:?}");
    })
    .await;
}

/// `GET /api/capacity-commitments` filters first and cuts after: what it lists, and whether it says it was cut,
/// follows from the commitments it can list (AU-172).
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn the_commitments_list_filters_first_and_cuts_after() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    let policy = json!({ "rules": [
        { "effect": "deny", "actions": ["read"],
          "when": { "dept": ["outsider"], "resource.stage": ["g0_concept"] } },
        { "effect": "allow", "actions": ["write"], "when": { "access": ["write"] } }
    ] });
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH", "1");
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS", keys.to_string());
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_ABAC_POLICY",
            policy.to_string(),
        );
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_SEARCH_INDEX_PATH",
            std::env::temp_dir().join(format!("ppm-commitments-index-{}", std::process::id())),
        );
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_SEARCH_BOOT_REINDEX", "0");
    }

    request::<App, _, _>(|request, ctx| async move {
        let mut plans = Vec::new();
        for body in [gated_plan(), ordinary_plan()] {
            let (k, v) = auth_header(&mint(&kid, &[("access", &["write"])]));
            let made = request.post("/api/plans").add_header(k, v).json(&body).await;
            assert_eq!(made.status_code(), 200, "{}", made.text());
            plans.push(made.json::<Value>()["pid"].as_str().expect("pid").to_string());
        }
        for (sql, plan) in [
            ("UPDATE plans SET stage = 'g0_concept' WHERE pid = $1::uuid", &plans[0]),
            (
                "INSERT INTO capacity_commitments (pid, pool_pid, plan_pid, kind, month, committed_milli_fte)
                 SELECT gen_random_uuid(), gen_random_uuid(), $1::uuid, 'supply', '2026-05-01', 1000
                 FROM generate_series(1, 1001)",
                &plans[0],
            ),
            (
                "INSERT INTO capacity_commitments (pid, pool_pid, plan_pid, kind, month, committed_milli_fte)
                 SELECT gen_random_uuid(), gen_random_uuid(), $1::uuid, 'supply', '2026-01-01', 1000
                 FROM generate_series(1, 3)",
                &plans[1],
            ),
        ] {
            sqlx::query(sql)
                .bind(plan)
                .execute(project_portfolio_management::db::pool(&ctx))
                .await
                .expect("the setup");
        }
        for (attrs, listed, truncated) in [
            (("dept", ["outsider"]), 3, false),
            (("access", ["write"]), 1000, true),
        ] {
            let (k, v) = auth_header(&mint(&kid, &[(attrs.0, &attrs.1)]));
            let answer: Value = request
                .get("/api/capacity-commitments")
                .add_header(k, v)
                .await
                .json();
            assert_eq!(
                (answer["commitments"].as_array().map(Vec::len), &answer["truncated"]),
                (Some(listed), &json!(truncated)),
            );
        }
    })
    .await;
}
