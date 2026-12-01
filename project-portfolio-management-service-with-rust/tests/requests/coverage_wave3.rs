//! Batch 2 of targeted DB request tests for uncovered branches across MSPDI export, financials,
//! tolerances, schedule & cost risk, deployment moves, portfolio resources, cost rates, status
//! updates, director packs & pack rhythm, cutover decisions, public roadmaps, plan templates,
//! controlled documents, ledger, de-escalation, and automation/scheduler sweeps.
//!
//! `#[ignore]`d: needs PostgreSQL; run with `cargo test -- --ignored`.

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use serde_json::{Value, json};
use serial_test::serial;
use uuid::Uuid;

async fn create_plan(request: &axum_test::TestServer, kind: &str, name: &str) -> String {
    let created: Value = request
        .post("/api/plans")
        .json(&json!({ "kind": kind, "name": name }))
        .await
        .json();
    created["pid"].as_str().expect("plan pid").to_string()
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn mspdi_export_covers_all_constraints_link_kinds_calendar_and_punctuation_name() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let p = create_plan(&request, "Project", "!!!").await;
        // Set a plan calendar so export includes it.
        request
            .put(&format!("/api/plans/{p}/calendar"))
            .json(&json!({ "weekdays": "1111100", "holidays": ["2026-12-25"] }))
            .await
            .assert_status_ok();

        let mut pids = Vec::new();
        for (i, ck) in ["mso", "mfo", "snet", "snlt", "fnet", "fnlt"]
            .iter()
            .enumerate()
        {
            let t: Value = request
                .post(&format!("/api/plans/{p}/tasks"))
                .json(&json!({
                    "title": format!("Task {i}"),
                    "start_date": "2026-11-02",
                    "duration_days": 2
                }))
                .await
                .json();
            let tpid = t["pid"].as_str().unwrap().to_string();
            request
                .put(&format!("/api/plans/{p}/tasks/{tpid}/schedule"))
                .json(&json!({
                    "start_date": "2026-11-02",
                    "duration_days": 2,
                    "constraint_kind": ck,
                    "constraint_date": "2026-11-05",
                    "reason": "Regulatory date"
                }))
                .await
                .assert_status_ok();
            pids.push(tpid);
        }
        // Add FF, SF dependencies and a blocks relation between tasks.
        for (from, to, kind) in [(&pids[0], &pids[1], "ff"), (&pids[1], &pids[2], "sf")] {
            request
                .post("/api/dependencies")
                .json(&json!({ "predecessor_pid": from, "successor_pid": to, "kind": kind }))
                .await
                .assert_status_ok();
        }
        request
            .post(&format!("/api/plans/{p}/tasks/{}/relations", pids[2]))
            .json(&json!({ "kind": "blocks", "to_task_pid": pids[3] }))
            .await
            .assert_status_ok();
        let exported = request.get(&format!("/api/plans/{p}/export/mspdi")).await;
        exported.assert_status_ok();
        let xml = exported.text();
        assert!(xml.contains("<ConstraintType>2</ConstraintType>"), "{xml}");
        assert!(xml.contains("<ConstraintType>3</ConstraintType>"), "{xml}");
        assert!(xml.contains("<ConstraintType>4</ConstraintType>"), "{xml}");
        assert!(xml.contains("<ConstraintType>5</ConstraintType>"), "{xml}");
        assert!(xml.contains("<ConstraintType>6</ConstraintType>"), "{xml}");
        assert!(xml.contains("<ConstraintType>7</ConstraintType>"), "{xml}");
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn financials_and_tolerances_cover_baseline_forecast_overrun_and_empty_plan() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let p = create_plan(&request, "Project", "FinTol Plan").await;
        // Forecast with no baseline + tolerances with no tasks, no baseline, no bookings.
        request
            .get(&format!("/api/plans/{p}/financials/forecast"))
            .await
            .assert_status_ok();
        let tol_empty: Value = request
            .get(&format!("/api/plans/{p}/tolerances"))
            .await
            .json();
        assert!(tol_empty.is_object(), "{tol_empty}");

        // Too many periods (> MAX_ARRAY_LEN = 500) -> 422.
        let many: Vec<Value> = (0..505)
            .map(|i| {
                let d = project_portfolio_management::datetime::Date::from_ymd_opt(2026, 1, 1)
                    .unwrap()
                    .checked_add_days(project_portfolio_management::datetime::Days::new(i))
                    .unwrap()
                    .to_string();
                json!({ "period_start": d, "period_end": d, "planned_minor": 100 })
            })
            .collect();
        assert_eq!(
            request
                .post(&format!("/api/plans/{p}/budget-baselines"))
                .json(&json!({ "currency": "GBP", "periods": many }))
                .await
                .status_code(),
            422
        );

        // Add budget baseline + budget line with actuals -> tolerances reads latest_baseline + overrun_bps.
        request
            .post(&format!("/api/plans/{p}/budget-baselines"))
            .json(&json!({
                "currency": "GBP",
                "periods": [
                    { "period_start": "2026-01-01", "period_end": "2026-06-30", "planned_minor": 50_000 },
                    { "period_start": "2026-07-01", "period_end": "2026-12-31", "planned_minor": 50_000 }
                ]
            }))
            .await
            .assert_status_ok();
        request
            .put(&format!("/api/plans/{p}/tolerances/cost"))
            .json(&json!({ "limit": 1000, "amber_from_percent": 75, "note": "Cost cap" }))
            .await
            .assert_status_ok();
        let bl: Value = request
            .post(&format!("/api/plans/{p}/budget-lines"))
            .json(&json!({ "category": "capex", "description": "Build", "currency": "GBP", "planned_minor": 100_000 }))
            .await
            .json();
        let bl_pid = bl["pid"].as_str().unwrap();
        request
            .post(&format!("/api/plans/{p}/budget-lines/{bl_pid}/actual"))
            .json(&json!({ "amount_minor": 120_000, "note": "Overrun" }))
            .await
            .assert_status_ok();
        let tol_with: Value = request
            .get(&format!("/api/plans/{p}/tolerances"))
            .await
            .json();
        assert!(tol_with.is_object(), "{tol_with}");
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn schedule_risk_and_cost_risk_cover_validation_unscheduled_and_joint_errors() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let p = create_plan(&request, "Project", "Risk Sim Plan").await;
        let other = create_plan(&request, "Project", "Other Sim Plan").await;

        // Unscheduled plan -> schedule-risk and joint-risk return 422.
        assert_eq!(
            request
                .get(&format!("/api/plans/{p}/schedule-risk?distribution=bogus"))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .get(&format!("/api/plans/{p}/schedule-risk?fallback_band_percent=101"))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .get(&format!("/api/plans/{p}/schedule-risk"))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .get(&format!("/api/plans/{p}/cost-risk?distribution=bogus"))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .get(&format!("/api/plans/{p}/cost-risk?fallback_band_percent=101"))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .get(&format!("/api/plans/{p}/joint-risk?currency=GBP"))
                .await
                .status_code(),
            422
        );

        // Task without duration -> estimate refused; task with duration -> invalid optimistic/pessimistic refused.
        let t_nodur: Value = request
            .post(&format!("/api/plans/{p}/tasks"))
            .json(&json!({ "title": "No dur" }))
            .await
            .json();
        let t_nodur_pid = t_nodur["pid"].as_str().unwrap();
        assert_eq!(
            request
                .put(&format!("/api/plans/{p}/tasks/{t_nodur_pid}/estimate"))
                .json(&json!({ "optimistic_days": 1, "pessimistic_days": 5 }))
                .await
                .status_code(),
            422
        );
        let t_ok: Value = request
            .post(&format!("/api/plans/{p}/tasks"))
            .json(&json!({ "title": "Dated", "start_date": "2026-11-02", "duration_days": 5 }))
            .await
            .json();
        let t_ok_pid = t_ok["pid"].as_str().unwrap();
        assert_eq!(
            request
                .put(&format!("/api/plans/{p}/tasks/{t_ok_pid}/estimate"))
                .json(&json!({ "optimistic_days": -1, "pessimistic_days": 3 }))
                .await
                .status_code(),
            422
        );
        let t_other: Value = request
            .post(&format!("/api/plans/{other}/tasks"))
            .json(&json!({ "title": "Foreign" }))
            .await
            .json();
        let t_other_pid = t_other["pid"].as_str().unwrap();

        // Risk schedule-impact and cost-impact validation errors.
        let risk: Value = request
            .post(&format!("/api/plans/{p}/risks"))
            .json(&json!({ "title": "Delay risk", "probability": 3, "impact": 3 }))
            .await
            .json();
        let r_pid = risk["pid"].as_str().unwrap();
        assert_eq!(
            request
                .put(&format!("/api/plans/{p}/risks/{r_pid}/schedule-impact"))
                .json(&json!({ "impact_days": 0, "probability_percent": 101, "task_pid": t_other_pid }))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .put(&format!("/api/plans/{p}/risks/{r_pid}/cost-impact"))
                .json(&json!({ "cost_currency": "BAD1", "cost_low_minor": 100, "cost_high_minor": 200, "probability_percent": 101 }))
                .await
                .status_code(),
            422
        );
        // Budget line estimate negative low_minor -> 422.
        let bl: Value = request
            .post(&format!("/api/plans/{p}/budget-lines"))
            .json(&json!({ "category": "capex", "description": "Kit", "currency": "GBP", "planned_minor": 10_000 }))
            .await
            .json();
        let bl_pid = bl["pid"].as_str().unwrap();
        assert_eq!(
            request
                .put(&format!("/api/plans/{p}/budget-lines/{bl_pid}/estimate"))
                .json(&json!({ "low_minor": -1, "high_minor": 20_000 }))
                .await
                .status_code(),
            422
        );

        // Schedule risk with no-task risk + unscheduled-task risk + closed risk.
        let r2: Value = request
            .post(&format!("/api/plans/{p}/risks"))
            .json(&json!({ "title": "Unsched risk", "probability": 2, "impact": 2 }))
            .await
            .json();
        let r2_pid = r2["pid"].as_str().unwrap();
        request
            .put(&format!("/api/plans/{p}/risks/{r2_pid}/schedule-impact"))
            .json(&json!({ "impact_days": 3, "probability_percent": 50, "task_pid": t_nodur_pid }))
            .await
            .assert_status_ok();
        request
            .get(&format!("/api/plans/{p}/schedule-risk"))
            .await
            .assert_status_ok();
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn deployment_moves_portfolio_resources_and_cost_rates_cover_edges() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        // 1. Deployment moves validation + approval.
        let standalone = create_plan(&request, "Project", "Standalone").await;
        let st_task: Value = request
            .post(&format!("/api/plans/{standalone}/tasks"))
            .json(&json!({ "title": "Go live", "start_date": "2026-11-10", "duration_days": 2 }))
            .await
            .json();
        let st_pid = st_task["pid"].as_str().unwrap();
        // Not part of a programme -> 422.
        assert_eq!(
            request
                .post(&format!("/api/plans/{standalone}/deployment-moves"))
                .json(&json!({
                    "task_pid": st_pid,
                    "new_start": "2026-11-20",
                    "reason": "Testing standalone rejection"
                }))
                .await
                .status_code(),
            422
        );

        let prog = create_plan(&request, "Program", "Rollout Prog").await;
        request
            .put(&format!("/api/plans/{prog}/delivery-model"))
            .json(&json!({ "delivery_model": "central_platform_local_deployment" }))
            .await
            .assert_status_ok();
        let dep: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Site A", "parent_ref": prog }))
            .await
            .json();
        let dep_pid = dep["pid"].as_str().unwrap();
        let approver = format!("person:{}", Uuid::new_v4());
        let no_start: Value = request
            .post(&format!("/api/plans/{dep_pid}/tasks"))
            .json(&json!({ "title": "Undated" }))
            .await
            .json();
        let no_start_pid = no_start["pid"].as_str().unwrap();
        let go_live: Value = request
            .post(&format!("/api/plans/{dep_pid}/tasks"))
            .json(&json!({ "title": "Go live", "start_date": "2026-11-10", "duration_days": 3 }))
            .await
            .json();
        let gl_pid = go_live["pid"].as_str().unwrap();

        for body in [
            json!({ "task_pid": gl_pid, "new_start": "2026-11-20", "reason": "short", "approver_ref": approver }),
            json!({ "task_pid": Uuid::new_v4(), "new_start": "2026-11-20", "reason": "Valid length reason here", "approver_ref": approver }),
            json!({ "task_pid": no_start_pid, "new_start": "2026-11-20", "reason": "Valid length reason here", "approver_ref": approver }),
            json!({ "task_pid": gl_pid, "new_start": "2026-11-10", "reason": "Valid length reason here", "approver_ref": approver }),
        ] {
            assert_eq!(
                request
                    .post(&format!("/api/plans/{dep_pid}/deployment-moves"))
                    .json(&body)
                    .await
                    .status_code(),
                422
            );
        }
        let mv: Value = request
            .post(&format!("/api/plans/{dep_pid}/deployment-moves"))
            .json(&json!({
                "task_pid": gl_pid,
                "new_start": "2026-11-24",
                "reason": "Hospital readiness delay confirmed",
                "approver_ref": approver
            }))
            .await
            .json();
        let mpid = mv["pid"].as_str().unwrap();
        assert_eq!(
            request
                .post(&format!("/api/plans/{dep_pid}/deployment-moves/{mpid}/decision"))
                .json(&json!({ "decision": "maybe", "reason": "Decision reason text" }))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .post(&format!("/api/plans/{dep_pid}/deployment-moves/{mpid}/decision"))
                .json(&json!({ "decision": "approve", "reason": "Approved after site readiness review" }))
                .await
                .status_code(),
            403
        );

        // 2. Portfolio resources & cost rates edges.
        request
            .get("/api/resource-plan?group_by=skill")
            .await
            .assert_status_ok();
        assert_eq!(
            request
                .get("/api/resource-plan/hours?from=2026-11-10&to=2026-11-01")
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .get("/api/resource-plan/hours?from=2020-01-01&to=2035-01-01")
                .await
                .status_code(),
            422
        );
        let person = format!("person:{}", Uuid::new_v4());
        request
            .put("/api/resource-roles")
            .json(&json!({ "person_ref": person, "role": null }))
            .await
            .assert_status_ok();
        assert_eq!(
            request
                .post(&format!("/api/plans/{dep_pid}/allocations/{}/resolve", Uuid::new_v4()))
                .json(&json!({ "person_ref": person }))
                .await
                .status_code(),
            404
        );

        // Unrated work + unplaced fixed cost + unrated time entry -> cost-plan + labour-costs + hours.
        let unrated_task: Value = request
            .post(&format!("/api/plans/{dep_pid}/tasks"))
            .json(&json!({
                "title": "Unrated work",
                "start_date": "2026-11-02",
                "duration_days": 2,
                "work_minutes": 480,
                "assignee_ref": person
            }))
            .await
            .json();
        let _unassigned: Value = request
            .post(&format!("/api/plans/{dep_pid}/tasks"))
            .json(&json!({
                "title": "No assignee work",
                "start_date": "2026-11-02",
                "duration_days": 2,
                "work_minutes": 240
            }))
            .await
            .json();
        request
            .post(&format!("/api/plans/{dep_pid}/tasks/{no_start_pid}/costs"))
            .json(&json!({
                "kind": "fixed",
                "description": "Hardware",
                "amount_minor": 5000,
                "currency": "GBP",
                "accrual": "start"
            }))
            .await
            .assert_status_ok();
        let ut_pid = unrated_task["pid"].as_str().unwrap();
        request
            .post(&format!("/api/plans/{dep_pid}/time-entries"))
            .json(&json!({
                "task_pid": ut_pid,
                "actor_ref": person,
                "spent_on": "2026-11-03",
                "minutes": 120
            }))
            .await
            .assert_status_ok();
        request
            .get(&format!("/api/plans/{dep_pid}/cost-plan"))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/plans/{dep_pid}/labour-costs/record"))
            .json(&json!({}))
            .await
            .assert_status_ok();
        request
            .get("/api/resource-plan/hours?from=2026-11-01&to=2026-11-30")
            .await
            .assert_status_ok();
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn status_updates_director_packs_pack_rhythm_cutover_roadmaps_templates_and_docs() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let p = create_plan(&request, "Project", "Governance Edges").await;

        // 1. Status cadence update + get + remind (unaddressed plan with no owner).
        request
            .put(&format!("/api/plans/{p}/status-cadence"))
            .json(&json!({ "cadence_days": 7 }))
            .await
            .assert_status_ok();
        request
            .put(&format!("/api/plans/{p}/status-cadence"))
            .json(&json!({ "cadence_days": 14 }))
            .await
            .assert_status_ok();
        request
            .get(&format!("/api/plans/{p}/status-cadence"))
            .await
            .assert_status_ok();
        request
            .post("/api/status-updates/remind")
            .await
            .assert_status_ok();

        // 2. Director packs (with change request) + duplicate draft 409 + reissue draft 409.
        request
            .post(&format!("/api/plans/{p}/change-requests"))
            .json(&json!({
                "title": "Scope add",
                "description": "Add extra reporting module for clinical board",
                "reason": "Clinical governance reporting requirement"
            }))
            .await
            .assert_status_ok();
        let dp: Value = request
            .post("/api/director-packs")
            .json(&json!({ "period": "2026-11", "audience": "board" }))
            .await
            .json();
        let dp_pid = dp["pid"].as_str().unwrap();
        assert_eq!(
            request
                .post("/api/director-packs")
                .json(&json!({ "period": "2026-11", "audience": "board" }))
                .await
                .status_code(),
            409
        );
        assert_eq!(
            request
                .post(&format!("/api/director-packs/{dp_pid}/reissue"))
                .json(&json!({ "change_note": "Fix typo" }))
                .await
                .status_code(),
            409
        );

        // 3. Pack rhythm schedule empty update + day update + subscription validation.
        let sched: Value = request
            .post("/api/director-pack-schedules")
            .json(&json!({ "audience": "board", "day_of_month": 5 }))
            .await
            .json();
        let spid = sched["pid"].as_str().unwrap();
        request
            .put(&format!("/api/director-pack-schedules/{spid}"))
            .json(&json!({}))
            .await
            .assert_status_ok();
        request
            .put(&format!("/api/director-pack-schedules/{spid}"))
            .json(&json!({ "day_of_month": 12 }))
            .await
            .assert_status_ok();
        assert_eq!(
            request
                .put("/api/director-pack-subscriptions")
                .json(&json!({ "audience": "bogus", "person": "person:x" }))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .put("/api/director-pack-subscriptions")
                .json(&json!({ "audience": "board", "person": "   " }))
                .await
                .status_code(),
            422
        );

        // 4. Cutover validation + duplicate title 409.
        assert_eq!(
            request
                .post(&format!("/api/plans/{p}/cutover-decisions"))
                .json(&json!({ "title": "ab", "criteria": ["Valid criterion text"] }))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .post(&format!("/api/plans/{p}/cutover-decisions"))
                .json(&json!({ "title": "Cutover One", "criteria": ["tiny"] }))
                .await
                .status_code(),
            422
        );
        request
            .post(&format!("/api/plans/{p}/cutover-decisions"))
            .json(&json!({ "title": "Cutover One", "criteria": ["Backup verified before start"] }))
            .await
            .assert_status_ok();
        assert_eq!(
            request
                .post(&format!("/api/plans/{p}/cutover-decisions"))
                .json(&json!({ "title": "Cutover One", "criteria": ["Backup verified before start"] }))
                .await
                .status_code(),
            409
        );

        // 5. Public roadmaps slug/title validation + translation clear.
        let prod = create_plan(&request, "Product", "Public Portal").await;
        assert_eq!(
            request
                .put(&format!("/api/plans/{prod}/roadmap"))
                .json(&json!({ "title": "Good", "slug": "BAD SLUG!" }))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .put(&format!("/api/plans/{prod}/roadmap"))
                .json(&json!({ "title": "!!!" }))
                .await
                .status_code(),
            422
        );
        request
            .put(&format!("/api/plans/{prod}/roadmap"))
            .json(&json!({ "title": "Portal Roadmap", "slug": "portal-roadmap-edge" }))
            .await
            .assert_status_ok();
        request
            .put(&format!("/api/plans/{prod}/roadmap/translations/cy"))
            .json(&json!({ "title": "Map Ffordd" }))
            .await
            .assert_status_ok();
        request
            .put(&format!("/api/plans/{prod}/roadmap/translations/cy"))
            .json(&json!({}))
            .await
            .assert_status_ok();

        // 6. Plan templates blank name + bad parent_pid.
        assert_eq!(
            request
                .post(&format!("/api/plans/{p}/save-as-template"))
                .json(&json!({ "name": "   " }))
                .await
                .status_code(),
            422
        );
        let tpl: Value = request
            .post(&format!("/api/plans/{p}/save-as-template"))
            .json(&json!({ "name": "Edge Tpl" }))
            .await
            .json();
        let tpid = tpl["pid"].as_str().unwrap();
        assert_eq!(
            request
                .post(&format!("/api/plans/from-template/{tpid}"))
                .json(&json!({ "name": "From Tpl", "parent_pid": Uuid::new_v4() }))
                .await
                .status_code(),
            422
        );

        // 7. Ledger & de-escalation edge refusals.
        let bl: Value = request
            .post(&format!("/api/plans/{p}/budget-lines"))
            .json(&json!({ "category": "capex", "description": "Line", "currency": "GBP", "planned_minor": 1000 }))
            .await
            .json();
        let bl_pid = bl["pid"].as_str().unwrap();
        assert_eq!(
            request
                .put(&format!("/api/plans/{p}/budget-lines/{bl_pid}/funding-allocation"))
                .json(&json!({ "funding_allocation_pid": Uuid::new_v4() }))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .put("/api/cost-codes")
                .json(&json!({ "cost_code": "CC-999", "budget_line_pid": Uuid::new_v4() }))
                .await
                .status_code(),
            422
        );
        let sc: Value = request
            .post("/api/scorecards")
            .json(&json!({ "name": "Edge Scorecard" }))
            .await
            .json();
        let sc_pid = sc["pid"].as_str().unwrap();
        let kpis: Vec<Value> = (0..61)
            .map(|_| json!({ "kpi_pid": Uuid::new_v4() }))
            .collect();
        assert_eq!(
            request
                .put(&format!("/api/scorecards/{sc_pid}/kpis"))
                .json(&json!({ "kpis": kpis }))
                .await
                .status_code(),
            422
        );
    })
    .await;
}
