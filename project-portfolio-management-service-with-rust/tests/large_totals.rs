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
        let plan = async |name: &str| made("/api/plans", json!({ "kind": "Project", "name": name, "tags": ["must"] })).await;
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
