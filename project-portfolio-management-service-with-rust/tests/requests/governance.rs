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
// OF-4b: proposals and gate reviews record `decide_by`, `deciding_forum`, and `returned` outcomes
// with a required reason and return count; a returned proposal can be edited and re-submitted; and
// `GET /api/decisions/overdue` lists overdue proposals and held/returned gate reviews in calendar
// days without person-level breakdowns (OF-P1, OF-P2, OF-P4).
async fn decisions_track_deadlines_returns_and_overdue_list() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        // 1. Create a proposal with `decide_by` in the past and a named deciding forum.
        let mut body = a_proposal("Grid substation upgrade");
        body["decide_by"] = json!("2020-01-15");
        body["deciding_forum"] = json!("Investment Committee");
        let created: Value = request.post("/api/proposals").json(&body).await.json();
        let prop_pid = created["pid"].as_str().expect("pid").to_string();

        // Draft is not yet awaiting decision, so it is not overdue.
        let before_submit: Value = request.get("/api/decisions/overdue").await.json();
        assert_eq!(before_submit["duration_unit"], "calendar_days");
        assert_eq!(before_submit["proposals_total"], 0, "{before_submit}");

        // Submit -> enters overdue proposals list with calendar days and forum (no person fields).
        request
            .post(&format!("/api/proposals/{prop_pid}/submit"))
            .await
            .assert_status_ok();
        let overdue_prop: Value = request.get("/api/decisions/overdue").await.json();
        assert_eq!(overdue_prop["proposals_total"], 1, "{overdue_prop}");
        let p_item = &overdue_prop["proposals"][0];
        assert_eq!(p_item["pid"], prop_pid);
        assert_eq!(p_item["deciding_forum"], "Investment Committee");
        assert!(
            p_item["days_overdue_calendar"].as_i64().unwrap_or(0) > 0,
            "{p_item}"
        );
        assert!(p_item.get("sponsor_ref").is_none(), "OF-P4: {p_item}");

        // Returning without a reason is refused (422).
        request
            .post(&format!("/api/proposals/{prop_pid}/return"))
            .json(&json!({ "reason": "   " }))
            .await
            .assert_status_unprocessable_entity();

        // Return with a reason -> status becomes `returned`, `return_count` increments to 1,
        // and the proposal can be edited and re-submitted.
        let returned: Value = request
            .post(&format!("/api/proposals/{prop_pid}/return"))
            .json(&json!({ "reason": "Missing whole-life maintenance costings" }))
            .await
            .json();
        assert_eq!(returned["status"], "returned");
        assert_eq!(
            returned["return_reason"],
            "Missing whole-life maintenance costings"
        );
        assert_eq!(returned["return_count"], 1);

        // Returned proposal is editable and no longer sits in overdue awaiting-decision queue.
        let mut revised = body.clone();
        revised["title"] = json!("Grid substation upgrade (revised)");
        let edited: Value = request
            .put(&format!("/api/proposals/{prop_pid}"))
            .json(&revised)
            .await
            .json();
        assert_eq!(edited["title"], "Grid substation upgrade (revised)");
        assert_eq!(edited["return_count"], 1);
        let while_returned: Value = request.get("/api/decisions/overdue").await.json();
        assert_eq!(while_returned["proposals_total"], 0, "{while_returned}");

        // Omitting decide_by/deciding_forum on PUT preserves stored values (older-client safety).
        let preserved: Value = request
            .put(&format!("/api/proposals/{prop_pid}"))
            .json(&json!({
                "title": "Grid substation upgrade (revised v2)",
                "kind_target": "Project",
                "external_ask": true
            }))
            .await
            .json();
        assert_eq!(preserved["decide_by"], "2020-01-15");
        assert_eq!(preserved["deciding_forum"], "Investment Committee");

        // Trade-off can still be recorded while returned (OF-4b + EX-13).
        request
            .put(&format!("/api/proposals/{prop_pid}/tradeoff"))
            .json(&json!({ "tradeoff": "Defer regional depot refurbishment by one quarter" }))
            .await
            .assert_status_ok();

        // Illegal return from `returned` -> 422.
        request
            .post(&format!("/api/proposals/{prop_pid}/return"))
            .json(&json!({ "reason": "Cannot return twice in a row" }))
            .await
            .assert_status_unprocessable_entity();

        // Re-submit -> review -> second return increments `return_count` to 2 with updated reason.
        request
            .post(&format!("/api/proposals/{prop_pid}/submit"))
            .await
            .assert_status_ok();
        let after_resubmit: Value = request.get("/api/decisions/overdue").await.json();
        assert_eq!(after_resubmit["proposals_total"], 1, "{after_resubmit}");
        assert_eq!(after_resubmit["proposals"][0]["return_count"], 1);
        request
            .post(&format!("/api/proposals/{prop_pid}/review"))
            .await
            .assert_status_ok();
        let returned_twice: Value = request
            .post(&format!("/api/proposals/{prop_pid}/return"))
            .json(&json!({ "reason": "Add contingency schedule" }))
            .await
            .json();
        assert_eq!(returned_twice["status"], "returned");
        assert_eq!(returned_twice["return_count"], 2);
        assert_eq!(returned_twice["return_reason"], "Add contingency schedule");

        // Re-submit -> review -> approve -> leaves overdue.
        request
            .post(&format!("/api/proposals/{prop_pid}/submit"))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/proposals/{prop_pid}/review"))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/proposals/{prop_pid}/approve"))
            .await
            .assert_status_ok();
        // Illegal return from `approved` -> 422.
        request
            .post(&format!("/api/proposals/{prop_pid}/return"))
            .json(&json!({ "reason": "Too late" }))
            .await
            .assert_status_unprocessable_entity();
        let after_approve: Value = request.get("/api/decisions/overdue").await.json();
        assert_eq!(after_approve["proposals_total"], 0, "{after_approve}");

        // Boundary dates + OF-P2 (`decide_by: null` counted separately, never zeroed).
        let today_str = project_portfolio_management::tz::deployment_today().to_string();
        for (title, decide_by) in [
            ("Due today (not overdue)", Some(today_str.as_str())),
            ("Due in future", Some("2099-12-31")),
            ("No decide_by set", None),
        ] {
            let mut body = json!({ "title": title, "kind_target": "Project" });
            if let Some(d) = decide_by {
                body["decide_by"] = json!(d);
            }
            let p: Value = request.post("/api/proposals").json(&body).await.json();
            let pid = p["pid"].as_str().expect("pid");
            request
                .post(&format!("/api/proposals/{pid}/submit"))
                .await
                .assert_status_ok();
        }
        let boundaries: Value = request.get("/api/decisions/overdue").await.json();
        assert_eq!(boundaries["proposals_total"], 0, "{boundaries}");
        assert_eq!(boundaries["proposals_without_decide_by"], 1, "{boundaries}");

        // 2. Gate reviews: `returned` requires `return_reason`, non-returned refuses it, does not
        // advance stage, increments `return_count`, and appears in `/api/decisions/overdue` when
        // `decide_by` has passed.
        let plan: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "OF-4b Gate Plan" }))
            .await
            .json();
        let plan_pid = plan["pid"].as_str().expect("plan pid").to_string();

        // Missing return_reason -> 422; return_reason on hold -> 422.
        request
            .post(&format!("/api/plans/{plan_pid}/gate-reviews"))
            .json(&json!({
                "gate": "g0_concept",
                "decision": "returned",
                "decide_by": "2020-02-01",
                "deciding_forum": "Design Authority"
            }))
            .await
            .assert_status_unprocessable_entity();
        request
            .post(&format!("/api/plans/{plan_pid}/gate-reviews"))
            .json(&json!({
                "gate": "g0_concept",
                "decision": "hold",
                "return_reason": "Should not be accepted on hold"
            }))
            .await
            .assert_status_unprocessable_entity();

        // Hold with no decide_by -> counted in `gate_reviews_without_decide_by` (OF-P2).
        request
            .post(&format!("/api/plans/{plan_pid}/gate-reviews"))
            .json(&json!({
                "gate": "g0_concept",
                "decision": "hold",
                "deciding_forum": "Design Authority"
            }))
            .await
            .assert_status_ok();
        let unknown_gate: Value = request.get("/api/decisions/overdue").await.json();
        assert_eq!(unknown_gate["gate_reviews_total"], 0, "{unknown_gate}");
        assert_eq!(
            unknown_gate["gate_reviews_without_decide_by"], 1,
            "{unknown_gate}"
        );

        let gr_resp = request
            .post(&format!("/api/plans/{plan_pid}/gate-reviews"))
            .json(&json!({
                "gate": "g0_concept",
                "decision": "returned",
                "decide_by": "2020-02-01",
                "deciding_forum": "Design Authority",
                "return_reason": "Need security sign-off",
                "approver_ref": "person:00000000-0000-0000-0000-000000000001"
            }))
            .await;
        gr_resp.assert_status_ok();
        let gr_returned: Value = gr_resp.json();
        assert_eq!(gr_returned["decision"], "returned");
        assert!(gr_returned["stage"].is_null(), "{gr_returned}");
        assert_eq!(gr_returned["deciding_forum"], "Design Authority");

        // Second return increments `return_count` to 2.
        request
            .post(&format!("/api/plans/{plan_pid}/gate-reviews"))
            .json(&json!({
                "gate": "g0_concept",
                "decision": "returned",
                "decide_by": "2020-02-05",
                "deciding_forum": "Design Authority",
                "return_reason": "Need penetration test scope"
            }))
            .await
            .assert_status_ok();

        let listed: Value = request
            .get(&format!("/api/plans/{plan_pid}/gate-reviews"))
            .await
            .json();
        assert_eq!(listed["return_count"], 2, "{listed}");
        assert_eq!(listed["next_gate"], "g0_concept");

        let overdue_gate: Value = request.get("/api/decisions/overdue").await.json();
        assert_eq!(overdue_gate["gate_reviews_total"], 1, "{overdue_gate}");
        let g_item = &overdue_gate["gate_reviews"][0];
        assert_eq!(g_item["plan_pid"], plan_pid);
        assert_eq!(g_item["deciding_forum"], "Design Authority");
        assert_eq!(g_item["return_count"], 2);
        assert!(g_item["days_overdue_calendar"].as_i64().unwrap_or(0) > 0);
        assert!(g_item.get("approver_ref").is_none(), "OF-P4: {g_item}");

        // Rejecting the gate clears it from the overdue list too.
        request
            .post(&format!("/api/plans/{plan_pid}/gate-reviews"))
            .json(&json!({
                "gate": "g0_concept",
                "decision": "rejected",
                "deciding_forum": "Design Authority"
            }))
            .await
            .assert_status_ok();
        let cleared: Value = request.get("/api/decisions/overdue").await.json();
        assert_eq!(cleared["gate_reviews_total"], 0, "{cleared}");
        assert_eq!(cleared["total_overdue"], 0, "{cleared}");
    })
    .await;
}
