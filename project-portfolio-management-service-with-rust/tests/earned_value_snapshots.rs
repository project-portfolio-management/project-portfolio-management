//! A day's earned-value snapshot (AU-25): a plan's currencies commit together, and a plan that cannot be recorded
//! is reported by the sweep, which still records the others.
//!
//! `#[ignore]`d — needs PostgreSQL via `DB_URL`. Run with
//! `cargo test --test main earned_value_snapshots:: -- --ignored`.

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use project_portfolio_management::controllers::earned_value::snapshot_all;
use serde_json::{Value, json};

#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main earned_value_snapshots:: -- --ignored`"]
async fn a_plans_currencies_commit_together_and_a_failure_is_reported() {
    axa_test::own_process!();
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let plan = || async {
            let p: Value = request
                .post("/api/plans?force=true")
                .json(&json!({ "kind": "Project", "name": "Two currencies" }))
                .await
                .json();
            let p = p["pid"].as_str().expect("pid").to_string();
            request
                .post(&format!("/api/plans/{p}/tasks"))
                .json(&json!({ "title": "A", "duration_days": 3, "start_date": "2026-11-02" }))
                .await
                .assert_status_ok();
            for currency in ["GBP", "USD"] {
                request
                    .post(&format!("/api/plans/{p}/budget-baselines"))
                    .json(&json!({ "currency": currency, "reason": "second currency", "periods": [
                        { "period_start": "2026-01-01", "period_end": "2026-12-31", "planned_minor": 50_000 }
                    ] }))
                    .await
                    .assert_status_ok();
            }
            p
        };
        // The sweep goes in pid order: the plan that fails is the one it reaches first.
        let mut made = [plan().await, plan().await];
        made.sort();
        let [first, second] = made;
        let deleted = plan().await;
        request
            .delete(&format!("/api/plans/{deleted}"))
            .await
            .assert_status_ok();
        let rows = |p: String| async move {
            sqlx::query_scalar::<_, i64>(
                "SELECT COUNT(*) FROM earned_value_snapshots WHERE plan_pid = $1::uuid",
            )
            .bind(p)
            .fetch_one(db)
            .await
            .expect("count")
        };
        // The first plan's second currency is refused, whichever currency that is.
        sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
            "CREATE OR REPLACE FUNCTION au25_refuse() RETURNS trigger LANGUAGE plpgsql AS $$
             BEGIN
               IF EXISTS (SELECT 1 FROM earned_value_snapshots WHERE plan_pid = NEW.plan_pid) THEN
                 RAISE EXCEPTION 'au25';
               END IF;
               RETURN NEW;
             END $$;
             CREATE TRIGGER au25_second BEFORE INSERT ON earned_value_snapshots FOR EACH ROW
               WHEN (NEW.plan_pid = '{first}') EXECUTE FUNCTION au25_refuse();"
        )))
        .execute(db)
        .await
        .expect("trigger");

        let asked = request
            .post(&format!("/api/plans/{first}/earned-value/snapshot"))
            .await
            .status_code()
            .as_u16();
        let after_request = rows(first.clone()).await;
        let swept = snapshot_all(&ctx).await;
        let after_sweep = (rows(first.clone()).await, rows(second.clone()).await);
        sqlx::raw_sql("DROP TRIGGER au25_second ON earned_value_snapshots")
            .execute(db)
            .await
            .expect("drop");

        assert_eq!((asked, after_request), (500, 0), "both currencies or neither");
        assert_eq!(after_sweep, (0, 2), "the other plan is still recorded");
        let why = swept.expect_err("the sweep says it failed").to_string();
        assert!(why.contains(&first), "{why}");
        // Once the fault is gone, the next pass records the plan.
        assert_eq!(snapshot_all(&ctx).await.expect("swept"), 2);
        assert_eq!(rows(first).await, 2);
        assert_eq!(rows(deleted).await, 0, "a deleted plan is not swept");
    })
    .await;
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main earned_value_snapshots:: -- --ignored`"]
async fn a_currency_whose_figures_cannot_be_worked_out_is_named_not_dropped() {
    axa_test::own_process!();
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let p: Value = request
            .post("/api/plans?force=true")
            .json(&json!({ "kind": "Program", "name": "Left out" }))
            .await
            .json();
        let p = p["pid"].as_str().expect("pid").to_string();
        request
            .post(&format!("/api/plans/{p}/tasks"))
            .json(&json!({ "title": "A", "duration_days": 3, "start_date": "2026-11-02" }))
            .await
            .assert_status_ok();
        let period = |minor: i64| {
            json!({ "period_start": "2026-01-01", "period_end": "2026-12-31", "planned_minor": minor })
        };
        let baseline = |currency: &str, periods: Vec<Value>| {
            request
                .post(&format!("/api/plans/{p}/budget-baselines"))
                .json(&json!({ "currency": currency, "reason": "another currency", "periods": periods }))
        };
        // A budget at completion that no figure can hold is refused when it is approved.
        baseline("CHF", vec![period(i64::MAX), period(1)])
            .await
            .assert_status(axum::http::StatusCode::UNPROCESSABLE_ENTITY);
        baseline("GBP", vec![period(50_000)]).await.assert_status_ok();
        baseline("USD", vec![period(50_000)]).await.assert_status_ok();
        // One stored before that rule: a second period takes the total past the limit.
        sqlx::query(
            "INSERT INTO budget_baseline_periods (pid, baseline_pid, period_start, period_end, planned_minor)
             SELECT gen_random_uuid(), pid, '2027-01-01', '2027-12-31', $2
             FROM budget_baselines WHERE plan_pid = $1::uuid AND currency = 'USD'",
        )
        .bind(&p)
        .bind(i64::MAX)
        .execute(db)
        .await
        .expect("a period");

        let get = |path: &str| request.get(&format!("/api/plans/{p}/{path}"));
        let usd = json!(["USD"]);
        for path in ["earned-value", "earned-value/forecast", "earned-value/series"] {
            let body: Value = get(path).await.json();
            assert_eq!(body["unreadable_currencies"], usd, "{path}: {body}");
        }
        let csv = get("earned-value/series?format=csv").await.text();
        assert!(csv.contains("\nUSD,,,,\n"), "{csv}");
        let rollup: Value = get("earned-value/rollup").await.json();
        assert_eq!(rollup["plans_with_a_currency_left_out"], 1, "{rollup}");
        assert_eq!(rollup["currencies"][0]["currency"], "GBP", "{rollup}");
        let performance: Value = get("performance").await.json();
        assert_eq!(performance["schedule"]["absent"], "unreadable_baseline", "{performance}");
        let taken: Value = request
            .post(&format!("/api/plans/{p}/earned-value/snapshot"))
            .await
            .json();
        assert_eq!(taken["snapshotted"], 1, "{taken}");
        assert_eq!(taken["unreadable_currencies"], usd, "{taken}");
        // The daily pass records what it can and says what it could not.
        sqlx::query("DELETE FROM earned_value_snapshots WHERE plan_pid = $1::uuid")
            .bind(&p)
            .execute(db)
            .await
            .expect("clear");
        let why = snapshot_all(&ctx).await.expect_err("it says so").to_string();
        assert!(why.contains(&p) && why.contains("USD"), "{why}");
        let recorded: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM earned_value_snapshots WHERE plan_pid = $1::uuid")
                .bind(&p)
                .fetch_one(db)
                .await
                .expect("count");
        assert_eq!(recorded, 1);

        the_same_baseline_fails_no_other_view(&request, &p).await;
    })
    .await;
}

/// AU-57: the stored baseline above, the plan's newest, fails no other view either.
async fn the_same_baseline_fails_no_other_view(request: &axa_test::TestServer, p: &str) {
    let read = |url: String| async move {
        let r = request.get(&url).await;
        assert_eq!(r.status_code(), 200, "{url}: {}", r.text());
        r.json::<Value>()
    };
    let one = read(format!("/api/plans/{p}/financials/forecast")).await;
    assert_eq!(one["forecast"]["absent"], "unreadable_baseline", "{one}");
    assert_eq!(one["forecast"]["currency"], "USD", "{one}");
    assert!(
        one["forecast"]["estimate_at_completion_minor"].is_null(),
        "{one}"
    );
    let tree = read(format!("/api/financials/forecast?plan={p}")).await;
    assert_eq!(tree["rollup"]["unreadable_baseline"], 1, "{tree}");
    assert_eq!(
        tree["rollup"]["rows"],
        json!([]),
        "not a row with a missing estimate: {tree}"
    );
    let money = read("/api/portfolio-money".to_string()).await;
    let whole = &money["programmes"][0]["whole_life_forecast"];
    assert_eq!(whole["plans_with_an_unreadable_baseline"], 1, "{money}");
    let drafted = request
        .post("/api/director-packs")
        .json(&json!({ "period": "2026-11", "audience": "partner" }))
        .await;
    drafted.assert_status(axum::http::StatusCode::CREATED);
    let pack = drafted.json::<Value>()["pid"]
        .as_str()
        .expect("pack")
        .to_string();
    let pack = read(format!("/api/director-packs/{pack}")).await;
    assert!(
        pack.to_string()
            .contains("\"plans_with_an_unreadable_baseline\":1"),
        "{pack}"
    );
    request
        .put(&format!("/api/plans/{p}/tolerances/cost"))
        .json(&json!({ "limit": 500 }))
        .await
        .assert_status_ok();
    let cost = |board: Value| {
        board["dimensions"]
            .as_array()
            .and_then(|d| d.iter().find(|d| d["dimension"] == "cost").cloned())
            .unwrap_or_else(|| panic!("no cost dimension: {board}"))
    };
    let measured = cost(read(format!("/api/plans/{p}/tolerances")).await);
    assert_eq!(measured["status"], "unknown", "{measured}");
    read("/api/tolerances".to_string()).await;
    // With a cost-to-complete there is an estimate, and still no total to hold it against.
    request
        .post(&format!("/api/plans/{p}/tpc"))
        .json(&json!({ "currency": "USD", "expected_monetary_value": 1000, "cost_estimate_to_complete": 500 }))
        .await
        .assert_status_ok();
    let one = read(format!("/api/plans/{p}/financials/forecast")).await;
    assert_eq!(
        one["forecast"]["estimate_at_completion_minor"], 500,
        "{one}"
    );
    let measured = cost(read(format!("/api/plans/{p}/tolerances")).await);
    assert_eq!(measured["status"], "unknown", "{measured}");
    assert!(
        measured
            .to_string()
            .contains("more than the service can hold"),
        "{measured}"
    );
}
