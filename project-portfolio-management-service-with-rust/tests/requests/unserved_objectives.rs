//! Objectives that no work serves (OF-7 step 1).

use std::collections::HashMap;

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use serde_json::{Value, json};
use serial_test::serial;

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn objectives_without_live_work_are_listed_with_their_reason() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let post = async |path: &str, body: Value| -> Value {
            let answer = request.post(path).json(&body).await;
            assert_eq!(answer.status_code(), 200, "{path}: {}", answer.text());
            answer.json()
        };
        let read = async |query: &str| -> Value {
            let answer = request
                .get(&format!("/api/executive/unserved-objectives{query}"))
                .await;
            assert_eq!(answer.status_code(), 200, "{}", answer.text());
            answer.json()
        };
        let mut plans: HashMap<&str, String> = HashMap::new();
        for name in ["Live", "Closing", "Closed out", "Stopped", "Paused", "Gone"] {
            let made = post("/api/plans", json!({ "kind": "Program", "name": name })).await;
            plans.insert(name, made["pid"].as_str().unwrap().to_string());
        }
        for (title, period, linked) in [
            ("Served", "2026-H2", vec!["Live", "Stopped"]),
            ("Being closed", "2026-H2", vec!["Closing"]),
            ("Paused for now", "2026-H2", vec!["Paused"]),
            ("Once served", "2026-H2", vec!["Closed out", "Stopped"]),
            ("Never served", "2026-H2", vec![]),
            ("Served by a deleted plan", "2027-H1", vec!["Gone"]),
        ] {
            let o = post(
                "/api/objectives",
                json!({ "title": title, "period": period }),
            )
            .await;
            for plan in linked {
                post(
                    &format!("/api/plans/{}/objectives", plans[plan]),
                    json!({ "objective_pid": o["pid"], "weight": 3 }),
                )
                .await;
            }
        }
        // Each plan ends, or does not, as a person ends it. A closeout that is open is still under way.
        for (name, status) in [("Stopped", "stopped"), ("Paused", "paused")] {
            post(
                &format!("/api/plans/{}/programme-status", plans[name]),
                json!({ "status": status, "reason": "The business case no longer holds" }),
            )
            .await;
        }
        for name in ["Closing", "Closed out"] {
            let case = post(
                &format!("/api/plans/{}/onboarding/cases", plans[name]),
                json!({ "kind": "plan_closeout", "effective_date": "2026-10-12" }),
            )
            .await;
            if name == "Closing" {
                continue;
            }
            let case = format!("/api/onboarding/cases/{}", case["pid"].as_str().unwrap());
            let opened: Value = request.get(&case).await.json();
            for item in opened["items"].as_array().unwrap() {
                request
                    .put(&format!("{case}/items/{}", item["pid"].as_str().unwrap()))
                    .json(&json!({ "resolution": "done" }))
                    .await
                    .assert_status_ok();
            }
            request
                .post(&format!("{case}/complete"))
                .await
                .assert_status_ok();
        }
        request
            .delete(&format!("/api/plans/{}", plans["Gone"]))
            .await
            .assert_status_ok();

        let all = read("").await;
        let states: Vec<(&str, &str)> = all["objectives"]
            .as_array()
            .unwrap()
            .iter()
            .map(|o| (o["title"].as_str().unwrap(), o["state"].as_str().unwrap()))
            .collect();
        assert_eq!(
            states,
            [
                ("Once served", "only_closed_plans"),
                ("Never served", "no_plan"),
                ("Served by a deleted plan", "no_plan"),
            ]
        );
        let closed: Vec<(&str, &str)> = all["objectives"][0]["closed_plans"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| {
                (
                    p["plan"].as_str().unwrap(),
                    p["closed_by"].as_str().unwrap(),
                )
            })
            .collect();
        assert_eq!(
            closed,
            [("Closed out", "closeout_completed"), ("Stopped", "stopped")]
        );
        assert_eq!(
            all["counts"],
            json!({ "objectives": 6, "served": 3, "no_plan": 2, "only_closed_plans": 1 })
        );
        assert!(all["derivation"].as_str().unwrap().contains("not closed"));

        assert_eq!(all["truncated"], false);

        // The alignment view agrees that a plan whose only objective is deleted is aligned to nothing.
        let aligned = async || -> i64 {
            let view: Value = request.get("/api/executive/alignment").await.json();
            view["by_collection"][0]["aligned"].as_i64().unwrap()
        };
        let before = aligned().await;
        let paused: Value = request.get("/api/okrs").await.json();
        let paused = paused["objectives"]
            .as_array()
            .unwrap()
            .iter()
            .find(|o| o["objective"]["title"] == "Paused for now")
            .expect("objective")["objective"]["pid"]
            .as_str()
            .unwrap()
            .to_string();
        request
            .delete(&format!("/api/objectives/{paused}"))
            .await
            .assert_status_ok();
        assert_eq!(aligned().await, before - 1);

        let later = read("?period=2027-H1").await;
        assert_eq!(later["period"], "2027-H1");
        assert_eq!(later["counts"]["objectives"], 1, "{later}");
        assert_eq!(read("?period=none").await["objectives"], json!([]));
    })
    .await;
}

/// Work that goes on after a closeout serves its objective again, and a deleted objective gives a plan no weight.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_plan_that_resumes_serves_its_objective_again() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let post = async |path: &str, body: Value| -> Value {
            let answer = request.post(path).json(&body).await;
            assert_eq!(answer.status_code(), 200, "{path}: {}", answer.text());
            answer.json()
        };
        let closed = async || -> u64 {
            let view: Value = request
                .get("/api/executive/unserved-objectives")
                .await
                .json();
            view["counts"]["only_closed_plans"].as_u64().unwrap()
        };
        let plan = post("/api/plans", json!({ "name": "Resumed" })).await["pid"]
            .as_str()
            .unwrap()
            .to_string();
        let objective = post("/api/objectives", json!({ "title": "Aim" })).await["pid"].clone();
        post(
            &format!("/api/plans/{plan}/objectives"),
            json!({ "objective_pid": objective, "weight": 3 }),
        )
        .await;
        let open_closeout = async || -> String {
            let case = post(
                &format!("/api/plans/{plan}/onboarding/cases"),
                json!({ "kind": "plan_closeout", "effective_date": "2026-10-12" }),
            )
            .await;
            format!("/api/onboarding/cases/{}", case["pid"].as_str().unwrap())
        };
        let case = open_closeout().await;
        let opened: Value = request.get(&case).await.json();
        for item in opened["items"].as_array().unwrap() {
            request
                .put(&format!("{case}/items/{}", item["pid"].as_str().unwrap()))
                .json(&json!({ "resolution": "done" }))
                .await
                .assert_status_ok();
        }
        assert_eq!(closed().await, 0);
        request
            .post(&format!("{case}/complete"))
            .await
            .assert_status_ok();
        assert_eq!(closed().await, 1);

        // Another closeout is open, so the work is under way; when that is abandoned, the first one stands.
        let second = open_closeout().await;
        assert_eq!(closed().await, 0);
        post(
            &format!("{second}/cancel"),
            json!({ "reason": "Opened by mistake" }),
        )
        .await;
        assert_eq!(closed().await, 1);
        // Bringing the phase up to date is not new work; moving it back is.
        let phase = async |body: Value| {
            let moved = request
                .put(&format!("/api/plans/{plan}/phase"))
                .json(&body)
                .await;
            assert_eq!(moved.status_code(), 200, "{}", moved.text());
        };
        for to in [
            "initiating",
            "planning",
            "executing",
            "controlling",
            "closing",
        ] {
            phase(json!({ "phase": to })).await;
            assert_eq!(closed().await, 1, "{to}");
        }
        phase(json!({ "phase": "controlling", "reason": "A defect was found" })).await;
        assert_eq!(closed().await, 0);

        let scenario = post(
            "/api/scenarios",
            json!({ "name": "S", "plan_pids": [plan] }),
        )
        .await;
        let weights = async || -> (Value, bool) {
            let evaluated: Value = request
                .get(&format!(
                    "/api/scenarios/{}/evaluate",
                    scenario["pid"].as_str().unwrap()
                ))
                .await
                .json();
            let scored: Value = request
                .get(&format!("/api/plans/{plan}/smart-score"))
                .await
                .json();
            let parts = scored["smart_score"]["components"].as_array().unwrap();
            (
                evaluated["evaluation"]["total_alignment"].clone(),
                parts.iter().any(|c| c["name"] == "strategic_alignment"),
            )
        };
        assert_eq!(weights().await, (json!(3), true));
        request
            .delete(&format!("/api/objectives/{}", objective.as_str().unwrap()))
            .await
            .assert_status_ok();
        assert_eq!(weights().await, (json!(0), false));
    })
    .await;
}

/// OF-7b: benefit-to-objective link, plan `enables` links with parent approval & version tracking,
/// and the end-to-end line-of-sight read reporting every gap honestly.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn line_of_sight_tracks_benefits_enabling_links_and_gaps() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let obj_served: Value = request
            .post("/api/objectives")
            .json(&json!({ "title": "Faster onboarding", "period": "2027-Q1" }))
            .await
            .json();
        let obj_served_pid = obj_served["pid"].as_str().unwrap().to_string();
        let obj_empty: Value = request
            .post("/api/objectives")
            .json(&json!({ "title": "Unplanned aim", "period": "2027-Q2" }))
            .await
            .json();
        let obj_empty_pid = obj_empty["pid"].as_str().unwrap().to_string();

        let parent: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Program", "name": "Core programme" }))
            .await
            .json();
        let parent_pid = parent["pid"].as_str().unwrap().to_string();
        let enabler: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Identity enabler" }))
            .await
            .json();
        let enabler_pid = enabler["pid"].as_str().unwrap().to_string();

        // Link enabler to objective + add a milestone.
        request
            .post(&format!("/api/plans/{enabler_pid}/objectives"))
            .json(&json!({ "objective_pid": obj_served_pid, "weight": 3 }))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/plans/{enabler_pid}/milestones"))
            .json(&json!({ "name": "SSO live", "due": "2027-03-01" }))
            .await
            .assert_status_ok();

        // Benefit creation rejects unknown objective_pid, accepts live objective_pid, and PUT toggles/clears it.
        let bad_obj = request
            .post(&format!("/api/plans/{enabler_pid}/benefits"))
            .json(&json!({
                "title": "Bad link",
                "category": "cost_saving",
                "target_note": "saves effort",
                "objective_pid": uuid::Uuid::new_v4()
            }))
            .await;
        assert_eq!(bad_obj.status_code(), 422, "{}", bad_obj.text());

        let benefit: Value = request
            .post(&format!("/api/plans/{enabler_pid}/benefits"))
            .json(&json!({
                "title": "Quicker sign-in",
                "category": "cost_saving",
                "currency": "GBP",
                "target_minor": 50_000,
                "objective_pid": obj_served_pid
            }))
            .await
            .json();
        let b_pid = benefit["pid"].as_str().unwrap().to_string();

        // Cross-plan benefit link is 404.
        assert_eq!(
            request
                .put(&format!(
                    "/api/plans/{parent_pid}/benefits/{b_pid}/objective"
                ))
                .json(&json!({ "objective_pid": obj_served_pid }))
                .await
                .status_code(),
            404
        );
        // Unlink and re-link benefit to objective, checking audit rows.
        let cleared: Value = request
            .put(&format!(
                "/api/plans/{enabler_pid}/benefits/{b_pid}/objective"
            ))
            .json(&json!({ "objective_pid": null }))
            .await
            .json();
        assert_eq!(cleared["objective_pid"], Value::Null);
        let relinked: Value = request
            .put(&format!(
                "/api/plans/{enabler_pid}/benefits/{b_pid}/objective"
            ))
            .json(&json!({ "objective_pid": obj_served_pid }))
            .await
            .json();
        assert_eq!(relinked["objective_pid"], obj_served_pid);

        // Enabling link validation: self-link and blank note are 422, unknown parent is 404.
        assert_eq!(
            request
                .put(&format!("/api/plans/{enabler_pid}/enables/{enabler_pid}"))
                .json(&json!({}))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .put(&format!("/api/plans/{enabler_pid}/enables/{parent_pid}"))
                .json(&json!({ "note": "   " }))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .put(&format!(
                    "/api/plans/{enabler_pid}/enables/{}",
                    uuid::Uuid::new_v4()
                ))
                .json(&json!({}))
                .await
                .status_code(),
            404
        );

        // Create enabling link before parent has any approved gate review -> parent_not_approved.
        let created_link: Value = request
            .put(&format!("/api/plans/{enabler_pid}/enables/{parent_pid}"))
            .json(&json!({ "note": "Provides shared login" }))
            .await
            .json();
        assert_eq!(created_link["status"], "parent_not_approved");
        assert_eq!(created_link["flags"], json!(["parent_not_approved"]));

        // Approve gate on parent -> parent is now approved, AND its content_hash changed -> parent_changed_since.
        request
            .post(&format!("/api/plans/{parent_pid}/gate-reviews"))
            .json(&json!({ "gate": "g0_concept", "decision": "approved" }))
            .await
            .assert_status_ok();
        let after_gate: Value = request
            .get(&format!("/api/plans/{enabler_pid}/enables"))
            .await
            .json();
        assert_eq!(
            after_gate["counts"]["parent_changed_since"], 1,
            "{after_gate}"
        );
        assert_eq!(after_gate["enables"][0]["status"], "parent_changed_since");
        assert_eq!(
            after_gate["enables"][0]["flags"],
            json!(["parent_changed_since"])
        );

        // Refresh enabling link -> aligned.
        let refreshed: Value = request
            .put(&format!("/api/plans/{enabler_pid}/enables/{parent_pid}"))
            .json(&json!({ "note": "Synced after G0" }))
            .await
            .json();
        assert_eq!(refreshed["status"], "aligned");
        assert_eq!(refreshed["flags"], json!([]));

        // Edit parent plan -> content_hash changes -> parent_changed_since returns.
        let parent_get = request.get(&format!("/api/plans/{parent_pid}")).await;
        let etag = parent_get
            .maybe_header("etag")
            .unwrap()
            .to_str()
            .unwrap()
            .to_string();
        let mut parent_body: Value = parent_get.json();
        parent_body["name"] = json!("Core programme v2");
        request
            .put(&format!("/api/plans/{parent_pid}"))
            .add_header(axum::http::header::IF_MATCH, etag.as_str())
            .json(&parent_body)
            .await
            .assert_status_ok();

        let after_edit: Value = request
            .get(&format!("/api/plans/{enabler_pid}/enables"))
            .await
            .json();
        assert_eq!(after_edit["enables"][0]["status"], "parent_changed_since");

        // End-to-end line-of-sight read shows every link and every gap honestly.
        let los: Value = request.get("/api/executive/line-of-sight").await.json();
        assert_eq!(los["effect_checks_built"], false);
        assert_eq!(los["counts"]["objectives"], 2);
        assert_eq!(los["counts"]["without_plan"], 1);
        assert_eq!(los["counts"]["enabling_parent_changed_since"], 1);
        assert_eq!(los["truncated"], false);

        let served_entry = los["objectives"]
            .as_array()
            .unwrap()
            .iter()
            .find(|o| o["objective"]["pid"] == obj_served_pid)
            .expect("served objective");
        assert_eq!(served_entry["plans"].as_array().unwrap().len(), 1);
        assert_eq!(served_entry["plans"][0]["milestones_count"], 1);
        assert_eq!(served_entry["plans"][0]["benefits_count"], 1);
        assert_eq!(served_entry["direct_benefits"].as_array().unwrap().len(), 1);
        assert_eq!(
            served_entry["plans"][0]["enables"][0]["status"],
            "parent_changed_since"
        );
        let served_gaps: Vec<&str> = served_entry["gaps"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        assert!(served_gaps.contains(&"no_effect_check"), "{served_gaps:?}");
        assert!(
            served_gaps.contains(&"parent_changed_since"),
            "{served_gaps:?}"
        );

        let empty_entry: Value = request
            .get(&format!(
                "/api/executive/line-of-sight?objective={obj_empty_pid}"
            ))
            .await
            .json();
        assert_eq!(empty_entry["counts"]["objectives"], 1);
        let empty_gaps: Vec<&str> = empty_entry["objectives"][0]["gaps"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        assert!(empty_gaps.contains(&"no_plan"), "{empty_gaps:?}");
        assert!(empty_gaps.contains(&"no_milestones"), "{empty_gaps:?}");
        assert!(empty_gaps.contains(&"no_benefits"), "{empty_gaps:?}");

        // Delete enabling link and verify second delete is 404.
        request
            .delete(&format!("/api/plans/{enabler_pid}/enables/{parent_pid}"))
            .await
            .assert_status_ok();
        assert_eq!(
            request
                .delete(&format!("/api/plans/{enabler_pid}/enables/{parent_pid}"))
                .await
                .status_code(),
            404
        );

        // Verify audit actions were written.
        let actions: Vec<String> = sqlx::query_scalar(
            "SELECT DISTINCT action FROM audit_logs
             WHERE action IN (
                'benefit_objective_linked',
                'benefit_objective_unlinked',
                'plan_enabling_link_set',
                'plan_enabling_link_removed'
             )
             ORDER BY action",
        )
        .fetch_all(project_portfolio_management::db::pool(&ctx))
        .await
        .unwrap();
        assert_eq!(
            actions,
            vec![
                "benefit_objective_linked",
                "benefit_objective_unlinked",
                "plan_enabling_link_removed",
                "plan_enabling_link_set",
            ]
        );
    })
    .await;
}
