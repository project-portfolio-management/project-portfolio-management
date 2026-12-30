//! PPM Phase-A governance request tests (spec/15-roadmap PPM-1/3/10/12):
//! the intake pipeline end-to-end (draft → … → promote mints the work
//! item), duplicate-demand detection, the strictly-ordered gate
//! journey, risks, and budget arithmetic — over the live routes.
//!
//! `#[ignore]`d: needs PostgreSQL (`DB_URL` /
//! `DB_URL`); run with `cargo test -- --ignored`.

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use serde_json::{Value, json};
use serial_test::serial;

/// A draft proposal payload targeting the `projects` collection.
fn a_proposal(title: &str) -> Value {
    json!({
        "title": title,
        "summary": "Replace the legacy platform",
        "kind_target": "projects",
        "sponsor_ref": format!("organization:{}", uuid::Uuid::new_v4()),
        "requested_minor": 25_000_000_i64,
        "currency": "GBP",
    })
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// T-28i: below the minimum periods of history, the forecast is
// null + a reason and never a confident-looking number; with enough
// periods and real approvals, it returns a real forecast, names the
// history window it drew from, and is deterministic (same seed, same
// answer, called twice back to back).
async fn intake_forecast_refuses_thin_history_and_is_deterministic() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        // Below MIN_THROUGHPUT_PERIODS (6): the forecast is null with
        // a reason, not silently a number.
        let thin: Value = request
            .get("/api/proposals/forecast?history_periods=2")
            .await
            .json();
        assert!(thin["forecast"]["median_items"].is_null());
        assert!(
            thin["forecast"]["reason"]
                .as_str()
                .is_some_and(|r| r.contains("periods of throughput history")),
            "{thin:?}"
        );
        assert_eq!(thin["history_window"]["periods"], 2);

        // Approve three proposals so the intake pipeline has real
        // approval throughput to sample from.
        for title in ["Alpha", "Beta", "Gamma"] {
            let created: Value = request
                .post("/api/proposals")
                .json(&a_proposal(title))
                .await
                .json();
            let pid = created["pid"].as_str().expect("pid").to_string();
            for action in ["submit", "review", "approve"] {
                request
                    .post(&format!("/api/proposals/{pid}/{action}"))
                    .await
                    .assert_status_ok();
            }
        }

        let query = "/api/proposals/forecast?history_periods=6&periods=4&seed=42";
        let first: Value = request.get(query).await.json();
        assert_eq!(first["history_window"]["periods"], 6);
        assert_eq!(first["history_window"]["period_days"], 7);
        assert!(first["history_window"]["from"].is_string());
        assert!(first["history_window"]["to"].is_string());
        assert!(
            first["forecast"]["median_items"].is_number(),
            "enough history for a real forecast: {first:?}"
        );
        assert!(first["forecast"]["reason"].is_null());
        let approvals: Vec<i64> = first["approvals_per_period"]
            .as_array()
            .expect("array")
            .iter()
            .map(|v| v.as_i64().unwrap_or(0))
            .collect();
        assert!(
            approvals.iter().sum::<i64>() >= 3,
            "at least our three approvals land in the window (others may too, \
             from other tests sharing this database): {approvals:?}"
        );

        // Same seed, same (unchanged) data ⇒ byte-identical forecast.
        let second: Value = request.get(query).await.json();
        assert_eq!(first["forecast"], second["forecast"]);
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// The full intake pipeline: draft → submitted → in_review → approved →
// promoted, which mints a real plan in the target collection;
// out-of-order actions and post-submission edits are refused.
async fn intake_pipeline_promotes_into_the_registry() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        // Bad target collection is 422; a valid draft creates.
        let bad = request
            .post("/api/proposals")
            .json(&json!({ "title": "X", "kind_target": "initiatives" }))
            .await;
        assert_eq!(bad.status_code(), 422);
        for body in [
            json!({ "title": "", "kind_target": "projects" }),
            json!({ "title": "Bad sponsor", "kind_target": "projects", "sponsor_ref": "email:nobody@example.invalid" }),
            json!({ "title": "Missing currency", "kind_target": "projects", "requested_minor": 1 }),
            json!({ "title": "Long tradeoff", "kind_target": "projects", "tradeoff": "x".repeat(2001) }),
        ] {
            assert_eq!(request.post("/api/proposals").json(&body).await.status_code(), 422, "{body}");
        }
        let created: Value = request
            .post("/api/proposals")
            .json(&a_proposal("Website replatform"))
            .await
            .json();
        assert_eq!(created["status"], "draft");
        let pid = created["pid"].as_str().expect("pid").to_string();

        let mut edited_body = a_proposal("Website replatform v2");
        edited_body["summary"] = json!("Updated summary");
        edited_body["strategic_rationale"] = json!("Reduce operational risk");
        edited_body["external_ask"] = json!(true);
        edited_body["tradeoff"] = json!("Pause the legacy refresh");
        let edited: Value = request
            .put(&format!("/api/proposals/{pid}"))
            .json(&edited_body)
            .await
            .json();
        assert_eq!((edited["title"].as_str(), edited["external_ask"].as_bool()), (Some("Website replatform v2"), Some(true)));

        // Promote straight from draft is refused (pipeline order).
        assert_eq!(
            request
                .post(&format!("/api/proposals/{pid}/promote"))
                .await
                .status_code(),
            422
        );

        // Walk the pipeline.
        for (action, expected) in [
            ("submit", "submitted"),
            ("review", "in_review"),
            ("approve", "approved"),
        ] {
            let stepped: Value = request
                .post(&format!("/api/proposals/{pid}/{action}"))
                .await
                .json();
            assert_eq!(stepped["status"], expected, "{action}");
        }
        // Submitted/approved proposals are no longer editable.
        let edit = request
            .put(&format!("/api/proposals/{pid}"))
            .json(&a_proposal("Renamed"))
            .await;
        assert_eq!(edit.status_code(), 422);

        // Promote mints the plan in `projects`.
        let promoted: Value = request
            .post(&format!("/api/proposals/{pid}/promote"))
            .await
            .json();
        assert_eq!(promoted["status"], "promoted");
        let item_pid = promoted["plan_pid"].as_str().expect("plan pid");
        let item: Value = request.get(&format!("/api/plans/{item_pid}")).await.json();
        assert_eq!(item["name"], "Website replatform v2");
        assert_eq!(item["kind"], "Project");

        // Promoting twice is refused; the proposal records the mint.
        assert_eq!(
            request
                .post(&format!("/api/proposals/{pid}/promote"))
                .await
                .status_code(),
            422
        );
        let final_state: Value = request.get(&format!("/api/proposals/{pid}")).await.json();
        assert_eq!(final_state["promoted_plan_pid"].as_str(), Some(item_pid));
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// AU-77: a text limit is in characters, as the message says, not bytes.
async fn a_proposals_text_limit_counts_characters() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        for (summary, status) in [("é".repeat(1024), 200), ("é".repeat(1025), 422)] {
            let mut body = a_proposal("Characters");
            body["summary"] = json!(summary);
            assert_eq!(
                request
                    .post("/api/proposals")
                    .json(&body)
                    .await
                    .status_code(),
                status
            );
        }
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// AU-72: a summary that is not a valid keyword (blank, or past a keyword's length) is left on the proposal, so the
// promoted plan can still be edited. One that is stays a keyword.
async fn a_promoted_plan_passes_creates_checks() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        for (summary, keywords) in [
            ("long ".repeat(120), json!([])),
            ("  ".to_string(), json!([])),
            ("Replace it".to_string(), json!(["Replace it"])),
            // The cap is in characters, not bytes.
            ("é".repeat(512), json!(["é".repeat(512)])),
            ("a".repeat(513), json!([])),
        ] {
            let mut body = a_proposal("Intake check");
            body["summary"] = json!(summary);
            let created = request.post("/api/proposals").json(&body).await;
            assert_eq!(created.status_code(), 200, "{}", created.text());
            let pid = created.json::<Value>()["pid"]
                .as_str()
                .expect("pid")
                .to_string();
            for action in ["submit", "review", "approve"] {
                request
                    .post(&format!("/api/proposals/{pid}/{action}"))
                    .await
                    .assert_status_ok();
            }
            let promoted: Value = request
                .post(&format!("/api/proposals/{pid}/promote"))
                .await
                .json();
            let plan = format!(
                "/api/plans/{}",
                promoted["plan_pid"].as_str().expect("plan")
            );
            let read: Value = request.get(&plan).await.json();
            assert_eq!(read["keywords"], keywords);
            let edit = request.put(&plan).json(&read).await;
            assert_eq!(edit.status_code(), 200, "{}", edit.text());
        }
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// Duplicate-demand detection at intake: a proposal whose title matches
// a live plan (and a sibling proposal) is flagged before funding.
async fn duplicate_demand_is_flagged_at_intake() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Data warehouse migration" }))
            .await
            .assert_status_ok();
        let first: Value = request
            .post("/api/proposals")
            .json(&a_proposal("Data warehouse migration"))
            .await
            .json();
        let second: Value = request
            .post("/api/proposals")
            .json(&a_proposal("Data warehouse migration"))
            .await
            .json();
        let hits: Value = request
            .get(&format!(
                "/api/proposals/{}/duplicates",
                second["pid"].as_str().unwrap()
            ))
            .await
            .json();
        let hits = hits.as_array().expect("hit list");
        assert!(
            hits.iter().any(|h| h["source"] == "plan"),
            "the live plan is flagged: {hits:?}"
        );
        assert!(
            hits.iter()
                .any(|h| h["source"] == "proposal" && h["pid"] == first["pid"]),
            "the sibling proposal is flagged: {hits:?}"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// The gate journey is strictly ordered: approvals advance the stage,
// hold does not, skipping refuses naming the expected gate, and the
// summary + review list expose stage / next_gate.
async fn gate_journey_advances_stage_in_order() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let item: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Gated delivery" }))
            .await
            .json();
        let pid = item["pid"].as_str().expect("pid").to_string();

        // Skipping ahead refuses and names the expected gate.
        let skipped = request
            .post(&format!("/api/plans/{pid}/gate-reviews"))
            .json(&json!({ "gate": "g2_definition", "decision": "approved" }))
            .await;
        assert_eq!(skipped.status_code(), 422);

        // g0 approved ⇒ stage g0; a hold at g1 records but stays g0.
        let g0: Value = request
            .post(&format!("/api/plans/{pid}/gate-reviews"))
            .json(&json!({
                "gate": "g0_concept", "decision": "approved",
                "approver_ref": format!("worker:{}", uuid::Uuid::new_v4()),
            }))
            .await
            .json();
        assert_eq!(g0["stage"], "g0_concept");
        let held: Value = request
            .post(&format!("/api/plans/{pid}/gate-reviews"))
            .json(&json!({ "gate": "g1_feasibility", "decision": "hold",
                            "conditions": "budget confirmation needed" }))
            .await
            .json();
        assert_eq!(held["stage"], "g0_concept", "hold does not advance");

        let listed: Value = request
            .get(&format!("/api/plans/{pid}/gate-reviews"))
            .await
            .json();
        assert_eq!(listed["stage"], "g0_concept");
        assert_eq!(listed["next_gate"], "g1_feasibility");
        assert_eq!(listed["reviews"].as_array().map(Vec::len), Some(2));
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// Risks: scoring bounds enforce 1–5, the list derives exposure
// (highest first), and escalation materializes an open risk.
async fn risks_score_and_escalate() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let item: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Program", "name": "Risky programme" }))
            .await
            .json();
        let pid = item["pid"].as_str().expect("pid").to_string();

        let out_of_range = request
            .post(&format!("/api/plans/{pid}/risks"))
            .json(&json!({ "title": "Bad", "probability": 9, "impact": 3 }))
            .await;
        assert_eq!(out_of_range.status_code(), 422);

        let low: Value = request
            .post(&format!("/api/plans/{pid}/risks"))
            .json(&json!({ "title": "Minor slip", "probability": 2, "impact": 2 }))
            .await
            .json();
        let high: Value = request
            .post(&format!("/api/plans/{pid}/risks"))
            .json(
                &json!({ "title": "Vendor collapse", "probability": 4, "impact": 5,
                            "mitigation": "second-source the contract" }),
            )
            .await
            .json();
        let listed: Value = request.get(&format!("/api/plans/{pid}/risks")).await.json();
        let listed = listed.as_array().expect("risk list");
        assert_eq!(listed[0]["exposure"], 20, "highest exposure first");
        assert_eq!(listed[1]["exposure"], 4);
        assert_eq!(listed[0]["pid"], high["pid"]);

        // Escalate the big one; a second escalation refuses.
        let escalate = format!(
            "/api/plans/{pid}/risks/{}/escalate",
            high["pid"].as_str().unwrap()
        );
        let materialized: Value = request.post(&escalate).await.json();
        assert_eq!(materialized["status"], "materialized");
        assert_eq!(request.post(&escalate).await.status_code(), 422);
        let low_pid = low["pid"].as_str().unwrap();
        assert_eq!(
            request
                .put(&format!("/api/plans/{pid}/risks/{low_pid}"))
                .json(&json!({ "status": "vanished", "mitigation": "x".repeat(2001) }))
                .await
                .status_code(),
            422
        );
        let revised: Value = request
            .put(&format!("/api/plans/{pid}/risks/{low_pid}"))
            .json(&json!({ "mitigation": "Monitor weekly", "review_date": "2027-01-15" }))
            .await
            .json();
        assert_eq!(
            (
                revised["mitigation"].as_str(),
                revised["review_date"].as_str()
            ),
            (Some("Monitor weekly"), Some("2027-01-15"))
        );
        let closed: Value = request
            .put(&format!("/api/plans/{pid}/risks/{low_pid}"))
            .json(&json!({ "status": "closed" }))
            .await
            .json();
        assert_eq!(closed["status"], "closed");

        // OF-3: every score change leaves a history row; an edit that leaves the score alone leaves none.
        let rescored = request
            .put(&format!("/api/plans/{pid}/risks/{low_pid}"))
            .json(&json!({ "probability": 5, "impact": 5, "reason": "Vendor slipped twice" }))
            .await;
        rescored.assert_status_ok();
        let history: Vec<(i32, i32, i32, Option<String>, bool)> = sqlx::query_as(
            "SELECT probability, impact, score, reason, backfilled FROM risk_scores WHERE risk_pid = $1::uuid ORDER BY id",
        )
        .bind(low_pid)
        .fetch_all(project_portfolio_management::db::pool(&ctx))
        .await
        .unwrap();
        assert_eq!(history.len(), 2, "created, then rescored; the mitigation and status edits wrote none: {history:?}");
        assert_eq!((history[1].2, history[1].3.as_deref(), history[1].4), (25, Some("Vendor slipped twice"), false));
        let hist: Value = request
            .get(&format!("/api/plans/{pid}/risks/{low_pid}/scores"))
            .await
            .json();
        let rows = hist["scores"].as_array().unwrap();
        assert_eq!((rows.len(), rows[1]["score"].as_i64(), rows[1]["reason"].as_str()), (2, Some(25), Some("Vendor slipped twice")));
        assert_eq!(hist["truncated"], false);
        // The newest page first, and the link leads to the older ones.
        let newest = request.get(&format!("/api/plans/{pid}/risks/{low_pid}/scores?limit=1")).await;
        let link = newest.headers().get("link").expect("a next page").to_str().unwrap().to_string();
        let newest: Value = newest.json();
        assert_eq!((&newest["scores"], &newest["truncated"]), (&json!([rows[1]]), &json!(true)));
        let older = request.get(link.split(['<', '>']).nth(1).unwrap()).await;
        assert!(older.headers().get("link").is_none(), "the last page");
        assert_eq!(older.json::<Value>()["scores"], json!([rows[0]]));
        for bad in ["limit=0", "limit=501", "cursor=made-up"] {
            let refused = request.get(&format!("/api/plans/{pid}/risks/{low_pid}/scores?{bad}")).await;
            assert_eq!(refused.status_code(), 422, "{bad}");
        }
        assert_eq!(
            request.get(&format!("/api/plans/{pid}/risks/{}/scores", uuid::Uuid::new_v4())).await.status_code(),
            404
        );
        assert!(
            sqlx::raw_sql("DELETE FROM risk_scores")
                .execute(project_portfolio_management::db::pool(&ctx))
                .await
                .is_err(),
            "the history is append-only"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn concurrent_risk_edits_preserve_omitted_scores() {
    use project_portfolio_management::db;
    use std::time::Duration;

    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let plan: Value = request
            .post("/api/plans")
            .json(&json!({ "name": "Concurrent edits" }))
            .await
            .json();
        let base = format!("/api/plans/{}/risks", plan["pid"].as_str().unwrap());
        let risk: Value = request
            .post(&base)
            .json(&json!({ "title": "Late delivery", "probability": 1, "impact": 2 }))
            .await
            .json();
        let risk_pid = risk["pid"].as_str().unwrap();
        let path = format!("{base}/{risk_pid}");

        // The service's test pool has one connection. A second session holds an uncommitted rescore.
        let writer = App::context(ctx.environment.clone(), (*ctx.config).clone()).await.unwrap();
        for (probability, edit, expected_impact) in [
            (3, json!({"mitigation": "Add a supplier"}), 2),
            (4, json!({"impact": 5, "reason": "Revised cost"}), 5),
        ] {
            let mut tx = db::begin(&writer).await.unwrap();
            sqlx::query(
                "SELECT set_config('ppm.actor', 'assessor', true),
                        set_config('ppm.reason', 'Reforecast', true)",
            )
            .execute(tx.conn())
            .await
            .unwrap();
            sqlx::query("UPDATE risks SET probability = $1 WHERE pid = $2::uuid")
                .bind(probability)
                .bind(risk_pid)
                .execute(tx.conn())
                .await
                .unwrap();

            let release_after_contention = async {
                tokio::time::timeout(Duration::from_secs(10), async {
                    loop {
                        let waiting: bool = sqlx::query_scalar(
                            "SELECT EXISTS (SELECT FROM pg_locks WHERE NOT granted
                             AND pg_backend_pid() = ANY(pg_blocking_pids(pid)))",
                        )
                        .fetch_one(tx.conn())
                        .await
                        .unwrap();
                        if waiting {
                            break;
                        }
                        tokio::time::sleep(Duration::from_millis(10)).await;
                    }
                })
                .await
                .expect("the request must reach the row lock before the rescore commits");
                tx.commit().await.unwrap();
            };
            let (response, ()) = tokio::join!(
                async { request.put(&path).json(&edit).await },
                release_after_contention
            );
            response.assert_status_ok();
            let row: Value = response.json();
            assert_eq!(row["probability"], probability);
            assert_eq!(row["impact"], expected_impact);
            assert_eq!(row["mitigation"], "Add a supplier");
        }

        let rejected = request
            .put(&path)
            .json(&json!({ "impact": 6, "mitigation": "Invalid change" }))
            .await;
        assert_eq!(rejected.status_code(), 422);
        let stored: (i32, i32, String) = sqlx::query_as(
            "SELECT probability, impact, mitigation FROM risks WHERE pid = $1::uuid"
        )
        .bind(risk_pid)
        .fetch_one(db::pool(&ctx))
        .await
        .unwrap();
        assert_eq!(stored, (4, 5, "Add a supplier".into()));
        let history: Value = request.get(&format!("{path}/scores")).await.json();
        let scores: Vec<_> = history["scores"].as_array().unwrap().iter()
            .map(|row| json!([row["score"], row["actor"], row["reason"]]))
            .collect();
        assert_eq!(scores, [
            json!([2, null, null]), json!([6, "assessor", "Reforecast"]),
            json!([8, "assessor", "Reforecast"]), json!([20, null, "Revised cost"])
        ]);
        let audits: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM audit_logs WHERE entity_pid = $1::uuid AND action = 'risk_updated'"
        )
        .bind(risk_pid)
        .fetch_one(db::pool(&ctx))
        .await
        .unwrap();
        assert_eq!(audits, 2, "one audit per accepted HTTP edit");
    }).await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// Budgets: minor-unit arithmetic, per-currency variance, currency
// shape validation, and the governance summary tying it together.
async fn budgets_track_variance_and_the_summary_aggregates() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let item: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Portfolio", "name": "Change portfolio" }))
            .await
            .json();
        let pid = item["pid"].as_str().expect("pid").to_string();

        let bad_currency = request
            .post(&format!("/api/plans/{pid}/budget-lines"))
            .json(&json!({ "category": "capex", "description": "x",
                            "currency": "pounds", "planned_minor": 100 }))
            .await;
        assert_eq!(bad_currency.status_code(), 422);
        for body in [
            json!({ "category": "capex", "description": "", "currency": "GBP", "planned_minor": 100 }),
            json!({ "category": "capex", "description": "x", "currency": "GBP", "planned_minor": -1 }),
            json!({ "category": "capex", "description": "x", "currency": "GBP", "planned_minor": 1,
                    "period_start": "2027-02-01", "period_end": "2027-01-01" }),
            json!({ "category": "capex", "description": "x", "currency": "GBP", "planned_minor": 1,
                    "gate": "not-a-gate" }),
        ] {
            assert_eq!(
                request.post(&format!("/api/plans/{pid}/budget-lines")).json(&body).await.status_code(),
                422,
                "{body}"
            );
        }

        let line: Value = request
            .post(&format!("/api/plans/{pid}/budget-lines"))
            .json(
                &json!({ "category": "capex", "description": "Platform build",
                            "currency": "GBP", "planned_minor": 10_000_000_i64 }),
            )
            .await
            .json();
        let line_pid = line["pid"].as_str().expect("line pid").to_string();
        for _ in 0..2 {
            request
                .post(&format!("/api/plans/{pid}/budget-lines/{line_pid}/actual"))
                .json(&json!({ "amount_minor": 2_500_000_i64, "note": "invoice" }))
                .await
                .assert_status_ok();
        }
        let listed: Value = request
            .get(&format!("/api/plans/{pid}/budget-lines"))
            .await
            .json();
        assert_eq!(listed["totals"][0]["currency"], "GBP");
        assert_eq!(listed["totals"][0]["planned_minor"], 10_000_000_i64);
        assert_eq!(listed["totals"][0]["actual_minor"], 5_000_000_i64);
        assert_eq!(listed["totals"][0]["variance_minor"], 5_000_000_i64);

        // One risk + one gate approval, then the summary aggregates.
        request
            .post(&format!("/api/plans/{pid}/risks"))
            .json(&json!({ "title": "Funding risk", "probability": 3, "impact": 4 }))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/plans/{pid}/gate-reviews"))
            .json(&json!({ "gate": "g0_concept", "decision": "approved_with_conditions" }))
            .await
            .assert_status_ok();
        let summary: Value = request
            .get(&format!("/api/plans/{pid}/governance"))
            .await
            .json();
        assert_eq!(summary["stage"], "g0_concept");
        assert_eq!(summary["next_gate"], "g1_feasibility");
        assert_eq!(summary["gate_reviews"], 1);
        assert_eq!(summary["risks"]["open"], 1);
        assert_eq!(summary["risks"]["max_exposure"], 12);
        assert_eq!(summary["budget"][0]["variance_minor"], 5_000_000_i64);
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// AU-3: `stage` and `data` are covered by the record's integrity values, so a gate approval and a phase change must
// write new ones, or verification reports an untouched record as tampered with.
async fn gate_approval_and_phase_change_leave_the_record_verifiable() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let plan: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Verified through its gates" }))
            .await
            .json();
        let pid = plan["pid"].as_str().expect("pid").to_string();
        let mismatched = async || -> bool {
            let report: Value = request.get("/api/compliance/records/verify").await.json();
            report["mismatched"]
                .as_array()
                .expect("mismatched")
                .iter()
                .any(|m| m["pid"] == pid.as_str())
        };
        assert!(!mismatched().await, "as created");

        request
            .post(&format!("/api/plans/{pid}/gate-reviews"))
            .json(&json!({ "gate": "g0_concept", "decision": "approved" }))
            .await
            .assert_status_ok();
        assert!(!mismatched().await, "after a gate approval");

        request
            .put(&format!("/api/plans/{pid}/phase"))
            .json(&json!({ "phase": "initiating" }))
            .await
            .assert_status_ok();
        assert!(!mismatched().await, "after a phase change");
        let read: Value = request.get(&format!("/api/plans/{pid}")).await.json();
        assert_eq!(read["phase"], "Initiating", "{read}");
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// OF-3c: risk mitigations as structured rows (owner, due date, state, target score) and the
// flat-risk finding when several mitigations finish without lowering the risk score.
async fn risk_mitigations_and_flat_risk_findings_flag_unmoved_scores() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let plan: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "OF-3c Mitigation Plan" }))
            .await
            .json();
        let plan_pid = plan["pid"].as_str().expect("plan pid").to_string();

        let risk: Value = request
            .post(&format!("/api/plans/{plan_pid}/risks"))
            .json(&json!({
                "title": "Database failover lag",
                "probability": 4,
                "impact": 4
            }))
            .await
            .json();
        let risk_pid = risk["pid"].as_str().expect("risk pid").to_string();
        let base = format!("/api/plans/{plan_pid}/risks/{risk_pid}/mitigations");

        // Validation: blank title, invalid state, out-of-range target_score, bad owner_ref -> 422.
        for bad in [
            json!({ "title": "   " }),
            json!({ "title": "Add replica", "state": "bogus" }),
            json!({ "title": "Add replica", "target_score": 26 }),
            json!({ "title": "Add replica", "owner_ref": "not-a-urn" }),
        ] {
            request
                .post(&base)
                .json(&bad)
                .await
                .assert_status_unprocessable_entity();
        }

        // Create two mitigations; only one completed initially -> no flat-risk finding yet.
        let m1: Value = request
            .post(&base)
            .json(&json!({
                "title": "Tune WAL compression",
                "owner_ref": format!("person:{}", uuid::Uuid::new_v4()),
                "due_date": "2026-11-15",
                "state": "done",
                "target_score": 9
            }))
            .await
            .json();
        let m1_pid = m1["pid"].as_str().expect("m1 pid").to_string();
        assert_eq!(m1["state"], "done");
        assert!(m1["completed_at"].is_string(), "{m1}");
        assert_eq!(m1["target_score"], 9);

        let m2: Value = request
            .post(&base)
            .json(&json!({
                "title": "Upgrade standby NIC",
                "due_date": "2026-11-30",
                "state": "in_progress",
                "target_score": 6
            }))
            .await
            .json();
        let m2_pid = m2["pid"].as_str().expect("m2 pid").to_string();
        assert!(m2["completed_at"].is_null(), "{m2}");

        let list: Value = request.get(&base).await.json();
        assert_eq!(list.as_array().unwrap().len(), 2, "{list}");

        // Paging contract (`?limit=1` + `Link: <...>; rel="next"`).
        let page1 = request.get(&format!("{base}?limit=1")).await;
        page1.assert_status_ok();
        let page1_rows = page1.json::<Vec<Value>>();
        assert_eq!(page1_rows.len(), 1);
        let next_url = super::next_page(&page1).expect("next page link");
        let page2 = request.get(&next_url).await;
        page2.assert_status_ok();
        assert_eq!(page2.json::<Vec<Value>>().len(), 1);
        assert!(super::next_page(&page2).is_none());

        // `flat-findings` query validation -> 422.
        for bad_q in [
            "/api/risks/flat-findings?days=0",
            "/api/risks/flat-findings?days=3651",
            "/api/risks/flat-findings?min_mitigations=0",
            "/api/risks/flat-findings?min_mitigations=101",
        ] {
            request
                .get(bad_q)
                .await
                .assert_status_unprocessable_entity();
        }

        let before: Value = request.get("/api/risks/flat-findings").await.json();
        assert_eq!(before["duration_unit"], "calendar_days");
        assert_eq!(before["window_days"], 90);
        assert!(before["window_start"].is_string(), "{before}");
        assert_eq!(before["without_score_history"], 0, "{before}");
        assert_eq!(before["total"], 0, "{before}");

        // Complete the second mitigation with the risk score still at 16 -> flat-risk finding fires.
        let m2_done: Value = request
            .put(&format!("{base}/{m2_pid}"))
            .json(&json!({ "state": "done" }))
            .await
            .json();
        assert_eq!(m2_done["state"], "done");
        let m2_completed_at = m2_done["completed_at"]
            .as_str()
            .expect("completed_at")
            .to_string();
        assert_eq!(m2_done["target_score"], 6, "omitted field preserved");

        // Re-updating a `done` mitigation keeps `completed_at` and supports explicit `null` clearing.
        let m1_cleared: Value = request
            .put(&format!("{base}/{m1_pid}"))
            .json(&json!({
                "owner_ref": null,
                "due_date": null,
                "target_score": null
            }))
            .await
            .json();
        assert_eq!(m1_cleared["state"], "done");
        assert_eq!(m1_cleared["completed_at"], m1["completed_at"]);
        assert!(m1_cleared["owner_ref"].is_null(), "{m1_cleared}");
        assert!(m1_cleared["due_date"].is_null(), "{m1_cleared}");
        assert!(m1_cleared["target_score"].is_null(), "{m1_cleared}");

        // PUT validation errors -> 422.
        for bad in [
            json!({ "title": "  " }),
            json!({ "state": "bogus" }),
            json!({ "target_score": 0 }),
            json!({ "owner_ref": "bad" }),
        ] {
            request
                .put(&format!("{base}/{m2_pid}"))
                .json(&bad)
                .await
                .assert_status_unprocessable_entity();
        }

        // Cross-plan and cross-risk spoofing -> 404.
        let other_plan: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "OF-3c Other Plan" }))
            .await
            .json();
        let other_plan_pid = other_plan["pid"].as_str().expect("other plan pid");
        request
            .get(&format!(
                "/api/plans/{other_plan_pid}/risks/{risk_pid}/mitigations"
            ))
            .await
            .assert_status_not_found();

        let flat: Value = request.get("/api/risks/flat-findings").await.json();
        assert_eq!(flat["total"], 1, "{flat}");
        let finding = &flat["findings"][0];
        assert_eq!(finding["risk_pid"], risk_pid);
        assert_eq!(finding["baseline_score"], 16);
        assert_eq!(finding["baseline_backfilled"], false);
        assert_eq!(finding["current_score"], 16);
        assert_eq!(finding["completed_mitigations"], 2);
        assert!(
            finding["mitigations"][0].get("owner_ref").is_none(),
            "OF-P4"
        );
        assert!(flat["rule"].as_str().unwrap().contains("calendar days"));
        assert!(flat["question"].as_str().unwrap().contains('?'));

        // Reopening `m2` clears `completed_at` and drops the risk from `flat-findings`; re-completing restores it.
        let m2_reopened: Value = request
            .put(&format!("{base}/{m2_pid}"))
            .json(&json!({ "state": "in_progress" }))
            .await
            .json();
        assert!(m2_reopened["completed_at"].is_null(), "{m2_reopened}");
        assert_eq!(
            request
                .get("/api/risks/flat-findings")
                .await
                .json::<Value>()["total"],
            0
        );
        let m2_done_again: Value = request
            .put(&format!("{base}/{m2_pid}"))
            .json(&json!({ "state": "done" }))
            .await
            .json();
        assert!(m2_done_again["completed_at"].is_string());
        let _ = m2_completed_at;
        assert_eq!(
            request
                .get("/api/risks/flat-findings")
                .await
                .json::<Value>()["total"],
            1
        );

        // Lowering the risk score clears the flat-risk finding (and writes are never refused).
        request
            .put(&format!("/api/plans/{plan_pid}/risks/{risk_pid}"))
            .json(&json!({
                "probability": 2,
                "impact": 4,
                "reason": "Failover drill confirmed lower lag"
            }))
            .await
            .assert_status_ok();
        let after_drop: Value = request.get("/api/risks/flat-findings").await.json();
        assert_eq!(after_drop["total"], 0, "{after_drop}");

        // Soft-deleting a mitigation removes it from the list, and subsequent PUT/DELETE return 404.
        request
            .delete(&format!("{base}/{m2_pid}"))
            .await
            .assert_status_ok();
        request
            .put(&format!("{base}/{m2_pid}"))
            .json(&json!({ "title": "After delete" }))
            .await
            .assert_status_not_found();
        request
            .delete(&format!("{base}/{m2_pid}"))
            .await
            .assert_status_not_found();
        let list_after_del: Value = request.get(&base).await.json();
        assert_eq!(
            list_after_del.as_array().unwrap().len(),
            1,
            "{list_after_del}"
        );
    })
    .await;
}
