//! Routes inside and outside the plan guard, with real identities. Whoever cannot read a private plan gets nothing
//! from routes that reach it by its own pid, a record's pid, or a field in the body. A person's inbox belongs to them.
//!
//! Its **own process** (`own_process!`) (the verifier is a process-wide `OnceLock`). `#[ignore]`d: needs PostgreSQL.
//! `cargo test --features paseto --test main private_routes:: -- --ignored --test-threads=1`.

#![cfg(feature = "paseto")]

use axa_test::prelude::*;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use ed25519_dalek::SigningKey;
use project_portfolio_management::app::App;
use rusty_paseto::core::{Footer, Key, Paseto, PasetoAsymmetricPrivateKey, Payload, Public, V4};
use serde_json::{Value, json};
use serial_test::serial;
use sha2::{Digest, Sha256};

const SEED: [u8; 32] = [83; 32];
const ISSUER: &str = "authentication-service";
const AUDIENCE: &str = "main-x-service";
const MEMBER: &str = "3f2c6b7e-0000-4000-8000-0000000002a1";
const OUTSIDER: &str = "3f2c6b7e-0000-4000-8000-0000000002a2";
const ADMIN: &str = "3f2c6b7e-0000-4000-8000-0000000002ad";
const EXPERT: &str = "3f2c6b7e-0000-4000-8000-0000000002a3";

type Header = (axum::http::HeaderName, axum::http::HeaderValue);

fn keys_and_kid() -> (Value, String) {
    let public = SigningKey::from_bytes(&SEED).verifying_key().to_bytes();
    let kid = URL_SAFE_NO_PAD.encode(Sha256::digest(public));
    let keys = json!({
        "keys": [{ "kty": "OKP", "crv": "Ed25519", "use": "sig",
                   "kid": kid, "x": URL_SAFE_NO_PAD.encode(public) }]
    });
    (keys, kid)
}

fn bearer(kid: &str, sub: &str, attrs: &[(&str, &str)]) -> Header {
    let iat: i64 = 1_700_000_000;
    let attrs = attrs.iter().fold(serde_json::Map::new(), |mut m, (k, v)| {
        m.insert((*k).to_string(), json!([*v]));
        m
    });
    let payload = json!({
        "sub": sub, "email": format!("{sub}@example.com"), "name": sub,
        "iss": ISSUER, "aud": AUDIENCE, "exp": iat + 10_000_000_000_i64, "iat": iat,
        "sid": "test-sid", "attrs": attrs,
    })
    .to_string();
    let key = Key::<64>::from(SigningKey::from_bytes(&SEED).to_keypair_bytes());
    let private = PasetoAsymmetricPrivateKey::<V4, Public>::from(&key);
    let footer = format!(r#"{{"kid":"{kid}"}}"#);
    let mut builder = Paseto::<V4, Public>::builder();
    builder.set_payload(Payload::from(payload.as_str()));
    builder.set_footer(Footer::from(footer.as_str()));
    let token = builder.try_sign(&private).expect("sign");
    (
        axum::http::header::AUTHORIZATION,
        format!("Bearer {token}").parse().unwrap(),
    )
}

/// Turn on real identities. The tests run serially, so nothing races these settings.
fn set_up(keys: &Value) {
    // SAFETY: the tests here are `#[serial]`, and each writes the same values.
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS", keys.to_string());
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH", "1");
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_ABAC_POLICY",
            json!({ "rules": [{ "effect": "allow", "actions": ["*"],
                                "when": { "access": ["write", "admin"] } }] })
            .to_string(),
        );
    }
}

/// The three callers every test here compares.
struct Callers {
    member: Header,
    outsider: Header,
    admin: Header,
}

fn callers(kid: &str) -> Callers {
    Callers {
        member: bearer(kid, MEMBER, &[("access", "write")]),
        outsider: bearer(kid, OUTSIDER, &[("access", "write")]),
        admin: bearer(kid, ADMIN, &[("access", "admin")]),
    }
}

macro_rules! with {
    ($req:expr, $who:expr) => {
        $req.add_header($who.0.clone(), $who.1.clone())
    };
}

/// A plan of `name` that only `MEMBER` (and an administrator) can read.
async fn private_plan(request: &axum_test::TestServer, who: &Callers, name: &str) -> String {
    let plan: Value = with!(request.post("/api/plans"), who.member)
        .json(&json!({ "kind": "Project", "name": name }))
        .await
        .json();
    let plan = plan["pid"].as_str().expect("plan").to_string();
    with!(
        request.put(&format!("/api/plans/{plan}/access")),
        who.member
    )
    .json(&json!({ "private": true, "members": [MEMBER] }))
    .await
    .assert_status_ok();
    plan
}

/// Security audit: `recipient` was a free query parameter, so anyone signed in read anyone's inbox and marked it read.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main private_routes:: -- --ignored`"]
async fn an_inbox_belongs_to_its_owner() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    set_up(&keys);
    let who = callers(&kid);
    request::<App, _, _>(|request, _ctx| async move {
        let plan: Value = with!(request.post("/api/plans"), who.member)
            .json(&json!({ "kind": "Project", "name": "Inbox" }))
            .await
            .json();
        let plan = plan["pid"].as_str().expect("plan");
        let task: Value = with!(
            request.post(&format!("/api/plans/{plan}/tasks")),
            who.member
        )
        .json(&json!({ "title": "Ask" }))
        .await
        .json();
        let task = task["pid"].as_str().expect("task");
        let mine = format!("person:{MEMBER}");
        with!(
            request.post(&format!("/api/plans/{plan}/tasks/{task}/assign")),
            who.member
        )
        .json(&json!({ "assignee_ref": mine }))
        .await
        .assert_status_ok();

        let url = format!("/api/notifications?recipient={mine}");
        let own = with!(request.get(&url), who.member).await;
        own.assert_status_ok();
        let own = own.json::<Value>();
        let note = own[0]["pid"].as_str().expect("the owner's notification");

        for other in [&who.outsider, &who.admin] {
            assert_eq!(with!(request.get(&url), other).await.status_code(), 403);
            let read = with!(
                request.post(&format!("/api/notifications/{note}/read")),
                other
            )
            .json(&json!({}))
            .await;
            assert_eq!(read.status_code(), 404, "as if it did not exist");
        }
        let still: Value = with!(request.get(&url), who.member).await.json();
        assert!(still[0]["read_at"].is_null(), "nobody else marked it read");

        // Upper case names the same person.
        let shouted = format!("person:{}", MEMBER.to_uppercase());
        with!(
            request.get(&format!("/api/notifications?recipient={shouted}")),
            who.member
        )
        .await
        .assert_status_ok();

        with!(
            request.post(&format!("/api/notifications/{note}/read")),
            who.member
        )
        .json(&json!({}))
        .await
        .assert_status_ok();
    })
    .await;
}

/// Security audit: a proposal's duplicate check named private plans, an objective's alignment listed them, and a proposal
/// that became a private plan was readable by pid and in the promoted list.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main private_routes:: -- --ignored`"]
async fn proposals_and_objectives_keep_a_private_plan_out() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    set_up(&keys);
    let who = callers(&kid);
    request::<App, _, _>(|request, ctx| async move {
        let name = "Quarterly secret replatform of the payments estate";
        let plan = private_plan(&request, &who, name).await;

        // A title is not a way of finding a plan.
        let proposal: Value = with!(request.post("/api/proposals"), who.outsider)
            .json(&json!({ "title": name, "summary": "Same", "kind_target": "projects", "sponsor_ref": format!("organization:{}", uuid::Uuid::new_v4()), "requested_minor": 1000, "currency": "GBP" }))
            .await
            .json();
        let proposal = proposal["pid"].as_str().expect("proposal");
        let url = format!("/api/proposals/{proposal}/duplicates");
        let hits = |v: Value| {
            v.as_array()
                .expect("hits")
                .iter()
                .filter(|h| h["source"] == "plan")
                .count()
        };
        assert_eq!(hits(with!(request.get(&url), who.outsider).await.json()), 0);
        assert_eq!(hits(with!(request.get(&url), who.member).await.json()), 1);
        assert_eq!(hits(with!(request.get(&url), who.admin).await.json()), 1);

        // Alignment: left out of the items and of every total.
        let objective: Value = with!(request.post("/api/objectives"), who.member)
            .json(&json!({ "title": "Aligned", "period": "2026-H2" }))
            .await
            .json();
        let objective = objective["pid"].as_str().expect("objective");
        with!(request.post(&format!("/api/plans/{plan}/objectives")), who.member)
            .json(&json!({ "objective_pid": objective, "weight": 3 }))
            .await
            .assert_status_ok();
        let url = format!("/api/objectives/{objective}/alignment");
        let seen: Value = with!(request.get(&url), who.outsider).await.json();
        assert_eq!(seen["items"], json!([]));
        assert_eq!(seen["total_weight"], 0);
        assert_eq!(seen["weight_by_collection"], json!({}));
        let seen: Value = with!(request.get(&url), who.member).await.json();
        assert_eq!(seen["items"][0]["name"], name);
        assert_eq!(seen["total_weight"], 3);

        // A proposal that became the private plan is the plan's.
        sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
                "UPDATE proposals SET status = 'promoted', promoted_plan_pid = '{plan}'
                 WHERE pid = '{proposal}'"
            ))).execute(project_portfolio_management::db::pool(&ctx))
            .await
            .expect("promote");
        let url = format!("/api/proposals/{proposal}");
        assert_eq!(with!(request.get(&url), who.outsider).await.status_code(), 404);
        with!(request.get(&url), who.member).await.assert_status_ok();
        let url = format!("/api/proposals/{proposal}/duplicates");
        assert_eq!(with!(request.get(&url), who.outsider).await.status_code(), 404);
        let listed = |v: Value| {
            v.as_array()
                .expect("rows")
                .iter()
                .any(|r| r["pid"] == proposal)
        };
        for tail in ["/submit", "/lessons"] {
            let url = format!("/api/proposals/{proposal}{tail}");
            let answer = if tail == "/submit" {
                with!(request.post(&url), who.outsider).json(&json!({})).await
            } else {
                with!(request.get(&url), who.outsider).await
            };
            assert_eq!(answer.status_code(), 404, "{url}");
        }
        let url = "/api/proposals?status=promoted";
        assert!(!listed(with!(request.get(url), who.outsider).await.json()));
        assert!(listed(with!(request.get(url), who.member).await.json()));
    })
    .await;
}

/// Security audit: nothing under `/api/canvases` looked at the plan, and an item's discussion passed as belonging to no plan.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main private_routes:: -- --ignored`"]
async fn a_private_plans_canvas_is_private() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    set_up(&keys);
    let who = callers(&kid);
    request::<App, _, _>(|request, _ctx| async move {
        let plan = private_plan(&request, &who, "Canvassed").await;
        let body = json!({ "template": "swot", "title": "Hidden canvas", "plan_pid": plan });
        assert_eq!(
            with!(request.post("/api/canvases"), who.outsider)
                .json(&body)
                .await
                .status_code(),
            404,
            "a body field is no way onto a hidden plan"
        );
        let canvas: Value = with!(request.post("/api/canvases"), who.member)
            .json(&body)
            .await
            .json();
        let canvas = canvas["pid"].as_str().expect("canvas");
        let item_url = format!("/api/canvases/{canvas}/items");
        let item_body = json!({ "box": "strengths", "body": "A hidden strength" });
        let item: Value = with!(request.post(&item_url), who.member)
            .json(&item_body)
            .await
            .json();
        let item = item["pid"].as_str().expect("item");

        let out = &who.outsider;
        let root = format!("/api/canvases/{canvas}");
        let one = format!("{item_url}/{item}");
        let promote = format!("{one}/promote");
        assert_eq!(with!(request.get(&root), out).await.status_code(), 404);
        assert_eq!(
            with!(request.delete(&root), who.outsider)
                .await
                .status_code(),
            404
        );
        for (req, body) in [
            (request.post(&item_url), item_body.clone()),
            (request.put(&one), json!({ "body": "edited" })),
            (
                request.post(&promote),
                json!({ "target": "risk", "probability": 2, "impact": 2 }),
            ),
        ] {
            assert_eq!(with!(req, out).json(&body).await.status_code(), 404);
        }
        assert_eq!(
            with!(request.delete(&one), who.outsider)
                .await
                .status_code(),
            404
        );

        // Its discussion goes with it.
        let comment = json!({ "subject_kind": "canvas_item", "subject_pid": item, "body": "psst" });
        assert_eq!(
            with!(request.post("/api/comments"), who.outsider)
                .json(&comment)
                .await
                .status_code(),
            404
        );
        with!(request.post("/api/comments"), who.member)
            .json(&comment)
            .await
            .assert_status_ok();
        let thread = format!("/api/comments?subject_kind=canvas_item&subject_pid={item}");
        assert_eq!(
            with!(request.get(&thread), who.outsider)
                .await
                .status_code(),
            404
        );

        let listed = |v: Value| {
            v.as_array()
                .expect("rows")
                .iter()
                .any(|c| c["pid"] == canvas)
        };
        for url in [
            "/api/canvases".to_string(),
            format!("/api/canvases?plan={plan}"),
        ] {
            assert!(!listed(with!(request.get(&url), who.outsider).await.json()));
            assert!(listed(with!(request.get(&url), who.member).await.json()));
            assert!(listed(with!(request.get(&url), who.admin).await.json()));
        }

        // Still whole for a member.
        let whole: Value = with!(request.get(&root), who.member).await.json();
        assert_eq!(whole["items"][0]["body"], "A hidden strength");
        with!(request.post(&promote), who.member)
            .json(&json!({ "target": "risk", "probability": 2, "impact": 2 }))
            .await
            .assert_status_ok();
    })
    .await;
}

/// Security audit: nothing under `/api/reviews` looked at the plan. The invited expert keeps their way in: being asked is the
/// disclosure decision.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main private_routes:: -- --ignored`"]
async fn a_private_plans_reviews_are_private() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    set_up(&keys);
    let who = callers(&kid);
    let expert = bearer(&kid, EXPERT, &[("access", "write")]);
    request::<App, _, _>(|request, _ctx| async move {
        let plan = private_plan(&request, &who, "Reviewed").await;
        let invite = json!({ "subject_kind": "plan", "subject_pid": plan,
                             "reviewer_ref": format!("person:{EXPERT}"), "reviewer_scope": "external" });
        let refused = with!(request.post("/api/reviews"), who.outsider)
            .json(&invite)
            .await;
        assert_eq!(refused.status_code(), 422, "as for a plan that does not exist");
        let review: Value = with!(request.post("/api/reviews"), who.member)
            .json(&invite)
            .await
            .json();
        let review = review["pid"].as_str().expect("review");

        let listed = |v: Value| v.as_array().expect("rows").iter().any(|r| r["pid"] == review);
        let list = format!("/api/reviews?subject_pid={plan}");
        let page = with!(request.get("/api/reviews"), who.outsider).await;
        assert!(
            page.maybe_header("x-total-count").is_none() && page.maybe_header("link").is_none(),
            "no total or next page counts it"
        );
        assert!(!listed(page.json()));
        assert!(!listed(with!(request.get(&list), who.outsider).await.json()));
        assert!(listed(with!(request.get(&list), who.member).await.json()));
        assert!(listed(with!(request.get(&list), expert).await.json()));

        let consensus = format!("/api/reviews/consensus?subject_kind=plan&subject_pid={plan}");
        assert_eq!(with!(request.get(&consensus), who.outsider).await.status_code(), 404);
        with!(request.get(&consensus), who.member).await.assert_status_ok();

        let respond = format!("/api/reviews/{review}/respond");
        let submit = format!("/api/reviews/{review}/submit");
        let verdict = json!({ "recommendation": "advance", "score": 80 });
        let accept = json!({ "response": "accept" });
        let refused = with!(request.post(&respond), who.outsider).json(&accept).await;
        assert_eq!(refused.status_code(), 404);
        let refused = with!(request.post(&submit), who.outsider).json(&verdict).await;
        assert_eq!(refused.status_code(), 404);
        assert_eq!(
            with!(request.delete(&format!("/api/reviews/{review}")), who.outsider)
                .await
                .status_code(),
            404
        );

        // The expert is not on the access list, and answers all the same.
        with!(request.post(&respond), expert).json(&accept).await.assert_status_ok();
        with!(request.post(&submit), expert).json(&verdict).await.assert_status_ok();
    })
    .await;
}

/// Security audit: a body `plan_pid` was only checked for existence, the lists and switches looked at nothing, and a rule
/// with no plan runs on private plans its author cannot see.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main private_routes:: -- --ignored`"]
async fn a_private_plans_automations_are_private() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    set_up(&keys);
    let who = callers(&kid);
    request::<App, _, _>(|request, _ctx| async move {
        let plan = private_plan(&request, &who, "Automated").await;
        let rule = |plan: Option<&str>| {
            json!({ "plan_pid": plan, "name": "Rule", "trigger_kind": "task_moved",
                    "actions": [{ "kind": "add_label", "value": { "label": "seen" } }] })
        };
        let refused = with!(request.post("/api/automations"), who.outsider)
            .json(&rule(Some(&plan)))
            .await;
        assert_eq!(refused.status_code(), 404, "no rule on a hidden plan");
        let everywhere = rule(None);
        let refused = with!(request.post("/api/automations"), who.member)
            .json(&everywhere)
            .await;
        assert_eq!(
            refused.status_code(),
            403,
            "every plan includes private ones"
        );
        let wide: Value = with!(request.post("/api/automations"), who.admin)
            .json(&everywhere)
            .await
            .json();
        let wide = wide["pid"].as_str().expect("rule on every plan");
        let own: Value = with!(request.post("/api/automations"), who.member)
            .json(&rule(Some(&plan)))
            .await
            .json();
        let own = own["pid"].as_str().expect("rule");

        let listed =
            |v: Value, pid: &str| v.as_array().expect("rows").iter().any(|r| r["pid"] == pid);
        let seen: Value = with!(request.get("/api/automations"), who.outsider)
            .await
            .json();
        assert!(!listed(seen.clone(), own));
        assert!(
            listed(seen, wide),
            "a rule on every plan is no plan's secret"
        );
        let seen: Value = with!(request.get("/api/automations"), who.member)
            .await
            .json();
        assert!(listed(seen, own));

        for action in ["enable", "disable"] {
            let url = format!("/api/automations/{own}/{action}");
            let refused = with!(request.post(&url), who.outsider)
                .json(&json!({}))
                .await;
            assert_eq!(refused.status_code(), 404);
            let url = format!("/api/automations/{wide}/{action}");
            let refused = with!(request.post(&url), who.member).json(&json!({})).await;
            assert_eq!(refused.status_code(), 403);
        }
        assert_eq!(
            with!(
                request.delete(&format!("/api/automations/{own}")),
                who.outsider
            )
            .await
            .status_code(),
            404
        );

        // Runs follow the rule, and the subject of a rule on every plan.
        let task: Value = with!(
            request.post(&format!("/api/plans/{plan}/tasks")),
            who.member
        )
        .json(&json!({ "title": "Moved" }))
        .await
        .json();
        let task = task["pid"].as_str().expect("task");
        with!(
            request.patch(&format!("/api/plans/{plan}/tasks/{task}")),
            who.member
        )
        .json(&json!({ "status": "in_progress" }))
        .await
        .assert_status_ok();
        let member: Value = with!(request.get("/api/automations/runs"), who.member)
            .await
            .json();
        assert!(
            member.as_array().is_some_and(|r| !r.is_empty()),
            "the rules ran"
        );
        let seen = with!(request.get("/api/automations/runs"), who.outsider).await;
        assert!(
            seen.maybe_header("x-total-count").is_none() && seen.maybe_header("link").is_none()
        );
        assert_eq!(seen.json::<Value>().as_array().map(Vec::len), Some(0));

        // Scheduled actions.
        let schedule = json!({ "subject_kind": "plan", "subject_pid": plan,
                               "action_kind": "expire_review", "in_days": 5 });
        let refused = with!(request.post("/api/scheduled-actions"), who.outsider)
            .json(&schedule)
            .await;
        assert_eq!(refused.status_code(), 404);
        let action: Value = with!(request.post("/api/scheduled-actions"), who.member)
            .json(&schedule)
            .await
            .json();
        let action = action["pid"].as_str().expect("action");
        let seen: Value = with!(request.get("/api/scheduled-actions"), who.outsider)
            .await
            .json();
        assert!(!listed(seen, action));
        let seen: Value = with!(request.get("/api/scheduled-actions"), who.member)
            .await
            .json();
        assert!(listed(seen, action));
        assert_eq!(
            with!(
                request.delete(&format!("/api/scheduled-actions/{action}")),
                who.outsider
            )
            .await
            .status_code(),
            404
        );
    })
    .await;
}

/// Security audit: a field of the body naming a plan was checked for existence at most, so it reached a plan the guard on
/// `/api/plans/{pid}` would have refused.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main private_routes:: -- --ignored`"]
async fn a_field_of_the_body_is_no_way_into_a_private_plan() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    set_up(&keys);
    let who = callers(&kid);
    request::<App, _, _>(|request, _ctx| async move {
        let plan = private_plan(&request, &who, "Fenced").await;
        let kpi = json!({ "name": "Uptime", "unit": "percent", "direction": "higher_better",
                          "target_value": 99, "amber_value": 95, "red_value": 90, "plan_pid": plan });
        let framework = json!({ "name": "Scrum", "methodology": "scrum", "cadence_days": 14,
                                "wip_limit": 5, "definition_of_done": "Done", "ceremonies": [],
                                "plan_pid": plan });
        let deploy = json!({ "plan_pid": plan, "kind": "deploy", "environment": "production" });
        let child = json!({ "kind": "Project", "name": "Child", "parent_ref": plan });
        let day = json!({ "minutes_per_day": 450, "working_days_per_week": 5,
                          "scope_ref": format!("plan:{plan}") });
        for (url, body) in [
            ("/api/working-time", &day),
            ("/api/kpis", &kpi),
            ("/api/ways-of-working", &framework),
            ("/api/devops/events", &deploy),
            ("/api/plans", &child),
        ] {
            let refused = with!(request.post(url), who.outsider).json(body).await;
            assert_eq!(refused.status_code(), 404, "{url}");
        }
        // A parent that does not exist gets the same answer, so a pid cannot be tried.
        let refused = with!(request.post("/api/plans"), who.outsider)
            .json(&json!({ "kind": "Project", "name": "Child", "parent_ref": uuid::Uuid::new_v4() }))
            .await;
        assert_eq!(refused.status_code(), 404);
        for (url, body) in [("/api/devops/events", &deploy), ("/api/plans", &child)] {
            with!(request.post(url), who.member).json(body).await.assert_status_ok();
        }

        // A parent on an existing plan, by update.
        let mine: Value = with!(request.post("/api/plans"), who.outsider)
            .json(&json!({ "kind": "Project", "name": "Mine" }))
            .await
            .json();
        let mine = mine["pid"].as_str().expect("plan");
        let moved = with!(request.put(&format!("/api/plans/{mine}")), who.outsider)
            .json(&child)
            .await;
        assert_eq!(moved.status_code(), 404);

        // A batch import names the plan per project: refused as if it did not exist, and nothing written.
        let xml = "<Project xmlns=\"http://schemas.microsoft.com/project\"><Name>X</Name><Tasks>\
                   <Task><UID>1</UID><Name>Planted</Name><OutlineLevel>1</OutlineLevel></Task></Tasks></Project>";
        let batch = |pid: &str| json!({ "projects": [{ "xml": xml, "plan_pid": pid }] });
        let url = "/api/import/mspdi-batch?dry_run=false";
        let hidden: Value = with!(request.post(url), who.outsider).json(&batch(&plan)).await.json();
        let absent = uuid::Uuid::new_v4().to_string();
        let missing: Value = with!(request.post(url), who.outsider).json(&batch(&absent)).await.json();
        assert_eq!(hidden.to_string().replace(&plan, ""), missing.to_string().replace(&absent, ""));

        // A plan import: a row keyed to a hidden plan gets the error of a pid that names nothing.
        let row = json!({ "pid": plan, "kind": "Project", "name": "Overwritten" }).to_string();
        let job = with!(request.post("/api/plans/import?format=jsonl&on_keyless=create"), who.outsider)
            .content_type("text/plain")
            .bytes(row.into_bytes().into())
            .await;
        let job: Value = job.json();
        let job: Value = with!(
            request.get(&format!("/api/plans/import/{}", job["job_id"].as_str().expect("job"))),
            who.outsider
        )
        .await
        .json();
        assert_eq!(job["counts"]["failed"], 1, "{job}");
        let errors = with!(request.get(job["errors_url"].as_str().expect("errors")), who.outsider).await;
        assert!(errors.text().contains("unknown_pid"), "{}", errors.text());

        // Merging into or out of one.
        let merge = json!({ "main_pid": mine, "duplicate_pid": plan });
        let refused = with!(request.post("/api/plans/merge"), who.outsider).json(&merge).await;
        assert_eq!(refused.status_code(), 404);

        let seen: Value = with!(request.get(&format!("/api/plans/{plan}")), who.member).await.json();
        assert_eq!(seen["name"], "Fenced", "still whole");
        let tasks: Value = with!(request.get(&format!("/api/plans/{plan}/tasks")), who.member).await.json();
        assert_eq!(tasks["tasks"], json!([]), "nothing planted");
    })
    .await;
}

/// Security audit: sprint ceremonies and commitments sit outside the guard and looked at nothing, and a calendar feed kept
/// listing a private plan after its owner lost access to it.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main private_routes:: -- --ignored`"]
async fn sprints_and_calendars_keep_a_private_plan_out() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    set_up(&keys);
    let who = callers(&kid);
    request::<App, _, _>(|request, _ctx| async move {
        let plan = private_plan(&request, &who, "Sprinted").await;
        let sprint: Value = with!(
            request.post(&format!("/api/plans/{plan}/sprints")),
            who.member
        )
        .json(&json!({ "name": "One", "starts_on": "2026-11-02", "ends_on": "2026-11-13" }))
        .await
        .json();
        let sprint = sprint["pid"].as_str().expect("sprint");
        let ceremony = json!({ "kind": "planning" });
        let ceremonies = format!("/api/sprints/{sprint}/ceremonies");
        let commitment = format!("/api/sprints/{sprint}/commitment");
        let commit = format!("/api/sprints/{sprint}/commit");
        for url in [&ceremonies, &commitment] {
            assert_eq!(
                with!(request.get(url), who.outsider).await.status_code(),
                404
            );
        }
        for (url, body) in [(&ceremonies, &ceremony), (&commit, &json!({}))] {
            let refused = with!(request.post(url), who.outsider).json(body).await;
            assert_eq!(refused.status_code(), 404);
        }
        with!(request.post(&ceremonies), who.member)
            .json(&ceremony)
            .await
            .assert_status_ok();
        // A sprint with no tasks has nothing to commit (AU-178).
        let planned: Value = with!(
            request.post(&format!("/api/plans/{plan}/tasks")),
            who.member
        )
        .json(&json!({ "title": "Planned", "sprint_pid": sprint }))
        .await
        .json();
        assert_eq!(planned["sprint_pid"], json!(sprint), "{planned}");
        with!(request.post(&commit), who.member)
            .json(&json!({}))
            .await
            .assert_status_ok();
        with!(request.get(&ceremonies), who.member)
            .await
            .assert_status_ok();

        // The outsider was assigned a task, was taken off the list, and still holds a feed URL.
        let task = json!({ "title": "Due soon", "due_date": "2026-12-01",
                           "assignee_ref": format!("person:{OUTSIDER}") });
        with!(
            request.post(&format!("/api/plans/{plan}/tasks")),
            who.member
        )
        .json(&task)
        .await
        .assert_status_ok();
        let feed: Value = with!(request.post("/api/me/feed-token"), who.outsider)
            .json(&json!({}))
            .await
            .json();
        let url = feed["calendar_url"].as_str().expect("feed url");
        let text = request.get(url).await.text();
        assert!(
            !text.contains("Sprinted") && !text.contains("Due soon"),
            "{text}"
        );

        // A member's own feed still has it.
        let feed: Value = with!(request.post("/api/me/feed-token"), who.member)
            .json(&json!({}))
            .await
            .json();
        let task = json!({ "title": "Mine too", "due_date": "2026-12-02",
                           "assignee_ref": format!("person:{MEMBER}") });
        with!(
            request.post(&format!("/api/plans/{plan}/tasks")),
            who.member
        )
        .json(&task)
        .await
        .assert_status_ok();
        let text = request
            .get(feed["calendar_url"].as_str().expect("feed url"))
            .await
            .text();
        assert!(text.contains("Mine too"), "{text}");
    })
    .await;
}

/// Security audit: a snapshot of a private plan, tasks and all, was readable and copyable by everyone.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main private_routes:: -- --ignored`"]
async fn a_template_is_hidden_with_its_plan() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    set_up(&keys);
    let who = callers(&kid);
    request::<App, _, _>(|request, _ctx| async move {
        let plan = private_plan(&request, &who, "Templated").await;
        with!(
            request.post(&format!("/api/plans/{plan}/tasks")),
            who.member
        )
        .json(&json!({ "title": "A hidden step" }))
        .await
        .assert_status_ok();
        let saved: Value = with!(
            request.post(&format!("/api/plans/{plan}/save-as-template")),
            who.member
        )
        .json(&json!({ "name": "Hidden template" }))
        .await
        .json();
        let template = saved["pid"].as_str().expect("template");

        let listed = |v: Value| {
            v.as_array()
                .expect("rows")
                .iter()
                .any(|t| t["pid"] == template)
        };
        let list = "/api/plan-templates";
        assert!(!listed(with!(request.get(list), who.outsider).await.json()));
        assert!(listed(with!(request.get(list), who.member).await.json()));

        let one = format!("/api/plan-templates/{template}");
        assert_eq!(
            with!(request.get(&one), who.outsider).await.status_code(),
            404
        );
        with!(request.get(&one), who.member)
            .await
            .assert_status_ok();
        let copy = with!(
            request.post(&format!("/api/plans/from-template/{template}")),
            who.outsider
        )
        .json(&json!({ "name": "Copy" }))
        .await;
        assert_eq!(copy.status_code(), 404);
        let delete = with!(
            request.post(&format!("/api/plan-templates/{template}/delete")),
            who.outsider
        )
        .json(&json!({}))
        .await;
        assert_eq!(delete.status_code(), 404);
        let own: Value = with!(request.post("/api/plans"), who.outsider)
            .json(&json!({ "kind": "Project", "name": "Own" }))
            .await
            .json();
        let own = own["pid"].as_str().expect("plan");
        for url in [format!("{one}/revise"), format!("{one}/plans")] {
            let response = if url.ends_with("plans") {
                with!(request.get(&url), who.outsider).await
            } else {
                with!(request.post(&url), who.outsider)
                    .json(&json!({ "from_plan": own }))
                    .await
            };
            assert_eq!(response.status_code(), 404, "{url}");
        }
    })
    .await;
}

/// Security audit: a reference to a record in another plan was checked for existence only, so a public plan could reach into
/// a private one: block its task, add to its effort, quote its KPI, or learn that a pid exists.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main private_routes:: -- --ignored`"]
async fn a_reference_is_no_way_into_a_private_plan() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    set_up(&keys);
    let who = callers(&kid);
    request::<App, _, _>(|request, _ctx| async move {
        let hidden = private_plan(&request, &who, "Hidden").await;
        let open: Value = with!(request.post("/api/plans"), who.outsider)
            .json(&json!({ "kind": "Project", "name": "Open" }))
            .await
            .json();
        let open = open["pid"].as_str().expect("plan");
        let task = |plan: String, by: Header, title: &'static str| {
            let request = &request;
            async move {
                let t: Value = with!(request.post(&format!("/api/plans/{plan}/tasks")), by)
                    .json(&json!({ "title": title }))
                    .await
                    .json();
                t["pid"].as_str().expect("task").to_string()
            }
        };
        let secret = task(hidden.clone(), who.member.clone(), "Secret task").await;
        let mine = task(open.to_string(), who.outsider.clone(), "My task").await;
        let absent = uuid::Uuid::new_v4().to_string();

        // A relation onto a hidden task is refused as one onto no task at all.
        let relations = format!("/api/plans/{open}/tasks/{mine}/relations");
        let onto = |pid: &str| json!({ "kind": "blocks", "to_task_pid": pid });
        let refused = with!(request.post(&relations), who.outsider)
            .json(&onto(&secret))
            .await;
        assert_eq!(refused.status_code(), 422);
        let unknown = with!(request.post(&relations), who.outsider)
            .json(&onto(&absent))
            .await;
        assert_eq!(refused.text(), unknown.text());

        // A blocker in a plan the caller cannot see still blocks, without being named.
        with!(
            request.post(&format!("/api/plans/{hidden}/tasks/{secret}/relations")),
            who.member
        )
        .json(&onto(&mine))
        .await
        .assert_status_ok();
        let stuck = with!(
            request.patch(&format!("/api/plans/{open}/tasks/{mine}")),
            who.outsider
        )
        .json(&json!({ "status": "done" }))
        .await;
        assert_eq!(stuck.status_code(), 422);
        assert!(
            stuck.text().contains("a task you cannot see"),
            "{}",
            stuck.text()
        );
        assert!(!stuck.text().contains("Secret task"), "{}", stuck.text());
        assert!(!stuck.text().contains(&secret), "{}", stuck.text());
        // It is listed without that task, and whoever may edit this one can remove it.
        // Another kind holds nothing here, so only its number is told.
        with!(
            request.post(&format!("/api/plans/{hidden}/tasks/{secret}/relations")),
            who.member
        )
        .json(&json!({ "kind": "related", "to_task_pid": mine }))
        .await
        .assert_status_ok();
        let listed: Value = with!(request.get(&relations), who.outsider).await.json();
        assert_eq!(
            listed["hidden_relations"].as_array().map(Vec::len),
            Some(1),
            "{listed}"
        );
        let held = &listed["hidden_relations"][0];
        assert_eq!(
            (&listed["hidden"], &held["kind"], &held["direction"]),
            (&json!(2), &json!("blocks"), &json!("incoming"))
        );
        assert!(!listed.to_string().contains(&secret), "{listed}");
        let link = held["pid"].as_str().expect("pid");
        with!(request.delete(&format!("{relations}/{link}")), who.outsider)
            .await
            .assert_status_ok();
        let listed: Value = with!(request.get(&relations), who.outsider).await.json();
        assert_eq!(
            (&listed["hidden"], &listed["hidden_relations"]),
            (&json!(1), &json!([]))
        );
        // The audit row names both tasks, so only a reader of both plans sees it.
        for (reader, seen) in [(&who.member, true), (&who.outsider, false)] {
            for url in [
                "/api/plans/audit/recent?limit=200".to_string(),
                format!("/api/plans/{link}/audit"),
            ] {
                let rows = with!(request.get(&url), reader).await.text();
                assert_eq!(rows.contains(&secret), seen, "{url}: {rows}");
            }
        }
        // A risk raised in a hidden plan is not in the number either.
        with!(
            request.post(&format!("/api/plans/{hidden}/risks")),
            who.member
        )
        .json(&json!({ "title": "Quiet", "probability": 3, "impact": 3 }))
        .await
        .assert_status_ok();
        for (reader, raised) in [(&who.member, 1), (&who.outsider, 0)] {
            let url = format!("/api/plans/{open}/standup");
            let digest: Value = with!(request.get(&url), reader).await.json();
            assert_eq!(digest["risks_raised_estate_wide"], raised, "{digest}");
        }

        // Time on a public plan cannot land on a private task.
        let entry = with!(
            request.post(&format!("/api/plans/{open}/time-entries")),
            who.outsider
        )
        .json(
            &json!({ "task_pid": secret, "actor_ref": format!("person:{OUTSIDER}"),
                       "spent_on": "2026-10-06", "minutes": 60, "category": "work" }),
        )
        .await;
        assert_eq!(entry.status_code(), 422);

        // A KPI of a hidden plan is no KPI to a scorecard.
        let kpi: Value = with!(request.post("/api/kpis"), who.member)
            .json(&json!({ "name": "Hidden KPI", "direction": "higher_better",
                           "target_value": 90, "red_value": 50, "plan_pid": hidden }))
            .await
            .json();
        let kpi = kpi["pid"].as_str().expect("kpi");
        let card: Value = with!(request.post("/api/scorecards"), who.outsider)
            .json(&json!({ "name": "Card" }))
            .await
            .json();
        let card = card["pid"].as_str().expect("scorecard");
        let set = |pids: Vec<&str>| json!({ "kpi_pids": pids });
        let url = format!("/api/scorecards/{card}/kpis");
        let refused = with!(request.put(&url), who.outsider)
            .json(&set(vec![kpi]))
            .await;
        let unknown = with!(request.put(&url), who.outsider)
            .json(&set(vec![&absent]))
            .await;
        assert_eq!(refused.status_code(), 422);
        assert_eq!(refused.text(), unknown.text());

        // Nor to a benefit, whose reading would then show on the portfolio's page.
        let benefit: Value = with!(
            request.post(&format!("/api/plans/{open}/benefits")),
            who.outsider
        )
        .json(&json!({ "title": "Softer", "category": "cost_saving", "target_note": "calmer" }))
        .await
        .json();
        let benefit = benefit["pid"].as_str().expect("benefit");
        let url = format!("/api/plans/{open}/benefits/{benefit}/classification");
        let refused = with!(request.put(&url), who.outsider)
            .json(&json!({ "kpi_pid": kpi, "classification": "societal" }))
            .await;
        assert_eq!(refused.status_code(), 422);
        assert!(refused.text().contains("kpi_pid is not a KPI"));

        // A recovery cannot resolve a hidden incident, or show that it exists.
        let incident: Value = with!(request.post("/api/devops/events"), who.member)
            .json(&json!({ "plan_pid": hidden, "kind": "incident" }))
            .await
            .json();
        let incident = incident["pid"].as_str().expect("incident");
        let recovery =
            |pid: &str| json!({ "plan_pid": open, "kind": "recovery", "incident_pid": pid });
        let refused = with!(request.post("/api/devops/events"), who.outsider)
            .json(&recovery(incident))
            .await;
        let unknown = with!(request.post("/api/devops/events"), who.outsider)
            .json(&recovery(&absent))
            .await;
        assert_eq!(refused.status_code(), unknown.status_code());
        assert_eq!(refused.text(), unknown.text());
    })
    .await;
}

/// Security audit: three actions that span every plan answered any writer with what they found on private plans.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main private_routes:: -- --ignored`"]
async fn a_sweep_a_writer_runs_stays_on_their_side() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    set_up(&keys);
    let who = callers(&kid);
    request::<App, _, _>(|request, _ctx| async move {
        let plan: Value = with!(request.post("/api/plans"), who.member)
            .json(&json!({ "kind": "Program", "name": "Swept secretly" }))
            .await
            .json();
        let plan = plan["pid"].as_str().expect("plan");
        with!(
            request.put(&format!("/api/plans/{plan}/access")),
            who.member
        )
        .json(&json!({ "private": true, "members": [MEMBER] }))
        .await
        .assert_status_ok();
        with!(
            request.put(&format!("/api/plans/{plan}/thresholds")),
            who.member
        )
        .json(&json!({ "kind": "forecast_past", "date": "2020-01-01" }))
        .await
        .assert_status_ok();
        let swept = with!(request.post("/api/threshold-sweep"), who.outsider)
            .json(&json!({}))
            .await;
        swept.assert_status_ok();
        assert!(!swept.text().contains(plan), "{}", swept.text());
        assert!(!swept.text().contains("Swept secretly"));
        let member = with!(request.post("/api/threshold-sweep"), who.member)
            .json(&json!({}))
            .await;
        assert!(
            member.text().contains(plan),
            "the member's sweep covers it: {}",
            member.text()
        );
        with!(request.post("/api/status-updates/remind"), who.outsider)
            .json(&json!({}))
            .await
            .assert_status_ok();

        // The figures of a snapshot cover private plans, so the answer holds none.
        let taken: Value = with!(request.post("/api/board/snapshots"), who.outsider)
            .json(&json!({}))
            .await
            .json();
        assert!(taken["id"].is_number(), "{taken}");
        assert!(taken.get("body").is_none(), "{taken}");
    })
    .await;
}

/// Security audit: what someone was told about a plan stays in their inbox after they lose access to it, in the plan's own
/// words. The reviewer's invitation stays, because it is what lets them in.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main private_routes:: -- --ignored`"]
async fn what_you_were_told_goes_when_your_access_does() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    set_up(&keys);
    let who = callers(&kid);
    request::<App, _, _>(|request, _ctx| async move {
        let plan: Value = with!(request.post("/api/plans"), who.member)
            .json(&json!({ "kind": "Project", "name": "Soon private" }))
            .await
            .json();
        let plan = plan["pid"].as_str().expect("plan");
        let task: Value = with!(
            request.post(&format!("/api/plans/{plan}/tasks")),
            who.member
        )
        .json(&json!({ "title": "Quoted title" }))
        .await
        .json();
        let task = task["pid"].as_str().expect("task");
        let outsider = format!("person:{OUTSIDER}");
        with!(
            request.post(&format!("/api/plans/{plan}/tasks/{task}/assign")),
            who.member
        )
        .json(&json!({ "assignee_ref": outsider }))
        .await
        .assert_status_ok();
        let watch = json!({ "subject_kind": "task", "subject_pid": task });
        with!(request.post("/api/watchers"), who.outsider)
            .json(&watch)
            .await
            .assert_status_ok();
        let inbox = format!("/api/notifications?recipient={outsider}");
        let feed: Value = with!(request.post("/api/me/feed-token"), who.outsider)
            .json(&json!({}))
            .await
            .json();
        let atom = feed["atom_url"].as_str().expect("feed");
        let before = with!(request.get("/api/me/inbox?tz=UTC"), who.outsider)
            .await
            .text();
        assert!(before.contains("Quoted title"), "{before}");
        assert!(
            with!(request.get(&inbox), who.outsider)
                .await
                .text()
                .contains("Quoted title")
        );
        assert!(request.get(atom).await.text().contains("Quoted title"));
        let watching: Value = with!(request.get("/api/me/watching"), who.outsider)
            .await
            .json();
        assert_eq!(watching["count"], 1);

        with!(
            request.put(&format!("/api/plans/{plan}/access")),
            who.member
        )
        .json(&json!({ "private": true, "members": [MEMBER] }))
        .await
        .assert_status_ok();

        let after: Value = with!(request.get("/api/me/inbox?tz=UTC"), who.outsider)
            .await
            .json();
        assert_eq!(after["unread_count"], 0, "{after}");
        assert_eq!(after["items"], json!([]));
        assert!(
            !with!(request.get(&inbox), who.outsider)
                .await
                .text()
                .contains("Quoted title")
        );
        assert!(!request.get(atom).await.text().contains("Quoted title"));
        let watching: Value = with!(request.get("/api/me/watching"), who.outsider)
            .await
            .json();
        assert_eq!(watching["count"], 0);

        // An invitation to review survives, or the expert would never know.
        with!(request.post("/api/reviews"), who.member)
            .json(&json!({ "subject_kind": "plan", "subject_pid": plan,
                           "reviewer_ref": outsider, "reviewer_scope": "external" }))
            .await
            .assert_status_ok();
        let invited: Value = with!(request.get("/api/me/inbox?tz=UTC"), who.outsider)
            .await
            .json();
        assert_eq!(
            invited["items"].as_array().expect("items").len(),
            1,
            "{invited}"
        );

        // So does a request to approve, which they still have to act on.
        with!(request.post("/api/approvals"), who.member)
            .json(&json!({ "subject_kind": "plan", "subject_pid": plan, "approver_ref": outsider }))
            .await
            .assert_status_ok();
        let asked: Value = with!(request.get("/api/me/inbox?tz=UTC"), who.outsider)
            .await
            .json();
        assert_eq!(
            asked["items"].as_array().expect("items").len(),
            2,
            "{asked}"
        );
    })
    .await;
}

/// CF-8: the plan guard covers the OKR and skill-gap reads. A private alignment leaves the organisation's key-result
/// and check-in lists unchanged.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main private_routes:: -- --ignored`"]
async fn the_okr_and_skill_gap_reads_keep_a_private_plan_out() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    set_up(&keys);
    let who = callers(&kid);
    request::<App, _, _>(|request, _ctx| async move {
        let name = "Confidential estate consolidation";
        let plan = private_plan(&request, &who, name).await;

        let objective: Value = with!(request.post("/api/objectives"), who.member)
            .json(&json!({ "title": "Fewer data centres", "period": "2026-H2" }))
            .await
            .json();
        let objective = objective["pid"].as_str().expect("objective").to_string();
        let key_results_url = format!("/api/objectives/{objective}/key-results");
        let key_result: Value = with!(request.post(&key_results_url), who.member)
            .json(
                &json!({ "title": "Sites closed", "metric": "number", "direction": "increase",
                       "start_value": 0, "target_value": 4 }),
            )
            .await
            .json();
        let key_result = key_result["pid"].as_str().expect("key result").to_string();
        let check_ins_url = format!("/api/key-results/{key_result}/check-ins");
        let check_in: Value = with!(request.post(&check_ins_url), who.member)
            .json(&json!({ "value": 1, "note": "first closed" }))
            .await
            .json();
        let key_results_before = with!(request.get(&key_results_url), who.outsider).await;
        key_results_before.assert_status_ok();
        assert_eq!(
            key_results_before.json::<Value>()[0]["key_result"]["pid"],
            key_result
        );
        let check_ins_before = with!(request.get(&check_ins_url), who.outsider).await;
        check_ins_before.assert_status_ok();
        assert_eq!(check_ins_before.json::<Value>()[0]["pid"], check_in["pid"]);
        assert_eq!(check_ins_before.json::<Value>()[0]["value"], 1);

        with!(
            request.post(&format!("/api/plans/{plan}/objectives")),
            who.member
        )
        .json(&json!({ "objective_pid": objective, "weight": 2 }))
        .await
        .assert_status_ok();

        // Under the plan guard: as if the plan did not exist, and the member's own reads still work.
        for tail in ["okr", "skill-gap"] {
            let url = format!("/api/plans/{plan}/{tail}");
            assert_eq!(
                with!(request.get(&url), who.outsider).await.status_code(),
                404,
                "{url}"
            );
            with!(request.get(&url), who.member)
                .await
                .assert_status_ok();
            with!(request.get(&url), who.admin).await.assert_status_ok();
        }
        let okr: Value = with!(request.get(&format!("/api/plans/{plan}/okr")), who.member)
            .await
            .json();
        assert_eq!(okr["objectives"][0]["objective_pid"], objective.as_str());
        let gaps: Value = with!(
            request.get(&format!("/api/plans/{plan}/skill-gap")),
            who.member
        )
        .await
        .json();
        assert_eq!(gaps["plan_pid"], plan);

        for (url, before) in [
            (key_results_url, key_results_before),
            (check_ins_url, check_ins_before),
        ] {
            let seen = with!(request.get(&url), who.outsider).await;
            seen.assert_status_ok();
            let text = seen.text();
            assert!(!text.contains(&plan), "{url} names the private plan's pid");
            assert!(!text.contains(name), "{url} names the private plan");
            assert_eq!(
                text,
                before.text(),
                "{url} changes after the private alignment"
            );
            let member = with!(request.get(&url), who.member).await;
            member.assert_status_ok();
            assert_eq!(
                member.text(),
                text,
                "{url} answers a member and a non-member alike"
            );
        }

        // OF-9: a private paused programme stays out of /api/programmes/long-pauses for a non-member,
        // and a private child plan stays out of a public stopped programme's stop checklist for a non-member.
        let secret_prog: Value = with!(request.post("/api/plans"), who.admin)
            .json(&json!({ "kind": "Program", "name": "Secret paused programme" }))
            .await
            .json();
        let secret_prog = secret_prog["pid"].as_str().expect("secret prog");
        with!(
            request.put(&format!("/api/plans/{secret_prog}/access")),
            who.admin
        )
        .json(&json!({ "private": true, "members": [] }))
        .await
        .assert_status_ok();
        with!(
            request.post(&format!("/api/plans/{secret_prog}/programme-status")),
            who.admin
        )
        .json(&json!({ "status": "paused", "reason": "Confidential funding review" }))
        .await
        .assert_status_ok();
        let later = project_portfolio_management::tz::deployment_today()
            .checked_add_days(project_portfolio_management::datetime::Days::new(120))
            .unwrap();
        let outsider_pauses = with!(
            request.get(&format!("/api/programmes/long-pauses?as_of={later}")),
            who.outsider
        )
        .await
        .text();
        assert!(!outsider_pauses.contains(secret_prog), "{outsider_pauses}");
        let admin_pauses = with!(
            request.get(&format!("/api/programmes/long-pauses?as_of={later}")),
            who.admin
        )
        .await
        .text();
        assert!(admin_pauses.contains(secret_prog), "{admin_pauses}");

        let pub_prog: Value = with!(request.post("/api/plans"), who.admin)
            .json(&json!({ "kind": "Program", "name": "Public stopped programme" }))
            .await
            .json();
        let pub_prog = pub_prog["pid"].as_str().expect("pub prog");
        let priv_child: Value = with!(request.post("/api/plans"), who.admin)
            .json(&json!({
                "kind": "Project",
                "name": "Classified child workstream",
                "parent_ref": pub_prog
            }))
            .await
            .json();
        let priv_child = priv_child["pid"].as_str().expect("priv child");
        with!(
            request.put(&format!("/api/plans/{priv_child}/access")),
            who.admin
        )
        .json(&json!({ "private": true, "members": [] }))
        .await
        .assert_status_ok();
        with!(
            request.post(&format!("/api/plans/{pub_prog}/programme-status")),
            who.admin
        )
        .json(&json!({ "status": "stopped", "reason": "Public programme wound down" }))
        .await
        .assert_status_ok();
        with!(
            request.post(&format!("/api/plans/{pub_prog}/stop-checklist")),
            who.admin
        )
        .json(&json!({}))
        .await
        .assert_status_ok();
        let outsider_cl = with!(
            request.get(&format!("/api/plans/{pub_prog}/stop-checklist")),
            who.outsider
        )
        .await
        .text();
        assert!(!outsider_cl.contains(priv_child), "{outsider_cl}");
        assert!(
            !outsider_cl.contains("Classified child workstream"),
            "{outsider_cl}"
        );
        let admin_cl: Value = with!(
            request.get(&format!("/api/plans/{pub_prog}/stop-checklist")),
            who.admin
        )
        .await
        .json();
        let priv_dep_pid = admin_cl["dependants"][0]["pid"].as_str().expect("dep pid");
        assert_eq!(admin_cl["dependants"][0]["dependant_pid"], priv_child);
        assert_eq!(
            with!(
                request.put(&format!(
                    "/api/plans/{pub_prog}/stop-checklist/dependants/{priv_dep_pid}"
                )),
                who.outsider
            )
            .json(&json!({ "answer": "released" }))
            .await
            .status_code(),
            404
        );
    })
    .await;
}
