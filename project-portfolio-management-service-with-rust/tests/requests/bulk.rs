//! Bulk import / export request tests (T-8): the acceptance cases of
//! `spec/bulk-import-export.md` §10 — idempotent re-import, the per-row error
//! report with reconciling counts, a keyless duplicate held for review,
//! masked versus full export, and a zero-row export that is still audited.
//!
//! The test profile runs workers inline (`ForegroundBlocking`), so a job is
//! finished by the time its `POST` returns. `#[ignore]`d: needs PostgreSQL.

#![expect(
    clippy::items_after_statements,
    reason = "request-level test: long, linear, short names; recorded under CQ-14"
)]

use axa_test::prelude::*;
use axum::body::Bytes;
use project_portfolio_management::app::App;
use serde_json::{Value, json};
use serial_test::serial;

async fn import(
    request: &axum_test::TestServer,
    format: &str,
    body: &str,
    key: Option<&str>,
    on_keyless: &str,
) -> (u16, Value) {
    let mut r = request
        .post(&format!(
            "/api/plans/import?format={format}&on_keyless={on_keyless}"
        ))
        .content_type("text/plain")
        .bytes(Bytes::copy_from_slice(body.as_bytes()));
    if let Some(k) = key {
        r = r.add_header(
            axum::http::HeaderName::from_static("idempotency-key"),
            axum::http::HeaderValue::from_str(k).unwrap(),
        );
    }
    let resp = r.await;
    (resp.status_code().as_u16(), resp.json())
}

async fn job(request: &axum_test::TestServer, id: &str) -> Value {
    request.get(&format!("/api/plans/import/{id}")).await.json()
}

async fn plan_count(request: &axum_test::TestServer) -> usize {
    let list: Value = request.get("/api/plans?limit=500").await.json();
    list.as_array().unwrap().len()
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn import_is_idempotent_reports_every_bad_row_and_reconciles() {
    super::isolate_search_index();
    let dir = tempfile::tempdir().expect("tempdir");
    // SAFETY: `#[serial]` — nothing else runs while this is set.
    unsafe { std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR", dir.path()) };
    request::<App, _, _>(|request, _ctx| async move {
        let before = plan_count(&request).await;
        let keyed = [
            json!({ "name": "Alpha", "kind": "Project",
                    "identifiers": [{ "scheme": "JiraProjectKey", "value": "ALPHA" }] }),
            json!({ "name": "Beta", "kind": "Project", "code": "B-1",
                    "owner_org_id": "organization:3f2c6b7e-0000-4000-8000-0000000000aa" }),
        ]
        .map(|v| v.to_string())
        .join("\n");

        // First import creates both and the counts reconcile.
        let (code, first) = import(&request, "jsonl", &keyed, Some("run-1"), "review").await;
        assert_eq!(code, 202);
        let id = first["job_id"].as_str().expect("job id").to_string();
        let j = job(&request, &id).await;
        let why = request.get(&format!("/api/plans/bulk-jobs/{id}/errors")).await.text();
        assert_eq!(j["status"], "completed", "{j}\n{why}");
        assert_eq!(j["counts"]["created"], 2);
        assert_eq!(j["reconciles"], true);
        assert_eq!(plan_count(&request).await, before + 2);

        // The same Idempotency-Key replays the original job.
        let (code, replay) = import(&request, "jsonl", &keyed, Some("run-1"), "review").await;
        assert_eq!(code, 200);
        assert_eq!(replay["job_id"], id);
        assert_eq!(replay["replayed"], true);
        assert_eq!(plan_count(&request).await, before + 2, "a replay creates nothing");

        // Re-importing the same file under a new key is idempotent: all unchanged.
        let (_, again) = import(&request, "jsonl", &keyed, Some("run-2"), "review").await;
        let j2 = job(&request, again["job_id"].as_str().unwrap()).await;
        assert_eq!(j2["counts"]["unchanged"], 2, "{j2}");
        assert_eq!(j2["counts"]["created"], 0);
        assert_eq!(plan_count(&request).await, before + 2, "no duplicates");

        // An edited keyed row updates in place rather than duplicating.
        let edited = json!({ "name": "Alpha (renamed)", "kind": "Project",
                             "identifiers": [{ "scheme": "JiraProjectKey", "value": "ALPHA" }] })
            .to_string();
        let (_, upd) = import(&request, "jsonl", &edited, None, "review").await;
        let j3 = job(&request, upd["job_id"].as_str().unwrap()).await;
        assert_eq!(j3["counts"]["updated"], 1);
        assert_eq!(plan_count(&request).await, before + 2);

        // ---- the per-row error report: one bad row never aborts the load.
        let mixed = [
            "{ not json".to_string(),
            json!({ "name": "Good one", "kind": "Project",
                    "identifiers": [{ "scheme": "JiraProjectKey", "value": "GOOD" }] }).to_string(),
            json!({ "name": "   ", "kind": "Project" }).to_string(),
            json!({ "pid": "3f2c6b7e-0000-4000-8000-000000000bad", "name": "Ghost" }).to_string(),
        ]
        .join("\n");
        let (_, m) = import(&request, "jsonl", &mixed, None, "review").await;
        let jm = job(&request, m["job_id"].as_str().unwrap()).await;
        assert_eq!(jm["status"], "completed_with_errors");
        assert_eq!(jm["counts"]["total"], 4);
        assert_eq!(jm["counts"]["created"], 1, "the good row landed");
        assert_eq!(jm["counts"]["failed"], 3);
        assert_eq!(jm["reconciles"], true);
        let report = request
            .get(&format!("/api/plans/bulk-jobs/{}/errors", m["job_id"].as_str().unwrap()))
            .await
            .text();
        assert!(report.starts_with("row_number,source_line,field,code,message\n"), "{report}");
        assert!(report.contains("1,1,,decode,"), "the bad line is row 1, line 1: {report}");
        assert!(report.contains(",pid,unknown_pid,"), "{report}");
        assert!(report.contains("validation"), "{report}");
        assert!(!report.contains("Ghost"), "the report never echoes a source value");

        // ---- CSV: JSON-in-cell, a multi-line quoted cell, an unmapped column.
        let csv = "name,kind,tags,description_extra\r\n\"Gamma, the \"\"third\"\"\nproject\",Project,\"[\"\"x\"\",\"\"y\"\"]\",oops\r\nDelta,Project,\"[\"\"z\"\"]\",\r\n";
        let (_, c) = import(&request, "csv", csv, None, "create").await;
        let jc = job(&request, c["job_id"].as_str().unwrap()).await;
        assert_eq!(jc["counts"]["total"], 2);
        assert_eq!(jc["counts"]["created"], 1, "Delta is fine; Gamma named a column the format lacks");
        assert_eq!(jc["counts"]["failed"], 1);
        let creport = request
            .get(&format!("/api/plans/bulk-jobs/{}/errors", c["job_id"].as_str().unwrap()))
            .await
            .text();
        assert!(creport.contains("description_extra,unmapped_field"), "{creport}");
        assert!(creport.contains("1,2,"), "row 1 starts on physical line 2 (after the header): {creport}");
    })
    .await;
    unsafe { std::env::remove_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR") };
}

/// AU-261: a `pid` that names no live plan ends the row. Its other keys are not tried, so it cannot write over the
/// plan they name.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_row_with_an_unknown_pid_does_not_fall_through_to_another_key() {
    super::isolate_search_index();
    let dir = tempfile::tempdir().expect("tempdir");
    // SAFETY: `#[serial]` — nothing else runs while this is set.
    unsafe { std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR", dir.path()) };
    request::<App, _, _>(|request, _ctx| async move {
        let tag = uuid::Uuid::new_v4().simple().to_string();
        let keys = json!({
            "identifiers": [{ "scheme": "JiraProjectKey", "value": format!("K{tag}") }],
            "owner_org_id": format!("organization:{tag}"),
            "code": "C-1",
        });
        let mut held = keys.clone();
        held["name"] = json!(format!("Held {tag}"));
        let made = request.post("/api/plans").json(&held).await;
        made.assert_status_ok();
        let pid = made.json::<Value>()["pid"]
            .as_str()
            .expect("pid")
            .to_string();
        let before = plan_count(&request).await;

        // A pid from nowhere, beside the identifier and the owner's code of the plan above.
        let mut row = keys.clone();
        row["pid"] = json!(uuid::Uuid::new_v4().to_string());
        row["name"] = json!("Written over");
        let (_, r) = import(&request, "jsonl", &row.to_string(), None, "create").await;
        let st = job(&request, r["job_id"].as_str().expect("job id")).await;
        assert_eq!(st["counts"]["failed"], 1, "{st}");
        assert_eq!(st["counts"]["updated"], 0, "{st}");
        assert_eq!(st["counts"]["created"], 0, "{st}");
        let report = request
            .get(st["errors_url"].as_str().expect("a report"))
            .await
            .text();
        assert!(report.contains(",pid,unknown_pid,"), "{report}");
        let seen: Value = request.get(&format!("/api/plans/{pid}")).await.json();
        assert_eq!(seen["name"], held["name"], "{seen}");
        assert_eq!(plan_count(&request).await, before);
    })
    .await;
    unsafe { std::env::remove_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR") };
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_keyless_duplicate_is_held_for_review_and_never_created_or_merged() {
    super::isolate_search_index();
    let dir = tempfile::tempdir().expect("tempdir");
    unsafe { std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR", dir.path()) };
    request::<App, _, _>(|request, _ctx| async move {
        request
            .post("/api/plans")
            .json(
                &json!({ "kind": "Project", "name": "Apollo platform migration programme",
                           "keywords": ["platform", "migration"] }),
            )
            .await
            .assert_status_ok();
        let before = plan_count(&request).await;
        let row = json!({ "kind": "Project", "name": "Apollo platform migration programme",
                          "keywords": ["platform", "migration"] })
        .to_string();
        let (_, j) = import(&request, "jsonl", &row, None, "review").await;
        let jid = j["job_id"].as_str().unwrap().to_string();
        let status = job(&request, &jid).await;
        assert_eq!(status["counts"]["queued_for_review"], 1, "{status}");
        assert_eq!(status["counts"]["created"], 0);
        assert_eq!(
            plan_count(&request).await,
            before,
            "nothing was created or merged"
        );
        assert!(status["review_url"].is_string());

        let queue: Value = request
            .get(&format!("/api/plans/review-queue?job={jid}"))
            .await
            .json();
        let item = &queue[0];
        assert_eq!(item["provenance"], "import");
        assert_eq!(item["status"], "pending");
        assert!(!item["matches"].as_array().unwrap().is_empty());
        let pid = item["pid"].as_str().unwrap().to_string();

        // A reviewer decides it is new after all.
        request
            .post(&format!("/api/plans/review-queue/{pid}/confirm"))
            .await
            .assert_status_ok();
        assert_eq!(plan_count(&request).await, before + 1);
        assert_eq!(
            request
                .post(&format!("/api/plans/review-queue/{pid}/confirm"))
                .await
                .status_code(),
            409
        );
        assert_eq!(
            request
                .post(&format!("/api/plans/review-queue/{pid}/reject"))
                .await
                .status_code(),
            409
        );

        // The same keyless row with on_keyless=create skips the check.
        let (_, j2) = import(&request, "jsonl", &row, None, "create").await;
        assert_eq!(
            job(&request, j2["job_id"].as_str().unwrap()).await["counts"]["created"],
            1
        );
    })
    .await;
    unsafe { std::env::remove_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR") };
}

/// AU-262: two held rows with one key, or a key given to a plan since the row was held, must not be confirmed into two
/// plans with that key.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_held_row_whose_key_a_plan_has_since_is_not_confirmed() {
    super::isolate_search_index();
    let dir = tempfile::tempdir().expect("tempdir");
    // SAFETY: `#[serial]` — nothing else runs while this is set.
    unsafe { std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR", dir.path()) };
    request::<App, _, _>(|request, _ctx| async move {
        let tag = uuid::Uuid::new_v4().simple().to_string();
        let jira = |name: &str, key: String| {
            json!({ "name": format!("{name} {tag}"),
                    "identifiers": [{ "scheme": "JiraProjectKey", "value": key }] })
        };
        for body in [
            jira("Billing", format!("BILL{tag}")),
            jira("Payroll", format!("PAY{tag}")),
        ] {
            request
                .post("/api/plans")
                .json(&body)
                .await
                .assert_status_ok();
        }
        let held = |row: Value| {
            let request = &request;
            async move {
                let (_, r) = import(request, "jsonl", &row.to_string(), None, "create").await;
                let st = job(request, r["job_id"].as_str().expect("job id")).await;
                assert_eq!(st["counts"]["queued_for_review"], 1, "{st}");
                let queue: Value = request
                    .get(st["review_url"].as_str().expect("a queue"))
                    .await
                    .json();
                queue[0]["pid"].as_str().expect("an item").to_string()
            }
        };
        let confirm = |item: String| {
            let request = &request;
            async move {
                request
                    .post(&format!("/api/plans/review-queue/{item}/confirm"))
                    .await
                    .status_code()
                    .as_u16()
            }
        };
        // The same row held by two imports: one confirmation makes the plan, the other is refused.
        let first = held(jira("Invoices", format!("bill{tag}"))).await;
        let second = held(jira("Invoices", format!("bill{tag}"))).await;
        let before = plan_count(&request).await;
        assert_eq!(confirm(first).await, 200);
        assert_eq!(confirm(second.clone()).await, 409);
        assert_eq!(plan_count(&request).await, before + 1);
        // A plan given the key after the row was held.
        let third = held(jira("Wages", format!("pay{tag}"))).await;
        request
            .post("/api/plans")
            .json(&jira("Pensions", format!("pay{tag}")))
            .await
            .assert_status_ok();
        assert_eq!(confirm(third).await, 409);
        assert_eq!(plan_count(&request).await, before + 2);
        // A refused item is still there to reject.
        request
            .post(&format!("/api/plans/review-queue/{second}/reject"))
            .await
            .assert_status_ok();
    })
    .await;
    unsafe { std::env::remove_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR") };
}

/// AU-262: a key that differs from a plan's only in what the matcher ignores would make a certain duplicate. The row
/// is held for review, whatever `on_keyless` says; it is neither created nor written over the plan.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_key_that_differs_only_in_case_is_held_for_review() {
    super::isolate_search_index();
    let dir = tempfile::tempdir().expect("tempdir");
    // SAFETY: `#[serial]` — nothing else runs while this is set.
    unsafe { std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR", dir.path()) };
    request::<App, _, _>(|request, _ctx| async move {
        let tag = uuid::Uuid::new_v4().simple().to_string();
        let jira = |name: &str, key: String| {
            json!({ "name": format!("{name} {tag}"),
                    "identifiers": [{ "scheme": "JiraProjectKey", "value": key }] })
        };
        let owned = |name: &str, code: String| {
            json!({ "name": format!("{name} {tag}"), "owner_org_id": format!("organization:{tag}"),
                    "code": code })
        };
        for body in [
            jira("Billing", format!("BILL{tag}")),
            owned("Ledger", format!("LG-{tag}")),
        ] {
            request
                .post("/api/plans")
                .json(&body)
                .await
                .assert_status_ok();
        }
        let before = plan_count(&request).await;
        // Against stored plans, and against a plan an earlier row of the same file made.
        let file = [
            jira("Invoices", format!("bill{tag}")),
            owned("Journal", format!("lg {tag}")),
            jira("Payroll", format!("PAY{tag}")),
            jira("Wages", format!("pay{tag}")),
        ]
        .map(|v| v.to_string())
        .join("\n");
        let (_, r) = import(&request, "jsonl", &file, None, "create").await;
        let st = job(&request, r["job_id"].as_str().expect("job id")).await;
        assert_eq!(st["counts"]["created"], 1, "{st}");
        assert_eq!(st["counts"]["queued_for_review"], 3, "{st}");
        assert_eq!(st["counts"]["updated"], 0, "{st}");
        assert_eq!(plan_count(&request).await, before + 1);
        let queue: Value = request
            .get(st["review_url"].as_str().expect("a queue"))
            .await
            .json();
        for item in queue.as_array().expect("items") {
            assert_eq!(item["matches"].as_array().map(Vec::len), Some(1), "{item}");
        }
    })
    .await;
    unsafe { std::env::remove_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR") };
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn export_masks_by_default_and_a_zero_row_export_is_still_audited() {
    super::isolate_search_index();
    let dir = tempfile::tempdir().expect("tempdir");
    unsafe { std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR", dir.path()) };
    request::<App, _, _>(|request, ctx| async move {
        request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Exportable plan",
                           "lead_ref": "person:3f2c6b7e-0000-4000-8000-000000000001",
                           "owner_org_id": "organization:3f2c6b7e-0000-4000-8000-0000000000aa",
                           "owner_org_name": "Acme Corporation Ltd" }))
            .await
            .assert_status_ok();
        let export = |body: Value| {
            let request = &request;
            async move {
                let r = request.post("/api/plans/export").json(&body).await;
                let code = r.status_code().as_u16();
                let text = r.text();
                (
                    code,
                    serde_json::from_str::<Value>(&text).unwrap_or_else(|_| json!({ "raw": text })),
                )
            }
        };
        let download = |id: &str| {
            let (request, id) = (&request, id.to_string());
            async move {
                request
                    .get(&format!("/api/plans/export/{id}/download"))
                    .await
                    .text()
            }
        };

        // Masked (the default): the people reference is gone, the org name partly hidden.
        let (code, m) = export(json!({ "name_like": "Exportable" })).await;
        assert_eq!(code, 202, "{m}");
        let mid = m["job_id"].as_str().unwrap().to_string();
        let st: Value = request
            .get(&format!("/api/plans/export/{mid}"))
            .await
            .json();
        assert_eq!(st["status"], "completed");
        assert_eq!(st["counts"]["total"], 1);
        assert!(st["expires_at"].is_string() && st["download_url"].is_string());
        let masked = download(&mid).await;
        assert!(
            !masked.contains("person:3f2c6b7e"),
            "the lead is not exported: {masked}"
        );
        assert!(
            !masked.contains("Acme Corporation Ltd"),
            "the org name is partly hidden: {masked}"
        );
        assert!(
            masked.contains("Exportable plan"),
            "operational content is not masked"
        );

        // Full: the same plan carries its people reference.
        let (_, f) = export(json!({ "name_like": "Exportable", "masking_profile": "full" })).await;
        let full = download(f["job_id"].as_str().unwrap()).await;
        assert!(
            full.contains("person:3f2c6b7e-0000-4000-8000-000000000001"),
            "{full}"
        );
        assert!(full.contains("Acme Corporation Ltd"));

        // Deterministic: two exports of unchanged data are byte-identical.
        let (_, again) = export(json!({ "name_like": "Exportable" })).await;
        assert_eq!(download(again["job_id"].as_str().unwrap()).await, masked);

        // CSV carries the same plan, with the pid column.
        let (_, c) = export(json!({ "name_like": "Exportable", "format": "csv" })).await;
        let csv = download(c["job_id"].as_str().unwrap()).await;
        assert!(csv.starts_with("pid,kind,name,"), "{csv}");

        // A zero-row export is still audited, with its profile and row count.
        let (_, z) = export(json!({ "name_like": "zzz-matches-nothing-zzz" })).await;
        let zid = z["job_id"].as_str().unwrap().to_string();
        let zs: Value = request
            .get(&format!("/api/plans/export/{zid}"))
            .await
            .json();
        assert_eq!(zs["status"], "completed");
        assert_eq!(zs["counts"]["total"], 0);
        let audited = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM audit_logs WHERE entity_pid = $1 AND action = $2",
        )
        .bind(uuid::Uuid::parse_str(&zid).unwrap())
        .bind("bulk_export")
        .fetch_one(project_portfolio_management::db::pool(&ctx))
        .await
        .expect("count");
        assert_eq!(audited, 1, "a zero-row export writes its audit record");

        // Bad parameters.
        for body in [
            json!({ "format": "xml" }),
            json!({ "masking_profile": "everything" }),
        ] {
            assert_eq!(export(body).await.0, 422);
        }
        // An unknown job is 404; the jobs list shows the exports.
        assert_eq!(
            request
                .get("/api/plans/export/3f2c6b7e-0000-4000-8000-000000000bad")
                .await
                .status_code(),
            404
        );
        let jobs: Value = request.get("/api/plans/bulk-jobs?kind=export").await.json();
        assert!(jobs.as_array().unwrap().len() >= 5);

        // The sweep deletes an expired artifact's file and leaves its row.
        use project_portfolio_management::models::_entities::artifacts;
        let one = sqlx::query_as::<_, artifacts::Model>("SELECT * FROM artifacts LIMIT 1")
            .fetch_optional(project_portfolio_management::db::pool(&ctx))
            .await
            .unwrap()
            .unwrap();
        let an_hour_ago: project_portfolio_management::datetime::OffsetDateTime =
            (project_portfolio_management::datetime::Timestamp::now()
                .checked_sub_signed(project_portfolio_management::datetime::Duration::hours(1))
                .unwrap())
            .into();
        let expired = sqlx::query_as::<_, artifacts::Model>(
            "UPDATE artifacts SET expires_at = $1 WHERE id = $2 RETURNING *",
        )
        .bind(Some(an_hour_ago))
        .bind(one.id)
        .fetch_one(project_portfolio_management::db::pool(&ctx))
        .await
        .unwrap();
        let swept = project_portfolio_management::controllers::bulk::run_sweep(&ctx)
            .await
            .unwrap();
        assert!(swept["artifacts_deleted"].as_u64().unwrap() >= 1);
        let after =
            sqlx::query_as::<_, artifacts::Model>("SELECT * FROM artifacts WHERE id = $1 LIMIT 1")
                .bind(expired.id)
                .fetch_optional(project_portfolio_management::db::pool(&ctx))
                .await
                .unwrap()
                .unwrap();
        assert!(
            after.storage_key.is_none(),
            "the file is gone, the row remains as a tombstone"
        );
    })
    .await;
    unsafe { std::env::remove_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR") };
}

/// A plan with every field an import row might leave out.
fn full_plan(name: &str) -> Value {
    json!({ "kind": "Project", "name": name, "alternate_names": ["Old title"], "code": "KEEP-1",
            "owner_org_id": "organization:3f2c6b7e-0000-4000-8000-0000000000aa",
            "owner_org_name": "Acme Corporation Ltd",
            "lead_ref": "person:3f2c6b7e-0000-4000-8000-000000000001", "status": "Active",
            "goals": [{ "title": "Keep this goal" }], "start_date": "2026-01-05", "target_date": "2026-06-30",
            "keywords": ["kept"], "tags": ["kept-tag"], "in_language": "en-GB",
            "identifiers": [{ "scheme": "JiraProjectKey", "value": "KEEPME" }],
            "same_as": ["https://pm.example.com/p/keep"] })
}

async fn made(request: &axum_test::TestServer, plan: &Value) -> (String, Value) {
    let made: Value = request.post("/api/plans").json(plan).await.json();
    let pid = made["pid"].as_str().expect("pid").to_string();
    let stored: Value = request.get(&format!("/api/plans/{pid}")).await.json();
    (pid, stored)
}

async fn counts(request: &axum_test::TestServer, format: &str, body: &str) -> Value {
    let (code, run) = import(request, format, body, None, "review").await;
    assert_eq!(code, 202, "{run}");
    job(request, run["job_id"].as_str().expect("job id")).await["counts"].clone()
}

/// AU-250: an import row changes only the columns or keys it carries.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_partial_import_row_keeps_what_it_leaves_out() {
    super::isolate_search_index();
    let dir = tempfile::tempdir().expect("tempdir");
    // SAFETY: `#[serial]` — nothing else runs while this is set.
    unsafe { std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR", dir.path()) };
    request::<App, _, _>(|request, _ctx| async move {
        let (parent, _) = made(&request, &json!({ "name": "Partial row parent" })).await;
        let mut plan = full_plan("Partial row plan");
        plan["parent_ref"] = json!(parent);
        let (pid, before) = made(&request, &plan).await;
        let get = || async {
            request
                .get(&format!("/api/plans/{pid}"))
                .await
                .json::<Value>()
        };

        // Only three columns: every other field stays.
        let csv = format!("pid,name,status\n{pid},Partial row renamed,Completed\n");
        assert_eq!(counts(&request, "csv", &csv).await["updated"], 1);
        let mut expected = before.clone();
        expected["name"] = json!("Partial row renamed");
        expected["status"] = json!("Completed");
        assert_eq!(
            get().await,
            expected,
            "a CSV without a column keeps the field"
        );

        // The same for a JSONL line without a key.
        let line = json!({ "pid": pid, "name": "Partial row renamed again" }).to_string();
        assert_eq!(counts(&request, "jsonl", &line).await["updated"], 1);
        expected["name"] = json!("Partial row renamed again");
        assert_eq!(
            get().await,
            expected,
            "a JSONL line without a key keeps the field"
        );

        // A row that states nothing new changes nothing.
        assert_eq!(counts(&request, "jsonl", &line).await["unchanged"], 1);

        // A short row has no cell for its last columns, so they are not stated either.
        let csv = format!("pid,name,code,tags\n{pid},Partial row renamed again\n");
        assert_eq!(counts(&request, "csv", &csv).await["unchanged"], 1);

        // A column that is there with a blank cell clears the field.
        let csv = format!("pid,name,code,tags\n{pid},Partial row renamed again,,\n");
        assert_eq!(counts(&request, "csv", &csv).await["updated"], 1);
        expected["code"] = Value::Null;
        expected["tags"] = json!([]);
        assert_eq!(get().await, expected, "a blank cell clears the field");

        // As does a JSONL key given as null, or as an empty list.
        let line = json!({ "pid": pid, "name": "Partial row renamed again",
                           "start_date": null, "parent_ref": null, "keywords": [] })
        .to_string();
        assert_eq!(counts(&request, "jsonl", &line).await["updated"], 1);
        expected["start_date"] = Value::Null;
        expected["parent_ref"] = Value::Null;
        expected["keywords"] = json!([]);
        assert_eq!(get().await, expected, "null and [] clear the field");
    })
    .await;
    unsafe { std::env::remove_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR") };
}

/// AU-250: a full export imported again changes nothing, in either format.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_full_export_imports_again_unchanged() {
    super::isolate_search_index();
    let dir = tempfile::tempdir().expect("tempdir");
    // SAFETY: `#[serial]` — nothing else runs while this is set.
    unsafe { std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR", dir.path()) };
    request::<App, _, _>(|request, _ctx| async move {
        let (parent, _) = made(&request, &full_plan("Whole round trip full")).await;
        made(&request, &json!({ "name": "Whole round trip bare" })).await;
        // A parent, a relationship, a phase and a status that is not one of the fixed words.
        made(
            &request,
            &json!({ "name": "Whole round trip child", "parent_ref": parent, "phase": "Executing",
                     "status": { "Custom": "Paused" },
                     "relationships": [{ "relation": "DependsOn", "plan_id": parent }] }),
        )
        .await;
        for format in ["csv", "jsonl"] {
            let exported: Value = request
                .post("/api/plans/export")
                .json(&json!({ "name_like": "Whole round trip", "format": format, "masking_profile": "full" }))
                .await
                .json();
            let eid = exported["job_id"].as_str().expect("job id");
            let file = request
                .get(&format!("/api/plans/export/{eid}/download"))
                .await
                .text();
            let counts = counts(&request, format, &file).await;
            assert_eq!(counts["unchanged"], 3, "{format}: {counts}\n{file}");
        }
    })
    .await;
    unsafe { std::env::remove_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR") };
}

/// AU-252: a masked export does not name the lead, so importing it keeps the lead of a plan with no owner to tell the
/// mask by. A row that names the lead as empty still removes it.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_masked_export_keeps_the_lead_of_a_plan_with_no_owner() {
    super::isolate_search_index();
    let dir = tempfile::tempdir().expect("tempdir");
    // SAFETY: `#[serial]` — nothing else runs while this is set.
    unsafe { std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR", dir.path()) };
    request::<App, _, _>(|request, _ctx| async move {
        let lead = "person:3f2c6b7e-0000-4000-8000-000000000001";
        let made: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Led with no owner", "lead_ref": lead }))
            .await
            .json();
        let pid = made["pid"].as_str().expect("pid").to_string();
        let run = |format: &'static str, body: String| {
            let request = &request;
            async move {
                let (code, run) = import(request, format, &body, None, "review").await;
                assert_eq!(code, 202, "{run}");
                job(request, run["job_id"].as_str().expect("job id")).await["counts"].clone()
            }
        };
        let get = || async {
            request
                .get(&format!("/api/plans/{pid}"))
                .await
                .json::<Value>()
        };
        for format in ["jsonl", "csv"] {
            let exported: Value = request
                .post("/api/plans/export")
                .json(&json!({ "name_like": "Led with no owner", "format": format }))
                .await
                .json();
            let eid = exported["job_id"].as_str().expect("job id");
            let file = request
                .get(&format!("/api/plans/export/{eid}/download"))
                .await
                .text();
            let counts = run(format, file.clone()).await;
            assert_eq!(get().await["lead_ref"], lead, "{format}: {file}");
            assert_eq!(counts["unchanged"], 1, "{format}: {counts}");
            assert!(!file.contains("lead_ref"), "{format}: {file}");
        }

        // Naming the lead as empty removes it: a JSON null, or a blank cell in a lead_ref column.
        let line =
            json!({ "pid": pid, "name": "Led with no owner", "kind": "Project", "lead_ref": null });
        assert_eq!(run("jsonl", line.to_string()).await["updated"], 1);
        assert_eq!(get().await["lead_ref"], Value::Null);
        let csv = format!("pid,kind,name,lead_ref\n{pid},Project,Led with no owner,{lead}\n");
        assert_eq!(run("csv", csv).await["updated"], 1);
        assert_eq!(get().await["lead_ref"], lead);
        let csv = format!("pid,kind,name,lead_ref\n{pid},Project,Led with no owner,\n");
        assert_eq!(run("csv", csv).await["updated"], 1);
        assert_eq!(get().await["lead_ref"], Value::Null);
    })
    .await;
    unsafe { std::env::remove_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR") };
}

/// AU-251: rows that carry a placeholder where an identifier goes are not one plan.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_placeholder_identifier_updates_no_plan() {
    axa_test::own_process!();
    super::isolate_search_index();
    let dir = tempfile::tempdir().expect("tempdir");
    // SAFETY: `own_process!` runs this test alone in its process.
    unsafe { std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR", dir.path()) };
    request::<App, _, _>(|request, _ctx| async move {
        let before = plan_count(&request).await;
        let rows = ["Roof repair", "Payroll audit", "Bridge survey"]
            .map(|name| {
                json!({ "name": name,
                        "identifiers": [{ "scheme": "JiraProjectKey", "value": "N/A" }] })
                .to_string()
            })
            .join("\n");
        let (code, run) = import(&request, "jsonl", &rows, None, "create").await;
        assert_eq!(code, 202, "{run}");
        let j = job(&request, run["job_id"].as_str().expect("job id")).await;
        assert_eq!(j["counts"]["updated"], 0, "{j}");
        assert_eq!(j["counts"]["created"], 3, "{j}");
        assert_eq!(plan_count(&request).await, before + 3);

        // The same owner and a code that says there is none is no key either.
        let row = |name: &str| {
            json!({ "name": name, "code": "TBD",
                    "owner_org_id": "organization:3f2c6b7e-0000-4000-8000-0000000000aa" })
            .to_string()
        };
        let rows = [row("Harbour lights"), row("Orchard drainage")].join("\n");
        let (_, run) = import(&request, "jsonl", &rows, None, "create").await;
        let j = job(&request, run["job_id"].as_str().expect("job id")).await;
        assert_eq!(j["counts"]["created"], 2, "{j}");
        assert_eq!(j["counts"]["updated"], 0, "{j}");
    })
    .await;
    unsafe { std::env::remove_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR") };
}

/// AU-31: the default export is the redacted one; importing it again must not store the redaction.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn re_importing_a_masked_export_keeps_what_was_hidden() {
    super::isolate_search_index();
    let dir = tempfile::tempdir().expect("tempdir");
    // SAFETY: `#[serial]` — nothing else runs while this is set.
    unsafe { std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR", dir.path()) };
    request::<App, _, _>(|request, _ctx| async move {
        let plan = json!({ "kind": "Project", "name": "Round trip through the mask",
                           "lead_ref": "person:3f2c6b7e-0000-4000-8000-000000000001",
                           "owner_org_id": "organization:3f2c6b7e-0000-4000-8000-0000000000aa",
                           "owner_org_name": "Acme Corporation Ltd" });
        let made: Value = request.post("/api/plans").json(&plan).await.json();
        let pid = made["pid"].as_str().expect("pid").to_string();
        let exported: Value = request
            .post("/api/plans/export")
            .json(&json!({ "name_like": "Round trip through" }))
            .await
            .json();
        let eid = exported["job_id"].as_str().expect("job id").to_string();
        let file = request
            .get(&format!("/api/plans/export/{eid}/download"))
            .await
            .text();
        assert!(file.contains('*'), "the default export is masked: {file}");

        // A phase in the row changes nothing either (AU-33), so the plan is unchanged, not "updated".
        let mut row: Value = serde_json::from_str(file.trim()).expect("one exported row");
        let target = if row.get("data").is_some() {
            &mut row["data"]
        } else {
            &mut row
        };
        target["phase"] = json!("Closing");
        let file = row.to_string();

        let (code, run) = import(&request, "jsonl", &file, None, "review").await;
        assert_eq!(code, 202, "{run}");
        let j = job(&request, run["job_id"].as_str().expect("job id")).await;
        assert_eq!(j["counts"]["unchanged"], 1, "{j}");
        let after: Value = request.get(&format!("/api/plans/{pid}")).await.json();
        for field in ["lead_ref", "owner_org_id", "owner_org_name"] {
            assert_eq!(after[field], plan[field], "{field}");
        }
    })
    .await;
}

/// AU-259: data the format cannot hold is refused, never read as something else or passed over.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_malformed_import_is_refused_and_writes_nothing() {
    super::isolate_search_index();
    let dir = tempfile::tempdir().expect("tempdir");
    // SAFETY: `#[serial]` — nothing else runs while this is set.
    unsafe { std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR", dir.path()) };
    request::<App, _, _>(|request, _ctx| async move {
        let tag = uuid::Uuid::new_v4().simple().to_string();
        let before = plan_count(&request).await;
        let run = |format: &'static str, body: String| {
            let request = &request;
            async move {
                let (code, r) = import(request, format, &body, None, "create").await;
                assert_eq!(code, 202, "{r}");
                job(request, r["job_id"].as_str().expect("job id")).await
            }
        };

        // Rows that fail one by one.
        for (format, body, field) in [
            (
                "csv",
                format!("name,code,owner_org_id\nAcme, Inc {tag},AC-1,org-1\n"),
                ",,decode,",
            ),
            (
                "jsonl",
                json!({ "name": format!("Dated {tag}"), "targetDate": "2027-01-01" }).to_string(),
                ",targetDate,unmapped_field,",
            ),
        ] {
            let st = run(format, body).await;
            assert_eq!(st["status"], "completed_with_errors", "{st}");
            assert_eq!(st["counts"]["failed"], 1, "{st}");
            assert_eq!(st["counts"]["created"], 0, "{st}");
            let report = request
                .get(st["errors_url"].as_str().expect("a report"))
                .await
                .text();
            assert!(report.contains(field), "{report}");
        }

        // Files that cannot be read at all.
        for body in [
            format!("name,code,name\nOne {tag},x,Two {tag}\n"),
            format!("name\rOne {tag}\rTwo {tag}\r"),
        ] {
            let st = run("csv", body).await;
            assert_eq!(st["status"], "failed", "{st}");
            assert!(st["failure_reason"].is_string(), "{st}");
        }
        assert_eq!(plan_count(&request).await, before, "nothing was written");

        // A byte order mark is not data.
        for (format, body) in [
            ("csv", format!("\u{feff}name\nMarked csv {tag}\n")),
            (
                "jsonl",
                format!(
                    "\u{feff}{}\n",
                    json!({ "name": format!("Marked jsonl {tag}") })
                ),
            ),
        ] {
            let st = run(format, body).await;
            assert_eq!(st["counts"]["created"], 1, "{st}");
        }
    })
    .await;
    unsafe { std::env::remove_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR") };
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_job_can_be_cancelled_keeps_what_it_finished_and_progress_never_goes_back() {
    use project_portfolio_management::controllers::bulk::run_job;
    use project_portfolio_management::models::_entities::bulk_jobs;
    super::isolate_search_index();
    let dir = tempfile::tempdir().expect("tempdir");
    // SAFETY: `#[serial]` — nothing else runs while this is set.
    unsafe { std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR", dir.path()) };
    request::<App, _, _>(|request, ctx| async move {
        use axum::http::StatusCode as S;
        let audits = |action: &'static str| {
            let db = project_portfolio_management::db::pool(&ctx);
            async move { sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM audit_logs WHERE action = $1").bind(action).fetch_one(db).await.unwrap() }
        };
        let cancel = |id: &str| {
            let (request, url) = (&request, format!("/api/plans/bulk-jobs/{id}/cancel"));
            async move { request.post(&url).await }
        };

        // Unknown and malformed ids are 404, not 500.
        cancel("00000000-0000-4000-8000-00000000ffff").await.assert_status(S::NOT_FOUND);
        cancel("not-a-uuid").await.assert_status(S::NOT_FOUND);

        // A finished job: cancelling it is a no-op, not an error, and is not audited.
        let rows: String = (0..25).map(|i| json!({ "name": format!("Plan {i}"), "kind": "Project", "code": format!("P-{i}") }).to_string()).collect::<Vec<_>>().join("\n");
        let (code, first) = import(&request, "jsonl", &rows, None, "create").await;
        assert_eq!(code, 202);
        let id = first["job_id"].as_str().unwrap().to_string();
        let done = job(&request, &id).await;
        assert_eq!((done["status"].as_str(), done["progress"].as_i64()), (Some("completed"), Some(100)), "{done}");
        let before = audits("bulk_job_cancel_requested").await + audits("bulk_job_cancelled").await;
        let r: Value = cancel(&id).await.json();
        assert_eq!((r["status"].as_str(), r["changed"].as_bool()), (Some("completed"), Some(false)));
        assert_eq!(audits("bulk_job_cancel_requested").await + audits("bulk_job_cancelled").await, before);
        assert_eq!(job(&request, &id).await["counts"]["created"], 25, "nothing was undone");

        // A queued job is cancelled before it ever runs, and the worker leaves it alone.
        let queued = sqlx::query_as::<_, bulk_jobs::Model>(
            "INSERT INTO bulk_jobs (pid, entity, kind, status, format, params, rows_total, rows_created, rows_updated, \
             rows_unchanged, rows_queued_for_review, rows_failed, rows_omitted, progress) \
             VALUES ($1, 'plan', 'import', 'queued', 'jsonl', $2, 0, 0, 0, 0, 0, 0, 0, 0) RETURNING *",
        )
        .bind(uuid::Uuid::new_v4())
        .bind(json!({}))
        .fetch_one(project_portfolio_management::db::pool(&ctx))
        .await
        .unwrap();
        let qid = queued.pid.to_string();
        let r: Value = cancel(&qid).await.json();
        assert_eq!((r["status"].as_str(), r["changed"].as_bool()), (Some("cancelled"), Some(true)));
        assert_eq!(audits("bulk_job_cancelled").await, 1);
        run_job(&ctx, queued.pid).await.unwrap();
        let after = job(&request, &qid).await;
        assert_eq!((after["status"].as_str(), after["cancelled"].as_bool()), (Some("cancelled"), Some(true)), "the worker did not resurrect it");
        let again: Value = cancel(&qid).await.json();
        assert_eq!(again["changed"], false, "cancelling twice is harmless");
        assert_eq!(audits("bulk_job_cancelled").await, 1, "audited once");

        // A running job notices between rows, ends cancelled, keeps and counts what it did.
        // (Re-queue the finished import with the cancel flag already raised, and without its row records, which
        // would otherwise say every row is done: AU-88.)
        let plans_before = plan_count(&request).await;
        sqlx::query("DELETE FROM bulk_job_rows WHERE job_pid = $1::uuid")
            .bind(&id)
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .unwrap();
        sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
            "UPDATE bulk_jobs SET status='queued', rows_total=0, rows_created=0, rows_updated=0, rows_unchanged=0, rows_queued_for_review=0, rows_failed=0, finished_at=NULL, cancel_requested_at=now() WHERE pid='{id}'"
        ))).execute(project_portfolio_management::db::pool(&ctx)).await.unwrap();
        run_job(&ctx, uuid::Uuid::parse_str(&id).unwrap()).await.unwrap();
        let c = job(&request, &id).await;
        assert_eq!(c["status"], "cancelled", "{c}");
        assert_eq!(c["counts"]["created"], 0, "it stopped before the first row");
        assert_eq!(c["rows_omitted"], 25, "and counted what it did not reach");
        assert!(c["note"].as_str().unwrap().contains("were not reached"));
        assert_eq!(plan_count(&request).await, plans_before, "no half-written rows");
        assert_eq!(audits("bulk_job_cancelled").await, 2);

        // Progress never goes backwards, whatever writes it.
        sqlx::raw_sql(sqlx::AssertSqlSafe(format!("UPDATE bulk_jobs SET progress = 60 WHERE pid='{qid}'"))).execute(project_portfolio_management::db::pool(&ctx)).await.unwrap();
        sqlx::raw_sql(sqlx::AssertSqlSafe(format!("UPDATE bulk_jobs SET progress = 10 WHERE pid='{qid}'"))).execute(project_portfolio_management::db::pool(&ctx)).await.unwrap();
        assert_eq!(job(&request, &qid).await["progress"], 60);
        assert!(sqlx::raw_sql(sqlx::AssertSqlSafe(format!("UPDATE bulk_jobs SET progress = 101 WHERE pid='{qid}'"))).execute(project_portfolio_management::db::pool(&ctx)).await.is_err(), "out of range is refused");
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn an_export_whose_audit_row_cannot_be_written_publishes_no_file() {
    super::isolate_search_index();
    let dir = tempfile::tempdir().expect("tempdir");
    // SAFETY: `#[serial]` — nothing else runs while this is set.
    unsafe { std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR", dir.path()) };
    request::<App, _, _>(|request, ctx| async move {
        request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Unaudited export plan" }))
            .await
            .assert_status_ok();
        let db = project_portfolio_management::db::pool(&ctx);
        // A constraint a panicking earlier run left behind would fail every export after it.
        sqlx::query("ALTER TABLE audit_logs DROP CONSTRAINT IF EXISTS au92_refuse_bulk_export")
            .execute(db)
            .await
            .unwrap();
        // Make the audit row of an export fail to insert, as a full disk or a lost connection would (AU-92).
        sqlx::query(
            "ALTER TABLE audit_logs ADD CONSTRAINT au92_refuse_bulk_export CHECK (action <> 'bulk_export') NOT VALID",
        )
        .execute(db)
        .await
        .unwrap();
        let r = request
            .post("/api/plans/export")
            .json(&json!({ "name_like": "Unaudited export" }))
            .await;
        sqlx::query("ALTER TABLE audit_logs DROP CONSTRAINT au92_refuse_bulk_export")
            .execute(db)
            .await
            .unwrap();
        assert_eq!(r.status_code().as_u16(), 202, "{}", r.text());
        let id = r.json::<Value>()["job_id"].as_str().unwrap().to_string();
        let st: Value = request.get(&format!("/api/plans/export/{id}")).await.json();
        assert_eq!(st["status"], "failed", "{st}");
        assert!(st["download_url"].is_null(), "{st}");
        let download = request
            .get(&format!("/api/plans/export/{id}/download"))
            .await;
        assert_eq!(download.status_code().as_u16(), 404, "no file without its audit row");
        let stored: Option<uuid::Uuid> =
            sqlx::query_scalar("SELECT result_artifact FROM bulk_jobs WHERE pid = $1::uuid")
                .bind(&id)
                .fetch_one(db)
                .await
                .unwrap();
        assert!(stored.is_none(), "a failed job keeps no result file");
        // And the file it wrote is gone now, not at its expiry.
        let left: Option<String> = sqlx::query_scalar(
            "SELECT storage_key FROM artifacts WHERE kind = 'bulk_result' ORDER BY id DESC LIMIT 1",
        )
        .fetch_one(db)
        .await
        .unwrap();
        assert!(left.is_none(), "the unaudited file was removed");
        fn files(at: &std::path::Path) -> usize {
            std::fs::read_dir(at).map_or(0, |d| {
                d.filter_map(Result::ok)
                    .map(|e| {
                        let p = e.path();
                        if p.is_dir() { files(&p) } else { 1 }
                    })
                    .sum()
            })
        }
        let root = std::env::var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR").unwrap();
        assert_eq!(files(std::path::Path::new(&root)), 0, "no file is left in the store");
    })
    .await;
    unsafe { std::env::remove_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR") };
}

/// AU-260: a parameter the import does not have, `dry_run` above all, is refused before anything is stored.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn an_import_refuses_a_parameter_it_does_not_have() {
    super::isolate_search_index();
    let dir = tempfile::tempdir().expect("tempdir");
    // SAFETY: `#[serial]` — nothing else runs while this is set.
    unsafe { std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR", dir.path()) };
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let jobs = || async {
            sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM bulk_jobs")
                .fetch_one(db)
                .await
                .unwrap()
        };
        let (before, jobs_before) = (plan_count(&request).await, jobs().await);
        for query in [
            "dry_run=true",
            "dry_run=false",
            "format=jsonl&dedupe_mode=skip",
            "on_keyles=review",
        ] {
            let response = request
                .post(&format!("/api/plans/import?{query}"))
                .content_type("text/plain")
                .bytes(Bytes::from(json!({ "name": "Only rehearsed" }).to_string()))
                .await;
            assert_eq!(response.status_code(), 400, "{query}: {}", response.text());
        }
        assert_eq!(plan_count(&request).await, before, "nothing was written");
        assert_eq!(jobs().await, jobs_before, "no job was queued");
    })
    .await;
    unsafe { std::env::remove_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR") };
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_reclaimed_lease_belongs_to_the_new_worker_alone() {
    use project_portfolio_management::controllers::bulk::{heartbeat, run_sweep};
    super::isolate_search_index();
    let dir = tempfile::tempdir().expect("tempdir");
    // SAFETY: `#[serial]` — nothing else runs while this is set.
    unsafe { std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR", dir.path()) };
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let r: Value = request
            .post("/api/plans/export")
            .json(&json!({ "format": "jsonl" }))
            .await
            .json();
        let pid = uuid::Uuid::parse_str(r["job_id"].as_str().unwrap()).unwrap();
        let token = |db| async move {
            sqlx::query_scalar::<_, Option<uuid::Uuid>>("SELECT claim_token FROM bulk_jobs WHERE pid = $1")
                .bind(pid)
                .fetch_one(db)
                .await
                .unwrap()
        };
        let first = token(db).await.expect("the claim wrote a token");
        assert!(!heartbeat(&ctx, pid, Some(first), 50).await.unwrap(), "a finished job takes no heartbeat");

        // A worker that died holding the lease: running, its token, and an expired `updated_at` (AU-90).
        let dead = uuid::Uuid::new_v4();
        sqlx::query(
            "UPDATE bulk_jobs SET status = 'running', claim_token = $1, updated_at = NOW() - INTERVAL '5 hours'
             WHERE pid = $2",
        )
        .bind(dead)
        .bind(pid)
        .execute(db)
        .await
        .unwrap();
        assert!(!heartbeat(&ctx, pid, Some(uuid::Uuid::new_v4()), 10).await.unwrap(), "another token renews nothing");
        let swept = run_sweep(&ctx).await.unwrap();
        assert!(swept["jobs_requeued"].as_u64().unwrap() >= 1, "{swept}");
        // The test profile runs the re-queued job at once: a new worker claimed it with a new token and finished it.
        let after: Value = request.get(&format!("/api/plans/export/{pid}")).await.json();
        assert_eq!(after["status"], "completed", "{after}");
        let second = token(db).await.expect("the new claim wrote a token");
        assert_ne!(second, dead);
        assert!(!heartbeat(&ctx, pid, Some(dead), 90).await.unwrap(), "the old worker's lease is gone");

        // A live lease is renewed by its own heartbeat, which the sweep then leaves alone.
        let live = uuid::Uuid::new_v4();
        sqlx::query(
            "UPDATE bulk_jobs SET status = 'running', claim_token = $1, updated_at = NOW() - INTERVAL '5 hours'
             WHERE pid = $2",
        )
        .bind(live)
        .bind(pid)
        .execute(db)
        .await
        .unwrap();
        assert!(heartbeat(&ctx, pid, Some(live), 95).await.unwrap(), "its own heartbeat renews the lease");
        run_sweep(&ctx).await.unwrap();
        assert_eq!(token(db).await, Some(live), "a renewed lease is not reclaimed");
        sqlx::query("UPDATE bulk_jobs SET status = 'failed' WHERE pid = $1")
            .bind(pid)
            .execute(db)
            .await
            .unwrap();
    })
    .await;
    unsafe { std::env::remove_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR") };
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_job_whose_hand_off_failed_is_handed_over_again() {
    super::isolate_search_index();
    let dir = tempfile::tempdir().expect("tempdir");
    // SAFETY: `#[serial]` — nothing else runs while this is set.
    unsafe { std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR", dir.path()) };
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let body = r#"{"kind":"Project","name":"Owed hand-off plan"}"#;
        let key = format!("au93-{}", uuid::Uuid::new_v4());
        let (code, first) = import(&request, "jsonl", body, Some(&key), "review").await;
        assert_eq!(code, 202, "{first}");
        let id = first["job_id"].as_str().unwrap().to_string();
        let pid = uuid::Uuid::parse_str(&id).unwrap();
        let dispatched = |db| async move {
            sqlx::query_scalar::<_, Option<project_portfolio_management::datetime::OffsetDateTime>>(
                "SELECT dispatched_at FROM bulk_jobs WHERE pid = $1",
            )
            .bind(pid)
            .fetch_one(db)
            .await
            .unwrap()
        };
        assert!(dispatched(db).await.is_some(), "a handed-over job says so");
        // As if the hand-off had failed after the job row committed (AU-93).
        let owe = |db| async move {
            sqlx::query("UPDATE bulk_jobs SET status = 'queued', dispatched_at = NULL, claim_token = NULL WHERE pid = $1")
                .bind(pid)
                .execute(db)
                .await
                .unwrap();
        };
        owe(db).await;
        // A keyed replay hands it over again; the test profile runs it at once.
        let (code, again) = import(&request, "jsonl", body, Some(&key), "review").await;
        assert_eq!(code, 200, "{again}");
        assert_eq!(again["replayed"], true);
        assert_eq!(job(&request, &id).await["status"], "completed");
        assert!(dispatched(db).await.is_some());
        // And so does the sweep.
        owe(db).await;
        let swept = project_portfolio_management::controllers::bulk::run_sweep(&ctx).await.unwrap();
        assert!(swept["jobs_redispatched"].as_u64().unwrap() >= 1, "{swept}");
        assert_eq!(job(&request, &id).await["status"], "completed");
    })
    .await;
    unsafe { std::env::remove_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR") };
}

/// What another worker does between two rows of an import, in the transaction of the first of them, so that it is there
/// when the next is written. The job's key says what: `takeover` claims the job after row 1, `end` after the last of
/// three, `beat` after row 10, where the job renews its lease; `record` records row 2.
const MEANWHILE: &str = "
    CREATE OR REPLACE FUNCTION au156_meanwhile() RETURNS trigger LANGUAGE plpgsql AS $$
    BEGIN
        UPDATE bulk_jobs SET claim_token = gen_random_uuid()
            WHERE pid = NEW.job_pid AND idempotency_key LIKE CASE NEW.row_number
                WHEN 1 THEN 'au156-takeover-%' WHEN 3 THEN 'au156-end-%' WHEN 10 THEN 'au156-beat-%' END;
        INSERT INTO bulk_job_rows (job_pid, row_number, outcome)
            SELECT pid, 2, 'created' FROM bulk_jobs
            WHERE pid = NEW.job_pid AND NEW.row_number = 1 AND idempotency_key LIKE 'au156-record-%';
        RETURN NULL;
    END $$;
    -- A sequence keeps its count when the row is rolled back, so it tells of a third row that was tried in vain.
    DROP SEQUENCE IF EXISTS au156_tried;
    CREATE SEQUENCE au156_tried;
    CREATE OR REPLACE FUNCTION au156_try() RETURNS trigger LANGUAGE plpgsql AS $$
    BEGIN PERFORM nextval('au156_tried'); RETURN NEW; END $$;
    DROP TRIGGER IF EXISTS au156_try ON plans;
    CREATE TRIGGER au156_try BEFORE INSERT ON plans FOR EACH ROW
        WHEN (NEW.name LIKE 'Row three %') EXECUTE FUNCTION au156_try();
    DROP TRIGGER IF EXISTS au156_meanwhile ON bulk_job_rows;
    CREATE TRIGGER au156_meanwhile AFTER INSERT ON bulk_job_rows FOR EACH ROW
        EXECUTE FUNCTION au156_meanwhile()";

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_worker_that_lost_the_job_writes_none_of_the_rows_after() {
    super::isolate_search_index();
    let dir = tempfile::tempdir().expect("tempdir");
    // SAFETY: `#[serial]` — nothing else runs while this is set.
    unsafe { std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR", dir.path()) };
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let tag = uuid::Uuid::new_v4().simple().to_string();
        let keyed = |name: &str, code: &str| {
            json!({ "name": format!("{name} {tag}"), "kind": "Project",
                    "identifiers": [{ "scheme": "JiraProjectKey", "value": format!("{code}-{tag}") }] })
        };
        let parent: Value = request.post("/api/plans").json(&json!({ "name": "Parent", "kind": "Program" })).await.json();
        let (_, first) = import(&request, "jsonl", &keyed("Held", "HELD").to_string(), None, "review").await;
        assert_eq!(job(&request, first["job_id"].as_str().unwrap()).await["counts"]["created"], 1);
        // The plans of this test but for the first row's, and what waits for a review.
        let held = |db| {
            let like = format!("%{tag}");
            async move {
                sqlx::query_scalar::<_, String>(
                    "SELECT 'plan ' || name || ' under ' || COALESCE(parent_pid::text, '-') FROM plans
                      WHERE name LIKE $1 AND name NOT LIKE 'Row %'
                     UNION ALL
                     SELECT 'review' FROM review_queue_items WHERE candidate->>'name' LIKE $1",
                )
                .bind(like)
                .fetch_all(db)
                .await
                .unwrap()
            }
        };
        let before = held(db).await;
        assert_eq!(before, [format!("plan Held {tag} under -")]);
        let mut moved = keyed("Held", "HELD");
        moved["parent_ref"] = parent["pid"].clone();
        let rows = [
            ("created", keyed("New", "NEW").to_string()),
            ("queued", json!({ "name": format!("Held {tag}"), "kind": "Project" }).to_string()),
            ("updated", keyed("Renamed", "HELD").to_string()),
            ("moved", moved.to_string()),
            ("unchanged", keyed("Held", "HELD").to_string()),
            ("refused", json!({ "name": "  ", "kind": "Project" }).to_string()),
            ("not a row", "{ not json".to_string()),
        ];
        let import_two = async |what: &str, n: usize, second: &str| {
            let body = format!("{}\n{second}\n{}",
                keyed(&format!("Row one {what} {n}"), &format!("ONE-{what}-{n}")),
                keyed(&format!("Row three {what} {n}"), &format!("THREE-{what}-{n}")));
            let key = format!("au156-{what}-{tag}-{n}");
            let (code, started) = import(&request, "jsonl", &body, Some(&key), "review").await;
            assert_eq!(code, 202, "{started}");
            started["job_id"].as_str().unwrap().to_string()
        };
        let recorded = async |id: &str| -> Vec<(i32, String)> {
            sqlx::query_as("SELECT row_number, outcome FROM bulk_job_rows WHERE job_pid = $1::uuid ORDER BY row_number")
                .bind(id)
                .fetch_all(db)
                .await
                .unwrap()
        };

        let tried = async || -> bool {
            sqlx::query_scalar("SELECT is_called FROM au156_tried").fetch_one(db).await.unwrap()
        };

        // Without another worker each second row does something, or there would be nothing to stop.
        let outcomes = ["created", "queued_for_review", "updated", "updated", "unchanged", "failed", "failed"];
        for n in [4, 5, 6] {
            let id = import_two("alone", n, &rows[n].1).await;
            assert_eq!(recorded(&id).await[1], (2, outcomes[n].to_string()), "{}", rows[n].0);
        }
        sqlx::raw_sql(MEANWHILE).execute(db).await.unwrap();
        for (n, (what, second)) in rows.iter().enumerate() {
            let id = import_two("takeover", n, second).await;
            assert_eq!(recorded(&id).await, [(1, "created".to_string())], "{what}: the second row is not recorded");
            assert_eq!(held(db).await, before, "{what}: nor is anything written for it");
            let left = job(&request, &id).await;
            assert_eq!(left["status"], "running", "{what}: the job is the other worker's to end: {left}");
            assert!(left["failure_reason"].is_null(), "{what}: {left}");
            assert!(!tried().await, "{what}: the third row is not tried");
        }
        // Nor does it try the row after the tenth, where it finds the lease gone when it says how far it is.
        let mut body: Vec<String> = (1..=10)
            .map(|n| keyed(&format!("Row {n} beat"), &format!("BEAT-{n}")).to_string())
            .collect();
        body.push(keyed("Row three beat", "BEAT-11").to_string());
        let key = format!("au156-beat-{tag}");
        let (_, started) = import(&request, "jsonl", &body.join("\n"), Some(&key), "review").await;
        let id = started["job_id"].as_str().unwrap();
        assert_eq!((recorded(id).await.len(), tried().await), (10, false));
        assert_eq!(job(&request, id).await["status"], "running");
        // Every row is written when the job is taken: the other worker still ends it.
        let id = import_two("end", 0, &rows[4].1).await;
        assert_eq!(recorded(&id).await.len(), 3);
        let left = job(&request, &id).await;
        assert_eq!((&left["status"], left["failure_reason"].is_null()), (&json!("running"), true), "{left}");
        // A row that is already recorded is not written again, whatever kind it is, and its record stands.
        for (n, (what, second)) in rows.iter().enumerate() {
            let id = import_two("record", n, second).await;
            let all = [1, 2, 3].map(|row| (row, "created".to_string()));
            assert_eq!(recorded(&id).await, all, "{what}: and the job goes on with the third row");
            assert_eq!(held(db).await, before, "{what}: nothing is written a second time");
            assert_eq!(job(&request, &id).await["status"], "completed", "{what}");
        }
        assert!(tried().await, "a third row that is tried is counted, so the checks above say something");
        sqlx::raw_sql("DROP TRIGGER au156_meanwhile ON bulk_job_rows; DROP FUNCTION au156_meanwhile();
             DROP TRIGGER au156_try ON plans; DROP FUNCTION au156_try(); DROP SEQUENCE au156_tried",
        )
            .execute(db)
            .await
            .unwrap();
        // The same rows with nobody in between.
        for n in 0..4 {
            let id = import_two("after", n, &rows[n].1).await;
            assert_eq!(recorded(&id).await[1], (2, outcomes[n].to_string()), "{}", rows[n].0);
        }
        sqlx::query("UPDATE bulk_jobs SET status = 'failed' WHERE status = 'running' AND idempotency_key LIKE 'au156-%'")
            .execute(db)
            .await
            .unwrap();
    })
    .await;
    unsafe { std::env::remove_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR") };
}

/// Starts an import whose worker dies at its first heartbeat, after ten rows: no write of the running job lands, not
/// the heartbeat and not the note that the job failed, so the job is left `running` as a killed process leaves it
/// (AU-88). The trigger fires only for a job whose key starts `au88-`.
async fn import_whose_worker_dies(
    request: &axum_test::TestServer,
    ctx: &axa::AppContext,
    body: &str,
    key: &str,
) {
    let db = project_portfolio_management::db::pool(ctx);
    let drop_fault = "DROP TRIGGER IF EXISTS au88_worker_dies ON bulk_jobs";
    // A trigger a panicking earlier run left behind is replaced.
    sqlx::query(drop_fault).execute(db).await.unwrap();
    sqlx::query(
        "CREATE OR REPLACE FUNCTION au88_worker_dies() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN RAISE EXCEPTION 'the worker died (AU-88 test)'; END $$",
    )
    .execute(db)
    .await
    .unwrap();
    sqlx::query(
        "CREATE TRIGGER au88_worker_dies BEFORE UPDATE ON bulk_jobs FOR EACH ROW
         WHEN (OLD.status = 'running' AND OLD.idempotency_key LIKE 'au88-%') EXECUTE FUNCTION au88_worker_dies()",
    )
    .execute(db)
    .await
    .unwrap();
    let _ = import(request, "jsonl", body, Some(key), "create").await;
    sqlx::query(drop_fault).execute(db).await.unwrap();
    sqlx::query("DROP FUNCTION IF EXISTS au88_worker_dies()")
        .execute(db)
        .await
        .unwrap();
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_job_whose_worker_died_takes_up_after_the_rows_it_recorded() {
    super::isolate_search_index();
    let dir = tempfile::tempdir().expect("tempdir");
    // SAFETY: `#[serial]` — nothing else runs while this is set.
    unsafe { std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR", dir.path()) };
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let tag = uuid::Uuid::new_v4().simple().to_string();
        // Twelve keyless rows, created without duplicate detection: nothing but the row records can tell a second
        // run that a row is already written. The thirteenth cannot be decoded.
        let mut rows: Vec<String> = (1..=12)
            .map(|n| json!({ "kind": "Project", "name": format!("Resumed {tag} plan {n:02}") }).to_string())
            .collect();
        rows.push("not json".into());
        let body = rows.join("\n");
        let plans = |db| {
            let like = format!("Resumed {tag} plan %");
            async move {
                sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM plans WHERE name LIKE $1")
                    .bind(like)
                    .fetch_one(db)
                    .await
                    .unwrap()
            }
        };
        let key = format!("au88-{tag}");
        import_whose_worker_dies(&request, &ctx, &body, &key).await;
        let (pid, status): (uuid::Uuid, String) =
            sqlx::query_as("SELECT pid, status FROM bulk_jobs WHERE idempotency_key = $1")
                .bind(&key)
                .fetch_one(db)
                .await
                .unwrap();
        assert_eq!(status, "running", "the dead worker left the job running");
        assert_eq!(plans(db).await, 10, "ten rows were written before the worker died");
        let recorded = |db| async move {
            sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM bulk_job_rows WHERE job_pid = $1")
                .bind(pid)
                .fetch_one(db)
                .await
                .unwrap()
        };
        assert_eq!(recorded(db).await, 10, "each with its record");

        // Its lease runs out; the sweep hands the job to a new worker, which the test profile runs at once.
        sqlx::query("UPDATE bulk_jobs SET updated_at = NOW() - INTERVAL '5 hours' WHERE pid = $1")
            .bind(pid)
            .execute(db)
            .await
            .unwrap();
        let swept = project_portfolio_management::controllers::bulk::run_sweep(&ctx).await.unwrap();
        assert!(swept["jobs_requeued"].as_u64().unwrap() >= 1, "{swept}");
        let st = job(&request, &pid.to_string()).await;
        assert_eq!(st["status"], "completed_with_errors", "{st}");
        assert_eq!(plans(db).await, 12, "no row was written twice, and none was left out");
        // The counts are those of the whole file, though this run wrote two of its rows.
        let c = &st["counts"];
        assert_eq!(c["total"], 13, "{st}");
        assert_eq!(c["created"], 12, "{st}");
        assert_eq!(c["failed"], 1, "{st}");
        assert_eq!(recorded(db).await, 13);
        let report = request
            .get(&format!("/api/plans/bulk-jobs/{pid}/errors?format=jsonl"))
            .await
            .text();
        assert_eq!(report.lines().count(), 1, "{report}");
        assert!(report.contains("\"row_number\":13"), "{report}");
        // Every plan it wrote can be found, whichever run wrote it.
        let found: Value = request.get(&format!("/api/plans/search?q=Resumed%20{tag}&limit=50")).await.json();
        assert_eq!(found.as_array().map(Vec::len), Some(12), "{found}");

        // Once the job's files have expired, the sweep removes its row records too; the counts stay on the job.
        sqlx::query("UPDATE bulk_jobs SET finished_at = NOW() - INTERVAL '90 days' WHERE pid = $1")
            .bind(pid)
            .execute(db)
            .await
            .unwrap();
        let swept = project_portfolio_management::controllers::bulk::run_sweep(&ctx).await.unwrap();
        assert!(swept["job_rows_deleted"].as_u64().unwrap() >= 13, "{swept}");
        assert_eq!(recorded(db).await, 0);
        assert_eq!(job(&request, &pid.to_string()).await["counts"]["created"], 12);

        // A job cancelled while it waits to start again still counts what its dead worker wrote.
        let key = format!("au88-{tag}-cancelled");
        import_whose_worker_dies(&request, &ctx, &body.replace("Resumed", "Stopped"), &key).await;
        let waiting: uuid::Uuid = sqlx::query_scalar(
            "UPDATE bulk_jobs SET status = 'queued', claim_token = NULL WHERE idempotency_key = $1 RETURNING pid",
        )
        .bind(&key)
        .fetch_one(db)
        .await
        .unwrap();
        let r: Value = request.post(&format!("/api/plans/bulk-jobs/{waiting}/cancel")).await.json();
        assert_eq!(r["status"], "cancelled", "{r}");
        let st = job(&request, &waiting.to_string()).await;
        assert_eq!(st["counts"]["created"], 10, "{st}");
        assert_eq!(st["counts"]["total"], 10, "{st}");
        assert_eq!(st["reconciles"], true, "{st}");
    })
    .await;
    unsafe { std::env::remove_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR") };
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn an_expired_file_that_cannot_be_removed_keeps_its_key_for_the_next_sweep() {
    use project_portfolio_management::controllers::bulk::run_sweep;
    super::isolate_search_index();
    let dir = tempfile::tempdir().expect("tempdir");
    // SAFETY: `#[serial]` — nothing else runs while this is set.
    unsafe { std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR", dir.path()) };
    let root = dir.path().to_path_buf();
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let r: Value = request.post("/api/plans/export").json(&json!({ "format": "jsonl" })).await.json();
        let job: uuid::Uuid = r["job_id"].as_str().unwrap().parse().unwrap();
        let (artifact, key): (uuid::Uuid, String) = sqlx::query_as(
            "SELECT a.pid, a.storage_key FROM artifacts a JOIN bulk_jobs j ON j.result_artifact = a.pid WHERE j.pid = $1",
        )
        .bind(job)
        .fetch_one(db)
        .await
        .unwrap();
        sqlx::query("UPDATE artifacts SET expires_at = NOW() - INTERVAL '1 day' WHERE pid = $1")
            .bind(artifact)
            .execute(db)
            .await
            .unwrap();
        let stored_key = |db| async move {
            sqlx::query_scalar::<_, Option<String>>("SELECT storage_key FROM artifacts WHERE pid = $1")
                .bind(artifact)
                .fetch_one(db)
                .await
                .unwrap()
        };
        // The file cannot be removed: a directory with something in it stands where it was (AU-94).
        let path = root.join(&key);
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir(&path).unwrap();
        std::fs::write(path.join("held"), b"x").unwrap();
        let swept = run_sweep(&ctx).await.unwrap();
        assert!(swept["artifacts_kept"].as_u64().unwrap() >= 1, "{swept}");
        assert_eq!(stored_key(db).await.as_deref(), Some(key.as_str()), "the key is kept for the retry");

        // Once it can be removed, the next sweep removes it and clears the key.
        std::fs::remove_dir_all(&path).unwrap();
        std::fs::write(&path, b"x").unwrap();
        let swept = run_sweep(&ctx).await.unwrap();
        assert!(swept["artifacts_deleted"].as_u64().unwrap() >= 1, "{swept}");
        assert_eq!(stored_key(db).await, None);
        assert!(!path.exists());
    })
    .await;
    unsafe { std::env::remove_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR") };
}
