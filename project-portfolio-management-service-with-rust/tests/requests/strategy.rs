//! PPM Phase-C strategy request tests (spec/15-roadmap PPM-2/4/5/11):
//! the idea funnel end-to-end (idea → proposal → plan), scenario
//! evaluation + the infeasible-commit refusal, OKR alignment rollups,
//! and benefits with ROI against recorded spend.
//!
//! `#[ignore]`d: needs PostgreSQL; run with `cargo test -- --ignored`.

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use serde_json::{Value, json};
use serial_test::serial;

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// The full funnel: capture → vote (ranked) → convert to a draft
// proposal → the proposal promotes into the registry; dismissed and
// converted ideas refuse further actions.
async fn idea_funnel_flows_into_the_intake_pipeline() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        for body in [
            json!({ "title": "" }),
            json!({ "title": "Too many tags", "tags": vec!["x"; 33] }),
            json!({ "title": "Blank tag", "tags": ["ok", " "] }),
            json!({ "title": "Long tag", "tags": ["x".repeat(65)] }),
        ] {
            assert_eq!(request.post("/api/ideas").json(&body).await.status_code(), 422, "{body}");
        }
        let quiet: Value = request
            .post("/api/ideas")
            .json(&json!({ "title": "Modest idea" }))
            .await
            .json();
        let loud: Value = request
            .post("/api/ideas")
            .json(
                &json!({ "title": "Popular idea", "pitch": "Everyone wants this",
                            "tags": ["platform", "q3"] }),
            )
            .await
            .json();
        let loud_pid = loud["pid"].as_str().expect("pid").to_string();
        for _ in 0..3 {
            request
                .post(&format!("/api/ideas/{loud_pid}/vote"))
                .await
                .assert_status_ok();
        }
        let board: Value = request.get("/api/ideas").await.json();
        assert_eq!(board[0]["pid"], loud_pid.as_str(), "most-voted first");
        assert_eq!(board[0]["votes"], 3);

        // Convert the popular one; the draft proposal carries the pitch.
        let converted: Value = request
            .post(&format!("/api/ideas/{loud_pid}/convert"))
            .json(&json!({ "kind_target": "projects" }))
            .await
            .json();
        assert_eq!(converted["status"], "converted");
        let proposal_pid = converted["proposal_pid"].as_str().expect("proposal pid");
        let proposal: Value = request
            .get(&format!("/api/proposals/{proposal_pid}"))
            .await
            .json();
        assert_eq!(proposal["title"], "Popular idea");
        assert_eq!(proposal["summary"], "Everyone wants this");
        assert_eq!(proposal["status"], "draft");

        // Converted ideas take no more votes; dismiss the quiet one.
        assert_eq!(
            request
                .post(&format!("/api/ideas/{loud_pid}/vote"))
                .await
                .status_code(),
            422
        );
        let quiet_pid = quiet["pid"].as_str().expect("pid");
        request
            .post(&format!("/api/ideas/{quiet_pid}/dismiss"))
            .await
            .assert_status_ok();
        assert_eq!(
            request
                .post(&format!("/api/ideas/{quiet_pid}/convert"))
                .json(&json!({ "kind_target": "projects", "sponsor_ref": "email:nobody@example.invalid" }))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .post(&format!("/api/ideas/{quiet_pid}/convert"))
                .json(&json!({ "kind_target": "projects" }))
                .await
                .status_code(),
            422
        );

        // The funnel completes: submit → review → approve → promote.
        for action in ["submit", "review", "approve", "promote"] {
            request
                .post(&format!("/api/proposals/{proposal_pid}/{action}"))
                .await
                .assert_status_ok();
        }
        let done: Value = request
            .get(&format!("/api/proposals/{proposal_pid}"))
            .await
            .json();
        assert_eq!(done["status"], "promoted");
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// Scenario evaluation sums live budgets/risks per member, names cap
// and must-include violations, and refuses committing an infeasible
// scenario; a feasible one commits with the evaluation audited.
async fn scenarios_evaluate_and_commit_feasibly() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        // Two projects with budgets; one carries an open risk.
        let mk = |name: &str| {
            let request = &request;
            let name = name.to_string();
            async move {
                let created: Value = request
                    .post("/api/plans")
                    .json(&json!({ "kind": "Project", "name": name }))
                    .await
                    .json();
                created["pid"].as_str().expect("pid").to_string()
            }
        };
        let alpha = mk("Scenario Alpha").await;
        let beta = mk("Scenario Beta").await;
        for (pid, amount) in [(&alpha, 600_000), (&beta, 500_000)] {
            request
                .post(&format!("/api/plans/{pid}/budget-lines"))
                .json(&json!({ "category": "capex", "description": "build",
                                "currency": "GBP", "planned_minor": amount }))
                .await
                .assert_status_ok();
        }
        request
            .post(&format!("/api/plans/{alpha}/risks"))
            .json(&json!({ "title": "Supply risk", "probability": 3, "impact": 4 }))
            .await
            .assert_status_ok();

        for body in [
            json!({ "name": "" }),
            json!({ "name": "Too many", "plan_pids": vec![uuid::Uuid::new_v4(); 257] }),
            json!({ "name": "No currency", "budget_cap_minor": 1 }),
        ] {
            assert_eq!(
                request
                    .post("/api/scenarios")
                    .json(&body)
                    .await
                    .status_code(),
                422,
                "{body}"
            );
        }

        // Unknown member pid refuses at create.
        assert_eq!(
            request
                .post("/api/scenarios")
                .json(&json!({ "name": "Ghost", "plan_pids": [uuid::Uuid::new_v4()] }))
                .await
                .status_code(),
            422
        );

        // A capped scenario over both projects: 1.1m > 1m cap ⇒
        // infeasible; commit refuses.
        let tight: Value = request
            .post("/api/scenarios")
            .json(&json!({
                "name": "Tight",
                "plan_pids": [alpha, beta],
                "budget_cap_minor": 1_000_000, "currency": "GBP",
            }))
            .await
            .json();
        let tight_pid = tight["pid"].as_str().expect("pid");
        let evaluated: Value = request
            .get(&format!("/api/scenarios/{tight_pid}/evaluate"))
            .await
            .json();
        assert_eq!(evaluated["feasible"], false);
        assert_eq!(evaluated["evaluation"]["total_exposure"], 12);
        assert_eq!(
            evaluated["evaluation"]["planned_by_currency"][0],
            json!(["GBP", 1_100_000])
        );
        assert_eq!(
            request
                .post(&format!("/api/scenarios/{tight_pid}/commit"))
                .await
                .status_code(),
            422,
            "infeasible scenarios cannot commit"
        );

        // Alpha alone fits the cap and must-include; commits.
        let fits: Value = request
            .post("/api/scenarios")
            .json(&json!({
                "name": "Fits",
                "plan_pids": [alpha],
                "budget_cap_minor": 1_000_000, "currency": "GBP",
                "must_include": [alpha],
            }))
            .await
            .json();
        let fits_pid = fits["pid"].as_str().expect("pid");
        let committed: Value = request
            .post(&format!("/api/scenarios/{fits_pid}/commit"))
            .await
            .json();
        assert_eq!(committed["status"], "committed");
        assert_eq!(
            request
                .post(&format!("/api/scenarios/{fits_pid}/commit"))
                .await
                .status_code(),
            422,
            "already committed"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// T-28a: evaluate/compare carry `as_of` + the live rows they read
// (each with its own `updated_at`); commit -> rollback -> commit is
// idempotent (rollback only ever touches the scenario's own
// status/committed_at — there is no member funding state to restore,
// since commit never wrote any); rollback on a scenario that was
// never committed is refused 409, naming the actual status.
async fn scenario_rollback_and_evaluation_provenance() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let plan: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Rollback Target" }))
            .await
            .json();
        let plan_pid = plan["pid"].as_str().expect("pid").to_string();
        request
            .post(&format!("/api/plans/{plan_pid}/budget-lines"))
            .json(&json!({ "category": "capex", "description": "build",
                            "currency": "GBP", "planned_minor": 400_000 }))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/plans/{plan_pid}/risks"))
            .json(&json!({ "title": "Vendor risk", "probability": 2, "impact": 3 }))
            .await
            .assert_status_ok();

        let scenario: Value = request
            .post("/api/scenarios")
            .json(&json!({ "name": "Provenance", "plan_pids": [plan_pid] }))
            .await
            .json();
        let scenario_pid = scenario["pid"].as_str().expect("pid").to_string();

        // `evaluate` discloses when it ran and which live rows it summed.
        let evaluated: Value = request
            .get(&format!("/api/scenarios/{scenario_pid}/evaluate"))
            .await
            .json();
        assert!(evaluated["as_of"].is_string(), "as_of is disclosed");
        let inputs = evaluated["inputs_read"].as_array().expect("array");
        assert!(
            inputs
                .iter()
                .any(|i| i["kind"] == "budget_line" && i["updated_at"].is_string()),
            "the budget line is named with its own updated_at: {inputs:?}"
        );
        assert!(
            inputs.iter().any(|i| i["kind"] == "risk"),
            "the risk is named: {inputs:?}"
        );

        // `compare` discloses both sides' provenance independently.
        let other: Value = request
            .post("/api/scenarios")
            .json(&json!({ "name": "Empty" }))
            .await
            .json();
        let other_pid = other["pid"].as_str().expect("pid");
        let compared: Value = request
            .get(&format!(
                "/api/scenarios/compare?a={scenario_pid}&b={other_pid}"
            ))
            .await
            .json();
        assert!(compared["a"]["as_of"].is_string());
        assert!(compared["b"]["as_of"].is_string());
        assert!(!compared["a"]["inputs_read"].as_array().unwrap().is_empty());
        assert!(compared["b"]["inputs_read"].as_array().unwrap().is_empty());

        // A scenario that was never committed cannot be rolled back.
        assert_eq!(
            request
                .post(&format!("/api/scenarios/{scenario_pid}/rollback"))
                .await
                .status_code(),
            409,
            "draft scenarios cannot be rolled back"
        );

        // Commit -> rollback -> commit is idempotent on funding state:
        // the plan's own budget line is untouched by either call,
        // because commit never wrote to it in the first place.
        request
            .post(&format!("/api/scenarios/{scenario_pid}/commit"))
            .await
            .assert_status_ok();
        let before_rollback: Value = request
            .get(&format!("/api/plans/{plan_pid}/budget-lines"))
            .await
            .json();
        let rolled_back: Value = request
            .post(&format!("/api/scenarios/{scenario_pid}/rollback"))
            .await
            .json();
        assert_eq!(rolled_back["status"], "draft");
        assert!(rolled_back["committed_at"].is_null());
        let after_rollback: Value = request
            .get(&format!("/api/plans/{plan_pid}/budget-lines"))
            .await
            .json();
        assert_eq!(
            before_rollback, after_rollback,
            "rollback never touches member funding state, because commit never did either"
        );
        let recommitted: Value = request
            .post(&format!("/api/scenarios/{scenario_pid}/commit"))
            .await
            .json();
        assert_eq!(recommitted["status"], "committed");

        // Rolling back an already-draft scenario refuses the same way.
        request
            .post(&format!("/api/scenarios/{scenario_pid}/rollback"))
            .await
            .assert_status_ok();
        assert_eq!(
            request
                .post(&format!("/api/scenarios/{scenario_pid}/rollback"))
                .await
                .status_code(),
            409
        );

        // The audit trail names both the commit(s) and the rollback.
        let audit: Value = request
            .get(&format!("/api/plans/{scenario_pid}/audit"))
            .await
            .json();
        let actions: Vec<&str> = audit
            .as_array()
            .expect("array")
            .iter()
            .map(|row| row["action"].as_str().unwrap_or_default())
            .collect();
        assert!(actions.contains(&"scenario_rolled_back"));
        assert_eq!(
            actions
                .iter()
                .filter(|a| **a == "scenario_committed")
                .count(),
            2,
            "both commits are audited: {actions:?}"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// T-28h: POST /scenarios/generate scores every active plan (Smart
// Score), prices it (budget lines in the cap's currency), and
// greedily fills the cap; a no-evidence plan is excluded `no_score`
// (never scored zero); a must-include plan is force-included even
// over cap; the resulting scenario is an ordinary draft that the
// existing evaluate/commit/rollback paths already handle; the same
// call repeated against unchanged data is byte-identical.
async fn generate_scenario_scores_prices_and_never_silently_drops_must_include() {
    super::isolate_search_index();
    // Zero out `momentum` (default 500bp): under the default weights
    // *every* plan carries a momentum reading from `updated_at` alone,
    // so a genuinely no-evidence plan can never actually reach
    // `no_score` — there is no such thing as a plan with zero
    // `updated_at`. The freed weight moves to `strategic_alignment` so
    // the total still sums to 10 000bp.
    // SAFETY: this crate's request tests run `#[serial]`.
    unsafe {
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_SMART_SCORE_WEIGHTS",
            r#"{"roi":2500,"strategic_alignment":2500,"expert_review":1500,"risk":1500,"demand":1000,"priority":1000,"momentum":0}"#,
        );
    }
    request::<App, _, _>(|request, _ctx| async move {
        let objective: Value = request
            .post("/api/objectives")
            .json(&json!({ "title": "Modernize records" }))
            .await
            .json();
        let objective_pid = objective["pid"].as_str().expect("pid").to_string();

        // Best ratio: modest cost, decent evidence.
        let cheap: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Cheap Winner" }))
            .await
            .json();
        let cheap_pid = cheap["pid"].as_str().expect("pid").to_string();
        request
            .post(&format!("/api/plans/{cheap_pid}/objectives"))
            .json(&json!({ "objective_pid": objective_pid, "weight": 5 }))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/plans/{cheap_pid}/budget-lines"))
            .json(&json!({ "category": "capex", "description": "build",
                            "currency": "GBP", "planned_minor": 50_000 }))
            .await
            .assert_status_ok();

        // Scored but expensive: priced out once the cap is spent on
        // the cheap winner and the must-include member.
        let costly: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Costly Also-Ran" }))
            .await
            .json();
        let costly_pid = costly["pid"].as_str().expect("pid").to_string();
        request
            .post(&format!("/api/plans/{costly_pid}/objectives"))
            .json(&json!({ "objective_pid": objective_pid, "weight": 3 }))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/plans/{costly_pid}/budget-lines"))
            .json(&json!({ "category": "capex", "description": "build",
                            "currency": "GBP", "planned_minor": 900_000 }))
            .await
            .assert_status_ok();

        // No evidence at all: excluded `no_score`, never scored zero.
        let blank: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "No Evidence" }))
            .await
            .json();
        let blank_pid = blank["pid"].as_str().expect("pid").to_string();

        // Must-include, deliberately over-priced enough to consume
        // most of the cap alone.
        let mandatory: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Mandatory" }))
            .await
            .json();
        let mandatory_pid = mandatory["pid"].as_str().expect("pid").to_string();
        request
            .post(&format!("/api/plans/{mandatory_pid}/objectives"))
            .json(&json!({ "objective_pid": objective_pid, "weight": 1 }))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/plans/{mandatory_pid}/budget-lines"))
            .json(&json!({ "category": "capex", "description": "build",
                            "currency": "GBP", "planned_minor": 800_000 }))
            .await
            .assert_status_ok();

        let payload = json!({
            "name": "T-28h Generated",
            "budget_cap_minor": 900_000,
            "currency": "GBP",
            "must_include": [mandatory_pid],
        });
        let generated: Value = request
            .post("/api/scenarios/generate")
            .json(&payload)
            .await
            .json();
        assert_eq!(generated["status"], "draft");
        let scenario_pid = generated["pid"].as_str().expect("pid").to_string();
        let rationale = generated["rationale"].as_array().expect("rationale");

        let row_for = |pid: &str| -> &Value {
            rationale
                .iter()
                .find(|r| r["pid"] == pid)
                .unwrap_or_else(|| panic!("no rationale row for {pid} in {rationale:?}"))
        };
        assert_eq!(row_for(&mandatory_pid)["included"], true, "forced in");
        assert_eq!(row_for(&blank_pid)["reason"], "no_score");
        assert_eq!(row_for(&blank_pid)["included"], false);
        assert!(row_for(&blank_pid).get("score").is_none());
        assert_eq!(row_for(&cheap_pid)["included"], true, "best ratio, fits");
        assert_eq!(
            row_for(&costly_pid)["included"],
            false,
            "priced out once the mandatory member and the cheap winner spend the cap"
        );
        assert_eq!(row_for(&costly_pid)["reason"], "over_cap");

        // The generated scenario is an ordinary draft: the existing
        // evaluate → commit → rollback path handles it unmodified.
        let evaluated: Value = request
            .get(&format!("/api/scenarios/{scenario_pid}/evaluate"))
            .await
            .json();
        assert_eq!(evaluated["status"], "draft");
        assert!(evaluated["as_of"].is_string());

        // Same constraints, unchanged data ⇒ byte-identical rationale
        // (only the freshly-minted scenario pid/name differ).
        let regenerated: Value = request
            .post("/api/scenarios/generate")
            .json(&payload)
            .await
            .json();
        assert_eq!(regenerated["rationale"], generated["rationale"]);

        // An unresolvable must_include is named, not silently dropped.
        let ghost = uuid::Uuid::new_v4().to_string();
        let with_ghost: Value = request
            .post("/api/scenarios/generate")
            .json(&json!({ "must_include": [ghost] }))
            .await
            .json();
        let ghost_rationale = with_ghost["rationale"].as_array().expect("rationale");
        let ghost_row = ghost_rationale
            .iter()
            .find(|r| r["pid"] == ghost)
            .expect("ghost row");
        assert_eq!(ghost_row["reason"], "must_include_conflict");
    })
    .await;
    // SAFETY: same justification as the `set_var` above.
    unsafe {
        std::env::remove_var("PROJECT_PORTFOLIO_MANAGEMENT_SMART_SCORE_WEIGHTS");
    }
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// OKR alignment: weighted links upsert per (objective, item); the
// objective rolls weights up per collection; the item lists its
// mappings; weight bounds refuse.
async fn okr_alignment_rolls_up() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        assert_eq!(
            request
                .post("/api/objectives")
                .json(&json!({ "title": "" }))
                .await
                .status_code(),
            422
        );
        let objective: Value = request
            .post("/api/objectives")
            .json(&json!({ "title": "Reduce cost to serve", "period": "2026-H2" }))
            .await
            .json();
        let objective_pid = objective["pid"].as_str().expect("pid").to_string();
        let project: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Aligned project" }))
            .await
            .json();
        let project_pid = project["pid"].as_str().expect("pid").to_string();
        let program: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Program", "name": "Aligned programme" }))
            .await
            .json();
        let program_pid = program["pid"].as_str().expect("pid").to_string();

        assert_eq!(
            request
                .post(&format!("/api/plans/{project_pid}/objectives"))
                .json(&json!({ "objective_pid": objective_pid, "weight": 9 }))
                .await
                .status_code(),
            422,
            "weight bounds"
        );
        request
            .post(&format!("/api/plans/{project_pid}/objectives"))
            .json(&json!({ "objective_pid": objective_pid, "weight": 2 }))
            .await
            .assert_status_ok();
        // Re-linking the same pair updates the weight (upsert).
        request
            .post(&format!("/api/plans/{project_pid}/objectives"))
            .json(&json!({ "objective_pid": objective_pid, "weight": 5 }))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/plans/{program_pid}/objectives"))
            .json(&json!({ "objective_pid": objective_pid, "weight": 3 }))
            .await
            .assert_status_ok();

        let alignment: Value = request
            .get(&format!("/api/objectives/{objective_pid}/alignment"))
            .await
            .json();
        assert_eq!(alignment["total_weight"], 8, "5 (upserted) + 3");
        assert_eq!(alignment["weight_by_collection"]["Project"], 5);
        assert_eq!(alignment["weight_by_collection"]["Program"], 3);
        let item_view: Value = request
            .get(&format!("/api/plans/{project_pid}/objectives"))
            .await
            .json();
        assert_eq!(item_view[0]["weight"], 5);
        assert_eq!(item_view[0]["title"], "Reduce cost to serve");

        // A deleted plan counts in neither the items nor the total.
        request
            .delete(&format!("/api/plans/{program_pid}"))
            .await
            .assert_status_ok();
        let alignment: Value = request
            .get(&format!("/api/objectives/{objective_pid}/alignment"))
            .await
            .json();
        assert_eq!(alignment["total_weight"], 5);
        assert_eq!(alignment["items"].as_array().map(Vec::len), Some(1));
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// Benefits: declared targets, realized accumulation, and ROI in
// basis points against the item's recorded budget actuals.
async fn benefits_track_realization_and_roi() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let item: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Product", "name": "Benefit bearer" }))
            .await
            .json();
        let pid = item["pid"].as_str().expect("pid").to_string();

        // A benefit needs a financial target or a note.
        assert_eq!(
            request
                .post(&format!("/api/plans/{pid}/benefits"))
                .json(&json!({ "title": "Vague", "category": "other" }))
                .await
                .status_code(),
            422
        );
        for body in [
            json!({ "title": "", "category": "other", "note": "x" }),
            json!({ "title": "No currency", "category": "cost_saving", "target_minor": 1 }),
        ] {
            assert_eq!(
                request
                    .post(&format!("/api/plans/{pid}/benefits"))
                    .json(&body)
                    .await
                    .status_code(),
                422,
                "{body}"
            );
        }
        let benefit: Value = request
            .post(&format!("/api/plans/{pid}/benefits"))
            .json(
                &json!({ "title": "Support cost saving", "category": "cost_saving",
                            "currency": "GBP", "target_minor": 2_000_000,
                            "expected_on": "2026-12-31" }),
            )
            .await
            .json();
        let benefit_pid = benefit["pid"].as_str().expect("pid");
        assert_eq!(
            request
                .post(&format!("/api/plans/{pid}/benefits/{benefit_pid}/realize"))
                .json(&json!({ "amount_minor": 1, "status": "imaginary" }))
                .await
                .status_code(),
            422
        );

        // Spend 1m (budget line + actual), realize 1.5m ⇒ ROI +50%.
        let line: Value = request
            .post(&format!("/api/plans/{pid}/budget-lines"))
            .json(&json!({ "category": "opex", "description": "run",
                            "currency": "GBP", "planned_minor": 1_200_000 }))
            .await
            .json();
        let line_pid = line["pid"].as_str().expect("line pid");
        request
            .post(&format!("/api/plans/{pid}/budget-lines/{line_pid}/actual"))
            .json(&json!({ "amount_minor": 1_000_000 }))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/plans/{pid}/benefits/{benefit_pid}/realize"))
            .json(&json!({ "amount_minor": 1_500_000, "status": "on_track" }))
            .await
            .assert_status_ok();

        let listed: Value = request
            .get(&format!("/api/plans/{pid}/benefits"))
            .await
            .json();
        assert_eq!(listed["totals"][0]["currency"], "GBP");
        assert_eq!(listed["totals"][0]["target_minor"], 2_000_000);
        assert_eq!(listed["totals"][0]["realized_minor"], 1_500_000);
        assert_eq!(listed["totals"][0]["spend_minor"], 1_000_000);
        assert_eq!(listed["totals"][0]["roi_basis_points"], 5_000, "+50%");
        assert_eq!(listed["benefits"][0]["status"], "on_track");
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// NC-7: the frontier sweeps the budget cap; its value never falls as the cap rises on this
// fixture, and each point selects exactly what a single generate at that cap selects.
async fn the_efficient_frontier_matches_single_cap_generate_runs() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        for (name, cost) in [("Small", 10_000), ("Middle", 20_000), ("Large", 40_000)] {
            let plan: Value = request
                .post("/api/plans")
                .json(&json!({ "kind": "Project", "name": name }))
                .await
                .json();
            let pid = plan["pid"].as_str().expect("pid").to_string();
            request
                .post(&format!("/api/plans/{pid}/budget-lines"))
                .json(&json!({ "category": "capex", "description": "build",
                                "currency": "GBP", "planned_minor": cost }))
                .await
                .assert_status_ok();
        }
        let sweep: Value = request
            .get("/api/scenarios/frontier?currency=GBP&caps=0,10000,30000,70000,70000")
            .await
            .json();
        let points = sweep["points"].as_array().expect("points");
        assert_eq!(points.len(), 4, "duplicate caps are dropped");
        let values: Vec<f64> = points
            .iter()
            .map(|p| p["value"].as_f64().unwrap())
            .collect();
        assert!(values.windows(2).all(|w| w[0] <= w[1]), "{values:?}");
        assert_eq!(points[0]["included"], 0);
        assert_eq!(points[3]["included"], 3);

        for point in points {
            let cap = point["budget_cap_minor"].as_i64().unwrap();
            let single: Value = request
                .post("/api/scenarios/generate")
                .json(&json!({ "budget_cap_minor": cap, "currency": "GBP" }))
                .await
                .json();
            assert_eq!(point["rationale"], single["rationale"], "cap {cap}");
        }

        // Evenly spread caps by default; bad input is refused.
        let spread: Value = request
            .get("/api/scenarios/frontier?currency=GBP&steps=3")
            .await
            .json();
        let caps: Vec<i64> = spread["points"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p["budget_cap_minor"].as_i64().unwrap())
            .collect();
        assert_eq!(caps, vec![0, 35_000, 70_000]);
        request
            .get("/api/scenarios/frontier?currency=GBP&caps=-1")
            .await
            .assert_status(axum::http::StatusCode::UNPROCESSABLE_ENTITY);
        request
            .get("/api/scenarios/frontier?currency=gbp")
            .await
            .assert_status(axum::http::StatusCode::UNPROCESSABLE_ENTITY);
        request
            .get("/api/scenarios/frontier")
            .await
            .assert_status_bad_request();
        for query in [
            "/api/scenarios/frontier?currency=GBP&steps=1".to_string(),
            "/api/scenarios/frontier?currency=GBP&caps=".to_string(),
            "/api/scenarios/frontier?currency=GBP&must_include=not-a-uuid".to_string(),
            format!(
                "/api/scenarios/frontier?currency=GBP&caps={}",
                vec!["0"; 51].join(",")
            ),
        ] {
            request
                .get(&query)
                .await
                .assert_status(axum::http::StatusCode::UNPROCESSABLE_ENTITY);
        }
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// CQ-11: creating a scenario checks its members with one query per kind, so naming four plans takes as many
// statements as naming one.
async fn creating_a_scenario_runs_the_same_number_of_queries_for_one_plan_or_four() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let mut plans = Vec::new();
        for n in 0..4 {
            let created: Value = request
                .post("/api/plans")
                .json(&json!({ "kind": "Project", "name": format!("Member {n} {}", uuid::Uuid::new_v4()) }))
                .await
                .json();
            plans.push(created["pid"].as_str().expect("plan pid").to_string());
        }
        let counted = |members: Vec<String>| {
            let request = &request;
            async move {
                let created = request
                    .post("/api/scenarios")
                    .json(&json!({ "name": "Counted", "plan_pids": members }))
                    .await;
                created.assert_status_ok();
                super::scale::statements_of(&created)
            }
        };
        let one = counted(plans[..1].to_vec()).await;
        let four = counted(plans.clone()).await;
        assert!(one > 0, "the counter sees the app's own statements");
        assert_eq!(one, four, "one member took {one} statements, four took {four}");
    })
    .await;
}

/// AU-139: a member deleted since the scenario was made is reported as missing, adds nothing, and stops the commit.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main requests:: -- --ignored`"]
async fn a_deleted_member_adds_nothing_and_stops_the_commit() {
    request::<App, _, _>(|request, ctx| async move {
        let made = async |url: &str, body: Value| {
            let answer = request.post(url).json(&body).await;
            answer.assert_status_success();
            answer.json::<Value>()["pid"].as_str().expect("pid").to_string()
        };
        let mut plans = Vec::new();
        for (name, amount) in [("Stays", 300), ("Goes", 500)] {
            let plan = made("/api/plans", json!({ "kind": "Project", "name": name })).await;
            let line = json!({ "category": "capex", "description": "Hall", "currency": "GBP", "planned_minor": amount });
            made(&format!("/api/plans/{plan}/budget-lines"), line).await;
            made(&format!("/api/plans/{plan}/risks"), json!({ "title": "Late", "probability": 2, "impact": 3 })).await;
            plans.push(plan);
        }
        let idea = json!({ "title": "Asked", "kind_target": "projects", "currency": "GBP", "requested_minor": 40 });
        let proposal = made("/api/proposals", idea).await;
        let scenario = made(
            "/api/scenarios",
            json!({ "name": "Next year", "plan_pids": plans, "proposal_pids": [proposal], "must_include": [plans[1]] }),
        )
        .await;
        let url = format!("/api/scenarios/{scenario}");
        let before: Value = request.get(&format!("{url}/evaluate")).await.json();
        assert_eq!(before["feasible"], json!(true), "{before}");
        assert_eq!(before["evaluation"]["planned_by_currency"], json!([["GBP", 840]]), "{before}");

        request.delete(&format!("/api/plans/{}", plans[1])).await.assert_status_success();
        sqlx::query("UPDATE proposals SET deleted_at = now() WHERE pid = $1::uuid")
            .bind(&proposal)
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .expect("deleted");

        let after: Value = request.get(&format!("{url}/evaluate")).await.json();
        let evaluation = &after["evaluation"];
        assert_eq!(evaluation["planned_by_currency"], json!([["GBP", 300]]), "{after}");
        assert_eq!(evaluation["total_exposure"], 6, "{after}");
        assert_eq!(evaluation["missing_members"], json!([plans[1], proposal]), "{after}");
        assert_eq!(evaluation["violations"].as_array().map(Vec::len), Some(2), "{after}");
        assert_eq!(after["feasible"], json!(false), "{after}");
        let refused = request.post(&format!("{url}/commit")).await;
        refused.assert_status(axum::http::StatusCode::UNPROCESSABLE_ENTITY);
        assert!(refused.text().contains(&plans[1]), "{}", refused.text());
    })
    .await;
}

/// AU-202: a member named twice is refused; a draft saved before that rule counts it once, in every reading of it.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main requests:: -- --ignored`"]
async fn a_member_named_twice_is_refused_and_an_older_draft_counts_it_once() {
    request::<App, _, _>(|request, ctx| async move {
        let made = async |url: &str, body: Value| {
            let answer = request.post(url).json(&body).await;
            answer.assert_status_success();
            answer.json::<Value>()["pid"].as_str().expect("pid").to_string()
        };
        let plan = made("/api/plans", json!({ "kind": "Project", "name": "Hall" })).await;
        let line = json!({ "category": "capex", "description": "Hall", "currency": "GBP", "planned_minor": 6000 });
        made(&format!("/api/plans/{plan}/budget-lines"), line).await;
        made(&format!("/api/plans/{plan}/risks"), json!({ "title": "Late", "probability": 2, "impact": 3 })).await;
        let idea = json!({ "title": "Asked", "kind_target": "projects", "currency": "GBP", "requested_minor": 3000 });
        let proposal = made("/api/proposals", idea).await;

        for (list, twice) in [("plan_pids", &plan), ("proposal_pids", &proposal), ("must_include", &plan)] {
            let mut body = json!({ "name": "Twice", "plan_pids": [plan] });
            body[list] = json!([twice, twice.to_uppercase()]);
            let refused = request.post("/api/scenarios").json(&body).await;
            refused.assert_status(axum::http::StatusCode::UNPROCESSABLE_ENTITY);
            let said = refused.text();
            assert!(said.contains(&format!("{list} names {twice} more than once")), "{said}");
        }

        let scenario = json!({ "name": "Once", "plan_pids": [plan], "proposal_pids": [proposal], "must_include": [plan],
                               "budget_cap_minor": 10_000, "currency": "GBP" });
        let once = made("/api/scenarios", scenario.clone()).await;
        let old = made("/api/scenarios", scenario).await;
        // As one could be saved before the rule.
        sqlx::query("UPDATE scenarios SET members = $2, must_include = $3 WHERE pid = $1::uuid")
            .bind(&old)
            .bind(json!({ "plan_pids": [plan, plan], "proposal_pids": [proposal, proposal] }))
            .bind(json!([plan, plan]))
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .expect("an older draft");
        let read: Value = request.get(&format!("/api/scenarios/{old}/evaluate")).await.json();
        assert_eq!(read["evaluation"]["planned_by_currency"], json!([["GBP", 9000]]), "{read}");
        assert_eq!(read["evaluation"]["total_exposure"], 6, "{read}");
        assert_eq!(read["feasible"], json!(true), "{read}");
        let compared: Value = request.get(&format!("/api/scenarios/compare?a={once}&b={old}")).await.json();
        assert_eq!(compared["deltas"]["planned_by_currency"][0]["delta_minor"], 0, "{compared}");
        assert_eq!(compared["deltas"]["exposure"], 0, "{compared}");
        request.post(&format!("/api/scenarios/{old}/commit")).await.assert_status_ok();

        // One that must be included and is not is told once; a generated draft keeps each once.
        sqlx::query("UPDATE scenarios SET members = $2 WHERE pid = $1::uuid")
            .bind(&old)
            .bind(json!({ "plan_pids": [], "proposal_pids": [proposal] }))
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .expect("an older draft");
        let read: Value = request.get(&format!("/api/scenarios/{old}/evaluate")).await.json();
        assert_eq!(read["evaluation"]["violations"].as_array().map(Vec::len), Some(1), "{read}");
        let drafted = made("/api/scenarios/generate", json!({ "must_include": [plan, plan] })).await;
        let listed: Value = request.get("/api/scenarios").await.json();
        let row = listed.as_array().and_then(|all| all.iter().find(|s| s["pid"] == json!(drafted)));
        assert_eq!(row.expect("listed")["must_include"], json!([plan]), "{listed}");
    })
    .await;
}

/// AU-203: a plan that must be included and is budgeted in another currency is chosen, and named as not in the cost.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main requests:: -- --ignored`"]
async fn the_frontier_names_the_plans_whose_cost_is_not_whole() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let mut pids = std::collections::HashMap::new();
        for (name, lines) in [
            ("Foreign", vec![("EUR", 7_000)]),
            ("Both", vec![("GBP", 1_000), ("EUR", 2_000)]),
            ("Whole", vec![("GBP", 1_000)]),
            ("Zero", vec![("GBP", 0), ("EUR", 0)]),
            ("Unbudgeted", vec![]),
        ] {
            let plan: Value = request
                .post("/api/plans")
                .json(&json!({ "kind": "Project", "name": name }))
                .await
                .json();
            let pid = plan["pid"].as_str().expect("pid").to_string();
            for (currency, amount) in lines {
                let line = json!({ "category": "capex", "description": "build", "currency": currency,
                                   "planned_minor": amount });
                request
                    .post(&format!("/api/plans/{pid}/budget-lines"))
                    .json(&line)
                    .await
                    .assert_status_ok();
            }
            pids.insert(name, pid);
        }
        let all: Vec<&str> = pids.values().map(String::as_str).collect();
        let answer: Value = request
            .get(&format!(
                "/api/scenarios/frontier?currency=GBP&caps=0&must_include={}",
                all.join(",")
            ))
            .await
            .json();
        let point = &answer["points"][0];
        assert_eq!(point["included"], 5, "{answer}");
        assert_eq!(point["cost_minor"], 2_000, "{answer}");
        let mut named: Vec<&str> = point["cost_incomplete"]
            .as_array()
            .expect("a list")
            .iter()
            .filter_map(Value::as_str)
            .collect();
        named.sort_unstable();
        let mut expected = [pids["Foreign"].as_str(), pids["Both"].as_str()];
        expected.sort_unstable();
        assert_eq!(named, expected, "{answer}");

        let body = json!({ "currency": "GBP", "budget_cap_minor": 0, "must_include": [pids["Foreign"]] });
        let made: Value = request.post("/api/scenarios/generate").json(&body).await.json();
        let row = |name: &str| {
            made["rationale"]
                .as_array()
                .and_then(|rows| rows.iter().find(|r| r["pid"] == json!(pids[name])))
                .expect("a row for each plan")
        };
        assert_eq!(row("Foreign")["included"], true, "{made}");
        assert_eq!(row("Foreign")["cost_incomplete"], true, "{made}");
        assert_eq!(row("Unbudgeted")["cost_incomplete"], false, "{made}");
    })
    .await;
}

/// AU-206: evaluating, comparing and committing a scenario takes as many statements for four plans and four proposals as for
/// one of each, and says the same as reading each member by itself.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main requests:: -- --ignored`"]
async fn a_scenario_is_evaluated_with_the_same_number_of_queries_for_one_member_or_many() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let made = async |url: &str, body: Value| {
            let answer = request.post(url).json(&body).await;
            answer.assert_status_success();
            answer.json::<Value>()["pid"].as_str().expect("pid").to_string()
        };
        let (mut plans, mut proposals, mut lines) = (Vec::new(), Vec::new(), Vec::new());
        for n in 1..=4 {
            let plan = made("/api/plans", json!({ "kind": "Project", "name": format!("Member {n}") })).await;
            for (currency, amount) in [("GBP", 100 * n), ("EUR", 7), ("GBP", 1)] {
                let line = json!({ "category": "capex", "description": "Hall", "currency": currency, "planned_minor": amount });
                lines.push(made(&format!("/api/plans/{plan}/budget-lines"), line).await);
            }
            made(&format!("/api/plans/{plan}/risks"), json!({ "title": "Late", "probability": 1, "impact": n })).await;
            plans.push(plan);
            let idea = json!({ "title": format!("Asked {n}"), "kind_target": "projects", "currency": "GBP", "requested_minor": 1000 * n });
            proposals.push(made("/api/proposals", idea).await);
        }
        // Not in the order they were made: the answer follows the scenario's.
        plans.reverse();
        let scenario = async |count: usize| {
            made("/api/scenarios", json!({ "name": "Counted", "plan_pids": plans[..count], "proposal_pids": proposals[..count] })).await
        };
        let (one, four) = (scenario(1).await, scenario(4).await);
        let read = async |url: String| {
            let answer = request.get(&url).await;
            answer.assert_status_ok();
            (super::scale::statements_of(&answer), answer.json::<Value>())
        };
        let (few, _) = read(format!("/api/scenarios/{one}/evaluate")).await;
        let (many, whole) = read(format!("/api/scenarios/{four}/evaluate")).await;
        assert!(few > 0, "the counter sees the app's own statements");
        assert_eq!(few, many, "one member took {few} statements, four took {many}");
        let (few, _) = read(format!("/api/scenarios/compare?a={one}&b={one}")).await;
        let (many, _) = read(format!("/api/scenarios/compare?a={four}&b={four}")).await;
        assert_eq!(few, many, "comparing: {few} and {many}");

        let evaluation = &whole["evaluation"];
        assert_eq!(evaluation["planned_by_currency"], json!([["EUR", 28], ["GBP", 11_004]]), "{whole}");
        assert_eq!(evaluation["outside_cap"], json!([]), "it has no cap: {whole}");
        assert_eq!(evaluation["total_exposure"], 10, "{whole}");
        let rows: Vec<&Value> = whole["inputs_read"].as_array().expect("rows").iter().collect();
        assert_eq!(rows.len(), 4 * 4 + 4, "{whole}");
        // The first plan of the scenario is the last one made.
        assert_eq!(rows[0]["pid"], json!(lines[9]), "{whole}");
        assert_eq!(rows[3]["kind"], "risk", "{whole}");
        assert_eq!(rows[16]["pid"], json!(proposals[0]), "{whole}");

        let committed = async |pid: &str| super::scale::statements_of(&request.post(&format!("/api/scenarios/{pid}/commit")).await);
        assert_eq!(committed(&one).await, committed(&four).await, "committing");
    })
    .await;
}

/// AU-211: a cost in another currency than the cap's makes the scenario infeasible (`outside_cap` names it) on
/// evaluate and compare, and committing it is refused (`422`). A capped scenario priced only in the cap's currency
/// commits with an empty `outside_cap`.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main requests:: -- --ignored`"]
async fn a_scenario_names_the_currencies_its_cap_was_not_compared_with() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let made = async |url: &str, body: Value| {
            let answer = request.post(url).json(&body).await;
            answer.assert_status_success();
            answer.json::<Value>()["pid"].as_str().expect("pid").to_string()
        };
        let plan = made("/api/plans", json!({ "kind": "Project", "name": "Abroad" })).await;
        let line = json!({ "category": "capex", "description": "Hall", "currency": "EUR", "planned_minor": 9_000_000 });
        made(&format!("/api/plans/{plan}/budget-lines"), line).await;
        let ask = json!({ "title": "Asked", "kind_target": "projects", "currency": "USD", "requested_minor": 5 });
        let proposal = made("/api/proposals", ask).await;
        let body = json!({ "name": "Capped", "plan_pids": [plan], "proposal_pids": [proposal], "budget_cap_minor": 0, "currency": "GBP" });
        let scenario = made("/api/scenarios", body).await;
        let said = json!(["EUR", "USD"]);
        let read: Value = request.get(&format!("/api/scenarios/{scenario}/evaluate")).await.json();
        assert_eq!(read["evaluation"]["outside_cap"], said, "{read}");
        assert_eq!(read["feasible"], false, "{read}");
        let both: Value = request.get(&format!("/api/scenarios/compare?a={scenario}&b={scenario}")).await.json();
        assert_eq!(both["b"]["evaluation"]["outside_cap"], said, "{both}");
        assert_eq!(both["b"]["feasible"], false, "{both}");
        let refused = request.post(&format!("/api/scenarios/{scenario}/commit")).await;
        assert_eq!(refused.status_code(), 422, "{}", refused.text());
        assert!(refused.text().contains("EUR, USD"), "{}", refused.text());

        let local = made("/api/plans", json!({ "kind": "Project", "name": "Local" })).await;
        let gbp = json!({ "category": "capex", "description": "Room", "currency": "GBP", "planned_minor": 100 });
        made(&format!("/api/plans/{local}/budget-lines"), gbp).await;
        let ok_body = json!({ "name": "Local capped", "plan_pids": [local], "budget_cap_minor": 100, "currency": "GBP" });
        let ok_scenario = made("/api/scenarios", ok_body).await;
        request.post(&format!("/api/scenarios/{ok_scenario}/commit")).await.assert_status_ok();
        let recorded: Value = sqlx::query_scalar(
            "SELECT snapshot FROM audit_logs WHERE entity_pid = $1::uuid AND action = 'scenario_committed'",
        )
        .bind(&ok_scenario)
        .fetch_one(project_portfolio_management::db::pool(&ctx))
        .await
        .expect("an audit row");
        assert_eq!(recorded["outside_cap"], json!([]), "{recorded}");
    })
    .await;
}

/// Hold a new cost uncommitted until the scenario tries to read it (AU-249).
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL)"]
async fn a_commit_waits_for_a_budget_change_and_refuses_the_new_cost() {
    use project_portfolio_management::db;
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let plan: Value = request.post("/api/plans").json(&json!({"name":"Changing costs"})).await.json();
        let plan = plan["pid"].as_str().unwrap();
        let writer = App::context(ctx.environment.clone(), (*ctx.config).clone()).await.unwrap();
        let mut tx = db::begin(&writer).await.unwrap();
        sqlx::query("SELECT id FROM plans WHERE pid = $1::uuid FOR UPDATE")
            .bind(plan).fetch_one(tx.conn()).await.unwrap();
        let (created, waited) = crate::reparent_lock::release(tx, async {
            request.post(&format!("/api/plans/{plan}/budget-lines"))
                .json(&json!({"category":"capex","description":"Materials","currency":"GBP","planned_minor":90}))
                .await
        }).await;
        assert!(waited, "new lines must wait for a scenario's plan lock");
        created.assert_status_ok();
        let scenario: Value = request.post("/api/scenarios")
            .json(&json!({"name":"Near limit","plan_pids":[plan],"currency":"GBP","budget_cap_minor":100}))
            .await.json();
        let pid = scenario["pid"].as_str().unwrap();
        let url = format!("/api/scenarios/{pid}/commit");
        let mut tx = db::begin(&writer).await.unwrap();
        sqlx::query("UPDATE budget_lines SET planned_minor = 110 WHERE plan_pid = $1::uuid")
            .bind(plan).execute(tx.conn()).await.unwrap();
        let (answer, waited) = crate::reparent_lock::release(tx, async { request.post(&url).await }).await;
        assert!(waited, "scenario commit must wait for the budget writer");
        assert_eq!(answer.status_code(), 422, "{}", answer.text());
        let state: (String, i64) = sqlx::query_as(
            "SELECT status, (SELECT count(*) FROM audit_logs WHERE entity_pid = scenarios.pid
             AND action = 'scenario_committed') FROM scenarios WHERE pid = $1::uuid",
        ).bind(pid).fetch_one(db::pool(&ctx)).await.unwrap();
        assert_eq!(state, ("draft".to_string(), 0));
    }).await;
}

/// OF-5: optional limits on open objectives per period and open milestones per plan (EX-8 shape),
/// unique non-tied objective ranks per period, `replaces` field, and override listing.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn priority_and_deliverable_limits_enforce_caps_overrides_and_unique_ranks() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        // 1. Unset means no limit: create two objectives in 2026-Q3 with ranks and `replaces`.
        let o1: Value = request
            .post("/api/objectives")
            .json(&json!({
                "title": "Cut unplanned outages",
                "period": "2026-Q3",
                "rank": 1,
                "replaces": "Legacy telemetry refresh"
            }))
            .await
            .json();
        let o1_pid = o1["pid"].as_str().expect("o1 pid").to_string();

        // Duplicate rank in the same period -> 409 (no ties, never auto-reranks).
        let tie = request
            .post("/api/objectives")
            .json(&json!({
                "title": "Tied priority",
                "period": "2026-Q3",
                "rank": 1
            }))
            .await;
        assert_eq!(tie.status_code(), 409, "{}", tie.text());
        assert_eq!(tie.json::<Value>()["code"], "objective_rank_taken");

        let o2: Value = request
            .post("/api/objectives")
            .json(&json!({
                "title": "Shorten onboarding lead time",
                "period": "2026-Q3",
                "rank": 2
            }))
            .await
            .json();
        let o2_pid = o2["pid"].as_str().expect("o2 pid").to_string();

        // Same rank in another period is allowed.
        request
            .post("/api/objectives")
            .json(&json!({
                "title": "Q4 top priority",
                "period": "2026-Q4",
                "rank": 1
            }))
            .await
            .assert_status_ok();

        // PUT preserves rank/replaces when omitted, clears when explicit null, refuses ties.
        let preserved: Value = request
            .put(&format!("/api/objectives/{o1_pid}"))
            .json(&json!({ "title": "Cut unplanned outages (edited)", "period": "2026-Q3" }))
            .await
            .json();
        assert_eq!(preserved["rank"], 1);
        assert_eq!(preserved["replaces"], "Legacy telemetry refresh");

        let tie_put = request
            .put(&format!("/api/objectives/{o2_pid}"))
            .json(&json!({
                "title": "Shorten onboarding lead time",
                "period": "2026-Q3",
                "rank": 1
            }))
            .await;
        assert_eq!(tie_put.status_code(), 409, "{}", tie_put.text());

        let cleared: Value = request
            .put(&format!("/api/objectives/{o1_pid}"))
            .json(&json!({
                "title": "Cut unplanned outages (edited)",
                "period": "2026-Q3",
                "replaces": null
            }))
            .await
            .json();
        assert!(cleared["replaces"].is_null(), "{cleared}");
        assert_eq!(cleared["rank"], 1);

        // 2. Set objective limit = 2 for 2026-Q3; existing items stay visible (limit never hides).
        request
            .put("/api/objectives/limits")
            .json(&json!({ "period": "2026-Q3", "max_open": 2 }))
            .await
            .assert_status_ok();
        let listed_before: Value = request.get("/api/objectives").await.json();
        assert_eq!(
            listed_before.as_array().unwrap().len(),
            3,
            "{listed_before}"
        );

        // 3rd objective in 2026-Q3 without override_reason -> 409.
        let refused = request
            .post("/api/objectives")
            .json(&json!({ "title": "Over limit", "period": "2026-Q3", "rank": 3 }))
            .await;
        assert_eq!(refused.status_code(), 409, "{}", refused.text());
        assert_eq!(refused.json::<Value>()["code"], "objective_limit_reached");

        // Short override_reason (< 10 chars) -> 422.
        request
            .post("/api/objectives")
            .json(&json!({
                "title": "Over limit",
                "period": "2026-Q3",
                "override_reason": "too short"
            }))
            .await
            .assert_status_unprocessable_entity();

        // Valid override_reason -> 200 and recorded in /api/limit-overrides.
        request
            .post("/api/objectives")
            .json(&json!({
                "title": "Statutory audit remediation",
                "period": "2026-Q3",
                "rank": 3,
                "replaces": "Deferred portal redesign",
                "override_reason": "Mandatory statutory compliance deadline in Q3"
            }))
            .await
            .assert_status_ok();

        // Lowering limit to 1 never hides existing objectives; unsetting restores unlimited.
        request
            .put("/api/objectives/limits")
            .json(&json!({ "period": "2026-Q3", "max_open": 1 }))
            .await
            .assert_status_ok();
        let still_visible: Value = request.get("/api/objectives").await.json();
        assert_eq!(still_visible.as_array().unwrap().len(), 4);
        request
            .put("/api/objectives/limits")
            .json(&json!({ "period": "2026-Q3", "max_open": null }))
            .await
            .assert_status_ok();
        request
            .post("/api/objectives")
            .json(&json!({ "title": "Unlimited again", "period": "2026-Q3" }))
            .await
            .assert_status_ok();

        // 3. Plan milestone limits: limit = 1 -> 2nd open milestone refused without override_reason,
        // allowed with override_reason, and completing a milestone frees a slot.
        let plan: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "OF-5 Milestone Limit Plan" }))
            .await
            .json();
        let plan_pid = plan["pid"].as_str().expect("plan pid").to_string();

        request
            .put(&format!("/api/plans/{plan_pid}/milestone-limit"))
            .json(&json!({ "max_open": 1 }))
            .await
            .assert_status_ok();
        let m1: Value = request
            .post(&format!("/api/plans/{plan_pid}/milestones"))
            .json(&json!({ "name": "Phase 1 sign-off", "due": "2026-10-15" }))
            .await
            .json();
        let m1_pid = m1["pid"].as_str().expect("m1 pid").to_string();

        let ml_info: Value = request
            .get(&format!("/api/plans/{plan_pid}/milestone-limit"))
            .await
            .json();
        assert_eq!(ml_info["effective_max_open"], 1);
        assert_eq!(ml_info["open_milestones"], 1);

        let m_refused = request
            .post(&format!("/api/plans/{plan_pid}/milestones"))
            .json(&json!({ "name": "Second milestone", "due": "2026-10-20" }))
            .await;
        assert_eq!(m_refused.status_code(), 409, "{}", m_refused.text());
        assert_eq!(m_refused.json::<Value>()["code"], "milestone_limit_reached");

        request
            .post(&format!("/api/plans/{plan_pid}/milestones"))
            .json(&json!({
                "name": "Emergency security milestone",
                "due": "2026-10-18",
                "override_reason": "External penetration test remediation window"
            }))
            .await
            .assert_status_ok();

        // Completing m1 lowers open count; reopening at cap is gated; unsetting limit allows freely.
        request
            .post(&format!(
                "/api/plans/{plan_pid}/milestones/{m1_pid}/complete"
            ))
            .await
            .assert_status_ok();
        let ml_after: Value = request
            .get(&format!("/api/plans/{plan_pid}/milestone-limit"))
            .await
            .json();
        assert_eq!(ml_after["open_milestones"], 1);
        // Reopening m1 when open=1 and max_open=1 is refused without override_reason.
        let reopen_blocked = request
            .post(&format!("/api/plans/{plan_pid}/milestones/{m1_pid}/reopen"))
            .json(&json!({ "reason": "Re-checking sign-off" }))
            .await;
        assert_eq!(
            reopen_blocked.status_code(),
            409,
            "{}",
            reopen_blocked.text()
        );
        // Unsetting the milestone limit allows creating freely again.
        request
            .put(&format!("/api/plans/{plan_pid}/milestone-limit"))
            .json(&json!({ "max_open": null }))
            .await
            .assert_status_ok();
        let linked_m: Value = request
            .post(&format!("/api/plans/{plan_pid}/milestones"))
            .json(&json!({ "name": "Linked milestone", "due": "2026-10-25" }))
            .await
            .json();
        let linked_pid = linked_m["pid"].as_str().unwrap();
        let task: Value = request
            .post(&format!("/api/plans/{plan_pid}/tasks"))
            .json(&json!({ "title": "Complete linked milestone" }))
            .await
            .json();
        let task_pid = task["pid"].as_str().unwrap();
        request
            .put(&format!(
                "/api/plans/{plan_pid}/milestones/{linked_pid}/tasks"
            ))
            .json(&json!({ "task_pids": [task_pid], "completion_mode": "linked" }))
            .await
            .assert_status_ok();
        request
            .patch(&format!("/api/plans/{plan_pid}/tasks/{task_pid}"))
            .json(&json!({ "status": "done" }))
            .await
            .assert_status_ok();
        // Set limit to 2: emergency milestone is open (1), linked_m is achieved via its done task (not counted),
        // so creating one more milestone succeeds without hitting the cap or deadlocking the 1-connection pool.
        request
            .put(&format!("/api/plans/{plan_pid}/milestone-limit"))
            .json(&json!({ "max_open": 2 }))
            .await
            .assert_status_ok();
        let ml_linked: Value = request
            .get(&format!("/api/plans/{plan_pid}/milestone-limit"))
            .await
            .json();
        assert_eq!(ml_linked["open_milestones"], 1, "{ml_linked}");
        request
            .post(&format!("/api/plans/{plan_pid}/milestones"))
            .json(&json!({ "name": "Fits because linked is achieved", "due": "2026-10-28" }))
            .await
            .assert_status_ok();

        // Re-set a 2026-Q3 limit so GET /api/objectives/limits and PUT period-move gating are exercised.
        request
            .put("/api/objectives/limits")
            .json(&json!({ "period": "2026-Q3", "max_open": 2 }))
            .await
            .assert_status_ok();

        // GET /api/objectives/limits lists configured limits with total/truncated, and rejects literal "default".
        let obj_limits: Value = request.get("/api/objectives/limits").await.json();
        assert_eq!(obj_limits["truncated"], false);
        assert!(obj_limits["total"].as_u64().unwrap() >= 1, "{obj_limits}");
        request
            .put("/api/objectives/limits")
            .json(&json!({ "period": "default", "max_open": 2 }))
            .await
            .assert_status_unprocessable_entity();

        // Moving an objective into a capped period via PUT is also gated by the limit.
        let other_obj: Value = request
            .post("/api/objectives")
            .json(&json!({ "title": "Q4 objective", "period": "2026-Q4" }))
            .await
            .json();
        let other_pid = other_obj["pid"].as_str().unwrap();
        let move_blocked = request
            .put(&format!("/api/objectives/{other_pid}"))
            .json(&json!({ "title": "Q4 objective", "period": "2026-Q3" }))
            .await;
        assert_eq!(move_blocked.status_code(), 409, "{}", move_blocked.text());
        // Deleting the Q4 objective frees its slot and rank.
        request
            .delete(&format!("/api/objectives/{other_pid}"))
            .await
            .assert_status_ok();

        // 4. Overrides list shows both overrides with their reasons, filterable by kind.
        let all_ovr: Value = request.get("/api/limit-overrides").await.json();
        assert_eq!(all_ovr["total"], 2, "{all_ovr}");
        let obj_ovr: Value = request
            .get("/api/limit-overrides?kind=objectives_per_period")
            .await
            .json();
        assert_eq!(obj_ovr["total"], 1, "{obj_ovr}");
        assert_eq!(
            obj_ovr["overrides"][0]["reason"],
            "Mandatory statutory compliance deadline in Q3"
        );
        let ms_ovr: Value = request
            .get("/api/limit-overrides?kind=milestones_per_plan")
            .await
            .json();
        assert_eq!(ms_ovr["total"], 1, "{ms_ovr}");
        assert_eq!(
            ms_ovr["overrides"][0]["reason"],
            "External penetration test remediation window"
        );
        request
            .get("/api/limit-overrides?kind=bogus")
            .await
            .assert_status_unprocessable_entity();
    })
    .await;
}
