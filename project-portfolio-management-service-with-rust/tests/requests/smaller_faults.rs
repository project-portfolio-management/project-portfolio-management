//! AU-178: the smaller faults of the audit of 2026-12-22, each seen through the route that showed it.
//!
//! `#[ignore]`d: needs PostgreSQL; run with `cargo test -- --ignored`.

use axa_test::prelude::*;
use axum::http::StatusCode;
use project_portfolio_management::app::App;
use serde_json::{Value, json};
use serial_test::serial;

/// The `pid` of an answer.
fn pid_of(v: &Value) -> String {
    v["pid"]
        .as_str()
        .unwrap_or_else(|| panic!("{v}"))
        .to_string()
}

/// `POST` `body` to `path` and return the pid of what was made.
async fn make(request: &axum_test::TestServer, path: &str, body: Value) -> String {
    let made = request.post(path).json(&body).await;
    assert!(made.status_code().is_success(), "{path}: {}", made.text());
    pid_of(&made.json())
}

/// `GET` `path` as JSON.
async fn read(request: &axum_test::TestServer, path: &str) -> Value {
    let answer = request.get(path).await;
    assert_eq!(answer.status_code(), 200, "{path}: {}", answer.text());
    answer.json()
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_key_result_runs_the_way_it_says() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let objective = make(
            &request,
            "/api/objectives",
            json!({ "title": "Fewer defects", "period": "2027-Q1" }),
        )
        .await;
        let path = format!("/api/objectives/{objective}/key-results");
        let body = |direction: &str, start: i64, target: i64| {
            json!({ "title": "Defects", "metric": "number", "direction": direction,
                    "start_value": start, "target_value": target })
        };
        for (direction, start, target) in [("decrease", 100, 200), ("increase", 100, 50)] {
            let answer = request
                .post(&path)
                .json(&body(direction, start, target))
                .await;
            assert_eq!(
                answer.status_code(),
                StatusCode::UNPROCESSABLE_ENTITY,
                "{direction}"
            );
        }
        let kr = make(&request, &path, body("decrease", 100, 0)).await;
        let edit = async |target: i64| {
            request
                .put(&format!("/api/key-results/{kr}"))
                .json(&json!({ "title": "Defects", "target_value": target }))
                .await
                .status_code()
        };
        assert_eq!(edit(150).await, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(edit(10).await, StatusCode::OK);
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn subtasks_built_from_the_bottom_nest_no_deeper() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let plan = make(
            &request,
            "/api/plans",
            json!({ "kind": "Project", "name": "Deep" }),
        )
        .await;
        let tasks = format!("/api/plans/{plan}/tasks");
        let under = async |child: &str, parent: &str| {
            request
                .put(&format!("{tasks}/{child}"))
                .json(&json!({ "title": "T", "parent_task_pid": parent }))
                .await
                .status_code()
        };
        // Each new task becomes the parent of the last: the tree grows at the top.
        let mut top = make(&request, &tasks, json!({ "title": "T" })).await;
        for level in 2..=10 {
            let above = make(&request, &tasks, json!({ "title": "T" })).await;
            assert_eq!(under(&top, &above).await, StatusCode::OK, "{level} levels");
            top = above;
        }
        let above = make(&request, &tasks, json!({ "title": "T" })).await;
        assert_eq!(
            under(&top, &above).await,
            StatusCode::UNPROCESSABLE_ENTITY,
            "11 levels"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_merge_leaves_no_link_between_the_two_plans() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let main = make(&request, "/api/plans", json!({ "name": "Kept" })).await;
        let link = |to: &str| json!([{ "relation": "DependsOn", "plan_id": to }]);
        let folded = make(
            &request,
            "/api/plans",
            json!({ "name": "Folded", "relationships": link(&main) }),
        )
        .await;
        let edited = request
            .put(&format!("/api/plans/{main}"))
            .json(&json!({ "name": "Kept", "relationships": link(&folded) }))
            .await;
        assert_eq!(edited.status_code(), 200, "{}", edited.text());
        let merged = request
            .post("/api/plans/merge")
            .json(&json!({ "main_pid": main, "duplicate_pid": folded }))
            .await;
        assert_eq!(merged.status_code(), 200, "{}", merged.text());
        let v = read(&request, &format!("/api/plans/{main}")).await;
        let links = v["relationships"].as_array().map_or(0, Vec::len);
        assert_eq!(links, 0, "{v}");
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_forecast_keeps_the_other_currencies_apart() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let plan = make(&request, "/api/plans", json!({ "kind": "Project", "name": "Abroad" })).await;
        let baseline = json!({ "currency": "GBP", "periods": [
            { "period_start": "2099-01-01", "period_end": "2099-12-31", "planned_minor": 500_000 }] });
        make(&request, &format!("/api/plans/{plan}/budget-baselines"), baseline).await;
        for (currency, actual) in [("USD", 5_000), ("JPY", 700)] {
            let line = make(
                &request,
                &format!("/api/plans/{plan}/budget-lines"),
                json!({ "category": "opex", "description": "Work", "currency": currency, "planned_minor": 9_000 }),
            )
            .await;
            let spent = request
                .post(&format!("/api/plans/{plan}/budget-lines/{line}/actual"))
                .json(&json!({ "amount_minor": actual }))
                .await;
            assert_eq!(spent.status_code(), 200, "{}", spent.text());
        }
        let v = read(&request, &format!("/api/plans/{plan}/financials/forecast")).await;
        assert_eq!(v["forecast"]["excluded_other_currency_minor"], Value::Null, "{v}");
        assert_eq!(
            v["forecast"]["excluded_other_currencies"],
            json!([{ "currency": "JPY", "minor": 700 }, { "currency": "USD", "minor": 5_000 }])
        );
    })
    .await;
}
