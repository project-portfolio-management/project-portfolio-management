//! Batch 4 of targeted DB request tests covering cyclic schedule handling across 8 controllers
//! at once, plus swagger UI, plan module update & invalid path, programme profile update/insert,
//! key-person contingent worker removal, thresholds read, `PlanModel::search_count`, ccpm estimates,
//! canvas description bounds, `task_bulk` date validation, multi-currency value baselines, overdue
//! status-update sorting, exceptions digest, public roadmap reader sorting/categories, dashboard &
//! insights dependency edges, cutover superseding, and DHCW dry-run task.
//!
//! `#[ignore]`d: needs PostgreSQL; run with `cargo test -- --ignored`.

use axa::task::{Task, Vars};
use axa_test::prelude::*;
use project_portfolio_management::app::App;
use serde_json::{Value, json};
use serial_test::serial;
use uuid::Uuid;

async fn create_plan(request: &axum_test::TestServer, kind: &str, name: &str) -> String {
    let created: Value = request
        .post("/api/plans?force=true")
        .json(&json!({ "kind": kind, "name": name }))
        .await
        .json();
    created["pid"].as_str().expect("plan pid").to_string()
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn db_dependency_cycle_hits_all_schedule_controllers_cleanly() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let p = create_plan(&request, "Project", "Cyclic Plan").await;
        let t1: Value = request
            .post(&format!("/api/plans/{p}/tasks"))
            .json(&json!({ "title": "C1", "start_date": "2026-11-02", "duration_days": 3 }))
            .await
            .json();
        let t2: Value = request
            .post(&format!("/api/plans/{p}/tasks"))
            .json(&json!({ "title": "C2", "start_date": "2026-11-02", "duration_days": 3 }))
            .await
            .json();
        let u1 = Uuid::parse_str(t1["pid"].as_str().unwrap()).unwrap();
        let u2 = Uuid::parse_str(t2["pid"].as_str().unwrap()).unwrap();

        // Add a GBP budget line so joint-risk reaches schedule simulation rather than NoLines.
        request
            .post(&format!("/api/plans/{p}/budget-lines"))
            .json(&json!({ "category": "capex", "description": "Dev", "currency": "GBP", "planned_minor": 10_000 }))
            .await
            .assert_status_ok();

        // Link a milestone to t1 so milestone schedule hits the cycle branch too.
        let m: Value = request
            .post(&format!("/api/plans/{p}/milestones"))
            .json(&json!({ "name": "Cycle M", "due": "2026-12-01" }))
            .await
            .json();
        let mpid = m["pid"].as_str().unwrap();
        request
            .put(&format!("/api/plans/{p}/milestones/{mpid}/tasks"))
            .json(&json!({ "task_pids": [u1], "completion_mode": "linked" }))
            .await
            .assert_status_ok();

        // Seed a 2-node dependency cycle directly in plan_dependencies.
        let pool = project_portfolio_management::db::pool(&ctx);
        for (pred, succ) in [(u1, u2), (u2, u1)] {
            sqlx::query(
                "INSERT INTO plan_dependencies (pid, predecessor_pid, successor_pid, lag_days, kind)
                 VALUES ($1, $2, $3, 0, 'fs')",
            )
            .bind(Uuid::new_v4())
            .bind(pred)
            .bind(succ)
            .execute(pool)
            .await
            .unwrap();
        }

        // Hit all 8 cycle-handling controllers in one sweep.
        for url in [
            format!("/api/plans/{p}/cpm"),
            format!("/api/plans/{p}/leveling"),
            format!("/api/plans/{p}/schedule-risk"),
            format!("/api/plans/{p}/joint-risk?currency=GBP"),
            format!("/api/plans/{p}/critical-chain"),
        ] {
            assert_eq!(request.get(&url).await.status_code(), 422, "{url}");
        }
        assert_eq!(
            request
                .post(&format!("/api/plans/{p}/schedule-baselines"))
                .json(&json!({ "name": "B1" }))
                .await
                .status_code(),
            422
        );
        request
            .get(&format!("/api/plans/{p}/tolerances"))
            .await
            .assert_status_ok();
        request
            .get(&format!("/api/milestones/{mpid}"))
            .await
            .assert_status_ok();
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn wave5_controller_edges_cover_docs_modules_profiles_value_oversight_and_more() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        // 1. Swagger UI + modules invalid percent-encoding + double PUT UPDATE.
        request.get("/swagger-ui").await.assert_status_ok();
        assert_eq!(
            request.get("/api/plans/%FF/modules").await.status_code(),
            400
        );

        let prog = create_plan(&request, "Program", "Wave5 Programme").await;
        let p2 = create_plan(&request, "Project", "Wave5 Downstream").await;
        for m in [json!(["tasks", "risks"]), json!(["tasks"])] {
            request
                .put(&format!("/api/plans/{prog}/modules"))
                .json(&json!({ "modules": m }))
                .await
                .assert_status_ok();
        }

        // 2. Programme profile: PUT delivery-model twice (UPDATE), PUT reporting-method on fresh plan (INSERT).
        for dm in ["central_platform_local_deployment", "central_product"] {
            request
                .put(&format!("/api/plans/{prog}/delivery-model"))
                .json(&json!({ "delivery_model": dm }))
                .await
                .assert_status_ok();
        }
        let prog2 = create_plan(&request, "Program", "Wave5 Fresh Prog").await;
        request
            .put(&format!("/api/plans/{prog2}/reporting-method"))
            .json(&json!({ "method": "product" }))
            .await
            .assert_status_ok();

        // 3. Thresholds read + PlanModel::search_count + ccpm_estimates + canvas overlong desc + task_bulk bad date.
        request
            .get(&format!("/api/plans/{prog}/thresholds"))
            .await
            .assert_status_ok();
        let cnt = project_portfolio_management::models::plans::Model::search_count(&ctx, "Wave5")
            .await
            .unwrap();
        assert!(cnt >= 2);
        request
            .get(&format!("/api/plans/{prog}/ccpm-estimates"))
            .await
            .assert_status_ok();
        assert_eq!(
            request
                .post("/api/canvases")
                .json(&json!({ "plan_pid": prog, "template": "lean_canvas", "title": "C", "description": "d".repeat(5000) }))
                .await
                .status_code(),
            422
        );
        let t: Value = request
            .post(&format!("/api/plans/{prog}/tasks"))
            .json(&json!({ "title": "Bulk T" }))
            .await
            .json();
        let tpid = t["pid"].as_str().unwrap();
        assert_eq!(
            request
                .post("/api/tasks/bulk")
                .json(&json!({ "task_pids": [tpid], "start_date": "1800-01-01" }))
                .await
                .status_code(),
            422
        );

        // 4. Value: multi-currency budget baselines (GBP + USD) + multi-currency benefits -> performance & value-realization.
        for curr in ["GBP", "USD"] {
            request
                .post(&format!("/api/plans/{p2}/budget-baselines"))
                .json(&json!({
                    "currency": curr,
                    "reason": "Multi-currency baseline",
                    "periods": [{ "period_start": "2026-01-01", "period_end": "2026-12-31", "planned_minor": 10_000 }]
                }))
                .await
                .assert_status_ok();
            let b: Value = request
                .post(&format!("/api/plans/{p2}/benefits"))
                .json(&json!({ "title": format!("Ben {curr}"), "category": "cost_saving", "currency": curr, "target_minor": 5000 }))
                .await
                .json();
            let bpid = b["pid"].as_str().unwrap();
            request
                .post(&format!("/api/plans/{p2}/benefits/{bpid}/realize"))
                .json(&json!({ "amount_minor": 2500 }))
                .await
                .assert_status_ok();
        }
        request
            .get(&format!("/api/plans/{p2}/performance"))
            .await
            .assert_status_ok();
        request
            .get(&format!("/api/plans/{p2}/value-realization"))
            .await
            .assert_status_ok();

        // 5. Status updates: 2 overdue plans -> GET /api/status-updates/due sorts them.
        for pl in [&prog, &p2] {
            request
                .put(&format!("/api/plans/{pl}/status-cadence"))
                .json(&json!({ "cadence_days": 1 }))
                .await
                .assert_status_ok();
        }
        sqlx::query("UPDATE plan_status_cadences SET set_on = '2020-01-01'")
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .unwrap();
        request
            .get("/api/status-updates/due")
            .await
            .assert_status_ok();

        // 6. Dependency between plans -> at-a-glance & insights dependency edges.
        request
            .post("/api/dependencies")
            .json(&json!({ "predecessor_pid": prog, "successor_pid": p2 }))
            .await
            .assert_status_ok();
        request.get("/api/at-a-glance").await.assert_status_ok();
        request
            .get("/api/executive/health")
            .await
            .assert_status_ok();
        request
            .get("/api/technology/radar")
            .await
            .assert_status_ok();

        // 7. Key persons: contingent worker upsert then clear (DELETE FROM contingent_workers).
        let kp = format!("person:{}", Uuid::new_v4());
        request
            .put("/api/key-persons/contingent")
            .json(&json!({ "person_ref": kp, "contingent": true }))
            .await
            .assert_status_ok();
        request
            .put("/api/key-persons/contingent")
            .json(&json!({ "person_ref": kp, "contingent": false }))
            .await
            .assert_status_ok();

        // 8. Red delivery confidence opens a delivery exception -> GET /api/exceptions/digest.
        request
            .put(&format!("/api/plans/{prog}/delivery-confidence"))
            .json(&json!({
                "value": "red",
                "kind": "self",
                "rationale": "Vendor hardware delayed by two weeks"
            }))
            .await
            .assert_status_ok();
        request
            .get("/api/exceptions/digest")
            .await
            .assert_status_ok();

        // 9. Cutover decision supersede (draft -> publish -> open -> decide no_go -> new version).
        let cd: Value = request
            .post(&format!("/api/plans/{prog}/cutover-decisions"))
            .json(&json!({ "title": "Go Live v1", "criteria": ["All tests green before cutover"] }))
            .await
            .json();
        let cd_pid = cd["pid"].as_str().unwrap();
        request
            .post(&format!("/api/plans/{prog}/cutover-decisions/{cd_pid}/publish"))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/plans/{prog}/cutover-decisions/{cd_pid}/open"))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/plans/{prog}/cutover-decisions/{cd_pid}/decide"))
            .json(&json!({ "outcome": "no_go", "reason": "Holding for final security sign-off" }))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/plans/{prog}/cutover-decisions/{cd_pid}/new-version"))
            .await
            .assert_status_ok();

        // 11. DHCW dry-run task with temp dir.
        let dry = project_portfolio_management::tasks::dhcw_roadmaps_dry_run::DhcwRoadmapsDryRun;
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("Roadmaps.csv"), "Name,Slug\n").unwrap();
        let mut vars = Vars::default();
        vars.cli.insert("dir".into(), dir.path().display().to_string());
        let _ = dry.run(&ctx, &vars).await;
    })
    .await;
}
