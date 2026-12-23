//! Request tests for the **phased budget baseline** and the **EAC/ETC
//! forecast** (T-28b, `spec/13-tasks.md`). Pins the acceptance
//! criteria verbatim: a plan without a baseline reports `null` +
//! a reason unchanged; a re-baseline preserves its predecessor and the
//! old figure stays reproducible; a rollup over two currencies reports
//! two rows, never one sum.
//!
//! `#[ignore]`d: needs PostgreSQL; run with `cargo test -- --ignored`.

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use serde_json::{Value, json};
use serial_test::serial;

/// Seed one plan and return its pid.
async fn seed_plan(request: &axum_test::TestServer, name: &str) -> String {
    let created = request
        .post("/api/plans")
        .json(&json!({ "kind": "Project", "name": format!("{name} {}", uuid::Uuid::new_v4()) }))
        .await;
    created.assert_status_ok();
    let plan: Value = created.json();
    plan["pid"].as_str().expect("plan pid").to_string()
}

/// Create a plan nested under `parent`, returning its pid.
async fn seed_child(request: &axum_test::TestServer, parent: &str, name: &str) -> String {
    let created = request
        .post("/api/plans")
        .json(&json!({ "kind": "Project", "name": format!("{name} {}", uuid::Uuid::new_v4()), "parent_ref": parent }))
        .await;
    created.assert_status_ok();
    let plan: Value = created.json();
    plan["pid"].as_str().expect("child pid").to_string()
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_plan_without_a_baseline_reports_null_with_a_reason() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let plan = seed_plan(&request, "Unbaselined").await;
        let body: Value = request
            .get(&format!("/api/plans/{plan}/financials/forecast"))
            .await
            .json();
        assert!(body["forecast"]["currency"].is_null());
        assert_eq!(body["forecast"]["absent"], "no_currency_signal");
        assert!(body["forecast"]["estimate_at_completion_minor"].is_null());
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn registering_a_baseline_unlocks_a_forecast_from_its_remaining_periods() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let plan = seed_plan(&request, "Baselined").await;

        let registered: Value = request
            .post(&format!("/api/plans/{plan}/budget-baselines"))
            .json(&json!({
                "currency": "GBP",
                "periods": [
                    { "period_start": "2020-01-01", "period_end": "2020-03-31", "planned_minor": 100_000 },
                    { "period_start": "2099-01-01", "period_end": "2099-12-31", "planned_minor": 500_000 },
                ],
            }))
            .await
            .json();
        assert_eq!(registered["version"], 1);

        request
            .post(&format!("/api/plans/{plan}/budget-lines"))
            .json(&json!({ "category": "capex", "description": "spend", "currency": "GBP", "planned_minor": 0 }))
            .await
            .assert_status_ok();

        let forecast: Value = request
            .get(&format!("/api/plans/{plan}/financials/forecast"))
            .await
            .json();
        assert_eq!(forecast["forecast"]["currency"], "GBP");
        assert_eq!(forecast["forecast"]["etc_source"], "baseline_remaining");
        // The 2020 period has elapsed; only the 2099 one is remaining.
        assert_eq!(forecast["forecast"]["estimate_to_complete_minor"], 500_000);
        assert_eq!(forecast["forecast"]["estimate_at_completion_minor"], 500_000);
        assert_eq!(forecast["forecast"]["baseline_version"], 1);
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_tpc_observation_takes_precedence_over_the_baseline() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let plan = seed_plan(&request, "TpcWins").await;
        request
            .post(&format!("/api/plans/{plan}/budget-baselines"))
            .json(&json!({
                "currency": "GBP",
                "periods": [{ "period_start": "2099-01-01", "period_end": "2099-12-31", "planned_minor": 999_000 }],
            }))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/plans/{plan}/tpc"))
            .json(&json!({
                "currency": "GBP", "expected_monetary_value": 0,
                "cost_estimate_to_complete": 42_000,
            }))
            .await
            .assert_status_ok();

        let forecast: Value = request
            .get(&format!("/api/plans/{plan}/financials/forecast"))
            .await
            .json();
        assert_eq!(forecast["forecast"]["etc_source"], "tpc");
        assert_eq!(forecast["forecast"]["estimate_to_complete_minor"], 42_000);
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_rebaseline_needs_a_reason_and_the_predecessor_stays_reproducible() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let plan = seed_plan(&request, "Rebaselined").await;
        request
            .post(&format!("/api/plans/{plan}/budget-baselines"))
            .json(&json!({
                "currency": "GBP",
                "periods": [{ "period_start": "2099-01-01", "period_end": "2099-12-31", "planned_minor": 100_000 }],
            }))
            .await
            .assert_status_ok();

        // Silently re-baselining is refused — a re-baseline with no
        // stated reason is indistinguishable from a mistake.
        let no_reason = request
            .post(&format!("/api/plans/{plan}/budget-baselines"))
            .json(&json!({
                "currency": "GBP",
                "periods": [{ "period_start": "2099-01-01", "period_end": "2099-12-31", "planned_minor": 200_000 }],
            }))
            .await;
        assert_eq!(no_reason.status_code(), 422);

        let rebaselined: Value = request
            .post(&format!("/api/plans/{plan}/budget-baselines"))
            .json(&json!({
                "currency": "GBP",
                "periods": [{ "period_start": "2099-01-01", "period_end": "2099-12-31", "planned_minor": 200_000 }],
                "reason": "scope grew",
            }))
            .await
            .json();
        assert_eq!(rebaselined["version"], 2);

        let history: Value = request
            .get(&format!("/api/plans/{plan}/budget-baselines"))
            .await
            .json();
        let versions: Vec<Value> = history.as_array().expect("history").clone();
        assert_eq!(versions.len(), 2, "the predecessor is preserved, not overwritten");
        // Newest first.
        assert_eq!(versions[0]["version"], 2);
        assert_eq!(versions[0]["reason"], "scope grew");
        assert_eq!(versions[1]["version"], 1);
        assert!(versions[1]["reason"].is_null(), "the first baseline needed no reason");
        assert_eq!(
            versions[1]["periods"][0]["planned_minor"], 100_000,
            "the old version's own figure is reproducible from that version"
        );

        // The live forecast now uses the newer version.
        let forecast: Value = request
            .get(&format!("/api/plans/{plan}/financials/forecast"))
            .await
            .json();
        assert_eq!(forecast["forecast"]["baseline_version"], 2);
        assert_eq!(forecast["forecast"]["estimate_to_complete_minor"], 200_000);
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn the_rollup_never_merges_two_currencies_into_one_sum() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let root = seed_plan(&request, "RollupRoot").await;
        let gbp_child = seed_child(&request, &root, "GbpChild").await;
        let usd_child = seed_child(&request, &root, "UsdChild").await;

        request
            .post(&format!("/api/plans/{gbp_child}/budget-baselines"))
            .json(&json!({
                "currency": "GBP",
                "periods": [{ "period_start": "2099-01-01", "period_end": "2099-12-31", "planned_minor": 10_000 }],
            }))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/plans/{usd_child}/budget-baselines"))
            .json(&json!({
                "currency": "USD",
                "periods": [{ "period_start": "2099-01-01", "period_end": "2099-12-31", "planned_minor": 20_000 }],
            }))
            .await
            .assert_status_ok();

        let body: Value = request
            .get(&format!("/api/financials/forecast?plan={root}"))
            .await
            .json();
        let rows: Vec<Value> = body["rollup"]["rows"].as_array().expect("rows").clone();
        assert_eq!(rows.len(), 2, "two currencies, two rows, never one sum");
        let currencies: Vec<&str> = rows.iter().filter_map(|r| r["currency"].as_str()).collect();
        assert!(currencies.contains(&"GBP"));
        assert!(currencies.contains(&"USD"));
        // The root itself has no baseline; disclosed, not silently
        // absent from the response.
        assert_eq!(body["rollup"]["no_currency_signal"], 1);
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn performance_names_why_it_has_no_earned_value_once_a_baseline_exists() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let plan = seed_plan(&request, "PerformancePlan").await;

        let before: Value = request
            .get(&format!("/api/plans/{plan}/performance"))
            .await
            .json();
        assert_eq!(before["schedule"]["absent"], "no_baseline");

        request
            .post(&format!("/api/plans/{plan}/budget-baselines"))
            .json(&json!({
                "currency": "GBP",
                "periods": [{ "period_start": "2099-01-01", "period_end": "2099-12-31", "planned_minor": 1_000 }],
            }))
            .await
            .assert_status_ok();

        let after: Value = request
            .get(&format!("/api/plans/{plan}/performance"))
            .await
            .json();
        assert!(
            after["schedule"]["spi"].is_null(),
            "still null — a baseline with no task to measure is not on plan"
        );
        assert_eq!(
            after["schedule"]["absent"], "no_weighted_tasks",
            "the reason must stay true: it is no longer \"no baseline\", and there is nothing to measure percent complete against"
        );
    })
    .await;
}

/// A list endpoint's statements do not grow with the rows it returns (CQ-11): the periods of every baseline
/// come in one query, not one per baseline.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn listing_baselines_runs_the_same_number_of_queries_for_one_baseline_or_four() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let plan = seed_plan(&request, "QueryCount").await;
        let url = format!("/api/plans/{plan}/budget-baselines");
        let baseline = |reason: Option<&str>, planned: i64| {
            let mut body = json!({
                "currency": "GBP",
                "periods": [{ "period_start": "2099-01-01", "period_end": "2099-12-31", "planned_minor": planned }],
            });
            if let Some(r) = reason {
                body["reason"] = json!(r);
            }
            body
        };
        let counted = |url: String| {
            let request = &request;
            async move {
                let listed = request.get(&url).await;
                listed.assert_status_ok();
                let statements = super::scale::statements_of(&listed);
                (listed.json::<Value>().as_array().expect("array").len(), statements)
            }
        };
        request.post(&url).json(&baseline(None, 100_000)).await.assert_status_ok();
        let (one_row, one_queries) = counted(url.clone()).await;
        for n in 2..=4_i64 {
            request.post(&url).json(&baseline(Some("re-plan"), 100_000 * n)).await.assert_status_ok();
        }
        let (four_rows, four_queries) = counted(url.clone()).await;
        assert_eq!((one_row, four_rows), (1, 4));
        assert!(one_queries > 0, "the counter sees the app's own statements");
        assert_eq!(one_queries, four_queries, "one baseline took {one_queries} statements, four took {four_queries}");
    })
    .await;
}

/// AU-5: a rollup walks the tree under its root, however many other plans there are.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL; run with `cargo test -- --ignored`"]
async fn rollups_reach_a_subtree_created_after_thousands_of_other_plans() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        sqlx::query(
            "INSERT INTO plans (pid, name, data)
             SELECT gen_random_uuid(), 'au5 filler', '{\"name\":\"au5 filler\"}'::jsonb
             FROM generate_series(1, 5100)",
        )
        .execute(project_portfolio_management::db::pool(&ctx))
        .await
        .expect("fillers");
        let root = seed_plan(&request, "Au5 root").await;
        let child = seed_child(&request, &root, "Au5 child").await;
        let grandchild = seed_child(&request, &child, "Au5 grandchild").await;

        let forecast: Value = request
            .get(&format!("/api/financials/forecast?plan={root}"))
            .await
            .json();
        let flow: Value = request
            .get(&format!("/api/plans/{root}/rollup"))
            .await
            .json();
        let mix: Value = request
            .get(&format!("/api/plans/{root}/flow-distribution?rollup=true"))
            .await
            .json();
        let shallow: Value = request
            .get(&format!("/api/financials/forecast?plan={root}&depth=1"))
            .await
            .json();
        sqlx::query("DELETE FROM plans WHERE name = 'au5 filler'")
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .expect("clean up");

        assert_eq!(forecast["tree"]["plans"], 3, "{forecast}");
        assert_eq!(forecast["tree"]["truncated"], false);
        assert!(flow.to_string().contains(&grandchild), "{flow}");
        assert_eq!(mix["plans_counted"], 3, "{mix}");
        assert_eq!(mix["truncated"], false);
        // A cap that leaves plans out still says so.
        assert_eq!(shallow["tree"]["plans"], 2, "{shallow}");
        assert_eq!(shallow["tree"]["truncated"], true);
    })
    .await;
}

/// AU-170: an allocation is money of one source, so a budget line that moves to another source no longer draws on it.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_line_that_changes_its_source_leaves_the_old_allocation() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let plan = seed_plan(&request, "Moved money").await;
        let pid_of = |v: Value| v["pid"].as_str().unwrap_or_else(|| panic!("{v}")).to_string();
        let source = |name: &'static str| {
            let request = &request;
            async move {
                pid_of(request.post("/api/funding-sources").json(&json!({ "name": name })).await.json())
            }
        };
        let (grant, loan) = (source("Moved grant").await, source("Moved loan").await);
        let allocation = pid_of(
            request
                .post("/api/funding-allocations")
                .json(&json!({ "funding_source_pid": grant, "amount_minor": 900, "currency": "GBP", "allocated_on": "2026-04-01" }))
                .await
                .json(),
        );
        let line = pid_of(
            request
                .post(&format!("/api/plans/{plan}/budget-lines"))
                .json(&json!({ "category": "capex", "description": "Build", "currency": "GBP", "planned_minor": 600, "funding_source_pid": grant }))
                .await
                .json(),
        );
        let set = |what: &'static str, body: Value| {
            let (request, plan, line) = (&request, &plan, &line);
            async move {
                let r = request.put(&format!("/api/plans/{plan}/budget-lines/{line}/{what}")).json(&body).await;
                r.assert_status_ok();
                r.json::<Value>()
            }
        };
        let untraced = || async {
            let v: Value = request.get(&format!("/api/funding-allocations/{allocation}/trace")).await.json();
            v["money"]["untraced_minor"].as_i64()
        };
        set("funding-allocation", json!({ "funding_allocation_pid": allocation })).await;
        assert_eq!(untraced().await, Some(300));
        let same = set("funding-source", json!({ "funding_source_pid": grant })).await;
        assert_eq!(untraced().await, Some(300), "the same source changes nothing: {same}");
        let moved = set("funding-source", json!({ "funding_source_pid": loan })).await;
        assert_eq!(untraced().await, Some(900), "the loan's line is not the grant's");
        assert_eq!(moved["left_allocation_pid"], json!(allocation), "said: {moved}");
        assert!(moved["funding_allocation_pid"].is_null(), "{moved}");

        // A line left on the wrong allocation by an earlier version does not count there either.
        sqlx::query("UPDATE budget_lines SET funding_allocation_pid = $1::uuid WHERE pid = $2::uuid")
            .bind(&allocation)
            .bind(&line)
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .expect("the old state");
        assert_eq!(untraced().await, Some(900));
    })
    .await;
}

/// AU-170: assigned work on a task with no date to price it on is listed, with its minutes and why.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn the_cost_plan_lists_assigned_work_it_cannot_place() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let plan = seed_plan(&request, "Unplaced work").await;
        let task = |title: &'static str, who: Option<&'static str>, start: Option<&'static str>| {
            let (request, plan) = (&request, &plan);
            async move {
                let v: Value = request
                    .post(&format!("/api/plans/{plan}/tasks"))
                    .json(&json!({ "title": title, "assignee_ref": who, "start_date": start,
                        "duration_days": start.map(|_| 2) }))
                    .await
                    .json();
                v["pid"].as_str().unwrap_or_else(|| panic!("{v}")).to_string()
            }
        };
        let who = "person:00000000-0000-4000-8000-0000000000c1";
        let undated = task("Undated", Some(who), None).await;
        task("Nobody's", None, None).await;
        let dated = task("Dated", Some(who), Some("2026-11-02")).await;
        sqlx::query("UPDATE tasks SET work_minutes = 480 WHERE plan_pid = $1::uuid")
            .bind(&plan)
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .expect("the work");
        let v: Value = request.get(&format!("/api/plans/{plan}/cost-plan")).await.json();
        assert_eq!(
            v["unplaced_work"],
            json!([{ "pid": undated, "title": "Undated", "work_minutes": 480, "reason": "unscheduled" }]),
            "{v}"
        );
        assert_eq!(v["unassigned"].as_array().map(Vec::len), Some(1), "{v}");
        assert_eq!(v["unrated"][0]["title"], "Dated", "{v}");
        let preview: Value = request
            .post(&format!("/api/plans/{plan}/sandbox/preview"))
            .json(&json!({ "edits": [{ "op": "duration", "task_pid": dated, "duration_days": 3 }] }))
            .await
            .json();
        let cost = &preview["cost_impact"];
        assert_eq!(
            (&cost["unplaced_minutes_before"], &cost["unplaced_minutes_after"]),
            (&json!(480), &json!(480)),
            "the what-if counts it apart: {preview}"
        );
    })
    .await;
}
