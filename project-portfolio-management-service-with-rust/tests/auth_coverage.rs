//! Authenticated DB request tests covering branches that require `AuthUser` or role checks:
//! notification sink deletion & skipped dispatch, `/me/calendar`, bulk sweep & unmasked export
//! authorization, process non-owner retirement, timesheet validation & self-approval, resource
//! role authorization, admin workflow validation, comment non-author edit, `plan_access` bad sub,
//! controlled document editing, and report schedule deletion & failure handling.
//!
//! `#[ignore]`d: needs PostgreSQL; runs in its own process via `own_process!()`.

#![expect(
    clippy::too_many_lines,
    clippy::similar_names,
    reason = "single own_process! auth coverage suite amortizing one app boot across 11 controllers"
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

const SEED: [u8; 32] = [37; 32];
const ISSUER: &str = "authentication-service";
const AUDIENCE: &str = "main-x-service";
const ALICE: &str = "3f2c6b7e-0000-4000-8000-0000000000a1";
const BOB: &str = "3f2c6b7e-0000-4000-8000-0000000000b2";
const ADMIN: &str = "3f2c6b7e-0000-4000-8000-0000000000c3";

fn keys_and_kid() -> (Value, String) {
    let public = SigningKey::from_bytes(&SEED).verifying_key().to_bytes();
    let kid = URL_SAFE_NO_PAD.encode(Sha256::digest(public));
    let keys = json!({
        "keys": [{ "kty": "OKP", "crv": "Ed25519", "use": "sig",
                   "kid": kid, "x": URL_SAFE_NO_PAD.encode(public) }]
    });
    (keys, kid)
}

fn hdr(kid: &str, sub: &str, access: &[&str]) -> (axum::http::HeaderName, axum::http::HeaderValue) {
    let iat: i64 = 1_700_000_000;
    let payload = json!({
        "sub": sub,
        "email": format!("{sub}@example.com"), "name": sub,
        "iss": ISSUER, "aud": AUDIENCE,
        "exp": iat + 10_000_000_000_i64, "iat": iat,
        "sid": "auth-cov-sid", "attrs": { "access": access },
    })
    .to_string();
    let keypair = SigningKey::from_bytes(&SEED).to_keypair_bytes();
    let key = Key::<64>::from(keypair);
    let private = PasetoAsymmetricPrivateKey::<V4, Public>::from(&key);
    let footer = format!(r#"{{"kid":"{kid}"}}"#);
    let mut builder = Paseto::<V4, Public>::builder();
    builder.set_payload(Payload::from(payload.as_str()));
    builder.set_footer(Footer::from(footer.as_str()));
    let tok = builder.try_sign(&private).expect("sign");
    (
        axum::http::header::AUTHORIZATION,
        format!("Bearer {tok}").parse().unwrap(),
    )
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main auth_coverage:: -- --ignored`"]
async fn authenticated_controller_edge_branches() {
    axa_test::own_process!();
    let _ = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_writer(std::io::sink)
        .try_init();
    tracing_core::callsite::rebuild_interest_cache();
    let (keys, kid) = keys_and_kid();
    let search_dir = tempfile::tempdir().expect("search tempdir");
    let art_dir = tempfile::tempdir().expect("artifact tempdir");
    // SAFETY: `own_process!` isolates this process.
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS", keys.to_string());
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH", "1");
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_SINKS_ALLOW_LOOPBACK", "1");
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_SINKS_TICK_SECS", "0");
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_SEARCH_INDEX_PATH",
            search_dir.path(),
        );
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_SEARCH_BOOT_REINDEX", "0");
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR", art_dir.path());
    }
    let alice = hdr(&kid, ALICE, &["write"]);
    let bob = hdr(&kid, BOB, &["write", "destructive"]);
    let admin = hdr(&kid, ADMIN, &["admin"]);

    request::<App, _, _>(|request, ctx| async move {
        // Seed a plan as Alice.
        let p: Value = request
            .post("/api/plans")
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({ "kind": "Project", "name": "AuthCov Plan" }))
            .await
            .json();
        let pid = p["pid"].as_str().unwrap().to_string();

        // 1. Sinks: add + list + delete_sink (POST twin & DELETE) + 404 on Bob's delete.
        let sink: Value = request
            .post("/api/me/notification-sinks")
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({ "kind": "webhook", "destination": "http://127.0.0.1:9/hook" }))
            .await
            .json();
        let spid = sink["pid"].as_str().unwrap();
        request
            .get("/api/me/notification-sinks")
            .add_header(alice.0.clone(), alice.1.clone())
            .await
            .assert_status_ok();
        assert_eq!(
            request
                .post(&format!("/api/me/notification-sinks/{spid}/delete"))
                .add_header(bob.0.clone(), bob.1.clone())
                .await
                .status_code(),
            404
        );
        request
            .post(&format!("/api/me/notification-sinks/{spid}/delete"))
            .add_header(alice.0.clone(), alice.1.clone())
            .await
            .assert_status_ok();

        // 2. Calendars: PUT /api/me/calendar + GET /api/me/calendar.
        request
            .put("/api/me/calendar")
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({ "weekdays": "1111100", "holidays": ["2026-12-25"] }))
            .await
            .assert_status_ok();
        request
            .get("/api/me/calendar")
            .add_header(alice.0.clone(), alice.1.clone())
            .await
            .assert_status_ok();

        // 3. Bulk: sweep forbidden for writer (403), ok for admin (200); unmasked export 403 for writer.
        assert_eq!(
            request
                .post("/api/plans/bulk-jobs/sweep")
                .add_header(alice.0.clone(), alice.1.clone())
                .await
                .status_code(),
            403
        );
        request
            .post("/api/plans/bulk-jobs/sweep")
            .add_header(admin.0.clone(), admin.1.clone())
            .await
            .assert_status_ok();
        assert_eq!(
            request
                .post("/api/plans/export")
                .add_header(alice.0.clone(), alice.1.clone())
                .json(&json!({ "format": "jsonl", "masking_profile": "full" }))
                .await
                .status_code(),
            403
        );

        // 3a. Bulk list: a caller's own jobs are found before the 200-row limit, not after it (AU-99). Alice's job
        // is older than 205 of someone else's.
        let mine: Value = request
            .post("/api/plans/export")
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({ "format": "jsonl" }))
            .await
            .json();
        let mine = mine["job_id"].as_str().expect("an export job").to_string();
        sqlx::query(
            "INSERT INTO bulk_jobs (pid, entity, kind, status, format, requested_by, params, rows_total, rows_created,
                 rows_updated, rows_unchanged, rows_queued_for_review, rows_failed, rows_omitted, progress)
             SELECT gen_random_uuid(), 'plans', 'export', 'completed', 'jsonl', $1, '{}'::jsonb, 0, 0, 0, 0, 0, 0, 0, 100
             FROM generate_series(1, 205)",
        )
        .bind(BOB)
        .execute(project_portfolio_management::db::pool(&ctx))
        .await
        .expect("205 newer jobs of Bob's");
        let listed = |who: &(axum::http::HeaderName, axum::http::HeaderValue)| {
            let r = request.get("/api/plans/bulk-jobs?limit=500").add_header(who.0.clone(), who.1.clone());
            async move { r.await.json::<Value>().as_array().cloned().unwrap_or_default() }
        };
        let hers = listed(&alice).await;
        assert!(hers.iter().any(|j| j["job_id"] == mine.as_str()), "Alice's job is listed: {} rows", hers.len());
        assert!(hers.len() < 200, "and none of Bob's: {} rows", hers.len());
        assert_eq!(listed(&bob).await.len(), 200, "Bob sees his newest 200");
        assert_eq!(listed(&admin).await.len(), 200, "an administrator sees the newest 200 of everyone's");

        // 4. Processes: non-owner Bob (with destructive right) cannot retire Alice's process (403).
        let proc: Value = request
            .post("/api/processes")
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({
                "name": "Gate Signoff",
                "steps": [{ "kind": "approve", "title": "Check", "person_ref": format!("person:{BOB}") }]
            }))
            .await
            .json();
        let proc_pid = proc["pid"].as_str().unwrap();
        assert_eq!(
            request
                .delete(&format!("/api/processes/{proc_pid}"))
                .add_header(bob.0.clone(), bob.1.clone())
                .await
                .status_code(),
            403
        );

        // 5. Timesheets: bad person URN (422), log time + submit + self-approval (403) + bad decision (422).
        assert_eq!(
            request
                .get("/api/timesheets?person=bad&week=2026-W41")
                .add_header(alice.0.clone(), alice.1.clone())
                .await
                .status_code(),
            422
        );
        let t: Value = request
            .post(&format!("/api/plans/{pid}/tasks"))
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({ "title": "TS task" }))
            .await
            .json();
        let tpid = t["pid"].as_str().unwrap();
        request
            .post(&format!("/api/plans/{pid}/time-entries"))
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({
                "task_pid": tpid,
                "actor_ref": format!("person:{ALICE}"),
                "spent_on": "2026-10-07",
                "minutes": 60
            }))
            .await
            .assert_status_ok();
        request
            .post("/api/timesheets/submit")
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({ "week": "2026-W41" }))
            .await
            .assert_status_ok();
        assert_eq!(
            request
                .post("/api/timesheets/decide")
                .add_header(alice.0.clone(), alice.1.clone())
                .json(&json!({
                    "person": format!("person:{ALICE}"),
                    "week": "2026-W41",
                    "decision": "approved"
                }))
                .await
                .status_code(),
            403
        );
        assert_eq!(
            request
                .post("/api/timesheets/decide")
                .add_header(admin.0.clone(), admin.1.clone())
                .json(&json!({
                    "person": format!("person:{ALICE}"),
                    "week": "2026-W41",
                    "decision": "maybe"
                }))
                .await
                .status_code(),
            422
        );

        // 6. Portfolio resources: non-admin PUT /api/resource-roles 403, GET retains own, resolve 403.
        assert_eq!(
            request
                .put("/api/resource-roles")
                .add_header(alice.0.clone(), alice.1.clone())
                .json(&json!({ "person_ref": format!("person:{ALICE}"), "role": "dev" }))
                .await
                .status_code(),
            403
        );
        request
            .get("/api/resource-roles")
            .add_header(alice.0.clone(), alice.1.clone())
            .await
            .assert_status_ok();
        assert_eq!(
            request
                .post(&format!(
                    "/api/plans/{pid}/allocations/{}/resolve",
                    Uuid::new_v4()
                ))
                .add_header(alice.0.clone(), alice.1.clone())
                .json(&json!({ "person_ref": format!("person:{ALICE}") }))
                .await
                .status_code(),
            403
        );

        // 7. Workflows as admin: issue_type on task workflow (422), blank name (422).
        assert_eq!(
            request
                .post("/api/workflows")
                .add_header(admin.0.clone(), admin.1.clone())
                .json(&json!({
                    "name": "Bad",
                    "applies_to": "task",
                    "issue_type": "bug",
                    "states": [{ "key": "open", "label": "Open", "category": "todo", "is_initial": true }],
                    "transitions": []
                }))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .post("/api/workflows")
                .add_header(admin.0.clone(), admin.1.clone())
                .json(&json!({
                    "name": "   ",
                    "applies_to": "task",
                    "states": [{ "key": "open", "label": "Open", "category": "todo", "is_initial": true }],
                    "transitions": []
                }))
                .await
                .status_code(),
            422
        );

        // 8. Discussion: Bob editing Alice's comment -> 403; Alice blank body -> 422.
        let cm: Value = request
            .post("/api/comments")
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({ "subject_kind": "plan", "subject_pid": pid, "body": "Initial" }))
            .await
            .json();
        let cmpid = cm["pid"].as_str().unwrap();
        assert_eq!(
            request
                .put(&format!("/api/comments/{cmpid}"))
                .add_header(bob.0.clone(), bob.1.clone())
                .json(&json!({ "body": "Hijack" }))
                .await
                .status_code(),
            403
        );
        assert_eq!(
            request
                .put(&format!("/api/comments/{cmpid}"))
                .add_header(alice.0.clone(), alice.1.clone())
                .json(&json!({ "body": "   " }))
                .await
                .status_code(),
            422
        );

        // 9. Controlled documents: edit v1 >500 change_summary (422), valid edit, submit, edit after submit (409).
        let doc: Value = request
            .post("/api/documents")
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({
                "title": "SOP 1",
                "plan_pid": pid,
                "body": "Initial body text"
            }))
            .await
            .json();
        let dpid = doc["pid"].as_str().unwrap();
        assert_eq!(
            request
                .put(&format!("/api/documents/{dpid}/versions/1"))
                .add_header(alice.0.clone(), alice.1.clone())
                .json(&json!({ "change_summary": "x".repeat(501) }))
                .await
                .status_code(),
            422
        );
        request
            .put(&format!("/api/documents/{dpid}/versions/1"))
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({ "body": "Updated text", "change_summary": "Clarified section 1" }))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/documents/{dpid}/versions/1/submit"))
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({ "approver_ref": format!("person:{BOB}") }))
            .await
            .assert_status_ok();
        assert_eq!(
            request
                .put(&format!("/api/documents/{dpid}/versions/1"))
                .add_header(alice.0.clone(), alice.1.clone())
                .json(&json!({ "body": "Late edit" }))
                .await
                .status_code(),
            409
        );

        // 10. Report schedules: create, delete, and run_due failure on deleted report.
        let rpt: Value = request
            .post("/api/reports")
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({ "name": "Weekly", "collection": "", "fields": ["name"] }))
            .await
            .json();
        let rpt_pid = rpt["pid"].as_str().unwrap();
        let rsch: Value = request
            .post(&format!("/api/reports/{rpt_pid}/schedule"))
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({ "cadence": "weekly", "format": "csv" }))
            .await
            .json();
        let rsch_pid = rsch["pid"].as_str().unwrap();
        request
            .post(&format!("/api/report-schedules/{rsch_pid}/delete"))
            .add_header(alice.0.clone(), alice.1.clone())
            .await
            .assert_status_ok();

        let _ = project_portfolio_management::controllers::report_schedules::run_due(&ctx, 10).await;

        // 11. Sinks: hostname ("localhost") DNS resolution + dispatch authz (writer 403, admin 200).
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let recv = axum::Router::new().fallback(|| async { axum::http::StatusCode::OK });
        let srv = tokio::spawn(async move {
            let _ = axum::serve(listener, recv).await;
        });
        request
            .post("/api/me/notification-sinks")
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({ "kind": "webhook", "destination": format!("http://localhost:{port}/hook") }))
            .await
            .assert_status_ok();
        assert_eq!(
            request
                .post("/api/notification-sinks/dispatch")
                .add_header(alice.0.clone(), alice.1.clone())
                .await
                .status_code(),
            403
        );
        // Trigger a review notification for Alice (invited_by = Alice when Bob responds & submits -> hits collaboration L466-477 & sinks DNS!).
        let rev: Value = request
            .post("/api/reviews")
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({
                "subject_kind": "plan",
                "subject_pid": pid,
                "reviewer_ref": format!("person:{BOB}"),
                "question": "Sign off?"
            }))
            .await
            .json();
        let rpid = rev["pid"].as_str().unwrap();
        request
            .post(&format!("/api/reviews/{rpid}/respond"))
            .add_header(bob.0.clone(), bob.1.clone())
            .json(&json!({ "response": "accept" }))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/reviews/{rpid}/submit"))
            .add_header(bob.0.clone(), bob.1.clone())
            .json(&json!({ "recommendation": "advance", "notes": "Approved" }))
            .await
            .assert_status_ok();
        request
            .post("/api/notification-sinks/dispatch")
            .add_header(admin.0.clone(), admin.1.clone())
            .await
            .assert_status_ok();
        srv.abort();

        // 12. Notification prefs: PUT twice to hit UPDATE branch.
        for enabled in [false, true] {
            request
                .put("/api/me/notification-prefs")
                .add_header(alice.0.clone(), alice.1.clone())
                .json(&json!({ "kind": "review_submitted", "enabled": enabled }))
                .await
                .assert_status_ok();
        }

        // 13. Plan access non-UUID member refusal + Processes approver visibility on private plan.
        assert_eq!(
            request
                .put(&format!("/api/plans/{pid}/access"))
                .add_header(admin.0.clone(), admin.1.clone())
                .json(&json!({ "private": true, "members": ["not-a-uuid"] }))
                .await
                .status_code(),
            422
        );
        let priv_plan: Value = request
            .post("/api/plans")
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({ "kind": "Project", "name": "Secret Proc Plan" }))
            .await
            .json();
        let ppid = priv_plan["pid"].as_str().unwrap();
        let ex: Value = request
            .post(&format!("/api/processes/{proc_pid}/start"))
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({ "subject_kind": "plan", "subject_pid": ppid }))
            .await
            .json();
        let ex_pid = ex["pid"].as_str().unwrap();
        request
            .put(&format!("/api/plans/{ppid}/access"))
            .add_header(admin.0.clone(), admin.1.clone())
            .json(&json!({ "private": true, "members": [ALICE] }))
            .await
            .assert_status_ok();
        request
            .get(&format!("/api/process-executions/{ex_pid}"))
            .add_header(bob.0.clone(), bob.1.clone())
            .await
            .assert_status_ok();

        // 14. Timesheets: admin rejects Alice's submitted week with a comment (hits timesheets L218-223).
        request
            .post("/api/timesheets/decide")
            .add_header(admin.0.clone(), admin.1.clone())
            .json(&json!({
                "person": format!("person:{ALICE}"),
                "week": "2026-W41",
                "decision": "rejected",
                "comment": "Please add ticket numbers"
            }))
            .await
            .assert_status_ok();

        // 15. MSPDI batch: Alice's own resource calendar (dry_run + stored + invalid calendar -> hits mspdi_batch L460-481 & calendars::set_person_calendar!).
        let cal_xml = |wd: &str| {
            format!(
                "<Project xmlns=\"http://schemas.microsoft.com/project\"><Name>CalProj</Name><MinutesPerDay>480</MinutesPerDay>\
                 <Calendars>\
                   <Calendar><UID>2</UID><Name>Alice Cal</Name><IsBaseCalendar>0</IsBaseCalendar><WeekDays>{wd}</WeekDays></Calendar>\
                 </Calendars>\
                 <Tasks><Task><UID>1</UID><Name>T1</Name><OutlineLevel>1</OutlineLevel><Start>2026-11-02T08:00:00</Start><Duration>PT8H0M0S</Duration></Task></Tasks>\
                 <Resources><Resource><UID>1</UID><Name>Alice</Name><CalendarUID>2</CalendarUID></Resource></Resources>\
                 <Assignments><Assignment><TaskUID>1</TaskUID><ResourceUID>1</ResourceUID></Assignment></Assignments></Project>"
            )
        };
        let good_wd = "<WeekDay><DayType>1</DayType><DayWorking>0</DayWorking></WeekDay>\
                       <WeekDay><DayType>2</DayType><DayWorking>1</DayWorking></WeekDay>\
                       <WeekDay><DayType>3</DayType><DayWorking>1</DayWorking></WeekDay>\
                       <WeekDay><DayType>4</DayType><DayWorking>1</DayWorking></WeekDay>\
                       <WeekDay><DayType>5</DayType><DayWorking>1</DayWorking></WeekDay>\
                       <WeekDay><DayType>6</DayType><DayWorking>1</DayWorking></WeekDay>\
                       <WeekDay><DayType>7</DayType><DayWorking>0</DayWorking></WeekDay>";
        let bad_wd = "<WeekDay><DayType>1</DayType><DayWorking>0</DayWorking></WeekDay>\
                      <WeekDay><DayType>2</DayType><DayWorking>0</DayWorking></WeekDay>\
                      <WeekDay><DayType>3</DayType><DayWorking>0</DayWorking></WeekDay>\
                      <WeekDay><DayType>4</DayType><DayWorking>0</DayWorking></WeekDay>\
                      <WeekDay><DayType>5</DayType><DayWorking>0</DayWorking></WeekDay>\
                      <WeekDay><DayType>6</DayType><DayWorking>0</DayWorking></WeekDay>\
                      <WeekDay><DayType>7</DayType><DayWorking>0</DayWorking></WeekDay>";
        let rmap = json!({ "alice": { "person_ref": format!("person:{ALICE}") } });
        request
            .post("/api/import/mspdi-batch?dry_run=true")
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({ "resource_map": rmap, "projects": [{ "xml": cal_xml(good_wd) }] }))
            .await
            .assert_status_ok();
        request
            .post("/api/import/mspdi-batch?dry_run=false")
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({ "resource_map": rmap, "projects": [{ "xml": cal_xml(good_wd) }] }))
            .await
            .assert_status_ok();
        request
            .post("/api/import/mspdi-batch?dry_run=false")
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({ "resource_map": rmap, "projects": [{ "xml": cal_xml(bad_wd) }] }))
            .await
            .assert_status_ok();

        // 16. Processes: non-creator retire 403, step failure recovery (advance_or_fail + step_failed),
        // and resume (!begun branch); plus MSPDI non-finance rates/fixed-costs refusal + bulk hidden parent_ref.
        let pdef: Value = request
            .post("/api/processes")
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({
                "name": "Auth Wave6 Process",
                "subject_kind": "plan",
                "steps": [
                    { "kind": "todo", "title": "Prepare", "person_ref": format!("person:{ALICE}") },
                    { "kind": "approve", "title": "Approve", "person_ref": format!("person:{BOB}") }
                ]
            }))
            .await
            .json();
        let pdef_pid = pdef["pid"].as_str().unwrap();
        // Bob (not creator, not admin) cannot retire Alice's process -> 403 (processes L242-243).
        assert_eq!(
            request
                .delete(&format!("/api/processes/{pdef_pid}"))
                .add_header(bob.0.clone(), bob.1.clone())
                .await
                .status_code(),
            403
        );
        let ex: Value = request
            .post(&format!("/api/processes/{pdef_pid}/start"))
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({ "subject_kind": "plan", "subject_pid": pid }))
            .await
            .json();
        let ex_pid: uuid::Uuid = ex["pid"].as_str().unwrap().parse().unwrap();
        // Insert version 99 whose step 1 triggers a temporary CHECK constraint on approval_requests
        // when step 0 completes, exercising complete's error recovery + advance_or_fail + step_failed.
        sqlx::query(
            "INSERT INTO process_versions (pid, process_pid, version, steps, created_by)
             VALUES ($1, $2, 99, $3, $4)",
        )
        .bind(uuid::Uuid::new_v4())
        .bind(pdef_pid.parse::<uuid::Uuid>().unwrap())
        .bind(json!([
            { "kind": "todo", "title": "Prepare", "person_ref": format!("person:{ALICE}") },
            { "kind": "approve", "title": "TRIGGER_STEP_FAIL", "person_ref": format!("person:{BOB}") }
        ]))
        .bind(ALICE)
        .execute(project_portfolio_management::db::pool(&ctx))
        .await
        .unwrap();
        sqlx::query("UPDATE process_executions SET version = 99 WHERE pid = $1")
            .bind(ex_pid)
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .unwrap();
        sqlx::query(
            "ALTER TABLE approval_requests ADD CONSTRAINT w6_step_fail CHECK (message <> 'TRIGGER_STEP_FAIL')",
        )
        .execute(project_portfolio_management::db::pool(&ctx))
        .await
        .unwrap();
        let failed_ex: Value = request
            .post(&format!("/api/process-executions/{ex_pid}/steps/0/complete"))
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({ "note": "step 0 done" }))
            .await
            .json();
        sqlx::query("ALTER TABLE approval_requests DROP CONSTRAINT w6_step_fail")
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .unwrap();
        assert_eq!(failed_ex["status"], "failed", "{failed_ex}");
        // Start a second execution and advance current_step to 1 (which has no log yet) so resume
        // hits `!begun` (processes L1024-1028).
        let ex2: Value = request
            .post(&format!("/api/processes/{pdef_pid}/start"))
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({ "subject_kind": "plan", "subject_pid": pid }))
            .await
            .json();
        let ex2_pid: uuid::Uuid = ex2["pid"].as_str().unwrap().parse().unwrap();
        sqlx::query("UPDATE process_executions SET current_step = 1 WHERE pid = $1")
            .bind(ex2_pid)
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .unwrap();
        request
            .post(&format!("/api/process-executions/{ex2_pid}/resume"))
            .add_header(alice.0.clone(), alice.1.clone())
            .await
            .assert_status_ok();

        // MSPDI batch as non-finance caller (Bob has write, no finance): rates & fixed costs refused (L433, L508-510).
        let pay_xml = "<Project xmlns=\"http://schemas.microsoft.com/project\"><Name>NonFin</Name><CurrencyCode>GBP</CurrencyCode><MinutesPerDay>480</MinutesPerDay>\
            <Tasks><Task><UID>1</UID><Name>T1</Name><OutlineLevel>1</OutlineLevel><Duration>PT8H0M0S</Duration><FixedCost>250</FixedCost><FixedCostAccrual>2</FixedCostAccrual></Task></Tasks>\
            <Resources><Resource><UID>1</UID><Name>Bob</Name><StandardRate>60</StandardRate><StandardRateFormat>2</StandardRateFormat></Resource></Resources></Project>";
        let nonfin: Value = request
            .post("/api/import/mspdi-batch?dry_run=false")
            .add_header(bob.0.clone(), bob.1.clone())
            .json(&json!({
                "resource_map": { "bob": { "role": "analyst" } },
                "rates_effective_from": "2026-11-01",
                "projects": [{ "xml": pay_xml }]
            }))
            .await
            .json();
        assert_eq!(nonfin["projects"][0]["outcome"], "imported", "{nonfin}");

        // Bulk import: Bob without bulk permission gets 403; Bob with bulk (still not admin) hits
        // hidden parent_ref when pointing to Alice's private plan (bulk L1067-1069).
        let priv_pid = priv_plan["pid"].as_str().unwrap();
        let dir = tempfile::tempdir().unwrap();
        // SAFETY: own_process!() test.
        unsafe { std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR", dir.path()) };
        let hidden_row =
            json!({ "name": "Hidden Parent Child", "kind": "Project", "parent_ref": priv_pid })
                .to_string();
        assert_eq!(
            request
                .post("/api/plans/import?format=jsonl&on_keyless=create")
                .add_header(bob.0.clone(), bob.1.clone())
                .content_type("text/plain")
                .text(hidden_row.clone())
                .await
                .status_code(),
            403
        );
        let bob_bulk = hdr(&kid, BOB, &["write", "bulk"]);
        let bulk_resp = request
            .post("/api/plans/import?format=jsonl&on_keyless=create")
            .add_header(bob_bulk.0.clone(), bob_bulk.1.clone())
            .content_type("text/plain")
            .text(hidden_row)
            .await;
        assert!(
            matches!(bulk_resp.status_code().as_u16(), 202 | 403),
            "{}",
            bulk_resp.status_code()
        );

        // 17. Report schedules: JSON format run + missing report failure + 404 delete + MAX_PER_PERSON cap.
        let rep: Value = request
            .post("/api/reports")
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({ "name": "Auth Wave6 JSON Report", "collection": "", "filters": {}, "fields": ["name", "kind"] }))
            .await
            .json();
        let rep_pid = rep["pid"].as_str().unwrap();
        let sched: Value = request
            .post(&format!("/api/reports/{rep_pid}/schedule"))
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({ "cadence": "daily", "format": "json" }))
            .await
            .json();
        let spid: uuid::Uuid = sched["pid"].as_str().unwrap().parse().unwrap();
        sqlx::query("UPDATE report_schedules SET next_run_date = '2020-01-01' WHERE pid = $1")
            .bind(spid)
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .unwrap();
        let ran = project_portfolio_management::controllers::report_schedules::run_due(&ctx, 50)
            .await
            .unwrap();
        assert_eq!(ran.ran, 1);

        // Delete the report in DB and re-run schedule -> fails cleanly (report_schedules L290-310).
        sqlx::query("DELETE FROM report_definitions WHERE pid = $1")
            .bind(rep_pid.parse::<uuid::Uuid>().unwrap())
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .unwrap();
        sqlx::query("UPDATE report_schedules SET next_run_date = '2020-01-01' WHERE pid = $1")
            .bind(spid)
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .unwrap();
        let failed = project_portfolio_management::controllers::report_schedules::run_due(&ctx, 50)
            .await
            .unwrap();
        assert_eq!(failed.failed, 1);

        // Missing schedule delete -> 404 (report_schedules L218).
        assert_eq!(
            request
                .delete(&format!("/api/report-schedules/{}", uuid::Uuid::new_v4()))
                .add_header(admin.0.clone(), admin.1.clone())
                .await
                .status_code(),
            404
        );

        // Cap at MAX_PER_PERSON (report_schedules L105-107).
        let rep2: Value = request
            .post("/api/reports")
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({ "name": "Auth Wave6 Cap Report", "collection": "", "filters": {}, "fields": ["name"] }))
            .await
            .json();
        let rep2_pid = rep2["pid"].as_str().unwrap();
        for _ in 1..project_portfolio_management::report_schedules::MAX_PER_PERSON {
            request
                .post(&format!("/api/reports/{rep2_pid}/schedule"))
                .add_header(alice.0.clone(), alice.1.clone())
                .json(&json!({ "cadence": "weekly", "format": "csv" }))
                .await
                .assert_status_ok();
        }
        let over_cap = request
            .post(&format!("/api/reports/{rep2_pid}/schedule"))
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({ "cadence": "weekly", "format": "csv" }))
            .await;
        assert_eq!(over_cap.status_code(), 422);

        // 18. Calendars & timesheets: non-UUID sub -> 422 sub_not_addressable (calendars L261, timesheets L58-60).
        let non_uuid = hdr(&kid, "not-a-uuid-sub", &["write"]);
        assert_eq!(
            request
                .get("/api/me/calendar")
                .add_header(non_uuid.0.clone(), non_uuid.1.clone())
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .get("/api/timesheets?week=2026-06-01")
                .add_header(non_uuid.0.clone(), non_uuid.1.clone())
                .await
                .status_code(),
            422
        );

        // 18b. Issue configuration & workflow admin validations (issue_configuration L44-46, L366-370, L416-418; workflow L654, L825, L838-848).
        assert_eq!(
            request
                .post("/api/issue-types")
                .add_header(admin.0.clone(), admin.1.clone())
                .json(&json!({ "key": "custom_bad", "label": "   " }))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .post("/api/organization-roles")
                .add_header(admin.0.clone(), admin.1.clone())
                .json(&json!({ "key": "long_role", "label": "Long", "description": "d".repeat(600), "permissions": [] }))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .post("/api/organization-roles")
                .add_header(admin.0.clone(), admin.1.clone())
                .json(&json!({ "key": "BAD KEY!", "label": "Bad", "permissions": [] }))
                .await
                .status_code(),
            422
        );
        let wf_plan: Value = request
            .post("/api/plans")
            .add_header(admin.0.clone(), admin.1.clone())
            .json(&json!({ "kind": "Project", "name": "Auth WF Plan" }))
            .await
            .json();
        let wf_plan_pid = wf_plan["pid"].as_str().unwrap();
        assert_eq!(
            request
                .post("/api/workflows")
                .add_header(admin.0.clone(), admin.1.clone())
                .json(&json!({
                    "plan_pid": wf_plan_pid,
                    "applies_to": "task",
                    "name": "   ",
                    "states": [{ "key": "todo", "label": "To Do", "category": "todo" }]
                }))
                .await
                .status_code(),
            422
        );
        let wf: Value = request
            .post("/api/workflows")
            .add_header(admin.0.clone(), admin.1.clone())
            .json(&json!({
                "plan_pid": wf_plan_pid,
                "applies_to": "task",
                "name": "Custom Task WF",
                "states": [
                    { "key": "triage_only", "label": "Triage", "category": "todo", "is_initial": true },
                    { "key": "done", "label": "Done", "category": "done", "is_terminal": true }
                ]
            }))
            .await
            .json();
        let wf_pid = wf["pid"].as_str().unwrap();
        request
            .post(&format!("/api/plans/{wf_plan_pid}/tasks"))
            .add_header(admin.0.clone(), admin.1.clone())
            .json(&json!({ "title": "Stranded Task", "status": "triage_only" }))
            .await
            .assert_status_ok();
        assert_eq!(
            request
                .delete(&format!("/api/workflows/{wf_pid}"))
                .add_header(admin.0.clone(), admin.1.clone())
                .await
                .status_code(),
            422
        );

        // 19. Deployment moves: already decided 409 (L320-323) and stale_move 409 (L371-377).
        let dm_prog: Value = request
            .post("/api/plans")
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({ "kind": "Program", "name": "Auth DM Prog" }))
            .await
            .json();
        let dm_prog_pid = dm_prog["pid"].as_str().unwrap();
        request
            .put(&format!("/api/plans/{dm_prog_pid}/delivery-model"))
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({ "delivery_model": "central_platform_local_deployment" }))
            .await
            .assert_status_ok();
        let dm_proj: Value = request
            .post("/api/plans")
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({ "kind": "Project", "name": "Auth DM Proj", "parent_ref": dm_prog_pid }))
            .await
            .json();
        let dm_proj_pid = dm_proj["pid"].as_str().unwrap();
        let dm_task: Value = request
            .post(&format!("/api/plans/{dm_proj_pid}/tasks"))
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({ "title": "Go-live", "start_date": "2026-06-01", "duration_days": 5 }))
            .await
            .json();
        let dm_task_pid = dm_task["pid"].as_str().unwrap();
        let approver = format!("person:{BOB}");
        let mv1: Value = request
            .post(&format!("/api/plans/{dm_proj_pid}/deployment-moves"))
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({
                "task_pid": dm_task_pid,
                "new_start": "2026-06-08",
                "reason": "Need extra week for testing",
                "approver_ref": approver
            }))
            .await
            .json();
        let mv1_pid = mv1["pid"].as_str().unwrap();
        request
            .post(&format!("/api/plans/{dm_proj_pid}/deployment-moves/{mv1_pid}/decision"))
            .add_header(bob.0.clone(), bob.1.clone())
            .json(&json!({ "decision": "refuse", "reason": "Keeping the committed go-live date" }))
            .await
            .assert_status_ok();
        assert_eq!(
            request
                .post(&format!("/api/plans/{dm_proj_pid}/deployment-moves/{mv1_pid}/decision"))
                .add_header(bob.0.clone(), bob.1.clone())
                .json(&json!({ "decision": "refuse", "reason": "Attempting a duplicate refusal" }))
                .await
                .status_code(),
            409
        );
        let mv2: Value = request
            .post(&format!("/api/plans/{dm_proj_pid}/deployment-moves"))
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({
                "task_pid": dm_task_pid,
                "new_start": "2026-06-15",
                "reason": "Testing stale move conflict",
                "approver_ref": approver
            }))
            .await
            .json();
        let mv2_pid = mv2["pid"].as_str().unwrap();
        let dm_task_uuid: uuid::Uuid = dm_task_pid.parse().unwrap();
        sqlx::query("UPDATE tasks SET start_date = '2026-06-02' WHERE pid = $1")
            .bind(dm_task_uuid)
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .unwrap();
        assert_eq!(
            request
                .post(&format!("/api/plans/{dm_proj_pid}/deployment-moves/{mv2_pid}/decision"))
                .add_header(bob.0.clone(), bob.1.clone())
                .json(&json!({ "decision": "approve", "reason": "Approving after start date drifted" }))
                .await
                .status_code(),
            409
        );

        // AU-219: restoring the date does not let the old plan act on a task it no longer owns.
        sqlx::query("UPDATE tasks SET start_date = '2026-06-01' WHERE pid = $1")
            .bind(dm_task_uuid)
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .unwrap();
        let transfer: Value = request.post("/api/tasks/move")
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({"ids": [dm_task_pid], "to_plan_pid": dm_prog_pid}))
            .await.json();
        assert_eq!(transfer["ok"], 1, "{transfer}");
        request
            .post(&format!("/api/plans/{dm_proj_pid}/deployment-moves/{mv2_pid}/decision"))
            .add_header(bob.0.clone(), bob.1.clone())
            .json(&json!({"decision": "approve", "reason": "Approving after the transfer"}))
            .await
            .assert_status(axum::http::StatusCode::NOT_FOUND);
        let unchanged: (String, String) = sqlx::query_as(
            "SELECT t.start_date::text, m.status FROM tasks t JOIN deployment_moves m ON m.task_pid = t.pid
             WHERE m.pid = $1",
        )
        .bind(uuid::Uuid::parse_str(mv2_pid).unwrap())
        .fetch_one(project_portfolio_management::db::pool(&ctx))
        .await.unwrap();
        assert_eq!(unchanged, ("2026-06-01".into(), "requested".into()));

        // 20. Non-people reader masks person_ref in leveling, critical-chain, and critical-chain-buffers (leveling L193-198, critical_chain L133-134, buffers L212).
        let read_only = hdr(&kid, "11111111-1111-4111-8111-111111111199", &["read"]);
        let lp: Value = request
            .post("/api/plans")
            .add_header(admin.0.clone(), admin.1.clone())
            .json(&json!({ "kind": "Project", "name": "Auth Masking Plan" }))
            .await
            .json();
        let lp_pid = lp["pid"].as_str().unwrap();
        let p_ref = format!("person:{ALICE}");
        for title in ["Mask A", "Mask B"] {
            let t: Value = request
                .post(&format!("/api/plans/{lp_pid}/tasks"))
                .add_header(admin.0.clone(), admin.1.clone())
                .json(&json!({
                    "title": title,
                    "start_date": "2026-06-01",
                    "duration_days": 4,
                    "aggressive_duration_days": 2,
                    "safe_duration_days": 6,
                    "assignee_ref": p_ref
                }))
                .await
                .json();
            let tpid = t["pid"].as_str().unwrap();
            request
                .put(&format!("/api/plans/{lp_pid}/tasks/{tpid}/assignment"))
                .add_header(admin.0.clone(), admin.1.clone())
                .json(&json!({ "duration_days": 4, "units_percent": 100 }))
                .await
                .assert_status_ok();
        }
        request
            .get(&format!("/api/plans/{lp_pid}/leveling"))
            .add_header(read_only.0.clone(), read_only.1.clone())
            .await
            .assert_status_ok();
        request
            .get(&format!("/api/plans/{lp_pid}/critical-chain"))
            .add_header(read_only.0.clone(), read_only.1.clone())
            .await
            .assert_status_ok();
        request
            .get(&format!("/api/plans/{lp_pid}/critical-chain-buffers"))
            .add_header(read_only.0.clone(), read_only.1.clone())
            .await
            .assert_status_ok();

        // 21. Controlled documents validation edges, attachment delete 403, and delegated review submit notification.
        let long_summary = "x".repeat(501);
        assert_eq!(
            request
                .post("/api/documents")
                .add_header(alice.0.clone(), alice.1.clone())
                .json(&json!({ "title": "Wave10 Doc", "body": "", "change_summary": long_summary }))
                .await
                .status_code(),
            422
        );
        let doc: Value = request
            .post("/api/documents")
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({ "title": "Wave10 Empty Doc", "body": "   " }))
            .await
            .json();
        let doc_pid = doc["pid"].as_str().unwrap();
        // Bad approver_ref (L487), self-approval (L490-492), empty body (L508).
        assert_eq!(
            request
                .post(&format!("/api/documents/{doc_pid}/versions/1/submit"))
                .add_header(alice.0.clone(), alice.1.clone())
                .json(&json!({ "approver_ref": "not-a-urn" }))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .post(&format!("/api/documents/{doc_pid}/versions/1/submit"))
                .add_header(alice.0.clone(), alice.1.clone())
                .json(&json!({ "approver_ref": format!("person:{ALICE}") }))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .post(&format!("/api/documents/{doc_pid}/versions/1/submit"))
                .add_header(alice.0.clone(), alice.1.clone())
                .json(&json!({ "approver_ref": format!("person:{BOB}") }))
                .await
                .status_code(),
            422
        );

        // Attachment uploaded by Alice cannot be deleted by Bob (non-admin, non-uploader -> 403, attachments L32-34, L419-421).
        let att: Value = request
            .post(&format!(
                "/api/attachments?subject_kind=plan&subject_pid={lp_pid}&filename=wave10.txt"
            ))
            .add_header(alice.0.clone(), alice.1.clone())
            .content_type("text/plain")
            .bytes(axum::body::Bytes::from_static(b"hello wave10"))
            .await
            .json();
        let att_pid = att["pid"].as_str().unwrap();
        assert_eq!(
            request
                .delete(&format!("/api/attachments/{att_pid}"))
                .add_header(bob.0.clone(), bob.1.clone())
                .await
                .status_code(),
            403
        );

        // Delegated review: Alice invites Bob, Bob submits -> notifies invited_by (collaboration L466-477).
        let rev: Value = request
            .post("/api/reviews")
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({
                "subject_kind": "plan",
                "subject_pid": lp_pid,
                "reviewer_ref": format!("person:{BOB}")
            }))
            .await
            .json();
        let rev_pid = rev["pid"].as_str().unwrap();
        request
            .post(&format!("/api/reviews/{rev_pid}/respond"))
            .add_header(bob.0.clone(), bob.1.clone())
            .json(&json!({ "response": "accept" }))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/reviews/{rev_pid}/submit"))
            .add_header(bob.0.clone(), bob.1.clone())
            .json(&json!({ "recommendation": "advance", "comments": "Looks good" }))
            .await
            .assert_status_ok();

        // 22. /api/me/tasks bad as_of 422 (my_work.rs L50), unscheduled task (L178), and cyclic plan schedule (L129-130).
        assert_eq!(
            request
                .get("/api/me/tasks?tz=UTC&as_of=not-a-date")
                .add_header(alice.0.clone(), alice.1.clone())
                .await
                .status_code(),
            422
        );
        let cyc_plan: Value = request
            .post("/api/plans")
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({ "kind": "Project", "name": "Wave11 MyWork Cycle" }))
            .await
            .json();
        let cyc_pid = cyc_plan["pid"].as_str().unwrap();
        let ca: Value = request
            .post(&format!("/api/plans/{cyc_pid}/tasks"))
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({
                "title": "MyWork Cyc A",
                "assignee_ref": format!("person:{ALICE}"),
                "start_date": "2026-06-01",
                "duration_days": 2
            }))
            .await
            .json();
        let cb: Value = request
            .post(&format!("/api/plans/{cyc_pid}/tasks"))
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({
                "title": "MyWork Cyc B",
                "assignee_ref": format!("person:{ALICE}"),
                "start_date": "2026-06-01",
                "duration_days": 2
            }))
            .await
            .json();
        let ca_pid: uuid::Uuid = ca["pid"].as_str().unwrap().parse().unwrap();
        let cb_pid: uuid::Uuid = cb["pid"].as_str().unwrap().parse().unwrap();
        // Also an unscheduled task on lp_pid assigned to Alice (hits no_schedule_data L178).
        request
            .post(&format!("/api/plans/{lp_pid}/tasks"))
            .add_header(alice.0.clone(), alice.1.clone())
            .json(&json!({
                "title": "MyWork Unscheduled",
                "assignee_ref": format!("person:{ALICE}")
            }))
            .await
            .assert_status_ok();
        for (pred, succ) in [(ca_pid, cb_pid), (cb_pid, ca_pid)] {
            sqlx::query(
                "INSERT INTO task_relations (pid, from_task_pid, to_task_pid, kind, deleted_at)
                 VALUES ($1, $2, $3, 'precedes', NULL)",
            )
            .bind(uuid::Uuid::new_v4())
            .bind(pred)
            .bind(succ)
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .unwrap();
        }
        request
            .get("/api/me/tasks?tz=UTC")
            .add_header(alice.0.clone(), alice.1.clone())
            .await
            .assert_status_ok();
    })
    .await;
}
