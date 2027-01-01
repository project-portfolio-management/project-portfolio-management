//! Oversight bulk-read/export request tests (SEC-PPM-2): `GET
//! /api/auditor/evidence-pack` and `GET /api/auditor/trail` each write an
//! `audit_logs` row for the act of reading/exporting, not just for the
//! rows they read — the same posture `agents/share/bulk-import-export.md`
//! §8 requires of a bulk export.
//!
//! `#[ignore]`d: needs PostgreSQL; run with `cargo test -- --ignored`.

use axa_test::prelude::*;
use axum::http::StatusCode;
use project_portfolio_management::app::App;
use serde_json::{Value, json};
use serial_test::serial;

/// Every `action` recorded in `/api/plans/audit/recent`.
fn recorded_actions(rows: &Value) -> Vec<&str> {
    rows.as_array()
        .expect("audit rows array")
        .iter()
        .map(|r| r["action"].as_str().expect("action"))
        .collect()
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn evidence_pack_export_is_audited() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let response = request.get("/api/auditor/evidence-pack?format=json").await;
        assert_eq!(response.status_code(), 200, "evidence pack should succeed");

        let audit: Value = request.get("/api/plans/audit/recent").await.json();
        let actions = recorded_actions(&audit);
        assert!(
            actions.contains(&"oversight_evidence_pack_exported"),
            "the export act itself should be audited, got {actions:?}"
        );
        let row = audit
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["action"] == "oversight_evidence_pack_exported")
            .expect("the exported-audit row");
        assert_eq!(row["snapshot"]["format"], "json");
        assert!(
            row["snapshot"]["from"].is_string() && row["snapshot"]["to"].is_string(),
            "the audit row should name the requested window, got {row}"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn auditor_trail_read_is_audited() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let response = request.get("/api/auditor/trail?limit=10").await;
        assert_eq!(response.status_code(), 200, "auditor trail should succeed");

        let audit: Value = request.get("/api/plans/audit/recent").await.json();
        let actions = recorded_actions(&audit);
        assert!(
            actions.contains(&"oversight_auditor_trail_read"),
            "the read act itself should be audited, got {actions:?}"
        );
        let row = audit
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["action"] == "oversight_auditor_trail_read")
            .expect("the read-audit row");
        assert_eq!(row["snapshot"]["limit"], 10);
        request
            .get("/api/auditor/trail?actor=nobody&action=plan_created&entity=00000000-0000-0000-0000-000000000000&from=2020-01-01&to=2030-01-01T00:00:00Z")
            .await
            .assert_status_ok();
    })
    .await;
}

/// RE-33: the trail is in the order rows were written, not in the order of the clocks that stamped them. A row from
/// an instance whose clock runs five minutes ahead, written first, stays behind the row written after it.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn the_audit_trail_is_in_the_order_written_not_the_order_of_the_clocks() {
    use project_portfolio_management::compliance::audit_integrity::{AuditInput, digests};
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let entity = uuid::Uuid::new_v4();
        let ahead_micros: i64 = sqlx::query_scalar(
            "SELECT (extract(epoch FROM date_trunc('microseconds', now() + interval '5 minutes')) * 1000000)::bigint",
        )
        .fetch_one(db)
        .await
        .expect("a time five minutes ahead");
        // Digests as the service would make them, so the integrity checks other tests run still pass.
        let stamp = digests(&AuditInput {
            entity_pid: entity,
            action: "written_first_by_a_fast_clock",
            actor: None,
            snapshot: None,
            created_at_micros: ahead_micros,
        });
        sqlx::query(
            "INSERT INTO audit_logs (entity_pid, action, actor, snapshot, created_at, hash, hash_sha3, mac)
             VALUES ($1, 'written_first_by_a_fast_clock', NULL, NULL, to_timestamp($2::double precision / 1000000), $3, $4, $5)",
        )
        .bind(entity)
        .bind(ahead_micros)
        .bind(stamp.sha256)
        .bind(stamp.sha3)
        .bind(stamp.mac)
        .execute(db)
        .await
        .expect("the first row");
        project_portfolio_management::models::audit_logs::Model::record_on(db, entity, "written_second", None, None)
            .await
            .expect("the second row");

        let trail: Value = request.get(&format!("/api/auditor/trail?entity={entity}")).await.json();
        let actions: Vec<&str> = trail["rows"]
            .as_array()
            .expect("rows")
            .iter()
            .filter_map(|r| r["action"].as_str())
            .collect();
        assert_eq!(
            actions,
            ["written_second", "written_first_by_a_fast_clock"],
            "newest written first, whatever each row's clock said"
        );

        // The evidence pack lists the same rows oldest written first. Its window reaches past the fast clock's row.
        // From a minute ago, so the 2000-row cap cannot push these two out on a busy test database.
        let from: String = sqlx::query_scalar(
            "SELECT to_char((now() - interval '1 minute') AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')",
        )
        .fetch_one(db)
        .await
        .expect("a minute ago");
        let pack: Value = request
            .get(&format!("/api/auditor/evidence-pack?format=json&from={from}&to=2099-01-01T00:00:00Z"))
            .await
            .json();
        let entity = entity.to_string();
        let in_pack: Vec<&str> = pack["audit_rows"]
            .as_array()
            .expect("audit_rows")
            .iter()
            .filter(|r| r["entity_pid"] == entity.as_str())
            .filter_map(|r| r["action"].as_str())
            .collect();
        assert_eq!(in_pack, ["written_first_by_a_fast_clock", "written_second"], "{pack}");
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn compliance_and_risk_views_name_each_material_finding() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let plan: Value = request
            .post("/api/plans?force=true")
            .json(&json!({
                "kind": "Project",
                "name": "Overdue governed plan",
                "target_date": "2020-01-01"
            }))
            .await
            .json();
        let plan = plan["pid"].as_str().unwrap().to_string();
        let escalated: Value = request
            .post(&format!("/api/plans/{plan}/risks"))
            .json(&json!({ "title": "Escalated ownerless", "probability": 5, "impact": 5 }))
            .await
            .json();
        request
            .post(&format!(
                "/api/plans/{plan}/risks/{}/escalate",
                escalated["pid"].as_str().unwrap()
            ))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/plans/{plan}/risks"))
            .json(&json!({
                "title": "Review overdue",
                "probability": 4,
                "impact": 4,
                "review_date": "2020-01-01"
            }))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/plans/{plan}/gate-reviews"))
            .json(&json!({ "gate": "g0_concept", "decision": "approved" }))
            .await
            .assert_status_ok();
        request
            .post("/api/plans?force=true")
            .json(&json!({
                "kind": "Project",
                "name": "Overdue unreviewed plan",
                "target_date": "2020-01-01"
            }))
            .await
            .assert_status_ok();

        // A review window outside 1 to 365 is refused, not moved to a bound or to the default (RCA-IN-2).
        for bad in ["0", "366"] {
            request
                .get(&format!("/api/compliance/findings?review_days={bad}"))
                .await
                .assert_status(StatusCode::UNPROCESSABLE_ENTITY);
        }
        let findings: Value = request
            .get("/api/compliance/findings?review_days=1")
            .await
            .json();
        let rules: Vec<&str> = findings["findings"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|row| row["rule"].as_str())
            .collect();
        for expected in [
            "overdue_item_without_recent_gate_review",
            "escalated_risk_without_owner",
            "risk_past_review_date",
            "gate_approval_without_approver",
        ] {
            assert!(rules.contains(&expected), "missing {expected}: {rules:?}");
        }

        // SAFETY: this database test is serial and the risk view reads the
        // setting per request rather than caching it.
        unsafe {
            std::env::set_var(
                "PROJECT_PORTFOLIO_MANAGEMENT_RISK_APPETITE",
                r#"{"max_open_exposure":1,"max_item_exposure":1}"#,
            );
        }
        let heatmap: Value = request.get("/api/risk/heatmap").await.json();
        assert!(
            heatmap["breaches"]
                .as_array()
                .is_some_and(|rows| rows.len() >= 2)
        );
        unsafe {
            std::env::remove_var("PROJECT_PORTFOLIO_MANAGEMENT_RISK_APPETITE");
        }
    })
    .await;
}
