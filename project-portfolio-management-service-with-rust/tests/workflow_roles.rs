//! Per-role workflow transitions (RM-2), end to end over the real router
//! with real PASETO identities that carry a `role` attribute.
//!
//! Its **own process** (`own_process!`), for the same reason `enforcement.rs` is:
//! the auth posture (`require_auth`) and the ABAC policy are process-wide
//! `OnceLock`s, read once — sharing a process with the `tests/requests/`
//! suites would race whichever test happens to boot the app first.
//!
//! `#[ignore]`d — boots the app, so it needs PostgreSQL via
//! `DB_URL`. Run with
//! `cargo test --test main workflow_roles:: -- --ignored`.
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
const ADMIN: &str = "3f2c6b7e-0000-4000-8000-0000000002ad";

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
fn mint(kid: &str, sub: &str, roles: &[&str]) -> String {
    let iat: i64 = 1_700_000_000;
    let payload = json!({
        "sub": sub,
        "email": format!("{sub}@example.com"), "name": sub,
        "iss": ISSUER, "aud": AUDIENCE,
        "exp": iat + 10_000_000_000_i64, "iat": iat,
        "sid": "test-sid",
        "attrs": { "role": roles, "access": [if sub == ADMIN { "admin" } else { "write" }] },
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

/// A workflow with no `todo` state, moves restricted to backlog -> doing -> shipped.
fn ship_it(plan: &str) -> Value {
    json!({
        "name": "Ship it", "applies_to": "task", "plan_pid": plan,
        "states": [
            { "key": "backlog", "label": "Backlog", "category": "todo", "is_initial": true },
            { "key": "doing", "label": "Doing", "category": "active" },
            { "key": "shipped", "label": "Shipped", "category": "done", "is_terminal": true },
        ],
        "transitions": [
            { "from": "backlog", "to": "doing" },
            { "from": "doing", "to": "shipped" },
        ],
    })
}

/// RM-2 acceptance: a move restricted to `lead` is refused 403 for another
/// role and writes no transition row; the same move by a `lead` succeeds; an
/// unrestricted move is open to anyone; the refusal names the allowed roles.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main workflow_roles:: -- --ignored`"]
async fn a_role_restricted_transition_admits_only_that_role() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    // SAFETY: `own_process!` runs this test alone in its process, so no other test races the
    // process-wide verifier `OnceLock` it sets.
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS", keys.to_string());
    }
    let (lk, lv) = auth_header(&mint(&kid, ALICE, &["lead"]));
    let (dk, dv) = auth_header(&mint(&kid, BOB, &["dev"]));
    let (ak, av) = auth_header(&mint(&kid, ADMIN, &[]));

    request::<App, _, _>(|request, _ctx| async move {
        let plan: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Apollo" }))
            .await
            .json();
        let p = plan["pid"].as_str().expect("plan pid").to_string();
        let state = |key: &str, cat: &str, initial: bool, terminal: bool| {
            json!({ "key": key, "label": key, "category": cat, "is_initial": initial, "is_terminal": terminal })
        };
        request
            .post("/api/workflows")
            .add_header(ak, av)
            .json(&json!({
                "name": "Gated", "applies_to": "task", "plan_pid": p,
                "states": [
                    state("todo", "todo", true, false),
                    state("review", "waiting", false, false),
                    state("done", "done", false, true),
                ],
                "transitions": [
                    { "from": "todo", "to": "review" },
                    { "from": "review", "to": "done", "roles": ["lead"] },
                ],
            }))
            .await
            .assert_status_ok();
        let task: Value = request
            .post(&format!("/api/plans/{p}/tasks"))
            .json(&json!({ "title": "Ship" }))
            .await
            .json();
        let t = task["pid"].as_str().expect("task pid").to_string();
        let mv = |status: &'static str, k: axum::http::HeaderName, v: axum::http::HeaderValue| {
            let (request, p, t) = (&request, p.clone(), t.clone());
            async move {
                request
                    .patch(&format!("/api/plans/{p}/tasks/{t}"))
                    .add_header(k, v)
                    .json(&json!({ "status": status }))
                    .await
            }
        };
        let transitions = || {
            let (request, p, t) = (&request, p.clone(), t.clone());
            async move {
                let r: Value = request
                    .get(&format!("/api/plans/{p}/tasks/{t}/transitions"))
                    .await
                    .json();
                format!("{r}").matches("\"to_status\"").count()
            }
        };

        // An unrestricted move is open to a dev.
        mv("review", dk.clone(), dv.clone()).await.assert_status_ok();
        let before = transitions().await;

        // The restricted move is refused for a dev, naming the role, and
        // writes no transition row.
        let denied = mv("done", dk.clone(), dv.clone()).await;
        assert_eq!(denied.status_code(), 403);
        assert!(denied.text().contains("lead"), "names the allowed role: {}", denied.text());
        assert_eq!(transitions().await, before, "a refused move writes no transition row");

        // The same move by a lead succeeds.
        mv("done", lk, lv).await.assert_status_ok();
        assert_eq!(transitions().await, before + 1);

        // The registered workflow exposes the roles.
        let wf: Value = request.get(&format!("/api/plans/{p}/workflow")).await.json();
        assert!(format!("{wf}").contains("\"roles\":[\"lead\"]"));
    })
    .await;
}

/// AU-175: the deployment's default workflow is not withdrawn while tasks sit in a state that only it explains.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main workflow_roles:: -- --ignored`"]
async fn a_default_workflow_in_use_is_not_withdrawn() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    // SAFETY: `own_process!` runs this test alone in its process, so no other test races the verifier.
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS", keys.to_string());
    }
    let (ak, av) = auth_header(&mint(&kid, ADMIN, &[]));
    request::<App, _, _>(|request, _ctx| async move {
        let workflow: Value = request
            .post("/api/workflows")
            .add_header(ak.clone(), av.clone())
            .json(&json!({
                "name": "House rules", "applies_to": "task", "is_default": true,
                "states": [
                    { "key": "icebox", "label": "Icebox", "category": "todo", "is_initial": true, "is_terminal": false },
                    { "key": "done", "label": "Done", "category": "done", "is_initial": false, "is_terminal": true },
                ],
                "transitions": [{ "from": "icebox", "to": "done" }],
            }))
            .await
            .json();
        let w = workflow["pid"].as_str().expect("workflow pid").to_string();
        let plan: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Follows the default" }))
            .await
            .json();
        let p = plan["pid"].as_str().expect("plan pid").to_string();
        let task: Value = request
            .post(&format!("/api/plans/{p}/tasks"))
            .json(&json!({ "title": "Waiting" }))
            .await
            .json();
        assert_eq!(task["status"], "icebox", "{task}");
        let withdraw = || async {
            request
                .delete(&format!("/api/workflows/{w}"))
                .add_header(ak.clone(), av.clone())
                .await
        };
        let refused = withdraw().await;
        assert_eq!(refused.status_code(), 422, "{}", refused.text());
        assert!(refused.text().contains("icebox"), "{}", refused.text());
        request
            .patch(&format!("/api/plans/{p}/tasks/{}", task["pid"].as_str().expect("task pid")))
            .json(&json!({ "status": "done" }))
            .await
            .assert_status_ok();
        // Work of a plan that was deleted holds nothing: nobody could move it.
        let gone: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Deleted since" }))
            .await
            .json();
        let g = gone["pid"].as_str().expect("plan pid").to_string();
        let left: Value = request
            .post(&format!("/api/plans/{g}/tasks"))
            .json(&json!({ "title": "Left behind" }))
            .await
            .json();
        assert_eq!(left["status"], "icebox", "{left}");
        request
            .delete(&format!("/api/plans/{g}"))
            .await
            .assert_status_ok();
        withdraw().await.assert_status_ok();
    })
    .await;
}

/// AU-256: a sprint note converted to a task is a new task like any other. It starts in the initial state of the
/// workflow in force, with its opening transition, so that it can be moved and the flow figures have its start.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main workflow_roles:: -- --ignored`"]
async fn a_converted_sprint_note_starts_in_the_initial_state() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    // SAFETY: `own_process!` runs this test alone in its process, so no other test races the
    // process-wide verifier `OnceLock` it sets.
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS", keys.to_string());
    }
    let (ak, av) = auth_header(&mint(&kid, ADMIN, &[]));

    request::<App, _, _>(|mut request, _ctx| async move {
        request.add_header(ak, av);
        let plan: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Own workflow" }))
            .await
            .json();
        let p = plan["pid"].as_str().expect("plan pid").to_string();
        request
            .post("/api/workflows")
            .json(&ship_it(&p))
            .await
            .assert_status_ok();
        let sprint: Value = request
            .post(&format!("/api/plans/{p}/sprints"))
            .json(&json!({ "name": "S1", "starts_on": "2026-12-01", "ends_on": "2026-12-14" }))
            .await
            .json();
        let s = sprint["pid"].as_str().expect("sprint pid");
        let note: Value = request
            .post(&format!("/api/plans/{p}/sprints/{s}/notes"))
            .json(&json!({ "category": "action", "body": "Automate the smoke tests" }))
            .await
            .json();
        let n = note["pid"].as_str().expect("note pid");

        let converted: Value = request
            .post(&format!("/api/plans/{p}/sprints/{s}/notes/{n}/convert"))
            .await
            .json();
        assert_eq!(converted["task"]["status"], "backlog", "{converted}");
        let t = converted["task"]["pid"].as_str().expect("task pid");

        let log: Value = request
            .get(&format!("/api/plans/{p}/tasks/{t}/transitions"))
            .await
            .json();
        let entries = log["transitions"].as_array().expect("transitions");
        assert_eq!(entries.len(), 1, "creation writes the opening transition");
        assert_eq!(entries[0]["from_status"], Value::Null);
        assert_eq!(entries[0]["to_status"], "backlog");
        assert_eq!(entries[0]["backfilled"], false);

        request
            .patch(&format!("/api/plans/{p}/tasks/{t}"))
            .json(&json!({ "status": "doing" }))
            .await
            .assert_status_ok();

        // A workflow that starts work finished: the task is stamped done, as one created on the board is.
        let plan: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Log only" }))
            .await
            .json();
        let p = plan["pid"].as_str().expect("plan pid").to_string();
        request
            .post("/api/workflows")
            .json(&json!({
                "name": "Log", "applies_to": "task", "plan_pid": p,
                "states": [
                    { "key": "logged", "label": "Logged", "category": "done", "is_initial": true, "is_terminal": true },
                ],
            }))
            .await
            .assert_status_ok();
        let sprint: Value = request
            .post(&format!("/api/plans/{p}/sprints"))
            .json(&json!({ "name": "S1", "starts_on": "2026-12-01", "ends_on": "2026-12-14" }))
            .await
            .json();
        let s = sprint["pid"].as_str().expect("sprint pid");
        let note: Value = request
            .post(&format!("/api/plans/{p}/sprints/{s}/notes"))
            .json(&json!({ "category": "action", "body": "Write it down" }))
            .await
            .json();
        let n = note["pid"].as_str().expect("note pid");
        let converted: Value = request
            .post(&format!("/api/plans/{p}/sprints/{s}/notes/{n}/convert"))
            .await
            .json();
        assert_eq!(converted["task"]["status"], "logged", "{converted}");
        assert!(converted["task"]["done_at"].is_string(), "{converted}");
    })
    .await;
}
