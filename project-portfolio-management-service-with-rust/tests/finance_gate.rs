//! The finance and announcement areas, end to end with real PASETO identities:
//! the policy (with the service's own rules in front) decides who may see rates
//! and labour cost and who may publish announcements.
//!
//! Its **own process** (`own_process!`), for the same reason `enforcement.rs` is:
//! the auth posture (`require_auth`) and the ABAC policy are process-wide
//! `OnceLock`s, read once — sharing a process with the `tests/requests/`
//! suites would race whichever test happens to boot the app first.
//!
//! `#[ignore]`d — boots the app, so it needs PostgreSQL via
//! `DB_URL`. Run with
//! `cargo test --test main finance_gate:: -- --ignored`.

#![expect(
    clippy::similar_names,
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

const SEED: [u8; 32] = [41; 32];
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

#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main finance_gate:: -- --ignored`"]
async fn rates_labour_cost_and_publishing_follow_the_policy() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    // SAFETY: `own_process!` runs this test alone in its process, so nothing races the process-wide verifier.
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS", keys.to_string());
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH", "1");
        // A deployment policy that would, by itself, let every writer do everything:
        // the service's own rules must still hold.
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_ABAC_POLICY",
            json!({ "rules": [{ "effect": "allow", "actions": ["*"], "when": { "access": ["write", "admin"] } }] }).to_string(),
        );
    }
    let writer = bearer(&kid, "writer", &[("access", "write")]);
    let admin = bearer(&kid, "ops", &[("access", "admin")]);
    let fin = bearer(
        &kid,
        "fin",
        &[("access", "write"), ("finance", "cost_rates")],
    );
    let publisher = bearer(&kid, "pub", &[("access", "write"), ("comms", "publish")]);
    request::<App, _, _>(|request, _ctx| async move {
        macro_rules! with { ($rb:expr, $who:expr) => { $rb.add_header($who.0.clone(), $who.1.clone()) }; }

        // Rates: invisible (404) to a writer, open to finance and to an admin.
        assert_eq!(with!(request.get("/api/cost-rate-tables"), writer).await.status_code(), 404);
        let body = json!({ "name": "standard", "role": "Engineer", "currency": "GBP" });
        assert_eq!(with!(request.post("/api/cost-rate-tables"), writer).json(&body).await.status_code(), 404);
        let t: Value = with!(request.post("/api/cost-rate-tables"), fin).json(&body).await.json();
        let table = t["pid"].as_str().unwrap().to_string();
        with!(request.post(&format!("/api/cost-rate-tables/{table}/rates")), admin)
            .json(&json!({ "effective_from": "2026-01-01", "per_hour_minor": 5000 })).await.assert_status_ok();
        assert_eq!(with!(request.get("/api/cost-rate-tables"), fin).await.status_code(), 200);
        assert_eq!(with!(request.get("/api/cost-rates/lookup?person_ref=person:00000000-0000-4000-8000-0000000000c1&date=2026-10-05"), writer).await.status_code(), 404);

        // Announcements: everyone reads; only a publisher (or admin) writes.
        assert_eq!(with!(request.get("/api/announcements"), writer).await.status_code(), 200);
        let note = json!({ "title": "Hello", "body": "World" });
        assert_eq!(with!(request.post("/api/announcements"), writer).json(&note).await.status_code(), 403);
        assert_eq!(with!(request.get("/api/announcements?include=all"), writer).await.status_code(), 403);
        let a: Value = with!(request.post("/api/announcements"), publisher).json(&note).await.json();
        let pid = a["pid"].as_str().unwrap().to_string();
        assert_eq!(with!(request.get("/api/announcements?include=all"), publisher).await.status_code(), 200);
        assert_eq!(with!(request.delete(&format!("/api/announcements/{pid}")), writer).await.status_code(), 403);
        with!(request.delete(&format!("/api/announcements/{pid}")), admin).await.assert_status_ok();

        // Data-subject requests and the access review are for administrators only, whatever the
        // deployment's own policy says (it allows every writer here). RG-6, RG-9.
        let who = "person:00000000-0000-4000-8000-0000000000f3";
        for (method, url) in [
            ("GET", format!("/api/admin/subjects/{who}")),
            ("POST", format!("/api/admin/subjects/{who}/pseudonymise")),
            ("POST", format!("/api/admin/subjects/{who}/pseudonymise?apply=true")),
            ("POST", format!("/api/admin/subjects/{who}/erase")),
            ("GET", "/api/access-review".to_string()),
            ("GET", "/api/access-review?format=csv".to_string()),
        ] {
            for (name, bearer) in [("a writer", &writer), ("finance", &fin), ("a publisher", &publisher)] {
                let rb = if method == "GET" { request.get(&url) } else { request.post(&url) };
                assert_eq!(with!(rb, bearer).await.status_code(), 403, "{method} {url} for {name}");
            }
            let rb = if method == "GET" { request.get(&url) } else { request.post(&url) };
            assert_eq!(rb.await.status_code(), 401, "{method} {url} with no token");
            let rb = if method == "GET" { request.get(&url) } else { request.post(&url) };
            let status = with!(rb, admin).await.status_code();
            assert!(status == 200, "{method} {url} for an admin answered {status}");
        }
        // And the attribute really is access=admin: a near miss is not enough.
        let near = bearer(&kid, "near", &[("access", "write"), ("subjects", "admin"), ("role", "admin")]);
        assert_eq!(with!(request.get("/api/access-review"), near).await.status_code(), 403);

        // Earned value from labour cost is finance data; the default is not.
        let plan: Value = with!(request.post("/api/plans"), writer).json(&json!({ "kind": "Project", "name": "Apollo" })).await.json();
        let p = plan["pid"].as_str().unwrap().to_string();
        assert_eq!(with!(request.get(&format!("/api/plans/{p}/earned-value")), writer).await.status_code(), 200);
        for ac in ["labour", "both"] {
            assert_eq!(with!(request.get(&format!("/api/plans/{p}/earned-value?ac={ac}")), writer).await.status_code(), 403, "{ac}");
            assert_eq!(with!(request.get(&format!("/api/plans/{p}/earned-value?ac={ac}")), fin).await.status_code(), 200, "{ac}");
        }
        assert_eq!(with!(request.get(&format!("/api/plans/{p}/earned-value?ac=nonsense")), fin).await.status_code(), 422);

        // The what-if sandbox applies the same gates: no cost and no assignee for a plain
        // writer, a hard constraint only for who may set one, and a refusal writes nothing.
        let t: Value = with!(request.post(&format!("/api/plans/{p}/tasks")), writer)
            .json(&json!({ "title": "Ship", "start_date": "2026-10-05", "duration_days": 3,
                           "assignee_ref": "person:00000000-0000-4000-8000-0000000000f1" }))
            .await.json();
        let t = t["pid"].as_str().unwrap().to_string();
        let url = format!("/api/plans/{p}/sandbox/preview");
        let edit = json!({ "edits": [{ "op": "duration", "task_pid": t, "duration_days": 5 }] });
        let as_writer: Value = with!(request.post(&url), writer).json(&edit).await.json();
        assert_eq!(as_writer["masked"], true);
        assert_eq!(as_writer["cost_impact"]["reason"], "no_finance_access");
        assert!(as_writer["tasks"][0].get("assignee").is_none(), "who does the work stays masked: {as_writer}");
        let as_admin: Value = with!(request.post(&url), admin).json(&edit).await.json();
        assert_eq!(as_admin["masked"], false);
        assert!(as_admin["tasks"][0].get("assignee").is_some());
        assert_ne!(as_admin["cost_impact"]["reason"], "no_finance_access");
        let hard = json!({ "edits": [{ "op": "constraint", "task_pid": t, "constraint_kind": "mso",
            "constraint_date": "2026-10-07", "reason": "contractual" }] });
        assert_eq!(with!(request.post(&url), writer).json(&hard).await.status_code(), 403);
        with!(request.post(&url), admin).json(&hard).await.assert_status_ok();
        let commit = format!("/api/plans/{p}/sandbox/commit");
        let etag = with!(request.post(&url), writer).json(&edit).await.header("etag").to_str().unwrap().to_string();
        assert_eq!(with!(request.post(&commit), writer).json(&hard).add_header(axum::http::header::IF_MATCH, etag.parse::<axum::http::HeaderValue>().unwrap()).await.status_code(), 403, "a commit is gated like a preview");

        // Onboarding: a plan's own checklist is open to a writer; anything about a person
        // (joiners and leavers, access, handover) needs the permission to manage people.
        let person = "person:00000000-0000-4000-8000-0000000000f2";
        let cases = format!("/api/plans/{p}/onboarding/cases");
        let w_plan: Value = with!(request.post(&cases), writer).json(&json!({ "kind": "plan_closeout", "effective_date": "2026-10-12" })).await.json();
        assert_eq!(w_plan["masked"], true);
        let leave = json!({ "kind": "person_leave", "subject_ref": person, "effective_date": "2026-10-12" });
        assert_eq!(with!(request.post(&cases), writer).json(&leave).await.status_code(), 403);
        let made: Value = with!(request.post(&cases), admin).json(&leave).await.json();
        let case = made["pid"].as_str().unwrap().to_string();
        assert_eq!(made["subject_ref"], person);
        assert_eq!(with!(request.get(&format!("/api/onboarding/cases/{case}")), writer).await.status_code(), 404, "a person's case does not exist for a writer");
        assert_eq!(with!(request.get(&format!("/api/onboarding/cases/{case}")), admin).await.status_code(), 200);
        let listed: Value = with!(request.get(&cases), writer).await.json();
        assert_eq!(listed["hidden_people_cases"], 1);
        assert_eq!(listed["cases"].as_array().unwrap().len(), 1, "only the plan's own checklist");
        let access = format!("/api/plans/{p}/access-records");
        let grant = json!({ "person_ref": person, "access": "repo write", "action": "granted" });
        assert_eq!(with!(request.post(&access), writer).json(&grant).await.status_code(), 403);
        assert_eq!(with!(request.get(&access), writer).await.status_code(), 403);
        with!(request.post(&access), admin).json(&grant).await.assert_status_ok();
        let hand = json!({ "from_person": person, "to_person": null });
        assert_eq!(with!(request.post(&format!("/api/plans/{p}/handover/preview")), writer).json(&hand).await.status_code(), 403);
        with!(request.post(&format!("/api/plans/{p}/handover/preview")), admin).json(&hand).await.assert_status_ok();
        assert_eq!(with!(request.get(&format!("/api/plans/{p}/closeout")), writer).await.status_code(), 200, "readiness names no one");

        // A task read with `include`: what names people is masked for a caller who may not manage them.
        let task_url = format!("/api/plans/{p}/tasks/{t}");
        let as_writer: Value = with!(request.get(&format!("{task_url}?include=children,raci,time_entries,transitions")), writer).await.json();
        assert!(as_writer["included"].get("children").is_some());
        let masked: Vec<&str> = as_writer["omitted"].as_array().unwrap().iter().map(|o| o["name"].as_str().unwrap()).collect();
        assert_eq!(masked, vec!["raci", "time_entries", "transitions"], "{as_writer}");
        let as_admin: Value = with!(request.get(&format!("{task_url}?include=raci,time_entries,transitions")), admin).await.json();
        assert!(as_admin["omitted"].as_array().unwrap().is_empty());

        // Only the requester or an admin may cancel a bulk job; anyone else gets the 404 an unknown id would.
        let imported = with!(request.post("/api/plans/import?format=jsonl&on_keyless=create"), writer)
            .content_type("text/plain")
            .text(r#"{"name":"Imported","kind":"Project","code":"IMP-1"}"#)
            .await;
        let job_id = imported.json::<Value>()["job_id"].as_str().unwrap().to_string();
        let cancel_url = format!("/api/plans/bulk-jobs/{job_id}/cancel");
        assert_eq!(with!(request.post(&cancel_url), fin).await.status_code(), 404, "not the requester, not an admin");
        assert_eq!(with!(request.post(&cancel_url), writer).await.status_code(), 200, "the requester");
        assert_eq!(with!(request.post(&cancel_url), admin).await.status_code(), 200, "an admin");
    })
    .await;
}

/// Sends one request as `who` and gives back the JSON of a success.
async fn call(
    rb: axum_test::TestRequest,
    who: &(axum::http::HeaderName, axum::http::HeaderValue),
) -> Value {
    let r = rb.add_header(who.0.clone(), who.1.clone()).await;
    r.assert_status_ok();
    serde_json::from_str(&r.text()).unwrap_or(Value::Null)
}

/// Whether `text` holds one of `amounts` as a whole number or a quoted cell, so that a piece of an id or of a time is
/// not taken for one.
fn holds(text: &str, amounts: &[i64]) -> bool {
    text.split(|c: char| c.is_whitespace() || "[]{}()<>:;,=\"'\\".contains(c))
        .any(|word| word.parse::<i64>().is_ok_and(|n| amounts.contains(&n)))
}

/// Whether `text` holds any of `amounts` formatted as major-unit currency (e.g. `9,876.53` or `9876.53`),
/// as PDF tables and director-pack text render money via `director_pack_text::money`.
fn holds_formatted_money(text: &str, amounts: &[i64]) -> bool {
    amounts.iter().any(|&minor| {
        let grouped = project_portfolio_management::director_pack_text::money(minor, "GBP");
        let bare = grouped.strip_prefix("GBP ").unwrap_or(&grouped);
        let ungrouped = format!("{}.{:02}", minor / 100, (minor % 100).abs());
        text.contains(bare) || text.contains(&ungrouped)
    })
}

/// SA-5: the census of the reads that give out a rate, or a cost worked out from one. Amounts no other figure has are stored, and every
/// mounted `GET` is asked twice: the finance area sees them on exactly the routes named here, and a caller with
/// every other right on the plan sees them on none.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main finance_gate:: -- --ignored`"]
async fn rates_and_costs_are_read_with_finance_access_only() {
    const WHO: &str = "person:00000000-0000-4000-8000-0000000000d1";
    const RATE: i64 = 987_653;
    const LATER: i64 = 1_357_913;
    const FIXED: i64 = 876_541;
    const GIVES_COSTS: &[&str] = &[
        "/api/auditor/evidence-pack",
        "/api/auditor/feed",
        "/api/auditor/trail",
        "/api/cost-rate-tables",
        "/api/cost-rates/lookup",
        "/api/plans/audit/recent",
        "/api/plans/{pid}/audit",
        "/api/plans/{pid}/change-requests/{cr}/preview",
        "/api/plans/{pid}/cost-plan",
        "/api/plans/{pid}/deployment-moves",
        "/api/plans/{pid}/earned-value",
        "/api/plans/{pid}/labour-costs",
        "/api/plans/{pid}/tasks/{t_pid}/costs",
        "/api/portfolio-earned-value",
    ];
    // Routes the finance caller below gets no answer from, so this test says nothing about them: most want the id of a
    // record it does not make, some a record of the plan or a parameter, and some are an administrator's. Only a new reason
    // may add one.
    const UNREAD: &[&str] = &[
        "/api/access-review",
        "/api/admin/subjects/{subject}",
        "/api/attachments/{pid}/download",
        "/api/canvases/{pid}",
        "/api/comments/{pid}/history",
        "/api/compliance/audit/verify",
        "/api/compliance/records/verify",
        "/api/controls/{pid}/readings",
        "/api/custom-fields/search",
        "/api/documents/{pid}",
        "/api/documents/{pid}/in-force",
        "/api/documents/{pid}/versions/{version}",
        "/api/email-deliveries",
        "/api/feeds/calendar.ics",
        "/api/feeds/me.atom",
        "/api/funding-allocations/{pid}/trace",
        "/api/governance-frameworks/{pid}",
        "/api/governance-frameworks/{pid}/versions",
        "/api/key-persons",
        "/api/me/notification-sinks/{pid}/deliveries",
        "/api/onboarding/cases/{pid}",
        "/api/plan-templates/{pid}",
        "/api/plan-templates/{pid}/plans",
        "/api/plans/bulk-jobs/{id}/errors",
        "/api/plans/export/{id}",
        "/api/plans/export/{id}/download",
        "/api/plans/import/{id}",
        "/api/plans/{pid}/access-records",
        "/api/plans/{pid}/benefits/{benefit}/validations",
        "/api/plans/{pid}/burndown",
        "/api/plans/{pid}/escalations/{epid}",
        "/api/plans/{pid}/escalations/{epid}/acknowledgement",
        "/api/plans/{pid}/escalations/{epid}/resolution",
        "/api/plans/{pid}/references",
        "/api/plans/{pid}/roadmap",
        "/api/plans/{pid}/sprints/{s_pid}/notes",
        "/api/plans/{pid}/template-diff",
        "/api/process-executions/{pid}",
        "/api/processes/{pid}",
        "/api/public/roadmaps",
        "/api/public/roadmaps/{slug}",
        "/api/report-schedules/{pid}/latest",
        "/api/reports/{pid}/run",
        "/api/resource-plan/role-tasks",
        "/api/scenarios/compare",
        "/api/scorecards/{pid}",
        "/api/sprints/{pid}/ceremonies",
        "/api/sprints/{pid}/commitment",
        "/api/ways-of-working/{pid}",
        "/api/ways-of-working/{pid}/versions",
        "/api/webhook-deliveries",
        "/api/workflows/{pid}",
    ];
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    // SAFETY: `own_process!` runs this test alone in its process, so nothing races the process-wide verifier.
    unsafe {
        // A keyed digest too, so that the test sees one withheld.
        std::env::set_var("PORTFOLIO_INTEGRITY_MAC_KEY", "0123456789abcdef".repeat(4));
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS", keys.to_string());
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH", "1");
        // Every writer may do everything the policy decides, the auditor's reads too: only the service's own rule is left.
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_ABAC_POLICY",
            json!({ "rules": [{ "effect": "allow", "actions": ["*"], "when": { "access": ["write"] } }] }).to_string(),
        );
    }
    // Both may read the audit feed, so that it is the rows' own rule that is seen there.
    // Both are the person whose time is priced, so each route about "me" is about them.
    let me = WHO.trim_start_matches("person:");
    let writer = bearer(
        &kid,
        me,
        &[
            ("access", "write"),
            ("audit", "feed"),
            ("directorpack", "editor"),
        ],
    );
    let fin = bearer(
        &kid,
        me,
        &[
            ("access", "write"),
            ("audit", "feed"),
            ("directorpack", "editor"),
            ("finance", "cost_rates"),
        ],
    );
    request::<App, _, _>(|request, _ctx| async move {
        let pid = |v: &Value| v["pid"].as_str().expect("pid").to_string();
        let hub = pid(&call(request.post("/api/plans").json(&json!({ "kind": "Program", "name": "Platform" })), &writer).await);
        call(request.put(&format!("/api/plans/{hub}/delivery-model")).json(&json!({ "delivery_model": "central_platform_local_deployment" })), &writer).await;
        let plan = pid(&call(request.post("/api/plans").json(&json!({ "kind": "Project", "name": "Site", "parent_ref": hub })), &writer).await);
        let own = format!("/api/plans/{plan}");
        let task = pid(&call(request.post(&format!("{own}/tasks")).json(&json!({ "title": "Go-live", "start_date": "2026-10-05", "duration_days": 1, "assignee_ref": WHO })), &writer).await);
        call(request.put(&format!("{own}/tasks/{task}/assignment")).json(&json!({ "units_percent": 100 })), &writer).await;
        call(request.post(&format!("{own}/time-entries")).json(&json!({ "task_pid": task, "actor_ref": WHO, "spent_on": "2026-10-05", "minutes": 60, "category": "work" })), &writer).await;
        let table = pid(&call(request.post("/api/cost-rate-tables").json(&json!({ "name": "standard", "person_ref": WHO, "currency": "GBP" })), &fin).await);
        for (from, rate) in [("2026-01-01", RATE), ("2026-10-12", LATER)] {
            call(request.post(&format!("/api/cost-rate-tables/{table}/rates")).json(&json!({ "effective_from": from, "per_hour_minor": rate })), &fin).await;
        }
        call(request.post(&format!("{own}/tasks/{task}/costs")).json(&json!({ "kind": "fixed", "description": "Crane", "amount_minor": FIXED, "currency": "GBP", "accrual": "start" })), &fin).await;
        call(request.post(&format!("{own}/labour-costs/record")), &fin).await;
        // A move past the new rate changes what the day costs. Neither the one who asks nor the approver is told.
        let ask = json!({ "task_pid": task, "new_start": "2026-10-12", "reason": "The supplier needs another week", "approver_ref": "role:board" });
        let moved = call(request.post(&format!("{own}/deployment-moves")).json(&ask), &writer).await;
        let withheld = json!({ "available": false, "reason": "no_finance_access" });
        assert_eq!(moved["knock_on_cost"], withheld);
        let board = bearer(&kid, "board", &[("access", "write"), ("role", "board")]);
        let decision = json!({ "decision": "refuse", "reason": "The audit needs the first date" });
        let decided = call(request.post(&format!("{own}/deployment-moves/{}/decision", pid(&moved))).json(&decision), &board).await;
        assert_eq!(decided["knock_on_cost"], withheld);
        let moves = call(request.get(&format!("{own}/deployment-moves")), &writer).await;
        assert_eq!((&moves["cost_available"], &moves["cost_by_requester"][0]["knock_on_labour"]), (&json!(false), &json!([])));
        let moves = call(request.get(&format!("{own}/deployment-moves")), &fin).await;
        assert_eq!(moves["cost_by_requester"][0]["knock_on_labour"][0]["delta_minor"], 8 * (LATER - RATE));

        // Amounts are looked for, not what is worked out from them, such as a cost performance index.
        // What the figures above come to: a rate, a day of it, the difference the move makes, and the totals with the expense.
        let amounts = [RATE, LATER, FIXED, 8 * RATE, 8 * LATER, 8 * (LATER - RATE), 8 * RATE + FIXED, 8 * LATER + FIXED];
        let today = project_portfolio_management::datetime::Timestamp::now().date_naive().to_string();
        let period = json!({ "period_start": today, "period_end": "2099-12-31", "planned_minor": 10 });
        call(request.post(&format!("{own}/budget-baselines")).json(&json!({ "currency": "GBP", "periods": [period] })), &writer).await;
        // What most routes that need a parameter ask for; the others ignore it.
        let query = format!(
            "subject_kind=plan&subject_pid={plan}&plan={plan}&pid={plan}&kind=plan&applies_to=plan&person={WHO}&person_ref={WHO}&role=dev\
             &q=Site&currency=GBP&group_by=person&day=2026-10-05&week=2026-10-05&tz=UTC&from=2026-10-01&to=2026-10-31\
             &ac=labour&model=wsjf&recipient={WHO}"
        );
        // A change that makes the task a day longer, whose forecast prices that day.
        let change_body = json!({ "title": "Longer", "description": "A second day", "reason": "The crane is slow", "kind": "schedule",
            "edits": [{ "op": "duration", "task_pid": task, "duration_days": 2 }] });
        let change_resp = call(request.post(&format!("{own}/change-requests")).json(&change_body), &writer).await;
        assert!(!holds(&change_resp.to_string(), &amounts), "change-request create leaked cost: {change_resp}");
        let change = pid(&change_resp);

        // SA-5: check non-finance write responses (sandbox preview, plan update, director pack, scenario).
        let sandbox_edits = json!({ "edits": [{ "op": "duration", "task_pid": task, "duration_days": 2 }] });
        let sb_writer = call(request.post(&format!("{own}/sandbox/preview")).json(&sandbox_edits), &writer).await;
        assert_eq!(sb_writer["cost_impact"], withheld, "sandbox preview must withhold cost without finance: {sb_writer}");
        assert!(!holds(&sb_writer.to_string(), &amounts), "sandbox preview leaked cost: {sb_writer}");
        let sb_fin = call(request.post(&format!("{own}/sandbox/preview")).json(&sandbox_edits), &fin).await;
        assert_eq!(sb_fin["cost_impact"]["available"], true, "sandbox preview shows cost to finance: {sb_fin}");
        assert!(holds(&sb_fin.to_string(), &amounts), "sandbox preview for finance must carry priced labour: {sb_fin}");
        let updated_plan = call(request.put(&own).json(&json!({ "kind": "Project", "name": "Site", "parent_ref": hub, "description": "Checked" })), &writer).await;
        assert!(!holds(&updated_plan.to_string(), &amounts), "plan update leaked cost: {updated_plan}");

        // Seed additional non-finance records so previously UNREAD routes (including PDFs and cost-risk) are actively checked.
        let line = pid(&call(request.post(&format!("{own}/budget-lines")).json(&json!({ "category": "capex", "description": "Budget", "currency": "GBP", "planned_minor": 10_000 })), &writer).await);
        call(request.put(&format!("{own}/budget-lines/{line}/estimate")).json(&json!({ "low_minor": 8_000, "high_minor": 15_000 })), &writer).await;
        let milestone = pid(&call(request.post(&format!("{own}/milestones")).json(&json!({ "name": "Gate M", "due": "2026-10-20" })), &writer).await);
        let risk = pid(&call(request.post(&format!("{own}/risks")).json(&json!({ "title": "Supply risk", "probability": 3, "impact": 4 })), &writer).await);
        let issue = pid(&call(request.post(&format!("{own}/issues")).json(&json!({ "title": "Access issue", "severity": "med" })), &writer).await);
        let meeting = pid(&call(request.post(&format!("{own}/meetings")).json(&json!({ "title": "Board", "scheduled_on": "2026-10-10" })), &writer).await);
        call(request.post(&format!("{own}/meetings/{meeting}/held")).json(&json!({ "minutes": "Reviewed." })), &writer).await;
        let objective = pid(&call(request.post("/api/objectives").json(&json!({ "title": "Deliver safely", "period": "2026-Q4" })), &writer).await);
        let kr = pid(&call(request.post(&format!("/api/objectives/{objective}/key-results")).json(&json!({ "title": "Zero incidents", "metric": "number", "direction": "increase", "start_value": 0, "target_value": 10 })), &writer).await);
        let kpi = pid(&call(request.post("/api/kpis").json(&json!({ "name": "On-time", "unit": "percent", "direction": "higher_better", "target_value": 90, "red_value": 50 })), &writer).await);
        let proposal = pid(&call(request.post("/api/proposals").json(&json!({ "title": "Phase 2", "kind_target": "Project" })), &writer).await);
        let scenario_resp = call(request.post("/api/scenarios").json(&json!({ "name": "Base", "plan_pids": [plan] })), &writer).await;
        assert!(!holds(&scenario_resp.to_string(), &amounts), "scenario create leaked cost: {scenario_resp}");
        let scenario = pid(&scenario_resp);
        let dpack_raw = request
            .post("/api/director-packs")
            .add_header(writer.0.clone(), writer.1.clone())
            .json(&json!({ "period": "2026-10", "audience": "board" }))
            .await;
        assert_eq!(dpack_raw.status_code(), 201, "{}", dpack_raw.text());
        let dpack_resp: Value = dpack_raw.json();
        assert!(!holds(&dpack_resp.to_string(), &amounts), "director pack create leaked cost: {dpack_resp}");
        let dpack = pid(&dpack_resp);
        call(request.put(&format!("{own}/status-cadence")).json(&json!({ "cadence_days": 14 })), &writer).await;
        call(request.put(&format!("/api/plans/{hub}/thresholds")).json(&json!({ "kind": "confidence_red_packs", "count": 2 })), &writer).await;
        call(request.put(&format!("/api/plans/{hub}/triage")).json(&json!({ "outcome": "finish", "reason": "Routine delivery on track" })), &writer).await;

        let mut given = std::collections::BTreeSet::new();
        let mut leaked = Vec::new();
        let mut unanswered = std::collections::BTreeMap::new();
        let mut not_read = std::collections::BTreeMap::new();
        let mut read = std::collections::BTreeSet::new();
        let mut pdfs_checked = std::collections::BTreeSet::new();
        for path in include_str!("../api-routes.txt").lines().filter_map(|l| l.strip_prefix("GET ")) {
            // An open stream has no end to read to; it sends events, which the feed below lists.
            if path.ends_with("/live") {
                continue;
            }
            let url = path
                .replace("{t_pid}", &task)
                .replace("{tpid}", &task)
                .replace("{cr}", &change)
                .replace("{mid}", &meeting)
                .replace("{risk_pid}", &risk)
                .replace("{issue_pid}", &issue);
            // Each top-level resource route takes its own seeded pid; programme routes take `hub`; plan-scoped routes take `plan`.
            let id = match path {
                "/api/plans/{pid}/audit" => &table,
                "/api/plans/{pid}/thresholds" | "/api/plans/{pid}/triage" => &hub,
                "/api/director-packs/{pid}" | "/api/director-packs/{pid}/pdf" => &dpack,
                "/api/milestones/{pid}" => &milestone,
                "/api/objectives/{pid}/alignment" | "/api/objectives/{pid}/key-results" => &objective,
                "/api/key-results/{pid}/check-ins" => &kr,
                "/api/kpis/{pid}" | "/api/kpis/{pid}/readings" => &kpi,
                "/api/proposals/{pid}"
                | "/api/proposals/{pid}/duplicates"
                | "/api/proposals/{pid}/lessons" => &proposal,
                "/api/scenarios/{pid}/evaluate" => &scenario,
                _ => &plan,
            };
            let url = url.replace("{pid}", id).replace(['{', '}'], "");
            let url = match path {
                "/api/cost-rates/lookup" => format!("{url}?person_ref={WHO}&date=2026-10-05"),
                "/api/auditor/evidence-pack" => format!("{url}?from=2020-01-01"),
                "/api/timesheets" => format!("{url}?person={WHO}&week=2026-W41"),
                _ => url,
            };
            let asked = if url.contains('?') { url.clone() } else { format!("{url}?{query}") };
            for (url, who, finance) in [(&url, &fin, true), (&asked, &fin, true), (&url, &writer, false), (&asked, &writer, false)] {
                let r = request.get(url).add_header(who.0.clone(), who.1.clone()).await;
                let status = r.status_code().as_u16();
                if finance && status == 200 {
                    read.insert(path);
                } else if finance {
                    not_read.insert(path, status);
                }
                if status >= 500 || [401, 429].contains(&status) {
                    unanswered.insert(path, status);
                }
                let bytes = r.as_bytes();
                let mut found = holds(&String::from_utf8_lossy(bytes), &amounts);
                if status == 200 && bytes.starts_with(b"%PDF") {
                    pdfs_checked.insert(path);
                    let decoded = project_portfolio_management::pdf::text_of(bytes);
                    found = found
                        || holds(&decoded, &amounts)
                        || holds_formatted_money(&decoded, &amounts);
                }
                if !found {
                    continue;
                }
                if finance {
                    given.insert(path);
                } else {
                    leaked.push(path);
                }
            }
        }
        assert!(
            holds_formatted_money("Total GBP 9,876.53", &amounts),
            "formatted-money PDF detector sanity check"
        );
        assert!(
            pdfs_checked.len() >= 4,
            "expected at least 4 PDF endpoints decoded and scanned (/api/board/pack.pdf, /api/plans/{{pid}}/summary.pdf, /api/director-packs/{{pid}}/pdf, /api/plans/{{pid}}/meetings/{{mid}}/pdf): {pdfs_checked:?}"
        );
        not_read.retain(|path, _| !read.contains(path));
        assert_eq!(not_read.keys().copied().collect::<Vec<_>>(), UNREAD, "{not_read:?}");
        assert_eq!(unanswered, std::collections::BTreeMap::new(), "routes that did not answer, so they show nothing");
        assert!(leaked.is_empty(), "a rate or a cost without finance access: {leaked:?}");
        assert_eq!(given.into_iter().collect::<Vec<_>>(), GIVES_COSTS, "a route that gives out rates or costs is named here");

        // The auditor's trail keeps the rows and says that what they hold is withheld; a feed leaves them out.
        let trail = call(request.get("/api/auditor/trail?action=cost_rate_added"), &writer).await;
        assert_eq!(trail["returned"], 2, "{trail}");
        assert_eq!(trail["rows"][0]["snapshot"], json!({ "withheld": "no_finance_access" }));
        let pack = call(request.get("/api/auditor/evidence-pack?from=2020-01-01"), &writer).await;
        let feed = call(request.get("/api/auditor/feed"), &writer).await;
        let held: Vec<&Value> = trail["rows"].as_array().into_iter().chain(pack["audit_rows"].as_array()).chain(feed["rows"].as_array()).flatten()
            .filter(|row| row["snapshot"]["withheld"].is_string()).collect();
        assert_eq!(held.len(), 2 + 5 + 5, "two rates in the trail; a table, two rates, a cost and the record of labour in the pack, and in the feed");
        for row in held {
            // A digest is made over the amount too, so it would let a guess be checked.
            for digest in ["hash", "hash_sha3", "mac"] {
                assert!(row[digest].is_null(), "{digest} of a withheld row");
            }
        }
        // To finance the same rows have all three, so it is the withholding that the lines above see.
        let whole = call(request.get("/api/auditor/trail?action=cost_rate_added"), &fin).await;
        for digest in ["hash", "hash_sha3", "mac"] {
            assert!(whole["rows"][0][digest].is_string(), "{digest} for finance");
        }
        // Labour cost summed over a programme is a person's cost when one person worked: it is refused, not left out.
        for ac in ["labour", "both"] {
            let url = format!("/api/portfolio-earned-value?ac={ac}");
            assert_eq!(request.get(&url).add_header(writer.0.clone(), writer.1.clone()).await.status_code(), 403);
        }
        // The export of one person's data holds whole rows, rates among them. It is the administrator's alone.
        let export = format!("/api/admin/subjects/{WHO}");
        let admin = bearer(&kid, "ops", &[("access", "admin")]);
        assert!(holds(&call(request.get(&export), &admin).await.to_string(), &amounts));
        for who in [&writer, &fin] {
            assert_eq!(request.get(&export).add_header(who.0.clone(), who.1.clone()).await.status_code(), 403);
        }
        assert_eq!(call(request.get(&format!("/api/plans/{table}/audit")), &writer).await, json!([]));
        // The plan's own feed says nothing of the labour priced, which names the rate table.
        for (who, shown) in [(&fin, true), (&writer, false)] {
            let feed = call(request.get(&format!("{own}/audit")), who).await;
            let rows = feed.as_array().expect("rows");
            assert!(rows.iter().any(|row| row["action"] == "created"), "{feed}");
            assert_eq!(rows.iter().any(|row| row["action"] == "labour_costs_recorded"), shown);
        }
        // The rest of the finance routes do not exist for the writer.
        for (what, rb) in [
            ("a table", request.post("/api/cost-rate-tables").json(&json!({ "name": "x", "person_ref": WHO, "currency": "GBP" }))),
            ("a rate", request.post(&format!("/api/cost-rate-tables/{table}/rates")).json(&json!({ "effective_from": "2026-11-01", "per_hour_minor": 1 }))),
            ("a cost", request.post(&format!("{own}/tasks/{task}/costs")).json(&json!({ "kind": "fixed", "description": "x", "amount_minor": 1, "currency": "GBP", "accrual": "start" }))),
            ("its removal", request.delete(&format!("{own}/tasks/{task}/costs/{table}"))),
            ("the record", request.post(&format!("{own}/labour-costs/record"))),
        ] {
            assert_eq!(rb.add_header(writer.0.clone(), writer.1.clone()).await.status_code(), 404, "{what}");
        }
    })
    .await;
}
