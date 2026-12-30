//! RM-8b: a private plan stays out of **every aggregate view**, end to end with real
//! PASETO identities. The method is differential: capture every aggregate route as a
//! non-member with only the public plan in the world; add a private plan carrying
//! data of every kind; capture again. For a non-member the two must be identical —
//! as if the private plan did not exist. A member, and an admin, must see the full
//! totals (and the same ones as each other).
//!
//! A test also enumerates the mounted GET routes, so a new aggregate cannot be added
//! without someone deciding whether it filters.
//!
//! Its **own process** (`own_process!`) (the verifier is a process-wide `OnceLock`).
//! `#[ignore]`d — needs PostgreSQL. `cargo test --test main private_aggregates:: -- --ignored`.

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
use serial_test::serial;
use sha2::{Digest, Sha256};

const SEED: [u8; 32] = [61; 32];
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
fn mint(kid: &str, sub: &str, access: &[&str], roles: &[&str]) -> String {
    let iat: i64 = 1_700_000_000;
    let payload = json!({
        "sub": sub,
        "email": format!("{sub}@example.com"), "name": sub,
        "iss": ISSUER, "aud": AUDIENCE,
        "exp": iat + 10_000_000_000_i64, "iat": iat,
        "sid": "test-sid", "attrs": { "access": access, "role": roles },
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

type Who = (axum::http::HeaderName, axum::http::HeaderValue);

fn hdr(kid: &str, sub: &str, access: &[&str]) -> Who {
    auth_header(&mint(kid, sub, access, &[]))
}

const ALICE: &str = "3f2c6b7e-0000-4000-8000-00000000000a";
const BOB: &str = "3f2c6b7e-0000-4000-8000-00000000000b";
const ADMIN: &str = "3f2c6b7e-0000-4000-8000-0000000000ad";
const PERSON: &str = "person:00000000-0000-4000-8000-0000000000c1";

/// Aggregate routes: a GET that counts, lists, totals or ranks across plans. Each is
/// captured as a non-member before and after a private plan appears, and must not change.
/// `{pub}` / `{secret}` are filled with the plans' pids.
const AGGREGATES: &[&str] = &[
    "/api/at-a-glance",
    "/api/public-roadmaps",
    "/api/roadmap-families",
    "/api/public-roadmaps/stale",
    "/api/capacity",
    "/api/capacity/utilization?by=plan",
    "/api/capacity/utilization?by=person",
    "/api/cost-risk",
    "/api/exceptions/digest",
    "/api/status-updates/due",
    "/api/executive/alignment",
    "/api/executive/benefits",
    "/api/executive/decisions",
    "/api/executive/health",
    "/api/executive/unserved-objectives",
    "/api/financials/exposure",
    "/api/financials/variance",
    "/api/issues",
    "/api/change-requests",
    "/api/director-pack/issues-and-changes",
    "/api/exceptions",
    "/api/portfolio-map",
    "/api/portfolio-money",
    "/api/buffer-fever",
    "/api/portfolio-earned-value",
    "/api/portfolio-benefits",
    "/api/capacity-heatmap",
    "/api/portfolio-drum",
    "/api/portfolio-pipeline",
    "/api/milestone-signoffs",
    "/api/milestone-slips",
    "/api/start-queue",
    "/api/deescalation",
    "/api/funding-allocations",
    "/api/cost-codes",
    "/api/register-completeness",
    "/api/capacity-commitments",
    "/api/financials/forecast?plan={pub}",
    "/api/financials/forecast?plan={hub}",
    "/api/plans/{hub}/flow-distribution?rollup=true",
    "/api/plans/{hub}/schedule",
    "/api/plans?parent={hub}",
    "/api/kpis",
    "/api/lifecycle",
    "/api/milestones",
    "/api/okrs",
    "/api/objectives",
    "/api/prioritization",
    "/api/prioritization?model=wsjf",
    "/api/scenarios/frontier?currency=GBP&steps=4",
    "/api/prioritization?model=rice",
    "/api/proposals",
    "/api/proposals/forecast",
    "/api/reports",
    "/api/resource-plan",
    "/api/resource-plan/hours",
    "/api/risk/heatmap",
    "/api/security/register",
    "/api/compliance/register",
    "/api/technology/debt",
    "/api/technology/flow",
    "/api/technology/radar",
    "/api/technology/dependency-risk",
    "/api/time-reports?group_by=plan",
    "/api/time-reports?group_by=person",
    "/api/time-reports?group_by=month",
    "/api/tpc?currency=EUR",
    "/api/work-profile",
    "/api/compliance/findings",
    "/api/controls/coverage",
    "/api/auditor/findings",
    "/api/regulator/extract",
    "/api/engineering/blocked",
    "/api/engineering/delivery-links",
    "/api/engineering/milestone-calendar",
    "/api/engineering/moscow",
    "/api/devops/metrics",
    "/api/devops/releases",
    "/api/assignees/workload",
    "/api/plans",
    "/api/ways-of-working",
    "/api/governance-frameworks",
    "/api/tolerances",
    "/api/escalations",
    "/api/plans/search?q=Secret",
    "/api/plans/search?q=Public",
    "/api/plans/audit/recent",
    "/api/plans/events/recent",
    "/api/plans/merges/recent",
    "/api/dependencies",
    "/api/ideas",
    "/api/reviews",
    "/api/approvals",
    "/api/approval-waits",
    "/api/plans/bulk-jobs",
    "/api/plans/review-queue",
    "/api/documents",
];

/// Reads that need an admin (or a machine peer) and are full by design: a non-admin, member or not,
/// gets 403, and an admin sees everything.
const PRIVILEGED: &[&str] = &[
    "/api/board/investments",
    "/api/board/pack",
    "/api/board/pack.pdf",
    "/api/board/trends",
    "/api/auditor/trail",
    "/api/auditor/feed",
    "/api/auditor/evidence-pack",
    // The access review is administrators only (the `access_review` area), and still leaves out
    // plans the caller cannot read.
    "/api/access-review",
    // The integrity verifiers read every plan and audit row, private ones included, and report counts and the
    // rows that differ: administrators only.
    "/api/compliance/records/verify",
    "/api/compliance/audit/verify",
    // What named people work on: administrators and resource managers only. It filters out tasks in plans
    // the caller cannot read the same way `/api/me/tasks` does; this census checks the 403/200 split, and
    // the end of the test checks the private-plan filter itself (CF-5).
    "/api/resource-plan/role-tasks?role=Engineer",
];

/// Reads where a member and an admin legitimately differ because a person's detail is masked for a
/// caller who may not manage people (the plan filter is still checked in the leak comparison).
const MASKED_FOR_MEMBER: &[&str] = &[
    "/api/resource-plan",
    "/api/resource-plan/hours",
    "/api/capacity",
    "/api/assignees/workload",
];

/// GET routes without a path parameter that are **not** cross-plan aggregates, each with the reason.
/// Every mounted such route must be here or in one of the lists above, so a new aggregate cannot
/// be added without someone deciding whether it filters private plans.
const NOT_AGGREGATE: &[(&str, &str)] = &[
    (
        "/api/issue-types",
        "a deployment catalogue of issue types; it reads no plan",
    ),
    (
        "/api/organization-roles",
        "a deployment catalogue of role names; it reads no plan",
    ),
    (
        "/api/scenarios",
        "the scenarios themselves; each one's member list drops the plans the caller may not read, which the end of this test checks for a non-member (and a member sees them)",
    ),
    (
        "/api/settings/today-time-zone",
        "a deployment setting (a zone name and the date it gives); it reads no plan",
    ),
    (
        "/api/scorecards",
        "the scorecard names only; the KPIs are read, filtered by the plans the caller may read, from /api/scorecards/{pid} and /api/deescalation",
    ),
    (
        "/api/public/roadmaps",
        "the public roadmap reader (RE-4): off here, and when on it serves no private or marked plan to anyone, which tests/public_reader.rs checks with real tokens",
    ),
    (
        "/api/roadmap-categories",
        "a deployment catalogue of category names (RE-7); it reads no plan",
    ),
    (
        "/api/scorecard-template",
        "a fixed list of suggested measures built into the service; no record",
    ),
    (
        "/api/status-metrics",
        "fixed definitions of how the status numbers are counted, built into the service; no record and no count",
    ),
    (
        "/api/webhook-deliveries",
        "the outbound webhook delivery log: administrators only (404 for anyone else), event ids, kinds and target URLs, no plan, no amount",
    ),
    (
        "/api/email-deliveries",
        "per-recipient email deliveries: administrators only (404 for anyone else), no plan, no amount",
    ),
    (
        "/api/key-persons",
        "the key-person register: resource managers only (404 for anyone else), holds no plan, and the pack carries counts only (tests/organizations.rs)",
    ),
    (
        "/api/organizations",
        "organization records (a name, a kind and an audience string); they hold no plan, person or amount",
    ),
    (
        "/api/director-pack-schedules",
        "the monthly schedules (an audience and a day); they hold no plan, person or amount",
    ),
    (
        "/api/director-pack-subscriptions",
        "your own subscriptions to audiences; they hold no plan or amount",
    ),
    (
        "/api/director-packs/{pid}/pdf",
        "one stored pack as a PDF, made from the stored JSON alone; computed once at drafting over plans that are neither private nor marked, and read by audience (tests/capacity_heatmap.rs)",
    ),
    (
        "/api/skill-pools",
        "the owner-supplied grouping of roles and skills into pools; it holds names, not plans, people or amounts",
    ),
    (
        "/api/funding-sources",
        "the owner-supplied reference list of where money comes from; it holds names, not plans or amounts",
    ),
    (
        "/api/director-packs",
        "the list of stored packs (metadata only); each pack is computed once, at drafting, over plans that are neither private nor marked, and read by audience (tests/director_packs.rs)",
    ),
    (
        "/api/handling-marks",
        "the deployment's configured scheme of marks (a list of words); no plan data",
    ),
    (
        "/api/break-glass",
        "the caller's own grants (all of them for an administrator): a plan id, a reason and times; no plan data",
    ),
    (
        "/api/processes",
        "process definitions: steps and people, no plan data",
    ),
    (
        "/api/process-executions",
        "the caller's own runs, or the runs on one subject they can read",
    ),
    ("/", "service banner"),
    ("/api/whoami", "the caller's own identity"),
    (
        "/api/me/inbox",
        "the caller's own inbox, without a hidden plan's notices (tests/private_routes.rs)",
    ),
    ("/api/me/plan", "the caller's own work"),
    (
        "/api/me/tasks",
        "the caller's own tasks (hidden plans filtered at source)",
    ),
    (
        "/api/me/watching",
        "the caller's own watches, without a hidden plan's (tests/private_routes.rs)",
    ),
    ("/api/me/calendar", "the caller's own availability"),
    ("/api/me/notification-prefs", "the caller's own preferences"),
    ("/api/me/notification-sinks", "the caller's own sinks"),
    (
        "/api/notifications",
        "the caller's own notifications, refused for anyone else's (tests/private_routes.rs)",
    ),
    ("/api/saved-views", "the caller's own views"),
    ("/api/availability", "a person's availability ranges"),
    ("/api/timesheets", "the caller's own week"),
    (
        "/api/workflows",
        "workflow definitions; a plan's own are left out for a caller who cannot read that plan",
    ),
    (
        "/api/plan-templates",
        "templates; one saved from a hidden plan left out (tests/private_routes.rs)",
    ),
    ("/api/canvas-templates", "templates"),
    (
        "/api/canvases",
        "a hidden plan's canvases left out (tests/private_routes.rs); canvases are not an aggregate",
    ),
    ("/api/custom-fields", "field definitions"),
    (
        "/api/custom-fields/search",
        "searches within one kind, by plan guard",
    ),
    ("/api/custom-fields/values", "values of one subject"),
    ("/api/flow-classes", "vocabulary"),
    ("/api/onboarding/templates", "checklist templates"),
    ("/api/announcements", "messages to everyone"),
    (
        "/api/automations",
        "rule definitions; a hidden plan's left out (tests/private_routes.rs)",
    ),
    (
        "/api/automations/runs",
        "runs of rules; a hidden plan's left out (tests/private_routes.rs)",
    ),
    (
        "/api/scheduled-actions",
        "scheduled actions; a hidden plan's left out (tests/private_routes.rs)",
    ),
    ("/api/report-schedules", "schedules of saved reports"),
    ("/api/resource-roles", "role vocabulary"),
    (
        "/api/cost-rate-tables",
        "finance rate tables, finance-gated",
    ),
    ("/api/cost-rates/lookup", "a rate lookup, finance-gated"),
    (
        "/api/feeds/calendar.ics",
        "token-authenticated personal feed",
    ),
    ("/api/feeds/me.atom", "token-authenticated personal feed"),
    ("/api/watchers", "watchers of one subject"),
    ("/api/reactions", "reactions on one subject"),
    ("/api/comments", "comments on one subject"),
    ("/api/attachments", "attachments of one subject"),
    (
        "/api/attachments/search",
        "searches attachments the caller can read",
    ),
    ("/api/reviews/consensus", "consensus on one subject"),
    (
        "/api/scenarios/compare",
        "two scenarios, evaluated for the caller",
    ),
    (
        "/api/approvals",
        "approvals, subjects resolved through the plan guard",
    ),
    ("/api/records/verify", "integrity check"),
    ("/api/audit/verify", "integrity check"),
    ("/api/metrics.prom", "process metrics"),
    ("/api/api-docs/openapi.json", "documentation"),
    ("/api/swagger-ui", "documentation"),
    ("/api/plans/whoami", "the caller's own identity"),
    ("/metrics.prom", "process metrics"),
];

/// Keys whose values legitimately differ between two captures (clocks), removed before comparing.
fn scrub(v: &mut Value) {
    const VOLATILE: &[&str] = &[
        "as_of",
        "generated_at",
        "computed_at",
        "now",
        "etag",
        "ts",
        "request_id",
        "created_at",
        "updated_at",
        "at",
        "occurred_at",
        "history_window",
        // Flow efficiency measures time since a task was created, so it moves with the clock.
        "denominator_ms",
        "numerator_ms",
    ];
    match v {
        Value::Object(m) => {
            for k in VOLATILE {
                m.remove(*k);
            }
            for x in m.values_mut() {
                scrub(x);
            }
        }
        Value::Array(a) => a.iter_mut().for_each(scrub),
        _ => {}
    }
}

async fn capture(
    request: &axum_test::TestServer,
    who: &Who,
    public: &str,
    hub: &str,
) -> std::collections::BTreeMap<String, (u16, Value)> {
    let mut out = std::collections::BTreeMap::new();
    for path in AGGREGATES.iter().chain(PRIVILEGED) {
        let url = path.replace("{pub}", public).replace("{hub}", hub);
        let r = request
            .get(&url)
            .add_header(who.0.clone(), who.1.clone())
            .await;
        let status = r.status_code().as_u16();
        let mut body: Value = serde_json::from_str(&r.text()).unwrap_or(Value::Null);
        scrub(&mut body);
        out.insert((*path).to_string(), (status, body));
    }
    out
}

struct Seeded {
    plan: String,
    task: String,
}

async fn seed(
    request: &axum_test::TestServer,
    who: &Who,
    name: &str,
    scale: i64,
    objective: &str,
    hub: &str,
) -> Seeded {
    let post = |path: String, body: Value| {
        let (request, who) = (request, who.clone());
        async move {
            request
                .post(&path)
                .add_header(who.0, who.1)
                .json(&body)
                .await
        }
    };
    let p: Value = post(
        "/api/plans".into(),
        json!({ "kind": "Project", "name": name, "code": format!("{name}-1"), "parent_ref": hub }),
    )
    .await
    .json();
    let p = p["pid"].as_str().unwrap().to_string();
    let line: Value = post(format!("/api/plans/{p}/budget-lines"), json!({ "category": "capex", "description": "spend", "currency": "GBP", "planned_minor": 100_000 * scale })).await.json();
    post(
        format!(
            "/api/plans/{p}/budget-lines/{}/actual",
            line["pid"].as_str().unwrap()
        ),
        json!({ "amount_minor": 40_000 * scale }),
    )
    .await;
    post(format!("/api/plans/{p}/risks"), json!({ "title": format!("{name} risk"), "probability": 4, "impact": 5, "owner_ref": PERSON, "cost_impact_minor": 5000 * scale, "cost_currency": "GBP", "category": "security" })).await;
    post(format!("/api/plans/{p}/risks"), json!({ "title": format!("{name} debt"), "probability": 2, "impact": 2, "category": "tech_debt" })).await;
    post(format!("/api/plans/{p}/controls"), json!({ "name": format!("{name} control"), "timing": "feedforward", "metric": "gate_readiness", "target_value": 10_000, "comparator": "at_least", "cadence_days": 7 })).await;
    // Marked done by the deleted-plan test, which has the database to hand.
    post(
        format!("/api/plans/{p}/milestones"),
        json!({ "name": format!("{name} delivered"), "due": "2026-10-20" }),
    )
    .await;
    post(format!("/api/plans/{p}/risks"), json!({ "title": format!("{name} compliance risk"), "probability": 3, "impact": 3, "category": "compliance" })).await;
    post(
        format!("/api/plans/{p}/milestones"),
        json!({ "name": format!("{name} milestone"), "due": "2026-10-20" }),
    )
    .await;
    // Waiting, for /api/approval-waits.
    post(
        "/api/approvals".to_string(),
        json!({ "subject_kind": "plan", "subject_pid": p, "approver_ref": PERSON }),
    )
    .await
    .assert_status_ok();
    // Moved later twice, for /api/milestone-slips.
    let slipping: Value = post(
        format!("/api/plans/{p}/milestones"),
        json!({ "name": format!("{name} slipping"), "due": "2026-10-20" }),
    )
    .await
    .json();
    for due in ["2026-10-21", "2026-10-22"] {
        request
            .put(&format!(
                "/api/plans/{p}/milestones/{}",
                slipping["pid"].as_str().unwrap()
            ))
            .add_header(who.0.clone(), who.1.clone())
            .json(&json!({ "due": due }))
            .await
            .assert_status_ok();
    }
    let t: Value = post(format!("/api/plans/{p}/tasks"), json!({ "title": format!("{name} task"), "start_date": "2026-10-05", "duration_days": 4 * scale, "assignee_ref": PERSON, "points": 3 })).await.json();
    let t = t["pid"].as_str().unwrap().to_string();
    request
        .put(&format!("/api/plans/{p}/tasks/{t}/assignment"))
        .add_header(who.0.clone(), who.1.clone())
        .json(&json!({ "units_percent": 100 }))
        .await;
    let blocked: Value = post(
        format!("/api/plans/{p}/tasks"),
        json!({ "title": format!("{name} blocked") }),
    )
    .await
    .json();
    request
        .patch(&format!(
            "/api/plans/{p}/tasks/{}",
            blocked["pid"].as_str().unwrap()
        ))
        .add_header(who.0.clone(), who.1.clone())
        .json(&json!({ "status": "blocked" }))
        .await;
    post(
        format!("/api/plans/{p}/allocations"),
        json!({ "person_ref": PERSON, "percent": 50, "role": "Engineer" }),
    )
    .await;
    post(format!("/api/plans/{p}/time-entries"), json!({ "task_pid": t, "actor_ref": PERSON, "spent_on": project_portfolio_management::tz::deployment_today().to_string(), "minutes": 120 * scale, "category": "work" })).await;
    post("/api/kpis".into(), json!({ "name": format!("{name} kpi"), "direction": "higher_better", "target_value": 90, "red_value": 50, "plan_pid": p })).await;
    post(format!("/api/plans/{p}/benefits"), json!({ "title": format!("{name} benefit"), "category": "cost_saving", "currency": "GBP", "target_minor": 9000 * scale })).await;
    post(
        format!("/api/plans/{p}/gate-reviews"),
        json!({ "gate": "g0_concept", "decision": "approved" }),
    )
    .await;
    // So the comparison of `/api/tpc` has something to find.
    post(format!("/api/plans/{p}/tpc"), json!({ "currency": "EUR", "expected_monetary_value": 1000 * scale, "cost_estimate_to_complete": 500 * scale })).await;
    // So the comparison of `/api/reviews` has something to find.
    post("/api/reviews".into(), json!({ "subject_kind": "plan", "subject_pid": p, "reviewer_ref": PERSON, "reviewer_scope": "internal" })).await;
    post(
        "/api/documents".into(),
        json!({ "title": format!("{name} policy"), "plan_pid": p, "body": format!("{name} text") }),
    )
    .await;
    post(format!("/api/plans/{p}/change-requests"), json!({ "title": format!("{name} change"), "description": "d", "reason": "r", "kind": "schedule", "impact_schedule_days": 3 * scale })).await;
    post(format!("/api/plans/{p}/issues"), json!({ "title": format!("{name} issue"), "kind": "blocker", "severity": "high", "owner_ref": PERSON, "raised_on": "2026-10-01" })).await;
    post(format!("/api/plans/{p}/access-records"), json!({ "person_ref": PERSON, "access": format!("{name} repo"), "action": "granted", "recorded_on": "2026-01-05" })).await;
    // An escalation on the plan: a non-member must not see it in the register.
    post(
        format!("/api/plans/{p}/escalations"),
        json!({ "title": format!("{name} escalation"), "reason_kind": "risk" }),
    )
    .await;
    // A tolerance on the plan: a non-member must not see the plan on the tolerance board.
    request
        .put(&format!("/api/plans/{p}/tolerances/risk"))
        .add_header(who.0.clone(), who.1.clone())
        .json(&json!({ "limit": 10 }))
        .await;
    // A framework owned by the plan: a non-member must not see it in either list.
    post(
        "/api/ways-of-working".into(),
        json!({ "name": format!("{name} way"), "methodology": "kanban", "plan_pid": p }),
    )
    .await;
    post(
        "/api/governance-frameworks".into(),
        json!({ "name": format!("{name} board"), "decision_model": "sponsor", "plan_pid": p }),
    )
    .await;
    post(format!("/api/plans/{p}/sprints"), json!({ "name": format!("{name} sprint"), "starts_on": "2026-10-05", "ends_on": "2026-10-19" })).await;
    post("/api/devops/events".into(), json!({ "plan_pid": p, "kind": "deploy", "environment": "prod", "version": format!("{name}-1.0") })).await;
    post(
        format!("/api/plans/{p}/objectives"),
        json!({ "objective_pid": objective, "weight": 3 }),
    )
    .await;
    Seeded { plan: p, task: t }
}

/// A proposal that has become a plan, so the proposal itself must follow the plan's privacy.
async fn promoted_proposal(request: &axum_test::TestServer, who: &Who, title: &str) -> String {
    let post = |path: String, body: Value| {
        let (request, who) = (request, who.clone());
        async move {
            request
                .post(&path)
                .add_header(who.0, who.1)
                .json(&body)
                .await
        }
    };
    let pr: Value = post("/api/proposals".into(), json!({ "title": title, "kind_target": "projects", "requested_minor": 7000, "currency": "GBP" })).await.json();
    let pid = pr["pid"].as_str().unwrap().to_string();
    for step in ["submit", "review", "approve"] {
        post(format!("/api/proposals/{pid}/{step}"), json!({})).await;
    }
    let promoted: Value = post(format!("/api/proposals/{pid}/promote"), json!({}))
        .await
        .json();
    promoted["plan_pid"]
        .as_str()
        .map_or_else(|| promoted.to_string(), str::to_string)
}

/// Record-keeping views that are right to show a product plan from the moment it exists.
const PRODUCT_RECORD_VIEWS: &[&str] = &[
    "/api/auditor/evidence-pack",
    "/api/auditor/feed",
    "/api/auditor/trail",
    "/api/compliance/audit/verify",
    "/api/compliance/records/verify",
    "/api/plans",
    "/api/plans/audit/recent",
    "/api/plans/events/recent",
    "/api/plans?parent={hub}",
    "/api/regulator/extract",
    // RE-5: a family lists and counts its products, so it is a family from its first product on.
    "/api/roadmap-families",
];

/// Decision views that a tool someone merely proposed should not move. They count it today, because no product stage
/// exists; PE-2 empties this list for a product in an intake stage, and PE-D2 is the rule.
const PRODUCT_DECISION_VIEWS: &[&str] = &[
    "/api/at-a-glance",
    "/api/board/pack",
    "/api/controls/coverage",
    "/api/engineering/delivery-links",
    "/api/engineering/moscow",
    "/api/executive/alignment",
    "/api/executive/health",
    "/api/financials/forecast?plan={hub}",
    "/api/lifecycle",
    "/api/plans/{hub}/flow-distribution?rollup=true",
    "/api/plans/{hub}/schedule",
    "/api/prioritization",
    "/api/prioritization?model=rice",
    "/api/prioritization?model=wsjf",
    "/api/scenarios/frontier?currency=GBP&steps=4",
];

/// PE-1: the census of what a product plan touches. A bare `Product` plan, the record of a tool someone merely proposed, is
/// added, and every aggregate that changes must be sorted into one of the two lists above (`spec/product-evaluation.md`).
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main private_aggregates:: -- --ignored`"]
async fn census_of_what_a_product_plan_touches() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    // SAFETY: the tests here are `#[serial]`, and each writes the same values.
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS", keys.to_string());
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH", "1");
    }
    let bob = hdr(&kid, BOB, &["write"]);
    let admin = hdr(&kid, ADMIN, &["admin"]);
    request::<App, _, _>(|request, _ctx| async move {
        let shared: Value = request
            .post("/api/objectives")
            .add_header(bob.0.clone(), bob.1.clone())
            .json(&json!({ "title": "Shared objective" }))
            .await
            .json();
        let shared = shared["pid"].as_str().unwrap().to_string();
        let hub: Value = request
            .post("/api/plans")
            .add_header(bob.0.clone(), bob.1.clone())
            .json(&json!({ "kind": "Portfolio", "name": "Hub" }))
            .await
            .json();
        let hub = hub["pid"].as_str().unwrap().to_string();
        let public = seed(&request, &bob, "Public", 1, &shared, &hub).await;
        let without = capture(&request, &admin, &public.plan, &hub).await;
        // A tool someone merely proposed: the record and nothing on it.
        request
            .post("/api/plans")
            .add_header(bob.0.clone(), bob.1.clone())
            .json(&json!({ "kind": "Product", "name": "Proposed tool", "parent_ref": hub }))
            .await
            .assert_status_ok();
        let bare = capture(&request, &admin, &public.plan, &hub).await;
        let touched: Vec<&str> = without
            .keys()
            .filter(|path| without[*path] != bare[*path])
            .map(String::as_str)
            .collect();
        let mut expected: Vec<&str> = PRODUCT_RECORD_VIEWS
            .iter()
            .chain(PRODUCT_DECISION_VIEWS)
            .copied()
            .collect();
        expected.sort_unstable();
        assert_eq!(
            touched, expected,
            "an aggregate that counts a bare product plan must be sorted into one of the two lists"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main private_aggregates:: -- --ignored`"]
async fn a_private_plan_is_in_no_aggregate_for_a_non_member() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    // SAFETY: the tests here are `#[serial]`, and each writes the same values.
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS", keys.to_string());
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH", "1");
    }
    let (alice, bob, admin) = (
        hdr(&kid, ALICE, &["write"]),
        hdr(&kid, BOB, &["write"]),
        hdr(&kid, ADMIN, &["admin"]),
    );
    request::<App, _, _>(|request, _ctx| async move {
        // ── the mounted routes: every parameterless GET is decided ──
        let docs: Value = request.get("/api-docs/openapi.json").add_header(bob.0.clone(), bob.1.clone()).await.json();
        let mut undecided = Vec::new();
        for (path, item) in docs["paths"].as_object().unwrap() {
            if path.contains('{') || item.get("get").is_none() { continue; }
            let known = AGGREGATES.iter().chain(PRIVILEGED).any(|a| a.split('?').next() == Some(path.as_str()))
                || NOT_AGGREGATE.iter().any(|(p, _)| p == path);
            if !known { undecided.push(path.clone()); }
        }
        assert!(undecided.is_empty(), "these GET routes are neither in AGGREGATES/PRIVILEGED (filtered and compared) nor in NOT_AGGREGATE (with a reason): {undecided:#?}");

        // ── the world as the non-member sees it with only the public plan in it ──
        let shared: Value = request.post("/api/objectives").add_header(bob.0.clone(), bob.1.clone()).json(&json!({ "title": "Shared objective" })).await.json();
        let shared = shared["pid"].as_str().unwrap().to_string();
        let hub: Value = request.post("/api/plans").add_header(bob.0.clone(), bob.1.clone()).json(&json!({ "kind": "Portfolio", "name": "Hub" })).await.json();
        let hub = hub["pid"].as_str().unwrap().to_string();
        let public = seed(&request, &bob, "Public", 1, &shared, &hub).await;
        let scen_a: Value = request.post("/api/scenarios").add_header(bob.0.clone(), bob.1.clone())
            .json(&json!({ "name": "Set", "plan_pids": [public.plan], "budget_cap_minor": 500_000, "currency": "GBP" })).await.json();
        let scen_a = scen_a["pid"].as_str().unwrap().to_string();
        let without = capture(&request, &bob, &public.plan, &hub).await;
        // The subtree rollup measures elapsed time, so it moves with the clock: compare what it
        // covers (which plans, how many), not the durations.
        let rollup_of = |who: Who| {
            let (request, url) = (&request, format!("/api/plans/{hub}/rollup"));
            async move { request.get(&url).add_header(who.0, who.1).await.json::<Value>() }
        };
        let rollup_without = rollup_of(bob.clone()).await;
        let eval_without: Value = request.get(&format!("/api/scenarios/{scen_a}/evaluate")).add_header(bob.0.clone(), bob.1.clone()).await.json();

        // ── add a private plan carrying data of every kind (twice the size, so any leak shows) ──
        let secret = seed(&request, &alice, "Secret", 2, &shared, &hub).await;
        let promoted = promoted_proposal(&request, &alice, "Secret proposal").await;
        for p in [&secret.plan, &promoted] {
            request.put(&format!("/api/plans/{p}/access")).add_header(alice.0.clone(), alice.1.clone()).json(&json!({ "private": true, "members": [] })).await.assert_status_ok();
        }

        let rollup_with = rollup_of(bob.clone()).await;
        assert_eq!(rollup_without["tree"], rollup_with["tree"], "the plans a non-member's rollup covers");
        assert_eq!(rollup_without["plan"], rollup_with["plan"]);
        assert!(!rollup_with.to_string().contains(&secret.plan), "{rollup_with}");
        assert!(rollup_of(alice.clone()).await["tree"]["plans"].as_i64() > rollup_with["tree"]["plans"].as_i64(), "a member's rollup covers the private plan too");
        let with_hidden = capture(&request, &bob, &public.plan, &hub).await;
        let member = capture(&request, &alice, &public.plan, &hub).await;
        let full = capture(&request, &admin, &public.plan, &hub).await;

        // A scenario naming the private plan (created after the captures: a scenario is a public record).
        let scen_b: Value = request.post("/api/scenarios").add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({ "name": "Set", "plan_pids": [public.plan, secret.plan], "must_include": [secret.plan], "budget_cap_minor": 500_000, "currency": "GBP" })).await.json();
        let scen_b = scen_b["pid"].as_str().unwrap().to_string();

        let mut leaks = Vec::new();
        let mut member_gaps = Vec::new();
        let mut not_ok = Vec::new();
        for path in AGGREGATES {
            let (s0, b0) = &without[*path];
            let (s1, b1) = &with_hidden[*path];
            if *s0 != 200 { not_ok.push(format!("{path} answered {s0}")); }
            if s0 != s1 || b0 != b1 {
                let (t0, t1) = (b0.to_string(), b1.to_string());
                let at = t0.bytes().zip(t1.bytes()).position(|(x, y)| x != y).unwrap_or(t0.len().min(t1.len()));
                let from = at.saturating_sub(60);
                let cut = |t: &str| t.get(from..t.len().min(at + 200)).unwrap_or("").to_string();
                leaks.push(format!("{path}: {} vs {}", cut(&t0), cut(&t1)));
            }
            // The approvals that involve the caller: a member's and an administrator's differ by design.
            if MASKED_FOR_MEMBER.contains(path) || *path == "/api/approvals" { continue; }
            let (sm, bm) = &member[*path];
            let (sf, bf) = &full[*path];
            if sm != sf || bm != bf { member_gaps.push(format!("{path} [member {sm}, admin {sf}]")); }
        }
        assert!(not_ok.is_empty(), "a route the test does not exercise (fix its parameters): {not_ok:?}");
        assert!(leaks.is_empty(), "for a non-member these change when a private plan appears (it leaks): {leaks:#?}");
        assert!(member_gaps.is_empty(), "a member must see the full totals an admin sees: {member_gaps:#?}");
        for path in PRIVILEGED {
            assert_eq!(with_hidden[*path].0, 403, "{path} for a non-admin");
            assert_eq!(member[*path].0, 403, "{path} for a member who is not an admin");
            assert_eq!(full[*path].0, 200, "{path} for an admin");
        }

        // The aggregates are not simply empty: the member and the admin do see the private plan's figures.
        let g: Value = request.get("/api/at-a-glance").add_header(admin.0.clone(), admin.1.clone()).await.json();
        let g_without = &without["/api/at-a-glance"].1;
        assert_ne!(&{ let mut x = g.clone(); scrub(&mut x); x }, g_without, "the private plan really does contribute to the full totals");

        // A route that names its plan in the query is not protected by the plan guard, so it checks itself.
        for url in [format!("/api/financials/forecast?plan={}", secret.plan), format!("/api/time-reports?group_by=plan&plan={}", secret.plan)] {
            let r = request.get(&url).add_header(bob.0.clone(), bob.1.clone()).await;
            let text = r.text();
            assert!(r.status_code() == 404 || !text.contains(&secret.plan), "{url}: {text}");
        }
        assert_eq!(request.get(&format!("/api/financials/forecast?plan={}", secret.plan)).add_header(bob.0.clone(), bob.1.clone()).await.status_code(), 404);
        assert_eq!(request.get(&format!("/api/financials/forecast?plan={}", secret.plan)).add_header(alice.0.clone(), alice.1.clone()).await.status_code(), 200);

        // A scenario that names the private plan evaluates, for a non-member, as if it did not.
        let eval_with: Value = request.get(&format!("/api/scenarios/{scen_b}/evaluate")).add_header(bob.0.clone(), bob.1.clone()).await.json();
        let strip = |mut v: Value| { for k in ["pid", "name", "as_of", "inputs_read"] { if let Some(m) = v.as_object_mut() { m.remove(k); } } v };
        let (a, b) = (strip(eval_without.clone()), strip(eval_with.clone()));
        assert_eq!(a, b, "the scenario for a non-member");
        assert!(!eval_with.to_string().contains(&secret.plan), "{eval_with}");
        let listed = request.get("/api/scenarios").add_header(bob.0.clone(), bob.1.clone()).await.text();
        assert!(!listed.contains(&secret.plan), "the scenario list names the private plan: {listed}");
        let alice_eval: Value = request.get(&format!("/api/scenarios/{scen_b}/evaluate")).add_header(alice.0.clone(), alice.1.clone()).await.json();
        assert_ne!(strip(alice_eval), b, "a member's evaluation does include it");
        // Nor can a non-member put it in a scenario of their own.
        let r = request.post("/api/scenarios").add_header(bob.0.clone(), bob.1.clone()).json(&json!({ "name": "Probe", "plan_pids": [secret.plan] })).await;
        assert_eq!(r.status_code(), 422);
        assert!(r.text().contains("unknown plan"));
        // The proposal that became the private plan is hidden with it.
        let proposals = request.get("/api/proposals").add_header(bob.0.clone(), bob.1.clone()).await.text();
        assert!(!proposals.contains("Secret proposal"), "{proposals}");
        let _ = (public.task, secret.task);

        // CF-5: the role drill-down shows a resource manager who is not a member none of the
        // private plan's tasks; an administrator sees them.
        let rm = auth_header(&mint(&kid, "3f2c6b7e-0000-4000-8000-0000000000c5", &["write"], &["resource_manager"]));
        let drilled = format!("person:{}", uuid::Uuid::new_v4());
        request.put("/api/resource-roles").add_header(admin.0.clone(), admin.1.clone())
            .json(&json!({ "person_ref": drilled, "role": "cf5-drill" })).await.assert_status_ok();
        for (plan, title) in [(&public.plan, "CF5 public task"), (&secret.plan, "CF5 secret task")] {
            request.post(&format!("/api/plans/{plan}/tasks")).add_header(admin.0.clone(), admin.1.clone())
                .json(&json!({ "title": title, "assignee_ref": drilled })).await.assert_status_ok();
        }
        let for_rm = request.get("/api/resource-plan/role-tasks?role=cf5-drill").add_header(rm.0.clone(), rm.1.clone()).await;
        assert_eq!(for_rm.status_code(), 200, "{}", for_rm.text());
        assert!(for_rm.text().contains("CF5 public task"), "{}", for_rm.text());
        assert!(!for_rm.text().contains("CF5 secret task") && !for_rm.text().contains(&secret.plan), "{}", for_rm.text());
        let for_admin = request.get("/api/resource-plan/role-tasks?role=cf5-drill").add_header(admin.0.clone(), admin.1.clone()).await.text();
        assert!(for_admin.contains("CF5 secret task"), "{for_admin}");
    })
    .await;
}

/// AU-135: the auditor findings are counted in the database, by the same rule as before: a row about something in a
/// hidden plan, or whose snapshot names the plan or a task of it, is not there for a non-member, and a row about costs is
/// not there without finance access.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main private_aggregates:: -- --ignored`"]
async fn the_auditor_findings_count_what_each_caller_may_see() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    // SAFETY: the tests here are `#[serial]`, and each writes the same values.
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS", keys.to_string());
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH", "1");
    }
    let (alice, bob, admin) = (
        hdr(&kid, ALICE, &["write"]),
        hdr(&kid, BOB, &["write"]),
        hdr(&kid, ADMIN, &["admin"]),
    );
    request::<App, _, _>(|request, ctx| async move {
        let pool = project_portfolio_management::db::pool(&ctx);
        let created = |who: &Who, path: String, body: Value| {
            let (request, who) = (&request, who.clone());
            async move {
                let made: Value = request.post(&path).add_header(who.0, who.1).json(&body).await.json();
                made["pid"].as_str().unwrap_or_else(|| panic!("{path}: {made}")).to_string()
            }
        };
        let open = created(&bob, "/api/plans".into(), json!({ "name": "Open plan" })).await;
        let line = created(&bob, format!("/api/plans/{open}/budget-lines"),
            json!({ "category": "capex", "description": "spend", "currency": "GBP", "planned_minor": 100 })).await;
        let hidden = created(&alice, "/api/plans".into(), json!({ "name": "Hidden plan" })).await;
        let task = created(&alice, format!("/api/plans/{hidden}/tasks"), json!({ "title": "Hidden task" })).await;
        request.put(&format!("/api/plans/{hidden}/access")).add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({ "private": true, "members": [] })).await.assert_status_ok();

        let other = uuid::Uuid::new_v4().to_string();
        let new = || uuid::Uuid::new_v4().to_string();
        let rows: Vec<(String, &str, Option<&str>, Value)> = vec![
            // Seen by everyone: nothing of the hidden plan is in them.
            (new(), "seen", None, json!({ "plan_pid": other })),
            (new(), "seen", None, Value::Null),
            // The task's pid is only part of a longer word.
            (new(), "seen", None, json!({ "text": format!("a{task}") })),
            // About the hidden plan's task, and naming the plan or the task, whatever its case.
            (task.clone(), "unseen", None, json!({})),
            (new(), "unseen", None, json!({ "text": format!("moved from {hidden}.") })),
            (new(), "unseen", None, json!({ "text": format!("x{hidden}") })),
            (new(), "unseen", None, json!({ "task": task.to_uppercase() })),
            // About costs.
            (new(), "task_cost_added", None, json!({})),
            // Not actorless.
            (new(), "seen", Some("someone"), json!({})),
            // Two gate reviews of the open plan and one release each: the second names the hidden plan.
            (open.clone(), "gate_reviewed", Some("both"), json!({})),
            (line.clone(), "budget_line_released", Some("both"), json!({})),
            (open.clone(), "gate_reviewed", Some("quiet"), json!({ "see": hidden })),
            (line.clone(), "budget_line_released", Some("quiet"), json!({})),
            // One proposal, created and decided by the same person.
            (other.clone(), "proposal_created", Some("both"), json!({})),
            (other.clone(), "proposal_approved", Some("both"), json!({})),
        ];
        for (entity, action, actor, snapshot) in rows {
            sqlx::query("INSERT INTO audit_logs (entity_pid, action, actor, snapshot) VALUES ($1::uuid, $2, $3, NULLIF($4, 'null'::jsonb))")
                .bind(entity).bind(action).bind(actor).bind(snapshot)
                .execute(pool).await.unwrap();
        }
        let seen = |who: Who| {
            let request = &request;
            async move {
                let body: Value = request.get("/api/auditor/findings").add_header(who.0, who.1).await.json();
                let mut rules: Vec<String> = body["findings"].as_array().unwrap().iter()
                    .map(|f| format!("{} {}", f["rule"].as_str().unwrap(), f["actor"].as_str().unwrap())).collect();
                rules.sort();
                (body["actorless_actions"].as_i64().unwrap(), rules)
            }
        };
        let (gate, gate_quiet, propose) = (
            "gate_and_release_same_actor both".to_string(),
            "gate_and_release_same_actor quiet".to_string(),
            "propose_and_decide_same_actor both".to_string(),
        );
        assert_eq!(seen(bob).await, (3, vec![gate.clone(), propose.clone()]), "a non-member");
        assert_eq!(seen(alice).await, (7, vec![gate.clone(), gate_quiet.clone(), propose.clone()]), "a member");
        assert_eq!(seen(admin).await, (8, vec![gate, gate_quiet, propose]), "an administrator");
    })
    .await;
}

/// AU-135: the count of rows with no actor stays cheap when a caller has many hidden plans. Searching each snapshot for each
/// of 300 plans took 15 seconds for 80,000 rows in one statement; no statement of it may take 2.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main private_aggregates:: -- --ignored`"]
async fn the_auditor_findings_stay_cheap_with_many_hidden_plans() {
    use sqlx::Connection;
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    // SAFETY: `own_process!` runs this test alone in its process.
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS", keys.to_string());
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH", "1");
        std::env::set_var("DB_STATEMENT_TIMEOUT_MS", "2000");
    }
    let bob = hdr(&kid, BOB, &["write"]);
    request::<App, _, _>(|request, _ctx| async move {
        // A connection of its own, without the limit. Every eighth row names a hidden plan.
        let mut setup = sqlx::PgConnection::connect(&std::env::var("DB_URL").expect("DB_URL")).await.unwrap();
        sqlx::raw_sql(
            "INSERT INTO plans (pid, name, data, active)
             SELECT md5('plan' || n)::uuid, 'P' || n, jsonb_build_object('name', 'P' || n), true FROM generate_series(1, 300) n;
             INSERT INTO plan_access_settings (pid, plan_pid, private, members) SELECT gen_random_uuid(), pid, true, '[]' FROM plans;
             INSERT INTO tasks (pid, plan_pid, title, status) SELECT gen_random_uuid(), pid, 'T', 'todo' FROM plans, generate_series(1, 10);
             INSERT INTO audit_logs (entity_pid, action, actor, snapshot)
             SELECT gen_random_uuid(), 'seen', NULL, jsonb_build_object(
                 'plan_pid', CASE WHEN n % 8 = 0 THEN md5('plan' || (1 + n % 300))::uuid ELSE gen_random_uuid() END,
                 'text', repeat('some words of a snapshot ', 14))
             FROM generate_series(1, 40000) n",
        )
        .execute(&mut setup)
        .await
        .unwrap();
        let started = std::time::Instant::now();
        let answer = request.get("/api/auditor/findings").add_header(bob.0, bob.1).await;
        println!("40,000 rows and 300 hidden plans: {:?}", started.elapsed());
        answer.assert_status_ok();
        assert_eq!(answer.json::<Value>()["actorless_actions"], 35_000);
    })
    .await;
}

/// What still differs once a plan has come and been deleted, and why that is not a total of its records.
const AFTER_DELETION_STILL_SHOWN: &[&str] = &[
    // The series has gained the snapshot the test itself took (its figures are asserted there).
    "/api/board/trends",
    // History: what happened stays on the record.
    "/api/auditor/evidence-pack",
    "/api/auditor/feed",
    "/api/auditor/trail",
    "/api/compliance/audit/verify",
    "/api/compliance/records/verify",
    "/api/plans/audit/recent",
    "/api/plans/events/recent",
    "/api/executive/decisions",
    "/api/board/pack",
    "/api/compliance/findings",
    // Records in their own right, which name the plan: whether they should follow it is not decided (tasks.md AU-66).
    "/api/documents",
    "/api/reviews",
];

/// AU-65 (spec §10.3): deleting a plan takes its records out of every total, as if it had never been there. The same
/// differential method as above, with the plan deleted instead of private.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main private_aggregates:: -- --ignored`"]
async fn a_deleted_plan_is_in_no_total() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    // SAFETY: the tests here are `#[serial]`, and each writes the same values.
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS", keys.to_string());
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH", "1");
    }
    let admin = hdr(&kid, ADMIN, &["admin"]);
    request::<App, _, _>(|request, ctx| async move {
        let shared: Value = request
            .post("/api/objectives")
            .add_header(admin.0.clone(), admin.1.clone())
            .json(&json!({ "title": "Shared objective" }))
            .await
            .json();
        let shared = shared["pid"].as_str().unwrap().to_string();
        let hub: Value = request
            .post("/api/plans")
            .add_header(admin.0.clone(), admin.1.clone())
            .json(&json!({ "kind": "Portfolio", "name": "Hub" }))
            .await
            .json();
        let hub = hub["pid"].as_str().unwrap().to_string();
        let public = seed(&request, &admin, "Public", 1, &shared, &hub).await;
        let deliver = || {
            sqlx::query(
                "UPDATE milestones SET done = true, done_at = now() WHERE name LIKE '% delivered' AND done = false",
            )
            .execute(project_portfolio_management::db::pool(&ctx))
        };
        deliver().await.unwrap();
        let without = capture(&request, &admin, &public.plan, &hub).await;
        let gone = seed(&request, &admin, "Gone", 2, &shared, &hub).await;
        deliver().await.unwrap();
        let with = capture(&request, &admin, &public.plan, &hub).await;
        // Not vacuous: each of these totals does move when the second plan is there.
        for path in [
            "/api/approval-waits",
            "/api/at-a-glance",
            "/api/capacity/utilization?by=person",
            "/api/controls/coverage",
            "/api/executive/benefits",
            "/api/milestone-slips",
            "/api/technology/debt",
            "/api/technology/flow",
            "/api/time-reports?group_by=plan",
        ] {
            assert_ne!(without[path], with[path], "{path} does not see the seed");
        }
        let snapshot = || async {
            request
                .post("/api/board/snapshots")
                .add_header(admin.0.clone(), admin.1.clone())
                .await
                .assert_status_ok();
            let trends: Value = request
                .get("/api/board/trends")
                .add_header(admin.0.clone(), admin.1.clone())
                .await
                .json();
            trends["series"].as_array().unwrap().last().unwrap()["body"].clone()
        };
        request
            .delete(&format!("/api/plans/{}", gone.plan))
            .add_header(admin.0.clone(), admin.1.clone())
            .await
            .assert_status_ok();
        // A snapshot taken now holds the live plans only, as the one before the second plan would have.
        let stored = snapshot().await;
        assert_eq!(stored["open_exposure"], 20 + 9 + 4, "{stored}");
        let after = capture(&request, &admin, &public.plan, &hub).await;
        let mut changed: Vec<&str> = without
            .keys()
            .filter(|path| without[*path] != after[*path])
            .map(String::as_str)
            .collect();
        let mut expected = AFTER_DELETION_STILL_SHOWN.to_vec();
        changed.sort_unstable();
        expected.sort_unstable();
        assert_eq!(changed, expected, "a deleted plan still shows in a total");
    })
    .await;
}

/// AU-66 (spec §10.3): the code-leakage half — soft-deleting a plan removes its bookings from
/// levelling background load, its overdue milestones from the `milestone_due` sweep (including
/// `already_claimed`), its completed milestones and released budget tranches from `/api/board/pack`,
/// its time entries from `/api/timesheets` (including `omitted_unreadable` and weekly submission),
/// and its plan- and task-level dependency edges from `/api/dependencies`.
/// Historical records and the owner-decision half (documents, reviews, compliance findings,
/// board-pack decisions) are intentionally left untouched.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main private_aggregates:: -- --ignored`"]
async fn deleted_plan_leaves_no_remnants_in_leveling_sweeps_board_pack_timesheets_or_dependencies()
{
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    // SAFETY: the tests here are `#[serial]`, and each writes the same values.
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS", keys.to_string());
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH", "1");
    }
    let admin = hdr(&kid, ADMIN, &["admin"]);
    let alice = hdr(&kid, ALICE, &["write", "people"]);
    let alice_ref = format!("person:{ALICE}");
    request::<App, _, _>(|request, ctx| async move {
        let kept: Value = request
            .post("/api/plans")
            .add_header(admin.0.clone(), admin.1.clone())
            .json(&json!({
                "kind": "Project",
                "name": "AU-66 Kept Plan",
                "start_date": "2026-10-05",
                "target_date": "2026-10-30"
            }))
            .await
            .json();
        let kept_pid = kept["pid"].as_str().unwrap().to_string();

        let gone: Value = request
            .post("/api/plans")
            .add_header(admin.0.clone(), admin.1.clone())
            .json(&json!({
                "kind": "Project",
                "name": "AU-66 Deleted Plan",
                "start_date": "2026-10-05",
                "target_date": "2026-10-30"
            }))
            .await
            .json();
        let gone_pid = gone["pid"].as_str().unwrap().to_string();

        let partner: Value = request
            .post("/api/plans")
            .add_header(admin.0.clone(), admin.1.clone())
            .json(&json!({
                "kind": "Project",
                "name": "AU-66 Partner Plan",
                "start_date": "2026-11-02",
                "target_date": "2026-11-20"
            }))
            .await
            .json();
        let partner_pid = partner["pid"].as_str().unwrap().to_string();

        // 1. Levelling: a task on `kept` and a committed booking on `gone` for the same person.
        request
            .post(&format!("/api/plans/{kept_pid}/tasks"))
            .add_header(admin.0.clone(), admin.1.clone())
            .json(&json!({
                "title": "Levelled work",
                "assignee_ref": alice_ref,
                "start_date": "2026-10-05",
                "duration_days": 5,
                "units_percent": 100
            }))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/plans/{gone_pid}/allocations"))
            .add_header(admin.0.clone(), admin.1.clone())
            .json(&json!({
                "person_ref": alice_ref,
                "percent": 100,
                "role": "Engineer",
                "start_date": "2026-10-05",
                "end_date": "2026-10-09",
                "booking": "committed"
            }))
            .await
            .assert_status_ok();
        let lvl_before: Value = request
            .get(&format!(
                "/api/plans/{kept_pid}/leveling?allow_critical=true"
            ))
            .add_header(admin.0.clone(), admin.1.clone())
            .await
            .json();
        assert!(
            !lvl_before["moves"].as_array().unwrap().is_empty(),
            "non-vacuous: committed booking on live plan must cause a levelling move: {lvl_before}"
        );

        // 2. Milestone-due sweep: overdue milestones on both `kept` (positive control) and `gone`,
        // plus an enabled portfolio-wide rule.
        let kept_ms: Value = request
            .post(&format!("/api/plans/{kept_pid}/milestones"))
            .add_header(admin.0.clone(), admin.1.clone())
            .json(&json!({ "name": "Overdue on kept plan", "due": "2020-01-01" }))
            .await
            .json();
        let kept_ms_pid: uuid::Uuid = kept_ms["pid"].as_str().unwrap().parse().unwrap();
        let gone_ms: Value = request
            .post(&format!("/api/plans/{gone_pid}/milestones"))
            .add_header(admin.0.clone(), admin.1.clone())
            .json(&json!({ "name": "Overdue on deleted plan", "due": "2020-01-01" }))
            .await
            .json();
        let gone_ms_pid: uuid::Uuid = gone_ms["pid"].as_str().unwrap().parse().unwrap();
        request
            .post("/api/automations")
            .add_header(admin.0.clone(), admin.1.clone())
            .json(&json!({
                "name": "AU-66 milestone due rule",
                "trigger_kind": "milestone_due",
                "actions": [{ "kind": "notify", "value": { "recipient_ref": alice_ref } }]
            }))
            .await
            .assert_status_ok();

        // 3. Board pack: completed milestone & released budget tranche on `gone`.
        // Use Postgres `now() - interval '1 hour'` so host-clock vs DB-clock skew never excludes them.
        let done_ms: Value = request
            .post(&format!("/api/plans/{gone_pid}/milestones"))
            .add_header(admin.0.clone(), admin.1.clone())
            .json(&json!({ "name": "Completed on deleted plan", "due": "2026-10-20" }))
            .await
            .json();
        let done_ms_pid: uuid::Uuid = done_ms["pid"].as_str().unwrap().parse().unwrap();
        sqlx::query(
            "UPDATE milestones SET done = true, done_at = now() - interval '1 hour' WHERE pid = $1",
        )
        .bind(done_ms_pid)
        .execute(project_portfolio_management::db::pool(&ctx))
        .await
        .unwrap();
        let bl: Value = request
            .post(&format!("/api/plans/{gone_pid}/budget-lines"))
            .add_header(admin.0.clone(), admin.1.clone())
            .json(&json!({
                "category": "capex",
                "description": "Tranche on deleted plan",
                "currency": "GBP",
                "planned_minor": 50_000
            }))
            .await
            .json();
        let bl_pid: uuid::Uuid = bl["pid"].as_str().unwrap().parse().unwrap();
        sqlx::query(
            "UPDATE budget_lines SET released_at = now() - interval '1 hour' WHERE pid = $1",
        )
        .bind(bl_pid)
        .execute(project_portfolio_management::db::pool(&ctx))
        .await
        .unwrap();
        let pack_before: Value = request
            .get("/api/board/pack")
            .add_header(admin.0.clone(), admin.1.clone())
            .await
            .json();
        assert_eq!(pack_before["milestones_completed"], 1, "{pack_before}");
        assert_eq!(
            pack_before["tranches_released"]["count"], 1,
            "{pack_before}"
        );

        // 4. Weekly timesheet: Alice logs time on `gone` in 2026-W41.
        request
            .post(&format!("/api/plans/{gone_pid}/time-entries"))
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({
                "actor_ref": alice_ref,
                "spent_on": "2026-10-05",
                "minutes": 60,
                "category": "work"
            }))
            .await
            .assert_status_ok();
        let ts_before: Value = request
            .get("/api/timesheets?week=2026-W41")
            .add_header(alice.0.clone(), alice.1.clone())
            .await
            .json();
        assert_eq!(ts_before["omitted_unreadable"], 0, "{ts_before}");
        assert_eq!(ts_before["grid"]["total"], 60, "{ts_before}");

        // 5. Dependency edges: link a second soon-to-be-soft-deleted plan — and one of its tasks —
        // to `partner` so we verify `/api/dependencies` drops both plan-level and task-of-deleted-plan
        // edges (never turning them into phantom `"external dependency (restricted)"` entries).
        let gone_dep: Value = request
            .post("/api/plans")
            .add_header(admin.0.clone(), admin.1.clone())
            .json(&json!({ "kind": "Project", "name": "AU-66 Dep Plan" }))
            .await
            .json();
        let gone_dep_pid = gone_dep["pid"].as_str().unwrap().to_string();
        let gone_dep_task: Value = request
            .post(&format!("/api/plans/{gone_dep_pid}/tasks"))
            .add_header(admin.0.clone(), admin.1.clone())
            .json(&json!({ "title": "Task on deleted dep plan" }))
            .await
            .json();
        let gone_dep_task_pid = gone_dep_task["pid"].as_str().unwrap().to_string();
        request
            .post("/api/dependencies")
            .add_header(admin.0.clone(), admin.1.clone())
            .json(&json!({
                "predecessor_pid": gone_dep_pid,
                "successor_pid": partner_pid
            }))
            .await
            .assert_status_ok();
        request
            .post("/api/dependencies")
            .add_header(admin.0.clone(), admin.1.clone())
            .json(&json!({
                "predecessor_pid": gone_dep_task_pid,
                "successor_pid": partner_pid
            }))
            .await
            .assert_status_ok();
        let deps_before: Value = request
            .get("/api/dependencies")
            .add_header(admin.0.clone(), admin.1.clone())
            .await
            .json();
        assert_eq!(deps_before.as_array().unwrap().len(), 2, "{deps_before}");

        // Soft-delete `gone` through the API, and soft-delete `gone_dep` directly in SQL to
        // simulate pre-existing linked soft-deleted rows.
        request
            .delete(&format!("/api/plans/{gone_pid}"))
            .add_header(admin.0.clone(), admin.1.clone())
            .await
            .assert_status_ok();
        let gone_dep_uuid: uuid::Uuid = gone_dep_pid.parse().unwrap();
        sqlx::query("UPDATE plans SET deleted_at = now() WHERE pid = $1")
            .bind(gone_dep_uuid)
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .unwrap();

        // Check 1: Levelling no longer shifts the task on `kept`.
        let lvl_after: Value = request
            .get(&format!(
                "/api/plans/{kept_pid}/leveling?allow_critical=true"
            ))
            .add_header(admin.0.clone(), admin.1.clone())
            .await
            .json();
        assert!(
            lvl_after["moves"].as_array().unwrap().is_empty(),
            "deleted plan's committed booking must not act as background load: {lvl_after}"
        );

        // Check 2: Milestone-due sweep fires only on `kept`'s overdue milestone, ignoring `gone`'s.
        let sweep: Value = request
            .post("/api/automations/milestones/sweep")
            .add_header(admin.0.clone(), admin.1.clone())
            .await
            .json();
        assert_eq!(
            sweep["fired"], 1,
            "milestone-due sweep must fire for live plan and ignore deleted plan: {sweep}"
        );
        let fired_milestones: Vec<uuid::Uuid> =
            sqlx::query_scalar("SELECT milestone_pid FROM automation_milestone_fires")
                .fetch_all(project_portfolio_management::db::pool(&ctx))
                .await
                .unwrap();
        assert_eq!(
            fired_milestones,
            vec![kept_ms_pid],
            "only the live plan's milestone must fire (not deleted {gone_ms_pid})"
        );
        // If `kept` is later soft-deleted after its milestone already fired, `already_claimed`
        // must not count the deleted plan's previously fired milestone.
        let kept_uuid: uuid::Uuid = kept_pid.parse().unwrap();
        sqlx::query("UPDATE plans SET deleted_at = now() WHERE pid = $1")
            .bind(kept_uuid)
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .unwrap();
        let sweep_after_kept_deleted: Value = request
            .post("/api/automations/milestones/sweep")
            .add_header(admin.0.clone(), admin.1.clone())
            .await
            .json();
        assert_eq!(
            sweep_after_kept_deleted["already_claimed"], 0,
            "already_claimed must ignore milestones of soft-deleted plans: {sweep_after_kept_deleted}"
        );
        sqlx::query("UPDATE plans SET deleted_at = NULL WHERE pid = $1")
            .bind(kept_uuid)
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .unwrap();

        // Check 3: Board pack omits the deleted plan's completed milestone and released tranche.
        let pack_after: Value = request
            .get("/api/board/pack")
            .add_header(admin.0.clone(), admin.1.clone())
            .await
            .json();
        assert_eq!(pack_after["milestones_completed"], 0, "{pack_after}");
        assert_eq!(pack_after["tranches_released"]["count"], 0, "{pack_after}");

        // Check 4: Weekly timesheet drops the deleted plan's entries without counting them as
        // unreadable, and submitting the now-empty week is refused (422).
        let ts_after: Value = request
            .get("/api/timesheets?week=2026-W41")
            .add_header(alice.0.clone(), alice.1.clone())
            .await
            .json();
        assert_eq!(ts_after["omitted_unreadable"], 0, "{ts_after}");
        assert!(ts_after["grid"]["total"].is_null(), "{ts_after}");
        assert!(
            ts_after["grid"]["rows"].as_array().unwrap().is_empty(),
            "{ts_after}"
        );
        request
            .post("/api/timesheets/submit")
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({ "week": "2026-W41" }))
            .await
            .assert_status_unprocessable_entity();

        // Check 5: Dependencies omit edges touching a soft-deleted plan (not shown as restricted).
        let deps_after: Value = request
            .get("/api/dependencies")
            .add_header(admin.0.clone(), admin.1.clone())
            .await
            .json();
        assert!(
            deps_after.as_array().unwrap().is_empty(),
            "deleted plan's dependency edge must not leak: {deps_after}"
        );
    })
    .await;
}
