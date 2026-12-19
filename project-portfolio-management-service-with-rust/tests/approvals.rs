//! Approval requests (PL-1), end to end over the real router with real PASETO
//! identities: only the named approver decides, a decision is final, a
//! rejection must say why, only the requester withdraws.
//!
//! Its **own process** (`own_process!`), for the same reason `enforcement.rs` is:
//! the auth posture (`require_auth`) and the ABAC policy are process-wide
//! `OnceLock`s, read once — sharing a process with the `tests/requests/`
//! suites would race whichever test happens to boot the app first.
//!
//! `#[ignore]`d — boots the app, so it needs PostgreSQL via
//! `DB_URL`. Run with
//! `cargo test --test main approvals:: -- --ignored`.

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
use sha2::{Digest, Sha256};
use uuid::Uuid;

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
fn mint(kid: &str, sub: &str) -> String {
    let iat: i64 = 1_700_000_000;
    let payload = json!({
        "sub": sub,
        "email": format!("{sub}@example.com"), "name": sub,
        "iss": ISSUER, "aud": AUDIENCE,
        "exp": iat + 10_000_000_000_i64, "iat": iat,
        "sid": "test-sid", "attrs": {},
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
const CAROL: &str = "3f2c6b7e-0000-4000-8000-00000000000c";

/// PL-1 acceptance.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main approvals:: -- --ignored`"]
async fn only_the_named_approver_decides_and_a_decision_is_final() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    // SAFETY: `own_process!` runs this test alone in its process, so no other test races the
    // process-wide verifier `OnceLock` it sets.
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS", keys.to_string());
    }
    let (ak, av) = auth_header(&mint(&kid, ALICE));
    let (bk, bv) = auth_header(&mint(&kid, BOB));
    let (ck, cv) = auth_header(&mint(&kid, CAROL));

    request::<App, _, _>(|request, _ctx| async move {
        let plan: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Apollo" }))
            .await
            .json();
        let p = plan["pid"].as_str().expect("plan pid").to_string();
        let line: Value = request
            .post(&format!("/api/plans/{p}/budget-lines"))
            .json(&json!({ "category": "capex", "description": "rig", "currency": "GBP", "planned_minor": 1000 }))
            .await
            .json();
        let bl = line["pid"].as_str().expect("budget line pid").to_string();
        let ask = |kind: &str, subject: &str| {
            let (request, ak, av) = (&request, ak.clone(), av.clone());
            let body = json!({ "subject_kind": kind, "subject_pid": subject,
                               "approver_ref": format!("person:{BOB}"), "message": "please" });
            async move {
                request.post("/api/approvals").add_header(ak, av).json(&body).await
            }
        };
        let inbox = |k: axum::http::HeaderName, v: axum::http::HeaderValue| {
            let request = &request;
            async move {
                let r: Value = request.get("/api/me/inbox?tz=UTC").add_header(k, v).await.json();
                r["items"].as_array().expect("items").len()
            }
        };

        // A budget line is a valid subject; the approver is notified.
        let r1: Value = ask("budget_line", &bl).await.json();
        let r1 = r1["pid"].as_str().expect("request pid").to_string();
        assert_eq!(inbox(bk.clone(), bv.clone()).await, 1);

        // Bad subject kind, unknown subject and a bad approver are refused.
        assert_eq!(ask("nope", &bl).await.status_code(), 422);
        assert_eq!(ask("budget_line", "3f2c6b7e-0000-4000-8000-000000000bad").await.status_code(), 404);
        assert_eq!(
            request
                .post("/api/approvals")
                .add_header(ak.clone(), av.clone())
                .json(&json!({ "subject_kind": "plan", "subject_pid": p, "approver_ref": "bob" }))
                .await
                .status_code(),
            422
        );
        assert_eq!(request.post("/api/approvals").json(&json!({})).await.status_code(), 401);

        // Someone who is not the named approver cannot decide.
        let decide = |k: axum::http::HeaderName, v: axum::http::HeaderValue, id: String, body: Value| {
            let request = &request;
            async move {
                request
                    .post(&format!("/api/approvals/{id}/decide"))
                    .add_header(k, v)
                    .json(&body)
                    .await
            }
        };
        assert_eq!(
            decide(ck.clone(), cv.clone(), r1.clone(), json!({ "decision": "approved" })).await.status_code(),
            403
        );
        // A rejection must say why; the approver may not decide with an unknown verb.
        assert_eq!(
            decide(bk.clone(), bv.clone(), r1.clone(), json!({ "decision": "rejected" })).await.status_code(),
            422
        );
        assert_eq!(
            decide(bk.clone(), bv.clone(), r1.clone(), json!({ "decision": "maybe" })).await.status_code(),
            422
        );
        // Still pending after the refusals.
        let pending: Value = request
            .get("/api/approvals?mine=approver&status=pending")
            .add_header(bk.clone(), bv.clone())
            .await
            .json();
        assert_eq!(pending.as_array().unwrap().len(), 1);

        // The named approver rejects with a comment; the requester is told.
        let done: Value = decide(
            bk.clone(), bv.clone(), r1.clone(),
            json!({ "decision": "rejected", "comment": "over budget" }),
        )
        .await
        .json();
        assert_eq!(done["status"], "rejected");
        assert_eq!(done["decision_comment"], "over budget");
        assert_eq!(inbox(ak.clone(), av.clone()).await, 1, "the requester learns the outcome");

        // A decision is final; a decided request cannot be withdrawn.
        assert_eq!(
            decide(bk.clone(), bv.clone(), r1.clone(), json!({ "decision": "approved" })).await.status_code(),
            409
        );
        assert_eq!(
            request
                .post(&format!("/api/approvals/{r1}/withdraw"))
                .add_header(ak.clone(), av.clone())
                .await
                .status_code(),
            409
        );

        // Withdrawal: only the requester, only while pending, and no decision is written.
        let r2: Value = ask("plan", &p).await.json();
        let r2 = r2["pid"].as_str().expect("request pid").to_string();
        assert_eq!(
            request
                .post(&format!("/api/approvals/{r2}/withdraw"))
                .add_header(bk.clone(), bv.clone())
                .await
                .status_code(),
            403,
            "the approver is not the requester"
        );
        let w: Value = request
            .post(&format!("/api/approvals/{r2}/withdraw"))
            .add_header(ak.clone(), av.clone())
            .await
            .json();
        assert_eq!(w["status"], "withdrawn");
        assert!(w["decided_by"].is_null(), "withdrawing writes no decision");
        assert_eq!(
            decide(bk.clone(), bv.clone(), r2, json!({ "decision": "approved" })).await.status_code(),
            409,
            "a withdrawn request cannot be decided"
        );

        // Listing by subject.
        let by_subject: Value = request
            .get(&format!("/api/approvals?subject_kind=budget_line&subject_pid={bl}"))
            .add_header(ak, av)
            .await
            .json();
        assert_eq!(by_subject.as_array().unwrap().len(), 1);
    })
    .await;
}

/// OF-4 step 1: what waits and where, with a wait withheld where it would be one person's.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main approvals:: -- --ignored`"]
async fn waits_are_shown_by_step_and_never_by_person() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    // SAFETY: `own_process!` runs this test alone in its process, so no other test races the
    // process-wide verifier `OnceLock` it sets.
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS", keys.to_string());
    }
    let (ak, av) = auth_header(&mint(&kid, ALICE));
    let (bk, bv) = auth_header(&mint(&kid, BOB));

    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let post = async |path: &str, who: (&axum::http::HeaderName, &axum::http::HeaderValue), body: Value| -> Value {
            let answer = request.post(path).add_header(who.0.clone(), who.1.clone()).json(&body).await;
            assert_eq!(answer.status_code(), 200, "{path}: {}", answer.text());
            answer.json()
        };
        let read = async || -> Value {
            let answer = request
                .get("/api/approval-waits")
                .add_header(ak.clone(), av.clone())
                .await;
            assert_eq!(answer.status_code(), 200, "{}", answer.text());
            answer.json()
        };
        let plan = post("/api/plans", (&ak, &av), json!({ "name": "Apollo" })).await;
        let process = post("/api/processes", (&ak, &av), json!({ "name": "Sign-off", "steps": [
            { "kind": "approve", "person_ref": format!("person:{BOB}"), "title": "Finance" },
            { "kind": "todo", "person_ref": format!("person:{BOB}"), "title": "File it" },
            { "kind": "approve", "person_ref": format!("person:{CAROL}"), "title": "Board" },
        ] })).await;
        let start = format!("/api/processes/{}/start", process["pid"].as_str().unwrap());
        post(&start, (&ak, &av), json!({ "subject_kind": "plan", "subject_pid": plan["pid"] })).await;

        // Waiting on the first step: listed by the step, in no median, and nobody named.
        let open = read().await;
        assert_eq!(open["waiting_total"], 1, "{open}");
        assert_eq!(open["waiting"][0]["step"], "Finance");
        assert_eq!(open["waiting"][0]["step_index"], 0);
        assert_eq!(open["waiting"][0]["process_pid"], process["pid"]);
        assert!(open["processes"][0]["usual_days"].is_null(), "an open step is not a wait of zero");
        assert!(open["processes"][0]["steps"].is_null(), "{open}");
        assert_eq!(open["processes"][0]["approval_steps"], 2, "a to-do is not an approval");
        assert_eq!(open["days"], "calendar");

        // Every kind of record that can be asked about and made here waits beside it.
        let p = plan["pid"].as_str().unwrap().to_string();
        let mut kinds = vec![("plan", plan.clone())];
        for (kind, path, body) in [
            ("task", format!("/api/plans/{p}/tasks"), json!({ "title": "T" })),
            ("risk", format!("/api/plans/{p}/risks"), json!({ "title": "R", "probability": 2, "impact": 2 })),
            ("budget_line", format!("/api/plans/{p}/budget-lines"),
             json!({ "category": "capex", "description": "rig", "currency": "GBP", "planned_minor": 1000 })),
            ("idea", "/api/ideas".to_string(), json!({ "title": "I" })),
            ("proposal", "/api/proposals".to_string(), json!({ "title": "P", "kind_target": "Project" })),
        ] {
            kinds.push((kind, post(&path, (&ak, &av), body).await));
        }
        for (kind, subject) in &kinds {
            post("/api/approvals", (&ak, &av), json!({ "subject_kind": kind, "subject_pid": subject["pid"],
                "approver_ref": format!("person:{BOB}") })).await;
        }
        let asked = read().await;
        assert_eq!(asked["waiting_total"], 1 + kinds.len(), "{asked}");
        for (kind, subject) in &kinds {
            let row = asked["waiting"].as_array().unwrap().iter().find(|w| w["subject_kind"] == *kind && w["step"].is_null());
            assert_eq!(row.expect("listed")["subject_pid"], subject["pid"], "{kind}");
        }

        // A decision of this month is in no figure yet, so nobody can look for one day's.
        let first = open["waiting"][0]["pid"].as_str().unwrap().to_string();
        post(&format!("/api/approvals/{first}/decide"), (&bk, &bv), json!({ "decision": "approved" })).await;
        let execution: Uuid = sqlx::query_scalar("SELECT pid FROM process_executions").fetch_one(db).await.unwrap();
        // So many days' wait for each person, decided on one day of last month.
        let decided = async |step: Option<&str>, waits: &[(&str, i32)]| {
            for (who, days) in waits {
                sqlx::query(
                    "INSERT INTO approval_requests (pid, subject_kind, subject_pid, requested_by, approver_ref, status,
                         message, process_execution_pid, process_step, decided_by, created_at, decided_at)
                     SELECT gen_random_uuid(), 'plan', $1::uuid, 'a', 'person:x', 'approved', $2::text,
                         CASE WHEN $2 IS NOT NULL THEN $3 END, CASE WHEN $2 IS NOT NULL THEN 0 END, $4,
                         at - interval '1 day' * $5, at
                       FROM (SELECT date_trunc('month', now()) - interval '10 days' AS at) x",
                )
                .bind(&p)
                .bind(step)
                .bind(execution)
                .bind(who)
                .bind(days)
                .execute(db)
                .await
                .unwrap();
            }
        };
        let figures = |v: &Value| (v["processes"][0]["usual_days"].clone(), v["processes"][0]["steps"].clone(), v["one_off"].clone());
        decided(None, &[("p1", 2), ("p2", 4), ("p3", 6), ("p4", 8)]).await;
        decided(Some("Finance"), &[("p1", 2), ("p2", 4), ("p3", 6), ("p4", 8)]).await;
        let few = read().await;
        assert_eq!(figures(&few), (Value::Null, Value::Null, json!([])), "four are too few, and nothing says that there are four: {few}");
        // The fifth, and more by one of them, who counts once all the same.
        decided(None, &[("p5", 10), ("p1", 2), ("p1", 2), ("p1", 2)]).await;
        decided(Some("Finance"), &[("p5", 10), ("p1", 2), ("p1", 2), ("p1", 2)]).await;
        assert_eq!(
            figures(&read().await),
            (json!(6), json!([{ "step": "Finance", "usual_days": 6 }]), json!([{ "subject_kind": "plan", "usual_days": 6 }]))
        );
        // One person's step: it is not shown, and nor is the other, from which it could be had by subtraction.
        decided(Some("Board"), &[("p9", 40)]).await;
        let many = read().await;
        assert_eq!(figures(&many).0, 7, "{many}");
        assert_eq!(figures(&many).1, Value::Null, "{many}");
        for named in [BOB, CAROL, "person:", "p9"] {
            assert!(!many.to_string().contains(named), "{named} is in {many}");
        }
        assert_eq!(request.get("/api/approval-waits").await.status_code(), 401);

        // A process that one person decided in, with nothing open, is not there at all.
        sqlx::query("DELETE FROM approval_requests WHERE message = 'Finance' OR status = 'pending'").execute(db).await.unwrap();
        assert_eq!(read().await["processes"], json!([]));
    })
    .await;
}

/// AU-116: nobody is asked to approve what is in a deleted plan, and what was decided stays on the record.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main approvals:: -- --ignored`"]
async fn an_open_request_goes_with_its_plan() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    // SAFETY: `own_process!` runs this test alone in its process, so no other test races the
    // process-wide verifier `OnceLock` it sets.
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS", keys.to_string());
    }
    let (ak, av) = auth_header(&mint(&kid, ALICE));
    let (bk, bv) = auth_header(&mint(&kid, BOB));
    request::<App, _, _>(|request, _ctx| async move {
        let alice = async |path: &str, body: Value| {
            request.post(path).add_header(ak.clone(), av.clone()).json(&body).await
        };
        let decide = async |pid: &Value| {
            request
                .post(&format!("/api/approvals/{}/decide", pid.as_str().unwrap()))
                .add_header(bk.clone(), bv.clone())
                .json(&json!({ "decision": "approved" }))
                .await
                .status_code()
                .as_u16()
        };
        let ask = |kind: &str, pid: &Value| {
            json!({ "subject_kind": kind, "subject_pid": pid, "approver_ref": format!("person:{BOB}") })
        };
        let plan: Value = alice("/api/plans", json!({ "name": "Apollo" })).await.json();
        let idea: Value = alice("/api/ideas", json!({ "title": "Of no plan" })).await.json();
        let path = format!("/api/plans/{}", plan["pid"].as_str().unwrap());
        let task: Value = alice(&format!("{path}/tasks"), json!({ "title": "T" })).await.json();
        let mut asked = Vec::new();
        for (kind, record) in [("plan", &plan), ("plan", &plan), ("task", &task), ("idea", &idea)] {
            let made: Value = alice("/api/approvals", ask(kind, &record["pid"])).await.json();
            asked.push(made["pid"].clone());
        }
        assert_eq!(decide(&asked[0]).await, 200);
        request
            .delete(&path)
            .add_header(ak.clone(), av.clone())
            .await
            .assert_status_ok();

        for (who, key, value) in [("approver", &bk, &bv), ("requester", &ak, &av)] {
            let listed: Value = request
                .get(&format!("/api/approvals?mine={who}"))
                .add_header(key.clone(), value.clone())
                .await
                .json();
            let mut left: Vec<&Value> = listed.as_array().unwrap().iter().map(|r| &r["pid"]).collect();
            left.reverse();
            assert_eq!(left, [&asked[0], &asked[3]], "{who}: the decided one, and the one of no plan");
        }
        // The task itself is live, though its plan is not.
        for pid in &asked[1..3] {
            assert_eq!(decide(pid).await, 404);
        }
        assert_eq!(alice("/api/approvals", ask("task", &task["pid"])).await.status_code(), 404);
        assert_eq!(decide(&asked[3]).await, 200);
    })
    .await;
}

/// AU-116: no path asks somebody to approve what is gone, and a process that gets there fails and says why.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main approvals:: -- --ignored`"]
async fn nobody_is_asked_about_what_was_deleted() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    // SAFETY: `own_process!` runs this test alone in its process, so no other test races the
    // process-wide verifier `OnceLock` it sets.
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS", keys.to_string());
        std::env::set_var("DB_MAX_CONNECTIONS", "8");
    }
    let (ak, av) = auth_header(&mint(&kid, ALICE));
    let (bk, bv) = auth_header(&mint(&kid, BOB));
    request::<App, _, _>(|request, ctx| async move {
        let alice = async |path: &str, body: Value| {
            request
                .post(path)
                .add_header(ak.clone(), av.clone())
                .json(&body)
                .await
        };
        let made = async |path: &str, body: Value| -> Value {
            let answer = alice(path, body).await;
            assert_eq!(answer.status_code(), 200, "{path}: {}", answer.text());
            answer.json()
        };
        let text = |v: &Value| v.as_str().unwrap().to_string();
        let approver = format!("person:{BOB}");
        let gone = text(&made("/api/plans", json!({ "name": "Gone" })).await["pid"]);
        let kept = text(&made("/api/plans", json!({ "name": "Kept" })).await["pid"]);
        let task =
            made(&format!("/api/plans/{gone}/tasks"), json!({ "title": "T" })).await["pid"].clone();
        let dropped =
            text(&made(&format!("/api/plans/{kept}/tasks"), json!({ "title": "D" })).await["pid"]);
        let document = |title: &str| json!({ "title": title, "plan_pid": gone, "body": "Text" });
        let late = text(&made("/api/documents", document("Late")).await["pid"]);
        let early = text(&made("/api/documents", document("Early")).await["pid"]);
        let submit = async |doc: &str| {
            alice(
                &format!("/api/documents/{doc}/versions/1/submit"),
                json!({ "approver_ref": approver }),
            )
            .await
        };
        submit(&early).await.assert_status_ok();
        let todo =
            json!({ "kind": "todo", "person_ref": format!("person:{ALICE}"), "title": "Prepare" });
        let approve = json!({ "kind": "approve", "person_ref": approver, "title": "Sign" });
        let process = made(
            "/api/processes",
            json!({ "name": "P", "steps": [todo, approve] }),
        )
        .await;
        let start = format!("/api/processes/{}/start", text(&process["pid"]));
        let on_task = json!({ "subject_kind": "task", "subject_pid": task });
        let running = text(&made(&start, on_task.clone()).await["pid"]);
        made(
            "/api/approvals",
            json!({ "subject_kind": "task", "subject_pid": dropped, "approver_ref": approver }),
        )
        .await;

        for path in [
            format!("/api/plans/{gone}"),
            format!("/api/plans/{kept}/tasks/{dropped}"),
        ] {
            let deleted = request
                .delete(&path)
                .add_header(ak.clone(), av.clone())
                .await;
            assert_eq!(deleted.status_code(), 200, "{path}: {}", deleted.text());
        }
        // The request about the early document and the one about the deleted task of a live plan are both gone.
        let asked: Value = request
            .get("/api/approvals?mine=approver")
            .add_header(bk.clone(), bv.clone())
            .await
            .json();
        assert_eq!(asked, json!([]));
        assert_eq!(alice(&start, on_task).await.status_code(), 404);
        assert_eq!(submit(&late).await.status_code(), 404);

        let done = made(
            &format!("/api/process-executions/{running}/steps/0/complete"),
            json!({}),
        )
        .await;
        assert_eq!(
            (&done["status"], &done["note"]),
            (
                &json!("failed"),
                &json!("the record, or its plan, was deleted")
            )
        );
        let states: Vec<&str> = done["steps"].as_array().unwrap().iter().map(|s| s["state"].as_str().unwrap()).collect();
        assert_eq!(states, ["completed", "skipped"]);
        assert!(done["log"].as_array().unwrap().iter().any(|l| l["event"] == "execution_failed"));
        let asked: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM approval_requests")
            .fetch_one(project_portfolio_management::db::pool(&ctx))
            .await
            .unwrap();
        assert_eq!(asked, 2, "only the two made while the records were there");

        // A decision made while its task is moved out of a plan that is being deleted: the plan the task is in now decides.
        for (target, expected) in [(&kept, 200), (&gone, 404)] {
            let from = text(&made("/api/plans", json!({ "name": "From" })).await["pid"]);
            let moved = made(&format!("/api/plans/{from}/tasks"), json!({ "title": target })).await["pid"].clone();
            let asked = made("/api/approvals", json!({ "subject_kind": "task", "subject_pid": moved, "approver_ref": approver })).await;
            let decide = format!("/api/approvals/{}/decide", text(&asked["pid"]));
            let decided = crate::onboarding_races::after_change(
                &ctx,
                "WITH task AS (UPDATE tasks SET plan_pid = title::uuid WHERE pid = $1::uuid)
                 UPDATE plans SET deleted_at = now() WHERE pid = (SELECT plan_pid FROM tasks WHERE pid = $1::uuid)",
                moved.as_str().unwrap(),
                async {
                    let answer = request.post(&decide).add_header(bk.clone(), bv.clone())
                        .json(&json!({ "decision": "approved" })).await;
                    answer.status_code().as_u16()
                },
            )
            .await;
            assert_eq!(decided, expected);
        }

        // A decision made while the plan is being deleted waits for that, and then finds nothing to decide.
        let last = made(&format!("/api/plans/{kept}/tasks"), json!({ "title": "Last" })).await["pid"].clone();
        let asked = made("/api/approvals", json!({ "subject_kind": "task", "subject_pid": last, "approver_ref": approver })).await;
        let decide = format!("/api/approvals/{}/decide", text(&asked["pid"]));
        let decided = crate::onboarding_races::after_change(
            &ctx,
            "UPDATE plans SET deleted_at = now() WHERE pid = $1::uuid",
            &kept,
            async {
                let answer = request.post(&decide).add_header(bk.clone(), bv.clone())
                    .json(&json!({ "decision": "approved" })).await;
                answer.status_code().as_u16()
            },
        )
        .await;
        assert_eq!(decided, 404);
        let open: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM approval_requests WHERE status = 'pending' AND subject_pid = $1::text::uuid")
            .bind(last.as_str())
            .fetch_one(project_portfolio_management::db::pool(&ctx))
            .await
            .unwrap();
        assert_eq!(open, 1);
    })
    .await;
}
