//! Batch 3 of targeted DB request tests covering remaining uncovered branches in subjects,
//! plans reparenting/streaming, automation, discussion, collaboration, value, controls, KPIs,
//! milestones, TBA, workflows, change requests, prioritization, benefit validation, assignments,
//! timesheets, `deployment_id` rename validation, and DHCW/exception tasks.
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
        .post("/api/plans")
        .json(&json!({ "kind": kind, "name": name }))
        .await
        .json();
    created["pid"].as_str().expect("plan pid").to_string()
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn subjects_plans_reparent_streaming_and_deployment_rename_cover_edges() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let p = create_plan(&request, "Program", "Alpha Parent").await;
        let p_uuid = Uuid::parse_str(&p).unwrap();
        let child: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Alpha Child", "parent_ref": p }))
            .await
            .json();
        let _c = child["pid"].as_str().unwrap().to_string();
        let other = create_plan(&request, "Program", "Beta Parent").await;

        // 1. Subjects export/pseudonymise/erase over plan_access_settings.members + empty subject 422.
        let u1 = format!("person:{}", Uuid::new_v4());
        let u2 = format!("person:{}", Uuid::new_v4());
        sqlx::query(
            "INSERT INTO plan_access_settings (pid, plan_pid, private, members)
             VALUES ($1, $2, true, $3)
             ON CONFLICT (plan_pid) DO UPDATE SET members = EXCLUDED.members",
        )
        .bind(Uuid::new_v4())
        .bind(p_uuid)
        .bind(json!([u1, u2]))
        .execute(project_portfolio_management::db::pool(&ctx))
        .await
        .unwrap();

        assert_eq!(
            request.get("/api/admin/subjects/%20").await.status_code(),
            422
        );
        assert_eq!(
            request
                .post("/api/admin/subjects/%20/pseudonymise")
                .await
                .status_code(),
            422
        );
        let exp: Value = request
            .get(&format!("/api/admin/subjects/{u1}"))
            .await
            .json();
        assert!(exp.to_string().contains("plan_access_settings"), "{exp}");
        let pseudo: Value = request
            .post(&format!("/api/admin/subjects/{u1}/pseudonymise?apply=true"))
            .await
            .json();
        assert!(
            pseudo.to_string().contains("plan_access_settings"),
            "{pseudo}"
        );
        let erased: Value = request
            .post(&format!("/api/admin/subjects/{u2}/erase?apply=true"))
            .await
            .json();
        assert!(
            erased.to_string().contains("plan_access_settings"),
            "{erased}"
        );

        // 2. Plans reparenting on open plans: self-cycle 422, descendant-cycle 422, valid reparent hits update_in_tx + after_update_commit.
        let p_open = create_plan(&request, "Program", "Open Parent").await;
        let child2: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Open Child", "parent_ref": p_open }))
            .await
            .json();
        let c2 = child2["pid"].as_str().unwrap().to_string();
        assert_eq!(
            request
                .put(&format!("/api/plans/{p_open}"))
                .json(&json!({ "kind": "Program", "name": "Open Parent", "parent_ref": p_open }))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .put(&format!("/api/plans/{p_open}"))
                .json(&json!({ "kind": "Program", "name": "Open Parent", "parent_ref": c2 }))
                .await
                .status_code(),
            422
        );
        request
            .put(&format!("/api/plans/{c2}"))
            .json(&json!({ "kind": "Project", "name": "Open Child", "parent_ref": other }))
            .await
            .assert_status_ok();

        // Phonetic search + invalid pid entity audit.
        request
            .get("/api/plans/search?q=alpha&mode=phonetic")
            .await
            .assert_status_ok();
        assert_eq!(
            request
                .get("/api/plans/not-a-uuid/audit")
                .await
                .status_code(),
            400
        );

        // 3. deployment_id::rename validation & unbound-database errors.
        assert!(
            project_portfolio_management::deployment_id::rename(&ctx, "BAD!", "ok-name")
                .await
                .is_err()
        );
        assert!(
            project_portfolio_management::deployment_id::rename(&ctx, "ok-name", "BAD!")
                .await
                .is_err()
        );
        assert!(
            project_portfolio_management::deployment_id::rename(&ctx, "same-id", "same-id")
                .await
                .is_err()
        );
        sqlx::query("DELETE FROM deployment")
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .unwrap();
        assert!(
            project_portfolio_management::deployment_id::rename(&ctx, "old-id", "new-id")
                .await
                .unwrap_err()
                .contains("no deployment identity bound")
        );
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn discussion_collaboration_value_controls_and_kpis_cover_edges() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let p = create_plan(&request, "Project", "DiscCollabVal Plan").await;

        // 1. Discussion on risk, proposal, scenario, and unknown kind.
        let risk: Value = request
            .post(&format!("/api/plans/{p}/risks"))
            .json(&json!({ "title": "R1", "probability": 3, "impact": 3 }))
            .await
            .json();
        let prop: Value = request
            .post("/api/proposals")
            .json(&json!({ "title": "Prop1", "kind_target": "Project" }))
            .await
            .json();
        let scen: Value = request
            .post("/api/scenarios")
            .json(&json!({ "name": "Scen1", "plan_pids": [p] }))
            .await
            .json();
        for (kind, pid) in [
            ("risk", risk["pid"].as_str().unwrap()),
            ("proposal", prop["pid"].as_str().unwrap()),
            ("scenario", scen["pid"].as_str().unwrap()),
        ] {
            request
                .post("/api/comments")
                .json(&json!({ "subject_kind": kind, "subject_pid": pid, "body": "Checking" }))
                .await
                .assert_status_ok();
        }
        assert_eq!(
            request
                .post("/api/comments")
                .json(&json!({ "subject_kind": "bogus", "subject_pid": p, "body": "No" }))
                .await
                .status_code(),
            422
        );

        // 2. Collaboration: filter reviews by plan_pid, unread notifications, read twice.
        let rev: Value = request
            .post("/api/reviews")
            .json(&json!({
                "subject_kind": "plan",
                "subject_pid": p,
                "reviewer_ref": format!("person:{}", Uuid::new_v4()),
                "invited_by": format!("person:{}", Uuid::new_v4()),
                "question": "Ready?"
            }))
            .await
            .json();
        let rpid = rev["pid"].as_str().unwrap();
        request
            .post(&format!("/api/reviews/{rpid}/respond"))
            .json(&json!({ "response": "accept" }))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/reviews/{rpid}/submit"))
            .json(&json!({ "recommendation": "advance", "notes": "Looks good" }))
            .await
            .assert_status_ok();
        request
            .get(&format!("/api/reviews?plan_pid={p}"))
            .await
            .assert_status_ok();
        let notes: Value = request.get("/api/notifications?unread=true").await.json();
        if let Some(n) = notes.as_array().and_then(|a| a.first()) {
            let npid = n["pid"].as_str().unwrap();
            request
                .post(&format!("/api/notifications/{npid}/read"))
                .await
                .assert_status_ok();
            request
                .post(&format!("/api/notifications/{npid}/read"))
                .await
                .assert_status_ok();
        }

        // 3. Value validation + mixed-currency realization.
        assert_eq!(
            request
                .post(&format!("/api/plans/{p}/business-case"))
                .json(&json!({ "source": "bogus", "metric": "rev", "target_value": 100.0 }))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .post(&format!("/api/plans/{p}/business-case"))
                .json(&json!({ "source": "charter", "metric": "  ", "target_value": 100.0 }))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .post(&format!("/api/plans/{p}/adoption"))
                .json(&json!({ "active_users": -1, "window_days": 0 }))
                .await
                .status_code(),
            422
        );
        for body in [
            json!({ "instrument": "bad", "score": 5, "respondent_role": "user" }),
            json!({ "instrument": "nps", "score": 11, "respondent_role": "user" }),
            json!({ "instrument": "csat", "score": 5, "respondent_role": "alien" }),
        ] {
            assert_eq!(
                request
                    .post(&format!("/api/plans/{p}/satisfaction"))
                    .json(&body)
                    .await
                    .status_code(),
                422
            );
        }
        for (curr, title) in [("GBP", "B1"), ("USD", "B2")] {
            let b: Value = request
                .post(&format!("/api/plans/{p}/benefits"))
                .json(&json!({ "title": title, "category": "cost_saving", "currency": curr, "target_minor": 1000 }))
                .await
                .json();
            let bpid = b["pid"].as_str().unwrap();
            request
                .post(&format!("/api/plans/{p}/benefits/{bpid}/realize"))
                .json(&json!({ "amount_minor": 500 }))
                .await
                .assert_status_ok();
        }
        request
            .get(&format!("/api/plans/{p}/value-realization"))
            .await
            .assert_status_ok();
        request
            .get(&format!("/api/plans/{p}/performance"))
            .await
            .assert_status_ok();

        // 4. Controls validation + equals comparator Pass + corrective action validation.
        for body in [
            json!({ "name": "C", "timing": "bad", "metric": "schedule_slip_days", "comparator": "equals", "source_kind": "manual", "target_value": 1 }),
            json!({ "name": "C", "timing": "concurrent", "metric": "schedule_slip_days", "comparator": "bad", "source_kind": "manual", "target_value": 1 }),
            json!({ "name": "C", "timing": "concurrent", "metric": "schedule_slip_days", "comparator": "equals", "source_kind": "bad", "target_value": 1 }),
            json!({ "name": "x".repeat(250), "timing": "concurrent", "metric": "schedule_slip_days", "comparator": "equals", "source_kind": "manual", "target_value": 1 }),
            json!({ "name": "C", "timing": "concurrent", "metric": "schedule_slip_days", "comparator": "equals", "source_kind": "manual", "target_value": 1, "cadence_days": 0 }),
        ] {
            assert_eq!(
                request
                    .post(&format!("/api/plans/{p}/controls"))
                    .json(&body)
                    .await
                    .status_code(),
                422
            );
        }
        assert_eq!(
            request
                .post(&format!("/api/plans/{p}/controls/register-standard"))
                .json(&json!({ "budget_variance_tolerance_bps": -5 }))
                .await
                .status_code(),
            422
        );
        let ctrl: Value = request
            .post(&format!("/api/plans/{p}/controls"))
            .json(&json!({
                "name": "Exact check",
                "timing": "concurrent",
                "metric": "gate_readiness",
                "comparator": "equals",
                "source_kind": "manual",
                "target_value": 5
            }))
            .await
            .json();
        let cpid = ctrl["pid"].as_str().unwrap();
        let reading: Value = request
            .post(&format!("/api/controls/{cpid}/readings"))
            .json(&json!({ "value": 5 }))
            .await
            .json();
        let rdg_pid = reading["pid"].as_str().unwrap();
        assert_eq!(
            request
                .post(&format!("/api/readings/{rdg_pid}/actions"))
                .json(&json!({ "kind": "bad", "description": "Fix it" }))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .post(&format!("/api/readings/{rdg_pid}/actions"))
                .json(&json!({ "kind": "correct", "description": "   " }))
                .await
                .status_code(),
            422
        );

        // 5. KPIs validation, status filters, and reading bounds.
        assert_eq!(
            request
                .post("/api/kpis")
                .json(&json!({
                    "name": " ",
                    "unit": "u".repeat(50),
                    "cadence": "yearly",
                    "owner_ref": "bad",
                    "objective_pid": Uuid::new_v4()
                }))
                .await
                .status_code(),
            422
        );
        let kpi: Value = request
            .post("/api/kpis")
            .json(&json!({
                "name": "Uptime",
                "unit": "%",
                "cadence": "monthly",
                "direction": "higher_better",
                "target_value": 99,
                "red_value": 90
            }))
            .await
            .json();
        let kpid = kpi["pid"].as_str().unwrap();
        assert_eq!(
            request
                .put(&format!("/api/kpis/{kpid}"))
                .json(&json!({ "objective_pid": Uuid::new_v4() }))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .post(&format!("/api/kpis/{kpid}/readings"))
                .json(&json!({ "value": 96, "observed_on": "1800-01-01" }))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .post(&format!("/api/kpis/{kpid}/readings"))
                .json(&json!({ "value": 96, "note": "n".repeat(2100) }))
                .await
                .status_code(),
            422
        );
        request
            .post(&format!("/api/kpis/{kpid}/readings"))
            .json(&json!({ "value": 96 }))
            .await
            .assert_status_ok();
        for st in ["green", "amber", "red", "no_data"] {
            request
                .get(&format!("/api/kpis?status={st}"))
                .await
                .assert_status_ok();
        }
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn milestones_tba_workflow_cr_prioritization_benefits_assignments_timesheets_and_tasks() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let p = create_plan(&request, "Project", "Wave4 Misc Plan").await;

        // 1. Milestones: linked unscheduled task, to < from, bad mode, 404.
        let t_unsched: Value = request
            .post(&format!("/api/plans/{p}/tasks"))
            .json(&json!({ "title": "Unscheduled" }))
            .await
            .json();
        let t_pid = t_unsched["pid"].as_str().unwrap();
        let m: Value = request
            .post(&format!("/api/plans/{p}/milestones"))
            .json(&json!({ "name": "M1", "due": "2026-12-01" }))
            .await
            .json();
        let mpid = m["pid"].as_str().unwrap();
        assert_eq!(
            request
                .put(&format!("/api/plans/{p}/milestones/{mpid}/tasks"))
                .json(&json!({ "task_pids": [t_pid], "completion_mode": "bogus" }))
                .await
                .status_code(),
            422
        );
        request
            .put(&format!("/api/plans/{p}/milestones/{mpid}/tasks"))
            .json(&json!({ "task_pids": [t_pid], "completion_mode": "linked" }))
            .await
            .assert_status_ok();
        request
            .get(&format!("/api/milestones/{mpid}"))
            .await
            .assert_status_ok();
        request
            .put(&format!("/api/plans/{p}/milestones/{mpid}/tasks"))
            .json(&json!({ "task_pids": [], "completion_mode": "manual" }))
            .await
            .assert_status_ok();
        assert_eq!(
            request
                .get("/api/milestones?from=2026-12-10&to=2026-12-01")
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .get(&format!("/api/milestones/{}", Uuid::new_v4()))
                .await
                .status_code(),
            404
        );

        // 2. TBA sprint filter + aging-wip bounds.
        assert_eq!(
            request
                .get(&format!("/api/plans/{p}/time-analysis?sprint=not-a-uuid"))
                .await
                .status_code(),
            422
        );
        request
            .get(&format!("/api/plans/{p}/time-analysis?sprint={}", Uuid::new_v4()))
            .await
            .assert_status_ok();
        assert_eq!(
            request
                .get(&format!("/api/plans/{p}/cumulative-flow?days=0"))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .get(&format!("/api/plans/{p}/cumulative-flow?days=400"))
                .await
                .status_code(),
            422
        );

        // 3. Workflows query validation.
        assert_eq!(
            request
                .get(&format!("/api/plans/{p}/workflow?applies_to=bogus"))
                .await
                .status_code(),
            422
        );

        // 4. Change requests edges: preview with no edits 422, bad status 422, edit after submit 409, >200 links 422.
        let cr: Value = request
            .post(&format!("/api/plans/{p}/change-requests"))
            .json(&json!({ "title": "CR1", "description": "desc", "reason": "reason" }))
            .await
            .json();
        let crpid = cr["pid"].as_str().unwrap();
        assert_eq!(
            request
                .get(&format!("/api/plans/{p}/change-requests/{crpid}/preview"))
                .await
                .status_code(),
            422
        );
        let too_many_ids: Vec<Uuid> = (0..201).map(|_| Uuid::new_v4()).collect();
        assert_eq!(
            request
                .put(&format!("/api/plans/{p}/change-requests/{crpid}/links"))
                .json(&json!({ "issue_pids": too_many_ids, "risk_pids": [] }))
                .await
                .status_code(),
            422
        );
        request
            .get(&format!("/api/plans/{p}/change-requests?status=draft"))
            .await
            .assert_status_ok();
        assert_eq!(
            request
                .get("/api/change-requests?status=bogus")
                .await
                .status_code(),
            422
        );
        request
            .post(&format!("/api/plans/{p}/change-requests/{crpid}/submit"))
            .json(&json!({ "approver_ref": format!("person:{}", Uuid::new_v4()) }))
            .await
            .assert_status_ok();
        assert_eq!(
            request
                .put(&format!("/api/plans/{p}/change-requests/{crpid}"))
                .json(&json!({ "title": "Edited", "description": "desc", "reason": "reason" }))
                .await
                .status_code(),
            409
        );

        // 5. Prioritization + lifecycle with open idea + budget line.
        request
            .post("/api/ideas")
            .json(&json!({ "title": "Open Idea", "summary": "New portal idea" }))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/plans/{p}/budget-lines"))
            .json(&json!({ "category": "capex", "description": "B", "currency": "GBP", "planned_minor": 1000 }))
            .await
            .assert_status_ok();
        request.get("/api/lifecycle").await.assert_status_ok();
        assert_eq!(
            request
                .get("/api/prioritization?model=bogus")
                .await
                .status_code(),
            422
        );
        request
            .get("/api/prioritization?band=high&limit=1")
            .await
            .assert_status_ok();

        // 6. Benefit validation + assignments + timesheets edges.
        let ben: Value = request
            .post(&format!("/api/plans/{p}/benefits"))
            .json(&json!({ "title": "NonFin", "category": "cost_saving", "target_note": "Qualitative benefit" }))
            .await
            .json();
        let bpid = ben["pid"].as_str().unwrap();
        assert_eq!(
            request
                .put(&format!("/api/plans/{p}/benefits/{bpid}/classification"))
                .json(&json!({ "classification": "bogus", "annualized_minor": -5 }))
                .await
                .status_code(),
            422
        );
        request
            .get("/api/portfolio-benefits")
            .await
            .assert_status_ok();

        assert_eq!(
            request
                .put(&format!("/api/plans/{p}/tasks/{t_pid}/assignment"))
                .json(&json!({ "duration_days": 5 }))
                .await
                .status_code(),
            422
        );
        request
            .get(&format!("/api/plans/{p}/work-profile"))
            .await
            .assert_status_ok();
        let _ = request.get("/api/work-profile").await;

        assert_eq!(
            request
                .get("/api/time-reports?from=2026-12-10&to=2026-12-01&group_by=plan")
                .await
                .status_code(),
            422
        );

        // 7. Automation edges + scheduler sweep_once + tasks (dhcw_roadmaps_apply, exception_breaches).
        let rule: Value = request
            .post("/api/automations")
            .json(&json!({
                "plan_pid": p,
                "name": "Edge actions",
                "trigger_kind": "task_moved",
                "to_status": "in_progress",
                "actions": [
                    { "kind": "set_task_status", "value": { "status": "in_progress" } },
                    { "kind": "propose_reschedule", "value": { "recipient_ref": format!("person:{}", Uuid::new_v4()) } },
                    { "kind": "shift_dependents", "value": {} },
                    { "kind": "schedule_action", "value": { "in_days": 7, "action_kind": "notify", "recipient_ref": format!("person:{}", Uuid::new_v4()), "message": "hi" } }
                ]
            }))
            .await
            .json();
        assert!(rule["pid"].is_string(), "{rule}");
        request
            .patch(&format!("/api/plans/{p}/tasks/{t_pid}"))
            .json(&json!({ "status": "in_progress" }))
            .await
            .assert_status_ok();
        let _ = project_portfolio_management::scheduler::sweep_once(&ctx).await;

        let dhcw = project_portfolio_management::tasks::dhcw_roadmaps_apply::DhcwRoadmapsApply;
        assert!(dhcw.run(&ctx, &Vars::default()).await.is_err());
        let dir = tempfile::tempdir().unwrap();
        let plans_file = dir.path().join("plans.json");
        std::fs::write(&plans_file, "{}").unwrap();
        let mut vars = Vars::default();
        vars.cli.insert("plans".into(), plans_file.display().to_string());
        vars.cli.insert("dir".into(), dir.path().display().to_string());
        let _ = dhcw.run(&ctx, &vars).await;

        let eb = project_portfolio_management::tasks::exception_breaches::ExceptionBreaches;
        eb.run(&ctx, &Vars::default()).await.unwrap();
    })
    .await;
}
