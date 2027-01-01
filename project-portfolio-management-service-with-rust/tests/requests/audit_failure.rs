//! CQ-3: an audit row that cannot be written for a kept write is logged and counted, never
//! dropped silently. The insert is made to fail by running it in a transaction PostgreSQL has
//! already aborted.
//!
//! `#[ignore]`d: needs PostgreSQL; run with `cargo test -- --ignored`.

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use project_portfolio_management::metrics::Metrics;
use project_portfolio_management::models::audit_logs::Model as AuditModel;
use serde_json::{Value, json};
use serial_test::serial;
use uuid::Uuid;

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_failed_audit_write_is_counted_not_dropped() {
    request::<App, _, _>(|_request, ctx| async move {
        let failed = || Metrics::global().unwrap().audit_write_failed_total.get();
        let before = failed();

        // A good write is not counted.
        AuditModel::record_or_log_on(
            project_portfolio_management::db::pool(&ctx),
            Uuid::new_v4(),
            "cq3_ok",
            None,
            None,
        )
        .await;
        assert!(
            (failed() - before).abs() < f64::EPSILON,
            "a written row is not a failure"
        );

        // An aborted transaction refuses every further statement, the audit insert included.
        let mut tx = project_portfolio_management::db::begin(&ctx)
            .await
            .expect("begin");
        assert!(sqlx::query("SELECT 1/0").execute(tx.conn()).await.is_err());
        AuditModel::record_or_log_on(tx.conn(), Uuid::new_v4(), "cq3_failed", None, None).await;
        drop(tx); // rolls back
        assert!(
            (failed() - before - 1.0).abs() < f64::EPSILON,
            "the failed audit write is counted once"
        );
    })
    .await;
}

/// NFR-6 / CQ-3: a write whose audit row cannot be written is refused, and nothing of it remains. The
/// audit insert is made to fail by a trigger that refuses one action, so the write itself is fine and only
/// its audit row is not. Announcements stand for the writes whose audit moved into their transaction.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_write_whose_audit_row_cannot_be_written_is_refused() {
    use serde_json::{Value, json};
    request::<App, _, _>(|request, ctx| async move {
        let failed = || Metrics::global().unwrap().audit_write_failed_total.get();
        sqlx::raw_sql("CREATE OR REPLACE FUNCTION cq3_refuse_audit() RETURNS trigger AS $$
                 BEGIN RAISE EXCEPTION 'cq3: the audit table is unavailable'; END; $$ LANGUAGE plpgsql;
                 DROP TRIGGER IF EXISTS cq3_refuse ON audit_logs;
                 CREATE TRIGGER cq3_refuse BEFORE INSERT ON audit_logs FOR EACH ROW
                     WHEN (NEW.action = 'announcement_published') EXECUTE FUNCTION cq3_refuse_audit();").execute(project_portfolio_management::db::pool(&ctx))
            .await
            .unwrap();
        let title = format!("Audit refusal {}", Uuid::new_v4());
        let before = failed();
        let refused = request
            .post("/api/announcements")
            .json(&json!({ "title": title, "body": "this must not be kept" }))
            .await;
        let feed: Value = request.get("/api/announcements").await.json();
        let counted = failed() - before;
        // Put the table back before any assertion can stop the test.
        sqlx::raw_sql("DROP TRIGGER IF EXISTS cq3_refuse ON audit_logs; DROP FUNCTION IF EXISTS cq3_refuse_audit();").execute(project_portfolio_management::db::pool(&ctx))
            .await
            .unwrap();

        assert_eq!(refused.status_code(), 500, "{}", refused.text());
        assert_eq!(refused.json::<Value>()["code"], "audit_unavailable");
        let kept = feed["announcements"].as_array().unwrap().iter().any(|a| a["title"] == title.as_str());
        assert!(!kept, "the write was rolled back with its audit row");
        assert!((counted - 1.0).abs() < f64::EPSILON, "the refusal is counted once, got {counted}");

        // With the audit table back, the same request succeeds and is audited.
        let ok = request.post("/api/announcements").json(&json!({ "title": title, "body": "now it is kept" })).await;
        assert_eq!(ok.status_code(), 200, "{}", ok.text());
    })
    .await;
}

/// AU-13: the same for the plan itself, under the default event transport: a create, an edit, a delete and a merge whose
/// audit row is refused answer `500` and change nothing, and no event says that they happened.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_plan_write_whose_audit_row_cannot_be_written_is_refused() {
    use serde_json::{Value, json};
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let failed = || Metrics::global().unwrap().audit_write_failed_total.get();
        let mark = Uuid::new_v4().to_string();
        let make = async |name: String| {
            let made: Value = request.post("/api/plans?force=true").json(&json!({ "name": name })).await.json();
            made["pid"].as_str().expect("pid").to_string()
        };
        let (kept, other) = (make(format!("AU-13 {mark} A")).await, make(format!("AU-13 {mark} B")).await);
        let rows = async || {
            sqlx::query_as::<_, (String, Value, bool)>(
                "SELECT name, data, deleted_at IS NULL FROM plans WHERE name LIKE '%' || $1 || '%' ORDER BY id",
            )
            .bind(&mark)
            .fetch_all(db)
            .await
            .unwrap()
        };
        let events = async || {
            let all: Value = request.get("/api/plans/events/recent").await.json();
            all.as_array().unwrap().iter().filter(|e| e["name"].as_str().unwrap().contains(&mark)).count()
        };
        let (rows_before, events_before, failed_before) = (rows().await, events().await, failed());
        assert_eq!((rows_before.len(), events_before), (2, 2));

        sqlx::raw_sql("CREATE OR REPLACE FUNCTION au13_refuse_audit() RETURNS trigger AS $$
                 BEGIN RAISE EXCEPTION 'au13: the audit table is unavailable'; END; $$ LANGUAGE plpgsql;
                 DROP TRIGGER IF EXISTS au13_refuse ON audit_logs;
                 CREATE TRIGGER au13_refuse BEFORE INSERT ON audit_logs FOR EACH ROW
                     WHEN (NEW.action IN ('created', 'updated', 'deleted', 'merged')) EXECUTE FUNCTION au13_refuse_audit();")
            .execute(db)
            .await
            .unwrap();
        let answers = [
            ("create", request.post("/api/plans?force=true").json(&json!({ "name": format!("AU-13 {mark} C") })).await),
            ("edit", request.put(&format!("/api/plans/{kept}")).json(&json!({ "name": format!("AU-13 {mark} D") })).await),
            ("delete", request.delete(&format!("/api/plans/{kept}")).await),
            ("merge", request.post("/api/plans/merge").json(&json!({ "main_pid": kept, "duplicate_pid": other })).await),
        ];
        let (rows_after, events_after, counted) = (rows().await, events().await, failed() - failed_before);
        // Put the table back before any assertion can stop the test.
        sqlx::raw_sql("DROP TRIGGER IF EXISTS au13_refuse ON audit_logs; DROP FUNCTION IF EXISTS au13_refuse_audit();")
            .execute(db)
            .await
            .unwrap();

        for (what, answer) in answers {
            assert_eq!(answer.status_code(), 500, "{what}: {}", answer.text());
            assert_eq!(answer.json::<Value>()["code"], "audit_unavailable", "{what}");
        }
        assert_eq!(rows_after, rows_before, "nothing of any of them remains");
        assert_eq!(events_after, events_before, "and no event says otherwise");
        assert!((counted - 4.0).abs() < f64::EPSILON, "each refusal is counted once, got {counted}");

        // With the audit table back, the delete succeeds and is audited.
        assert_eq!(request.delete(&format!("/api/plans/{kept}")).await.status_code(), 200);
        let audited: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM audit_logs WHERE entity_pid = $1::uuid AND action = 'deleted'")
            .bind(&kept)
            .fetch_one(db)
            .await
            .unwrap();
        assert_eq!(audited, 1);
    })
    .await;
}

/// An outage while the audit row is written is answered as one (`503`, `Retry-After`), and a template create that
/// cannot be undone says which plans stay.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn an_outage_and_an_undo_that_fails_are_both_said() {
    use serde_json::{Value, json};
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let refuse = async |actions: &str, code: &str| {
            sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
                "CREATE OR REPLACE FUNCTION au13_code() RETURNS trigger AS $$
                 BEGIN
                     -- Of the deletes, only that of a plan below another is refused.
                     IF NEW.action <> 'deleted' OR EXISTS (
                         SELECT 1 FROM plans WHERE pid = NEW.entity_pid AND parent_pid IS NOT NULL
                     ) THEN RAISE EXCEPTION 'au13' USING ERRCODE = '{code}'; END IF;
                     RETURN NEW;
                 END; $$ LANGUAGE plpgsql;
                 DROP TRIGGER IF EXISTS au13_code ON audit_logs;
                 CREATE TRIGGER au13_code BEFORE INSERT ON audit_logs FOR EACH ROW
                     WHEN (NEW.action IN ({actions})) EXECUTE FUNCTION au13_code();"
            )))
            .execute(db)
            .await
            .unwrap();
        };
        let mark = Uuid::new_v4().to_string();
        let made: Value = request
            .post("/api/plans?force=true")
            .json(&json!({ "name": format!("Undo {mark}") }))
            .await
            .json();
        request
            .post("/api/plans?force=true")
            .json(&json!({ "name": format!("Below {mark}"), "parent_ref": made["pid"] }))
            .await
            .assert_status_ok();
        let saved: Value = request
            .post(&format!(
                "/api/plans/{}/save-as-template",
                made["pid"].as_str().unwrap()
            ))
            .json(&json!({ "name": format!("Template {mark}") }))
            .await
            .json();
        let from = format!(
            "/api/plans/from-template/{}",
            saved["pid"].as_str().unwrap_or_else(|| panic!("{saved}"))
        );
        let live = async |name: &str| -> i64 {
            sqlx::query_scalar("SELECT COUNT(*) FROM plans WHERE name = $1 AND deleted_at IS NULL")
                .bind(name)
                .fetch_one(db)
                .await
                .unwrap()
        };
        let (undone, stays) = (format!("Undone {mark}"), format!("Stays {mark}"));

        refuse("'created'", "57P03").await;
        let outage = request
            .post("/api/plans?force=true")
            .json(&json!({ "name": format!("Outage {mark}") }))
            .await;
        refuse("'plan_template_instantiated'", "P0001").await;
        let all_undone = request.post(&from).json(&json!({ "name": undone })).await;
        refuse("'plan_template_instantiated', 'deleted'", "P0001").await;
        let not_undone = request.post(&from).json(&json!({ "name": stays })).await;
        // Put the table back before any assertion can stop the test.
        sqlx::raw_sql(
            "DROP TRIGGER IF EXISTS au13_code ON audit_logs; DROP FUNCTION IF EXISTS au13_code();",
        )
        .execute(db)
        .await
        .unwrap();

        assert_eq!(outage.status_code(), 503, "{}", outage.text());
        assert!(outage.headers().contains_key("retry-after"));
        assert_eq!(all_undone.status_code(), 500, "{}", all_undone.text());
        assert_eq!(all_undone.json::<Value>()["code"], "audit_unavailable");
        assert_eq!(live(&undone).await, 0);
        assert_eq!(not_undone.status_code(), 500, "{}", not_undone.text());
        assert_eq!(not_undone.json::<Value>()["code"], "partly_created");
        // The plan below could not be deleted, so the one above it stays too, and both are named.
        let said = not_undone.text();
        assert!(said.contains("2 of the 2 plans"), "{said}");
        let left: Vec<String> = sqlx::query_scalar(
            "SELECT pid::text FROM plans WHERE deleted_at IS NULL
             AND (name = $1 OR parent_pid IN (SELECT pid FROM plans WHERE name = $1))",
        )
        .bind(&stays)
        .fetch_all(db)
        .await
        .unwrap();
        assert_eq!(left.len(), 2);
        assert!(
            left.iter().all(|pid| said.contains(pid)),
            "{left:?}: {said}"
        );
    })
    .await;
}

/// AU-159: a held import row that is rejected, and a checklist template that is deleted, are on record, or not done.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main requests:: -- --ignored`"]
async fn a_rejected_import_row_and_a_deleted_template_are_on_record_or_not_done() {
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let template = "/api/onboarding/templates/plan_closeout";
        request.delete(template).await.assert_status_success();
        let items = json!({ "items": [{ "title": "Switch off the lights", "offset_days": 1 }] });
        request.put(template).json(&items).await.assert_status_success();
        let held: String = sqlx::query_scalar(
            "INSERT INTO review_queue_items (pid, provenance, candidate, matches, status, source_line)
             VALUES (gen_random_uuid(), 'import', '{\"name\": \"Held\"}', '[]', 'pending', 7) RETURNING pid::text",
        )
        .fetch_one(db)
        .await
        .expect("held row");
        let reject = format!("/api/plans/review-queue/{held}/reject");
        let kept = async || -> (i64, i64) {
            sqlx::query_as(
                "SELECT (SELECT COUNT(*) FROM onboarding_templates WHERE kind = 'plan_closeout'),
                        (SELECT COUNT(*) FROM review_queue_items WHERE pid = $1::uuid AND status = 'pending')",
            )
            .bind(&held)
            .fetch_one(db)
            .await
            .expect("kept")
        };
        let recorded = async || -> Vec<(String, Value)> {
            sqlx::query_as(
                "SELECT action, snapshot FROM audit_logs
                  WHERE action IN ('import_row_rejected', 'onboarding_template_deleted') ORDER BY id",
            )
            .fetch_all(db)
            .await
            .expect("audit rows")
        };
        let before = recorded().await.len();

        sqlx::raw_sql(
            "CREATE OR REPLACE FUNCTION au159_refuse() RETURNS trigger AS $$
             BEGIN RAISE EXCEPTION 'au159'; END; $$ LANGUAGE plpgsql;
             CREATE TRIGGER au159_refuse BEFORE INSERT ON audit_logs FOR EACH ROW EXECUTE FUNCTION au159_refuse();",
        )
        .execute(db)
        .await
        .expect("trigger");
        let refused = [
            request.delete(template).await.status_code(),
            request.post(&reject).await.status_code(),
        ];
        sqlx::raw_sql("DROP TRIGGER au159_refuse ON audit_logs; DROP FUNCTION au159_refuse();")
            .execute(db)
            .await
            .expect("drop");
        assert_eq!(kept().await, (1, 1), "{refused:?}");

        request.delete(template).await.assert_status_success();
        // The second delete finds no template, and records nothing.
        request.delete(template).await.assert_status_success();
        request.post(&reject).await.assert_status_success();
        assert_eq!(kept().await, (0, 0));
        assert_eq!(
            recorded().await[before..],
            [
                ("onboarding_template_deleted".to_string(), json!({ "kind": "plan_closeout" })),
                ("import_row_rejected".to_string(), json!({ "job_pid": null, "source_line": 7 })),
            ]
        );
    })
    .await;
}
