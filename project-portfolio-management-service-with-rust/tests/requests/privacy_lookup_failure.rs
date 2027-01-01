//! CQ-6: when the privacy guard cannot tell whether a plan is private, it refuses with `503`
//! instead of letting the request through to the handler, and the failure is counted. The lookup
//! is made to fail by renaming its table for the length of one request.
//!
//! `#[ignore]`d: needs PostgreSQL; run with `cargo test -- --ignored`.

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use project_portfolio_management::metrics::Metrics;
use serde_json::{Value, json};
use serial_test::serial;

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_failed_privacy_lookup_refuses_and_is_counted() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let plan: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Lookup failure" }))
            .await
            .json();
        let pid = plan["pid"].as_str().unwrap().to_string();
        request
            .get(&format!("/api/plans/{pid}"))
            .await
            .assert_status_ok();

        let failed = || {
            Metrics::global()
                .unwrap()
                .visibility_lookup_failed_total
                .get()
        };
        let before = failed();
        sqlx::raw_sql("ALTER TABLE plan_access_settings RENAME TO plan_access_settings_cq6")
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .expect("rename");
        let res = request.get(&format!("/api/plans/{pid}")).await;
        sqlx::raw_sql("ALTER TABLE plan_access_settings_cq6 RENAME TO plan_access_settings")
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .expect("rename back");

        assert_eq!(res.status_code(), 503, "{}", res.text());
        assert_eq!(res.json::<Value>()["code"], "unavailable");
        assert!(failed() - before >= 1.0, "the failure is counted");
        request
            .get(&format!("/api/plans/{pid}"))
            .await
            .assert_status_ok();
    })
    .await;
}

/// An aggregate that filters through `hidden_plans` used to answer `200` with fewer rows when the
/// lookup failed. It now answers `503`; a write is not turned into one.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_failed_lookup_under_a_list_answers_503() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Aggregate failure" }))
            .await
            .assert_status_success();
        request.get("/api/plans").await.assert_status_ok();

        let before = Metrics::global()
            .unwrap()
            .visibility_lookup_failed_total
            .get();
        sqlx::raw_sql("ALTER TABLE plan_access_settings RENAME TO plan_access_settings_cq6")
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .expect("rename");
        let res = request.get("/api/plans").await;
        sqlx::raw_sql("ALTER TABLE plan_access_settings_cq6 RENAME TO plan_access_settings")
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .expect("rename back");

        assert_eq!(res.status_code(), 503, "{}", res.text());
        assert_eq!(res.json::<Value>()["code"], "unavailable");
        assert!(
            Metrics::global()
                .unwrap()
                .visibility_lookup_failed_total
                .get()
                - before
                >= 1.0
        );
        request.get("/api/plans").await.assert_status_ok();
    })
    .await;
}

/// AU-69: `check-duplicates` is a read by `POST`. A failed lookup under it answers `503` too, not `200` with fewer hits, which
/// reads as "no duplicates".
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_failed_lookup_under_check_duplicates_answers_503() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let name = "Duplicate under failure";
        request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": name }))
            .await
            .assert_status_success();
        let check = || {
            request
                .post("/api/plans/check-duplicates")
                .json(&json!({ "name": name }))
        };
        let found: Value = check().await.json();
        assert_eq!(found.as_array().map(Vec::len), Some(1), "{found}");

        sqlx::raw_sql("ALTER TABLE plan_access_settings RENAME TO plan_access_settings_au69")
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .expect("rename");
        let res = check().await;
        sqlx::raw_sql("ALTER TABLE plan_access_settings_au69 RENAME TO plan_access_settings")
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .expect("rename back");

        assert_eq!(res.status_code(), 503, "{}", res.text());
        assert_eq!(res.json::<Value>()["code"], "unavailable");
        assert_eq!(check().await.status_code(), 200);

        // The same request with an Idempotency-Key: the short answer is not kept and replayed once the fault is over.
        let key = axum::http::HeaderName::from_static("idempotency-key");
        let value = axum::http::HeaderValue::from_static("au69-check-duplicates");
        sqlx::raw_sql("ALTER TABLE plan_access_settings RENAME TO plan_access_settings_au69")
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .expect("rename");
        let faulted = check().add_header(key.clone(), value.clone()).await;
        sqlx::raw_sql("ALTER TABLE plan_access_settings_au69 RENAME TO plan_access_settings")
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .expect("rename back");
        assert_eq!(faulted.status_code(), 503, "{}", faulted.text());
        let retried = check().add_header(key, value).await;
        assert_eq!(retried.status_code(), 200, "{}", retried.text());
        assert_eq!(
            retried.json::<Value>().as_array().map(Vec::len),
            Some(1),
            "the retry is answered afresh"
        );
    })
    .await;
}

/// AU-83: the other two reads made by POST (an export and a ledger reconcile) answer 503 when a lookup fails, and the
/// export queues no job.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_failed_lookup_under_export_and_reconcile_answers_503() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Export under failure" }))
            .await
            .assert_status_success();
        let jobs = || async { request.get("/api/plans/bulk-jobs").await.json::<Value>() };
        let before = jobs().await.as_array().map(Vec::len);
        let csv = "cost_code,amount_minor,currency\nX1,100,USD\n";
        let fault = |on: bool| {
            let sql = if on {
                "ALTER TABLE plan_access_settings RENAME TO plan_access_settings_au83"
            } else {
                "ALTER TABLE plan_access_settings_au83 RENAME TO plan_access_settings"
            };
            sqlx::raw_sql(sql).execute(project_portfolio_management::db::pool(&ctx))
        };
        fault(true).await.expect("rename");
        let export = request.post("/api/plans/export").json(&json!({})).await;
        let reconcile = request.post("/api/ledger/reconcile").text(csv).await;
        fault(false).await.expect("rename back");
        assert_eq!(export.status_code(), 503, "{}", export.text());
        assert_eq!(reconcile.status_code(), 503, "{}", reconcile.text());
        assert_eq!(
            jobs().await.as_array().map(Vec::len),
            before,
            "no job was queued"
        );
        assert_eq!(
            request
                .post("/api/plans/export")
                .json(&json!({}))
                .await
                .status_code(),
            202
        );
        assert_eq!(
            request
                .post("/api/ledger/reconcile")
                .text(csv)
                .await
                .status_code(),
            200
        );
    })
    .await;
}

/// AU-86: an import queues a job that carries what was hidden from the caller. A failed lookup under it answers 503
/// and stores neither the file nor a job.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_failed_lookup_under_import_answers_503_and_stores_nothing() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let stored = |db| async move {
            sqlx::query_as::<_, (i64, i64)>(
                "SELECT (SELECT COUNT(*) FROM bulk_jobs), (SELECT COUNT(*) FROM artifacts WHERE kind = 'bulk_source')",
            )
            .fetch_one(db)
            .await
            .unwrap()
        };
        let before = stored(db).await;
        let import = || {
            request
                .post("/api/plans/import?format=jsonl")
                .content_type("text/plain")
                .text(r#"{"kind":"Project","name":"Import under failure"}"#)
        };
        sqlx::raw_sql("ALTER TABLE plan_access_settings RENAME TO plan_access_settings_au86")
            .execute(db)
            .await
            .expect("rename");
        let refused = import().await;
        sqlx::raw_sql("ALTER TABLE plan_access_settings_au86 RENAME TO plan_access_settings")
            .execute(db)
            .await
            .expect("rename back");
        assert_eq!(refused.status_code(), 503, "{}", refused.text());
        assert_eq!(refused.json::<Value>()["code"], "unavailable");
        assert_eq!(stored(db).await, before, "no file and no job were stored");
        let accepted = import().await;
        assert_eq!(accepted.status_code(), 202, "{}", accepted.text());
    })
    .await;
}

/// FR-11a: when `POST /api/plans` checks the search index for likely duplicates and the
/// visibility lookup fails, it fails closed with 503 and inserts no plan.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_failed_lookup_under_plan_create_answers_503_and_creates_nothing() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Create under failure" }))
            .await
            .assert_status_success();
        let count_plans = |db| async move {
            sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM plans")
                .fetch_one(db)
                .await
                .unwrap()
        };
        let before = count_plans(db).await;

        sqlx::raw_sql("ALTER TABLE plan_access_settings RENAME TO plan_access_settings_fr11a")
            .execute(db)
            .await
            .expect("rename");
        let refused = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Create under failure" }))
            .await;
        sqlx::raw_sql("ALTER TABLE plan_access_settings_fr11a RENAME TO plan_access_settings")
            .execute(db)
            .await
            .expect("rename back");

        assert_eq!(refused.status_code(), 503, "{}", refused.text());
        assert_eq!(refused.json::<Value>()["code"], "unavailable");
        assert_eq!(count_plans(db).await, before, "no plan was inserted");

        // Once the fault clears, normal duplicate conflict (409) and forced create (200) resume.
        let dup = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Create under failure" }))
            .await;
        assert_eq!(dup.status_code(), 409, "{}", dup.text());
        let forced = request
            .post("/api/plans?force=true")
            .json(&json!({ "kind": "Project", "name": "Create under failure" }))
            .await;
        assert_eq!(forced.status_code(), 200, "{}", forced.text());
    })
    .await;
}
