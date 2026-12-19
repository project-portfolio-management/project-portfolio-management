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
