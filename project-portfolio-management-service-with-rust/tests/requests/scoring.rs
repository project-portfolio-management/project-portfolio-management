//! WSJF and RICE (NC-6): the inputs are set per plan, validated and audited; each model scores from its inputs
//! alone; a plan missing an input is unscored with the missing input named, never scored as zero; and the
//! ranking by each model through `GET /api/prioritization?model=`.
//!
//! `#[ignore]`d: needs PostgreSQL; run with `cargo test -- --ignored`.

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use serde_json::{Value, json};
use serial_test::serial;
use sqlx::Row;

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn plans_are_ranked_by_wsjf_and_rice_from_their_estimated_inputs() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let make = |name: &'static str| {
            let request = &request;
            async move {
                let p: Value = request
                    .post("/api/plans")
                    .json(&json!({ "kind": "Project", "name": name }))
                    .await
                    .json();
                p["pid"].as_str().unwrap().to_string()
            }
        };
        let (big, quick, blank) = (make("Big bet").await, make("Quick win").await, make("Unestimated").await);
        let put = |pid: &str, body: Value| {
            let (request, url) = (&request, format!("/api/plans/{pid}/scoring-inputs"));
            async move { request.put(&url).json(&body).await }
        };

        // Nothing is set yet: both models say so and name what they wait for.
        let none: Value = request.get(&format!("/api/plans/{blank}/scoring-inputs")).await.json();
        assert_eq!(none["set"], false);
        let s: Value = request.get(&format!("/api/plans/{blank}/score?model=wsjf")).await.json();
        assert_eq!(s["score"]["score"], Value::Null);
        let missing: Vec<&str> = s["score"]["missing"].as_array().unwrap().iter().map(|m| m["input"].as_str().unwrap()).collect();
        assert_eq!(missing, ["business_value", "time_criticality", "risk_reduction", "job_size"]);
        assert!(s["score"]["missing"][0]["reason"].as_str().unwrap().len() > 5);

        // Bad values are refused, every one named; nothing is stored.
        let r = put(&big, json!({ "business_value": 0, "impact": 1.5, "effort": 0 })).await;
        assert_eq!(r.status_code(), 422, "{}", r.text());
        assert!(r.text().contains("business_value") && r.text().contains("impact") && r.text().contains("effort"), "{}", r.text());
        assert_eq!(request.get(&format!("/api/plans/{big}/scoring-inputs")).await.json::<Value>()["set"], false);

        // Two estimated plans.
        put(&big, json!({ "business_value": 13, "time_criticality": 8, "risk_reduction": 5, "job_size": 13,
                          "reach": 10000, "impact": 3, "confidence_percent": 50, "effort": 20 })).await.assert_status_ok();
        put(&quick, json!({ "business_value": 5, "time_criticality": 8, "risk_reduction": 3, "job_size": 2,
                            "reach": 500, "impact": 1, "confidence_percent": 100, "effort": 1 })).await.assert_status_ok();

        // WSJF: (13+8+5)/13 = 2 for the big bet, (5+8+3)/2 = 8 for the quick win.
        let w: Value = request.get(&format!("/api/plans/{big}/score?model=wsjf")).await.json();
        assert_eq!(w["score"]["score"], 2.0);
        assert!(w["score"]["formula"].as_str().is_some_and(|f| f.contains("job size")));
        let q: Value = request.get(&format!("/api/plans/{quick}/score?model=wsjf")).await.json();
        assert_eq!(q["score"]["score"], 8.0);
        // RICE: 10000 x 3 x 0.5 / 20 = 750 for the big bet; 500 x 1 x 1 / 1 = 500 for the quick win.
        let r1: Value = request.get(&format!("/api/plans/{big}/score?model=rice")).await.json();
        assert_eq!(r1["score"]["score"], 750.0);
        let r2: Value = request.get(&format!("/api/plans/{quick}/score?model=rice")).await.json();
        assert_eq!(r2["score"]["score"], 500.0);

        // The two models rank them in opposite orders; the unestimated plan is last in both, unscored.
        for (model, first, second) in [("wsjf", &quick, &big), ("rice", &big, &quick)] {
            let rank: Value = request.get(&format!("/api/prioritization?model={model}")).await.json();
            assert_eq!(rank["model"], model);
            let rows = rank["plans"].as_array().unwrap();
            let pos = |pid: &String| rows.iter().position(|r| r["pid"] == pid.as_str()).unwrap();
            assert!(pos(first) < pos(second), "{model}: {rank}");
            assert!(pos(second) < pos(&blank), "{model}: the estimated plans come before the unestimated");
            let row = &rows[pos(&blank)];
            assert_eq!(row["score"], Value::Null, "{model}: unscored, not zero");
            assert!(!row["missing_inputs"].as_array().unwrap().is_empty());
        }

        // Replacing the inputs with fewer makes the score null again: absent is not zero.
        put(&quick, json!({ "business_value": 5, "time_criticality": 8, "risk_reduction": 3 })).await.assert_status_ok();
        let q2: Value = request.get(&format!("/api/plans/{quick}/score?model=wsjf")).await.json();
        assert_eq!(q2["score"]["score"], Value::Null);
        assert_eq!(q2["score"]["missing"][0]["input"], "job_size");

        // An unknown model is refused; so is a band for a model that has none.
        assert_eq!(request.get(&format!("/api/plans/{big}/score?model=moscow")).await.status_code(), 422);
        assert_eq!(request.get("/api/prioritization?model=moscow").await.status_code(), 422);
        assert_eq!(request.get("/api/prioritization?model=rice&band=high").await.status_code(), 422);
        // The default is still the Smart Score.
        assert!(request.get("/api/prioritization").await.json::<Value>().get("model").is_none());

        // Setting inputs is audited with the before and after.
        let row = sqlx::query("SELECT snapshot::text AS s FROM audit_logs WHERE action = 'scoring_inputs_set' ORDER BY id DESC LIMIT 1").fetch_optional(project_portfolio_management::db::pool(&ctx)).await.unwrap().expect("an audit row");
        let snap: Value = serde_json::from_str(&row.try_get::<String, _>("s").unwrap()).unwrap();
        assert_eq!(snap["before"]["job_size"], 2);
        assert_eq!(snap["after"]["job_size"], Value::Null);
    })
    .await;
}

/// AU-165: money spent with no benefit in money recorded, or none due yet, is no evidence of a return, not a return of
/// nothing.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn spending_without_a_benefit_in_money_gives_no_roi_evidence() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let plan: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Spending" }))
            .await
            .json();
        let p = plan["pid"].as_str().unwrap().to_string();
        let line: Value = request
            .post(&format!("/api/plans/{p}/budget-lines"))
            .json(&json!({ "category": "opex", "description": "run", "currency": "GBP", "planned_minor": 1000 }))
            .await
            .json();
        request
            .post(&format!("/api/plans/{p}/budget-lines/{}/actual", line["pid"].as_str().unwrap()))
            .json(&json!({ "amount_minor": 500 }))
            .await
            .assert_status_ok();
        let missing_roi = || async {
            let rank: Value = request.get("/api/prioritization").await.json();
            let rows = rank["plans"].as_array().unwrap();
            let row = rows.iter().find(|r| r["pid"] == p.as_str()).unwrap();
            row["missing_evidence"].as_array().unwrap().iter().any(|m| m == "roi")
        };
        assert!(missing_roi().await, "no benefit at all");
        for (body, missing) in [
            (json!({ "title": "Happier staff", "category": "quality", "target_note": "fewer complaints" }), true),
            (json!({ "title": "Saving", "category": "cost_saving", "currency": "GBP", "target_minor": 900 }), true),
        ] {
            request
                .post(&format!("/api/plans/{p}/benefits"))
                .json(&body)
                .await
                .assert_status_ok();
            assert_eq!(missing_roi().await, missing, "{body}");
        }
        let benefits: Value = request.get(&format!("/api/plans/{p}/benefits")).await.json();
        let rows = benefits["benefits"].as_array().or(benefits.as_array()).unwrap();
        let saving = rows.iter().find(|b| b["title"] == "Saving").unwrap()["pid"].as_str().unwrap().to_string();
        request
            .post(&format!("/api/plans/{p}/benefits/{saving}/realize"))
            .json(&json!({ "amount_minor": 100 }))
            .await
            .assert_status_ok();
        assert!(!missing_roi().await, "some of it came back");
    })
    .await;
}

/// AU-172: every plan is scored, not the first 500 the database gives. The plan made last is the one it gives last.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn the_ranked_queue_scores_every_plan() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        sqlx::query(
            "INSERT INTO plans (pid, name, data, active, updated_at)
             SELECT gen_random_uuid(), 'Filler ' || n, jsonb_build_object('name', 'Filler ' || n), true, now() - interval '1 year'
             FROM generate_series(1, 520) AS n",
        )
        .execute(project_portfolio_management::db::pool(&ctx))
        .await
        .unwrap();
        let last: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Made last", "tags": ["moscow:must"] }))
            .await
            .json();
        let p = last["pid"].as_str().unwrap().to_string();
        request
            .put(&format!("/api/plans/{p}/scoring-inputs"))
            .json(&json!({ "business_value": 13, "time_criticality": 13, "risk_reduction": 13, "job_size": 1 }))
            .await
            .assert_status_ok();
        for model in ["smart", "wsjf"] {
            let rank: Value = request
                .get(&format!("/api/prioritization?model={model}&limit=1"))
                .await
                .json();
            assert_eq!(rank["scored_of"], 521, "{model}");
            assert_eq!(rank["plans"][0]["pid"], p.as_str(), "{model}: {rank}");
        }
    })
    .await;
}
