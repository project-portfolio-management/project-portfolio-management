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
    request::<App, _, _>(|request, ctx| async move {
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

        // One stored the wrong way before the rule: what does not touch the target can be edited, and the target put right.
        sqlx::query("UPDATE key_results SET target_value = 200 WHERE pid = $1::uuid")
            .bind(&kr)
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .unwrap();
        let renamed = request
            .put(&format!("/api/key-results/{kr}"))
            .json(&json!({ "title": "Fewer defects", "target_value": 200 }))
            .await;
        assert_eq!(renamed.status_code(), StatusCode::OK, "{}", renamed.text());
        assert_eq!(renamed.json::<Value>()["title"], "Fewer defects");
        assert_eq!(edit(300).await, StatusCode::UNPROCESSABLE_ENTITY);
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

/// AU-178: a page that says when it was read had another tag at every read, so nothing was ever answered from a cache.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_page_that_did_not_change_is_not_sent_again() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let plan = make(
            &request,
            "/api/plans",
            json!({ "kind": "Project", "name": "Cached" }),
        )
        .await;
        let mut paths: Vec<String> = [
            "okr",
            "effort",
            "phase-history",
            "flow-distribution",
            "financials/forecast",
            "value-realization",
            "performance",
            "controls/coverage",
        ]
        .iter()
        .map(|page| format!("/api/plans/{plan}/{page}"))
        .collect();
        paths.push("/api/controls/coverage".into());
        paths.push(format!("/api/financials/forecast?plan={plan}"));
        let again = async |path: &str, tag: &axum::http::HeaderValue| {
            request
                .get(path)
                .add_header(axum::http::header::IF_NONE_MATCH, tag.clone())
                .await
                .status_code()
        };
        let mut sent = Vec::new();
        for path in &paths {
            let first = request.get(path).await;
            assert_eq!(first.status_code(), 200, "{path}: {}", first.text());
            assert!(first.json::<Value>()["as_of"].is_string(), "{path}");
            if again(path, &first.header("etag")).await != StatusCode::NOT_MODIFIED {
                sent.push(path);
            }
        }
        assert!(sent.is_empty(), "sent again: {sent:?}");

        // What changed is sent.
        let path = format!("/api/plans/{plan}/controls/coverage");
        let tag = request.get(&path).await.header("etag");
        make(
            &request,
            &format!("/api/plans/{plan}/controls"),
            json!({ "name": "Gates", "timing": "feedforward", "metric": "gate_readiness",
                    "target_value": 10_000, "comparator": "at_least", "cadence_days": 7 }),
        )
        .await;
        assert_eq!(again(&path, &tag).await, StatusCode::OK);
    })
    .await;
}

/// AU-178: a commitment to nothing was accepted, and could be made again.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn an_empty_sprint_has_nothing_to_commit() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let plan = make(
            &request,
            "/api/plans",
            json!({ "kind": "Project", "name": "Sprints" }),
        )
        .await;
        let sprint = make(
            &request,
            &format!("/api/plans/{plan}/sprints"),
            json!({ "name": "S", "starts_on": "2027-01-04", "ends_on": "2027-01-15" }),
        )
        .await;
        let commit = async || {
            request
                .post(&format!("/api/sprints/{sprint}/commit"))
                .await
                .status_code()
        };
        assert_eq!(commit().await, StatusCode::UNPROCESSABLE_ENTITY, "empty");
        make(
            &request,
            &format!("/api/plans/{plan}/tasks"),
            json!({ "title": "T", "sprint_pid": sprint }),
        )
        .await;
        assert_eq!(commit().await, StatusCode::OK);
        assert_eq!(commit().await, StatusCode::UNPROCESSABLE_ENTITY, "twice");
    })
    .await;
}

/// AU-178: any insert that failed was answered as a reaction that is there already.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_reaction_that_was_not_stored_is_not_called_a_repeat() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let plan = make(&request, "/api/plans", json!({ "name": "Liked" })).await;
        let react = json!({ "subject_kind": "plan", "subject_pid": plan, "kind": "heart" });
        let db = project_portfolio_management::db::pool(&ctx);
        sqlx::raw_sql(
            "ALTER TABLE reactions ADD CONSTRAINT refused_by_a_test CHECK (false) NOT VALID",
        )
        .execute(db)
        .await
        .unwrap();
        let failed = request.post("/api/reactions").json(&react).await;
        sqlx::raw_sql("ALTER TABLE reactions DROP CONSTRAINT refused_by_a_test")
            .execute(db)
            .await
            .unwrap();
        assert_eq!(
            failed.status_code(),
            StatusCode::UNPROCESSABLE_ENTITY,
            "{}",
            failed.text()
        );
        for created in [true, false] {
            let v: Value = request.post("/api/reactions").json(&react).await.json();
            assert_eq!(v["created"], created);
        }
    })
    .await;
}

/// AU-178: a hammock is a span over other tasks, not work of its own.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_hammock_earns_no_value() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let plan = make(
            &request,
            "/api/plans",
            json!({ "kind": "Project", "name": "Spanned" }),
        )
        .await;
        let plan = format!("/api/plans/{plan}");
        let baseline = request
            .post(&format!("{plan}/budget-baselines"))
            .json(&json!({ "currency": "GBP", "periods": [
                { "period_start": "2026-01-01", "period_end": "2026-01-31", "planned_minor": 1000 } ] }))
            .await;
        assert!(baseline.status_code().is_success(), "{}", baseline.text());
        let mut tasks = Vec::new();
        for title in ["Done", "Open", "Span"] {
            tasks.push(make(&request, &format!("{plan}/tasks"), json!({ "title": title })).await);
        }
        request
            .patch(&format!("{plan}/tasks/{}", tasks[0]))
            .json(&json!({ "status": "done" }))
            .await
            .assert_status_ok();
        request
            .post(&format!("{plan}/tasks/{}/hammock", tasks[2]))
            .json(&json!({ "enabled": true }))
            .await
            .assert_status_ok();
        let v = read(&request, &format!("{plan}/earned-value")).await;
        assert_eq!(v["percent_complete"]["percent_bp"], 5_000, "{v}");
        assert_eq!(v["blocks"][0]["ev_minor"], 500, "{v}");
        let counted = request
            .put(&format!("{plan}/tasks/{}/percent-complete", tasks[2]))
            .json(&json!({ "method": "fifty_fifty" }))
            .await;
        assert_eq!(
            counted.status_code(),
            StatusCode::UNPROCESSABLE_ENTITY,
            "{}",
            counted.text()
        );
    })
    .await;
}
