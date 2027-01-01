//! Wave 9 request-level coverage tests targeting remaining bottom-percentage modules:
//! `tasks::dhcw_roadmaps_apply`, `tasks::deployment_rename`, `tasks::search`,
//! `critical_chain`, `schedule_baselines`, `meeting_actions`, `buffers`, `fever`,
//! `exceptions_digest`, and `flow_metrics`.

use std::collections::BTreeMap;

use axa::task::{Task as _, Vars};
use axa_test::prelude::*;
use project_portfolio_management::app::App;
use project_portfolio_management::db;
use serde_json::{Value, json};
use serial_test::serial;
use uuid::Uuid;

async fn create_plan(request: &TestServer, kind: &str, name: &str) -> String {
    let body: Value = request
        .post("/api/plans?force=true")
        .json(&json!({ "kind": kind, "name": name }))
        .await
        .json();
    body["pid"].as_str().unwrap().to_string()
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL)"]
async fn wave9_tasks_critical_chain_baselines_meetings_fever_and_digest() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        // 1. DhcwRoadmapsApply CLI task (tasks/dhcw_roadmaps_apply.rs L46-66).
        let prod = create_plan(&request, "Product", "Wave9 DHCW Product").await;
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("Roadmaps.csv"),
            "Sheet,Title,Vision,Service description,Category,Enabled,Last updated\n\
             Tab1,Wave9 Roadmap,Vision,Desc,,No,2026-06-01\n",
        )
        .unwrap();
        std::fs::write(
            dir.path().join("Tab1.csv"),
            "Title,Description,Outcome,Phase,Labels,Details,Horizon,Organisations,Item ID\n\
             Deliver feature,Details,,Delivery,,Note,Now,,\n",
        )
        .unwrap();
        let plans_csv = dir.path().join("plans.csv");
        std::fs::write(&plans_csv, format!("Sheet,Plan\nTab1,{prod}\n")).unwrap();
        let vars = Vars {
            cli: BTreeMap::from([
                ("dir".to_string(), dir.path().display().to_string()),
                ("plans".to_string(), plans_csv.display().to_string()),
            ]),
        };
        project_portfolio_management::tasks::dhcw_roadmaps_apply::DhcwRoadmapsApply
            .run(&ctx, &vars)
            .await
            .unwrap();

        // 2. DeploymentRename CLI task (tasks/deployment_rename.rs L57-64).
        let current_name: Option<String> =
            sqlx::query_scalar("SELECT deployment_id FROM deployment WHERE id = 1")
                .fetch_optional(db::pool(&ctx))
                .await
                .unwrap();
        if let Some(old_name) = current_name {
            let rename_vars = Vars {
                cli: BTreeMap::from([
                    ("old".to_string(), old_name.clone()),
                    ("new".to_string(), "wave9-renamed".to_string()),
                ]),
            };
            project_portfolio_management::tasks::deployment_rename::DeploymentRename
                .run(&ctx, &rename_vars)
                .await
                .unwrap();
            let restore_vars = Vars {
                cli: BTreeMap::from([
                    ("old".to_string(), "wave9-renamed".to_string()),
                    ("new".to_string(), old_name),
                ]),
            };
            project_portfolio_management::tasks::deployment_rename::DeploymentRename
                .run(&ctx, &restore_vars)
                .await
                .unwrap();
        }

        // 3. SearchReindex CLI task with tracing enabled (tasks/search.rs L88-91).
        project_portfolio_management::tasks::search::SearchReindex
            .run(&ctx, &Vars::default())
            .await
            .unwrap();

        // 4. Critical chain & schedule_baselines cycle errors (critical_chain L29-37, schedule_baselines L48-52).
        let p_cyc = create_plan(&request, "Project", "Wave9 Cycle Plan").await;
        let t1: Value = request
            .post(&format!("/api/plans/{p_cyc}/tasks"))
            .json(&json!({ "title": "C1", "start_date": "2026-06-01", "duration_days": 3 }))
            .await
            .json();
        let t2: Value = request
            .post(&format!("/api/plans/{p_cyc}/tasks"))
            .json(&json!({ "title": "C2", "start_date": "2026-06-01", "duration_days": 3 }))
            .await
            .json();
        let t1_pid: Uuid = t1["pid"].as_str().unwrap().parse().unwrap();
        let t2_pid: Uuid = t2["pid"].as_str().unwrap().parse().unwrap();
        sqlx::query(
            "INSERT INTO plan_dependencies (pid, predecessor_pid, successor_pid, lag_days, kind)
             VALUES ($1, $2, $3, 0, 'fs'), ($4, $3, $2, 0, 'fs')",
        )
        .bind(Uuid::new_v4())
        .bind(t1_pid)
        .bind(t2_pid)
        .bind(Uuid::new_v4())
        .execute(db::pool(&ctx))
        .await
        .unwrap();
        assert_eq!(
            request
                .get(&format!("/api/plans/{p_cyc}/critical-chain"))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .post(&format!("/api/plans/{p_cyc}/schedule-baselines"))
                .json(&json!({ "reason": "Cycle baseline" }))
                .await
                .status_code(),
            422
        );

        // 5. Meeting actions: empty proposals 422 (L99-102) and duplicate outcome proposal (L122).
        let p_meet = create_plan(&request, "Project", "Wave9 Meeting Plan").await;
        let mtg: Value = request
            .post(&format!("/api/plans/{p_meet}/meetings"))
            .json(&json!({ "title": "Wave9 Standup", "scheduled_on": "2026-06-01" }))
            .await
            .json();
        let mtg_pid = mtg["pid"].as_str().unwrap();
        request
            .post(&format!("/api/plans/{p_meet}/meetings/{mtg_pid}/held"))
            .json(&json!({
                "minutes": "Reviewed open actions",
                "outcomes": [{ "kind": "action", "text": "Follow up item" }]
            }))
            .await
            .assert_status_ok();
        assert_eq!(
            request
                .post(&format!(
                    "/api/plans/{p_meet}/meetings/{mtg_pid}/task-proposals/preview"
                ))
                .json(&json!({ "items": [] }))
                .await
                .status_code(),
            422
        );
        let dup_prev: Value = request
            .post(&format!(
                "/api/plans/{p_meet}/meetings/{mtg_pid}/task-proposals/preview"
            ))
            .json(&json!({
                "items": [
                    { "outcome": 0, "title": "Task 1", "excerpt": "Reviewed open actions" },
                    { "outcome": 0, "title": "Task 2", "excerpt": "Reviewed open actions" }
                ]
            }))
            .await
            .json();
        assert!(dup_prev.to_string().contains("outcome_proposed_twice"), "{dup_prev}");

        // 6. Buffers missing estimates (buffers L164-166) and fever zero critical duration / NoForecast (fever L109-111, L262-263).
        let p_buf = create_plan(&request, "Project", "Wave9 Buffer Plan").await;
        // Critical task with aggressive/safe, feeding task WITHOUT aggressive/safe.
        let tc1: Value = request
            .post(&format!("/api/plans/{p_buf}/tasks"))
            .json(&json!({
                "title": "Crit 1",
                "start_date": "2026-06-01",
                "duration_days": 5,
                "aggressive_duration_days": 3,
                "safe_duration_days": 7
            }))
            .await
            .json();
        let tc2: Value = request
            .post(&format!("/api/plans/{p_buf}/tasks"))
            .json(&json!({
                "title": "Crit 2",
                "duration_days": 5,
                "aggressive_duration_days": 3,
                "safe_duration_days": 7
            }))
            .await
            .json();
        let tf: Value = request
            .post(&format!("/api/plans/{p_buf}/tasks"))
            .json(&json!({ "title": "Feed NoEst", "start_date": "2026-06-01", "duration_days": 2 }))
            .await
            .json();
        let (tc1_p, tc2_p, tf_p) = (
            tc1["pid"].as_str().unwrap(),
            tc2["pid"].as_str().unwrap(),
            tf["pid"].as_str().unwrap(),
        );
        request
            .post("/api/dependencies")
            .json(&json!({ "predecessor_pid": tc1_p, "successor_pid": tc2_p, "kind": "fs" }))
            .await
            .assert_status_ok();
        request
            .post("/api/dependencies")
            .json(&json!({ "predecessor_pid": tf_p, "successor_pid": tc2_p, "kind": "fs" }))
            .await
            .assert_status_ok();
        request
            .get(&format!("/api/plans/{p_buf}/critical-chain-buffers"))
            .await
            .assert_status_ok();

        // Fever: baseline with 0-duration milestone -> 422 no critical duration (L109-111);
        // baseline + buffer, then delete tasks -> NoForecast in /api/buffer-fever (L262-263).
        let p_fev0 = create_plan(&request, "Program", "Wave9 Fever Zero").await;
        request
            .post(&format!("/api/plans/{p_fev0}/tasks"))
            .json(&json!({ "title": "Zero MS", "start_date": "2026-06-01", "duration_days": 0 }))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/plans/{p_fev0}/schedule-baselines"))
            .json(&json!({ "reason": "Zero baseline" }))
            .await
            .assert_status_ok();
        assert_eq!(
            request
                .put(&format!("/api/plans/{p_fev0}/project-buffer"))
                .json(&json!({ "rule": "half_of_critical_duration" }))
                .await
                .status_code(),
            422
        );

        let p_fev = create_plan(&request, "Program", "Wave9 Fever NoForecast").await;
        let tfv: Value = request
            .post(&format!("/api/plans/{p_fev}/tasks"))
            .json(&json!({ "title": "Work", "start_date": "2026-06-01", "duration_days": 6 }))
            .await
            .json();
        let tfv_pid = tfv["pid"].as_str().unwrap();
        request
            .post(&format!("/api/plans/{p_fev}/schedule-baselines"))
            .json(&json!({ "reason": "Initial baseline" }))
            .await
            .assert_status_ok();
        request
            .put(&format!("/api/plans/{p_fev}/project-buffer"))
            .json(&json!({ "rule": "half_of_critical_duration" }))
            .await
            .assert_status_ok();
        request
            .delete(&format!("/api/plans/{p_fev}/tasks/{tfv_pid}"))
            .await
            .assert_status_ok();
        request.get("/api/buffer-fever").await.assert_status_ok();

        // 7. Exceptions digest: amber tolerance breach (L42) + escalation on a plan without tolerance row (L97-104).
        let p_amb = create_plan(&request, "Project", "Wave9 Amber Plan").await;
        request
            .put(&format!("/api/plans/{p_amb}/tolerances/cost"))
            .json(&json!({ "limit": 10, "amber_from_percent": 50 }))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/plans/{p_amb}/budget-baselines"))
            .json(&json!({
                "currency": "GBP",
                "periods": [{ "period_start": "2026-06-01", "period_end": "2026-06-30", "planned_minor": 10_000 }]
            }))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/plans/{p_amb}/budget-lines"))
            .json(&json!({
                "category": "capex",
                "description": "Amber spend",
                "currency": "GBP",
                "planned_minor": 10_000,
                "actual_minor": 10_600
            }))
            .await
            .assert_status_ok();
        let p_esc = create_plan(&request, "Project", "Wave9 Esc Only Plan").await;
        request
            .post(&format!("/api/plans/{p_esc}/escalations"))
            .json(&json!({ "title": "Escalated without tolerance row", "reason_kind": "other" }))
            .await
            .assert_status_ok();
        request.get("/api/exceptions/digest").await.assert_status_ok();

        // 8. Flow metrics refresh_once with completed tasks (flow_metrics.rs L144).
        let p_fm = create_plan(&request, "Project", "Wave9 Flow Metrics").await;
        let p_fm_uuid: Uuid = p_fm.parse().unwrap();
        for i in 0..5 {
            sqlx::query(
                "INSERT INTO tasks (pid, plan_pid, title, status, created_at, done_at, status_changed_at)
                 VALUES ($1, $2, $3, 'done', NOW() - INTERVAL '3 days', NOW() - INTERVAL '1 day', NOW() - INTERVAL '1 day')",
            )
            .bind(Uuid::new_v4())
            .bind(p_fm_uuid)
            .bind(format!("Done {i}"))
            .execute(db::pool(&ctx))
            .await
            .unwrap();
        }
        let _ = project_portfolio_management::flow_metrics::refresh_once(&ctx)
            .await
            .unwrap();
    })
    .await;
}
