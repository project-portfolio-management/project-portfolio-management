//! Money totals at the edge of an `i64` (AU-205): the frontier's evenly spread caps reach a total whose product with the
//! steps does not fit, and a total that does not fit itself is an error, never a panic.
//!
//! Its **own process** (`own_process!`): it replaces the panic hook. The server answers a panic with the same `500`, so
//! only the hook tells the two apart.
//!
//! `#[ignore]`d — needs PostgreSQL via `DB_URL`. Run with `cargo test --test main large_totals:: -- --ignored`.

use std::sync::atomic::{AtomicUsize, Ordering};

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use project_portfolio_management::db;
use serde_json::{Value, json};

const LARGE: i64 = 1_100_000_000_000_000_000;
static PANICS: AtomicUsize = AtomicUsize::new(0);

#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main large_totals:: -- --ignored`"]
async fn large_totals_are_right_or_refused_and_never_panic() {
    axa_test::own_process!();
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| {
        PANICS.fetch_add(1, Ordering::SeqCst);
        before(panic);
    }));
    request::<App, _, _>(|request, ctx| async move {
        let made = async |url: &str, body: Value| {
            let answer = request.post(url).json(&body).await;
            answer.assert_status_success();
            answer.json::<Value>()["pid"].as_str().expect("pid").to_string()
        };
        let plan = async |name: &str| made("/api/plans?force=true", json!({ "kind": "Project", "name": name, "tags": ["must"] })).await;
        let line = async |plan: &str, amount: i64| {
            let body = json!({ "category": "capex", "description": "Hall", "currency": "GBP", "planned_minor": amount });
            made(&format!("/api/plans/{plan}/budget-lines"), body).await
        };
        let set = async |sql: &'static str, plan: &str| {
            sqlx::query(sql).bind(plan).bind(i64::MAX).execute(db::pool(&ctx)).await.expect("stored");
        };
        let refused = async |url: &str, figure: &str| {
            let answer = request.get(url).await;
            assert_eq!(answer.status_code(), 500, "{figure}: {}", answer.text());
            assert_eq!(PANICS.load(Ordering::SeqCst), 0, "{figure}: an error, not a panic");
        };
        let sweep = "/api/scenarios/frontier?currency=GBP";

        let one = plan("One").await;
        line(&one, LARGE).await;
        let swept: Value = request.get(sweep).await.json();
        let caps: Vec<i64> = swept["points"]
            .as_array()
            .expect("points")
            .iter()
            .filter_map(|p| p["budget_cap_minor"].as_i64())
            .collect();
        assert_eq!((caps.len(), caps[0], caps[9]), (10, 0, LARGE), "{swept}");
        assert_eq!(swept["points"][9]["included"], 1, "{swept}");

        // Each plan's cost fits, and the two together do not.
        let two = plan("Two").await;
        line(&two, i64::MAX).await;
        refused(sweep, "the cost of all plans").await;
        request.get(&format!("{sweep}&caps=1")).await.assert_status_ok();

        // One plan's lines do not.
        line(&two, 1).await;
        refused(&format!("{sweep}&caps=1"), "a plan's budget lines").await;
        let body = json!({ "currency": "GBP", "budget_cap_minor": 1 });
        let draft = request.post("/api/scenarios/generate").json(&body).await;
        assert_eq!(draft.status_code(), 500, "{}", draft.text());

        let (benefits, score) = (format!("/api/plans/{two}/benefits"), format!("/api/plans/{two}/smart-score"));
        for _ in 0..2 {
            let body = json!({ "title": "Saved", "category": "revenue", "currency": "GBP", "target_minor": 1 });
            made(&benefits, body).await;
        }
        request.get(&benefits).await.assert_status_ok();
        request.get(&score).await.assert_status_ok();
        set("UPDATE benefits SET target_minor = $2 WHERE plan_pid = $1::uuid", &two).await;
        refused(&benefits, "benefit targets").await;
        set(
            "UPDATE benefits SET target_minor = 1, realized_minor = $2, status = 'realized' WHERE plan_pid = $1::uuid",
            &two,
        )
        .await;
        refused(&benefits, "realized benefits").await;
        refused(&score, "realized benefits in the score").await;
        refused("/api/prioritization", "realized benefits in the ranking").await;
        set("UPDATE benefits SET realized_minor = 1 WHERE plan_pid = $1::uuid AND $2 > 0", &two).await;
        set("UPDATE budget_lines SET actual_minor = $2 WHERE plan_pid = $1::uuid", &two).await;
        refused(&benefits, "spending").await;
        refused(&score, "spending in the score").await;
        assert_eq!(PANICS.load(Ordering::SeqCst), 0);
    })
    .await;
}

/// AU-210: the money totals outside the scenarios. Each answers before its amounts are too large, and refuses after.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main large_totals:: -- --ignored`"]
async fn money_that_does_not_total_is_refused_wherever_it_is_added_up() {
    axa_test::own_process!();
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| {
        PANICS.fetch_add(1, Ordering::SeqCst);
        before(panic);
    }));
    request::<App, _, _>(|request, ctx| async move {
        const WHO: &str = "person:aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa";
        let made = async |url: &str, body: Value| {
            let answer = request.post(url).json(&body).await;
            assert!(answer.status_code().is_success(), "{url}: {}", answer.text());
            answer.json::<Value>()["pid"].as_str().unwrap_or_default().to_string()
        };
        let answers = async |url: &str, status: u16| {
            let answer = request.get(url).await;
            assert_eq!(answer.status_code(), status, "{url}: {}", answer.text());
            assert_eq!(PANICS.load(Ordering::SeqCst), 0, "{url}: no panic");
            answer.json::<Value>()
        };
        let programme = made("/api/plans?force=true", json!({ "kind": "Program", "name": "Works" })).await;
        let own = format!("/api/plans/{programme}");
        let source = made("/api/funding-sources", json!({ "name": "Grant" })).await;
        let given = json!({ "funding_source_pid": source, "amount_minor": 1, "currency": "GBP", "allocated_on": "2026-04-01" });
        let allocation = made("/api/funding-allocations", given).await;
        for _ in 0..2 {
            let body = json!({ "category": "capex", "description": "Hall", "currency": "GBP", "planned_minor": 1 });
            let line = made(&format!("{own}/budget-lines"), body).await;
            for (set, body) in [
                ("funding-source", json!({ "funding_source_pid": source })),
                ("funding-allocation", json!({ "funding_allocation_pid": allocation })),
            ] {
                let url = format!("{own}/budget-lines/{line}/{set}");
                request.put(&url).json(&body).await.assert_status_ok();
            }
        }
        made(&format!("{own}/programme-status"), json!({ "status": "paused", "reason": "Waiting for the grant" })).await;
        let day = json!({ "title": "Go-live", "start_date": "2026-10-05", "duration_days": 1, "assignee_ref": WHO });
        let task = made(&format!("{own}/tasks"), day).await;
        let all_day = json!({ "units_percent": 100 });
        request.put(&format!("{own}/tasks/{task}/assignment")).json(&all_day).await.assert_status_ok();

        let totals = [
            "/api/funding-allocations".to_string(),
            format!("/api/funding-allocations/{allocation}/trace"),
            "/api/portfolio-money".to_string(),
            format!("{own}/programme-status"),
        ];
        let runs = ["/api/cost-risk".to_string(), format!("{own}/cost-risk"), format!("{own}/joint-risk?currency=GBP")];
        for url in totals.iter().chain(&runs) {
            answers(url, 200).await;
        }
        sqlx::query("UPDATE budget_lines SET planned_minor = $1, period_start = CURRENT_DATE, period_end = CURRENT_DATE")
            .bind(i64::MAX)
            .execute(db::pool(&ctx))
            .await
            .expect("stored");
        for url in &totals {
            answers(url, 500).await;
        }
        for url in &runs {
            let refused = answers(url, 422).await;
            assert!(refused.to_string().contains("too large to simulate"), "{url}: {refused}");
        }
        // A colour only compares, so it needs no total that fits.
        answers("/api/at-a-glance", 200).await;

        // An expense of the largest amount is the plan's cost, and one more does not fit.
        let expense = |amount: i64| json!({ "kind": "fixed", "description": "Crane", "amount_minor": amount, "currency": "GBP", "accrual": "start" });
        made(&format!("{own}/tasks/{task}/costs"), expense(i64::MAX)).await;
        let plan = answers(&format!("{own}/cost-plan"), 200).await;
        assert_eq!(plan["currencies"][0]["total"]["total_minor"], i64::MAX, "{plan}");
        made(&format!("{own}/tasks/{task}/costs"), expense(1)).await;
        answers(&format!("{own}/cost-plan"), 500).await;

        // Two hours at the largest rate do not fit: they are listed, and an hour, which does, is still recorded.
        let table = made("/api/cost-rate-tables", json!({ "name": "standard", "person_ref": WHO, "currency": "GBP" })).await;
        let rate = json!({ "effective_from": "2026-01-01", "per_hour_minor": i64::MAX });
        made(&format!("/api/cost-rate-tables/{table}/rates"), rate).await;
        let record = async |minutes: i64| {
            let entry = json!({ "task_pid": task, "actor_ref": WHO, "spent_on": "2026-10-05", "minutes": minutes, "category": "work" });
            made(&format!("{own}/time-entries"), entry).await;
            let answer = request.post(&format!("{own}/labour-costs/record")).await;
            assert_eq!(answer.status_code(), 200, "{}", answer.text());
            answer.json::<Value>()
        };
        for (minutes, recorded) in [(120, 0), (60, 1)] {
            let said = record(minutes).await;
            assert_eq!((&said["recorded"], &said["no_rate"]), (&json!(recorded), &json!([])), "{said}");
            let large = said["too_large"].as_array().expect("too_large");
            assert_eq!((large.len(), &large[0]["minutes"], &large[0]["reason"]), (1, &json!(120), &json!("cost_too_large")), "{said}");
        }
        let recorded = answers(&format!("{own}/labour-costs"), 200).await;
        assert_eq!(recorded["currencies"][0]["cost_minor"], i64::MAX, "{recorded}");
        assert_eq!(recorded["unpriced"]["entries"], 1, "{recorded}");
        assert_eq!(PANICS.load(Ordering::SeqCst), 0);
    })
    .await;
}

/// AU-210: over a budget of the largest amount there is no estimate at completion, where it read as "on budget".
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main large_totals:: -- --ignored`"]
async fn an_estimate_at_completion_that_does_not_fit_is_absent() {
    axa_test::own_process!();
    request::<App, _, _>(|request, _ctx| async move {
        let made = async |url: &str, body: Value| {
            let answer = request.post(url).json(&body).await;
            assert!(answer.status_code().is_success(), "{url}: {}", answer.text());
            answer.json::<Value>()["pid"].as_str().unwrap_or_default().to_string()
        };
        let answers = async |url: &str| {
            let answer = request.get(url).await;
            assert_eq!(answer.status_code(), 200, "{url}: {}", answer.text());
            answer.json::<Value>()
        };
        let eac = |forecast: &Value, variant: &str| {
            let all = forecast["forecasts"][0]["variants"].as_array().expect("variants");
            all.iter().find(|v| v["variant"] == variant).expect("the variant")["eac"].clone()
        };
        // A baseline that has ended, and one with periods to come, which do not add to the cost either.
        for ends in ["2026-01-31", "2099-12-31"] {
        let vast = made("/api/plans?force=true", json!({ "kind": "Project", "name": "Vast" })).await;
        let vast = format!("/api/plans/{vast}");
        let period = json!({ "period_start": "2026-01-01", "period_end": ends, "planned_minor": i64::MAX });
        made(&format!("{vast}/budget-baselines"), json!({ "currency": "GBP", "periods": [period] })).await;
        made(&format!("{vast}/tasks"), json!({ "title": "Dig" })).await;
        let body = json!({ "category": "capex", "description": "Spade", "currency": "GBP", "planned_minor": 1 });
        let line = made(&format!("{vast}/budget-lines"), body).await;
        made(&format!("{vast}/budget-lines/{line}/actual"), json!({ "amount_minor": 1_000 })).await;
        let rolled = answers(&format!("{vast}/earned-value/rollup")).await;
        let row = &rolled["currencies"][0];
        assert_eq!((&row["totals"]["bac_minor"], &row["totals"]["ac_minor"]), (&json!(i64::MAX), &json!(1_000)), "{rolled}");
        assert!(row["eac"]["minor"].is_null() && row["vac_minor"].is_null(), "{rolled}");
        let forecast = answers(&format!("{vast}/earned-value/forecast")).await;
            assert_eq!(eac(&forecast, "budget_rate"), json!({ "minor": null, "absent": "too_large" }), "{forecast}");
            assert_eq!(eac(&forecast, "bottom_up")["absent"], "no_bottom_up_estimate", "{forecast}");
            // The plan's own estimate counts in the baseline's currency, with what is spent, and need not fit either.
            for (currency, to_complete, own) in [
                ("GBP", 500, json!({ "minor": 1_500 })),
                ("EUR", 500, json!({ "minor": null, "absent": "no_bottom_up_estimate" })),
                ("GBP", i64::MAX, json!({ "minor": null, "absent": "too_large" })),
            ] {
                let body = json!({
                    "currency": currency, "expected_monetary_value": 1, "cost_estimate_to_complete": to_complete
                });
                made(&format!("{vast}/tpc"), body).await;
                let forecast = answers(&format!("{vast}/earned-value/forecast")).await;
                assert_eq!(eac(&forecast, "bottom_up"), own, "{currency} {to_complete}: {forecast}");
            }
        }
    })
    .await;
}
