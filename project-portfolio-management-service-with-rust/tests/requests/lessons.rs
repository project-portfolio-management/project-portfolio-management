//! The lessons-learned register (NC-8): lessons recorded at a gate and at closure, shown at intake for a similar
//! proposal with the match evidence, and not shown for an unrelated one.
//!
//! `#[ignore]`d: needs PostgreSQL; run with `cargo test -- --ignored`.

use axa_test::prelude::*;
use axum::http::StatusCode;
use project_portfolio_management::app::App;
use serde_json::{Value, json};
use serial_test::serial;

fn proposal(title: &str) -> Value {
    json!({
        "title": title,
        "summary": "Intake",
        "kind_target": "projects",
        "sponsor_ref": format!("organization:{}", uuid::Uuid::new_v4()),
        "requested_minor": 1_000_000_i64,
        "currency": "GBP",
    })
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_similar_proposal_is_shown_the_lessons_of_a_past_plan_with_the_match_evidence() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let past: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Data warehouse migration" }))
            .await
            .json();
        let past_pid = past["pid"].as_str().expect("pid").to_string();
        let other: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Office relocation" }))
            .await
            .json();
        let other_pid = other["pid"].as_str().expect("pid").to_string();

        let url = format!("/api/plans/{past_pid}/lessons");
        let gate: Value = request
            .post(&url)
            .json(&json!({ "occasion": "g2_definition", "category": "went_badly",
                           "summary": "Cut-over rehearsal was left too late" }))
            .await
            .json();
        request
            .post(&url)
            .json(&json!({ "occasion": "closure", "category": "recommendation",
                           "summary": "Rehearse the cut-over twice", "detail": "Once early, once at freeze." }))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/plans/{other_pid}/lessons"))
            .json(&json!({ "occasion": "closure", "category": "went_well", "summary": "Movers were punctual" }))
            .await
            .assert_status_ok();

        // Refusals: an occasion that is neither a gate nor closure, a category, an empty summary.
        for bad in [
            json!({ "occasion": "kickoff", "category": "went_well", "summary": "x" }),
            json!({ "occasion": "closure", "category": "fun", "summary": "x" }),
            json!({ "occasion": "closure", "category": "went_well", "summary": "  " }),
        ] {
            request
                .post(&url)
                .json(&bad)
                .await
                .assert_status(StatusCode::UNPROCESSABLE_ENTITY);
        }

        let listed: Value = request.get(&url).await.json();
        assert_eq!(listed.as_array().unwrap().len(), 2);

        let similar: Value = request
            .post("/api/proposals")
            .json(&proposal("Data warehouse migration"))
            .await
            .json();
        let similar_pid = similar["pid"].as_str().expect("pid");
        let hits: Value = request
            .get(&format!("/api/proposals/{similar_pid}/lessons"))
            .await
            .json();
        let hits = hits.as_array().expect("array");
        assert_eq!(hits.len(), 1, "only the similar plan: {hits:?}");
        assert_eq!(hits[0]["plan_pid"], past_pid.as_str());
        assert!(hits[0]["match"]["score"].as_f64().unwrap() > 0.5);
        assert!(hits[0]["match"]["breakdown"].is_object(), "the evidence");
        assert_eq!(hits[0]["lessons"].as_array().unwrap().len(), 2);

        let unrelated: Value = request
            .post("/api/proposals")
            .json(&proposal("Staff canteen refit"))
            .await
            .json();
        let none: Value = request
            .get(&format!("/api/proposals/{}/lessons", unrelated["pid"].as_str().unwrap()))
            .await
            .json();
        assert!(none.as_array().unwrap().is_empty());

        // A withdrawn lesson is no longer shown, and the withdrawal is audited.
        request
            .post(&format!("{url}/{}/withdraw", gate["pid"].as_str().unwrap()))
            .await
            .assert_status_ok();
        let after: Value = request
            .get(&format!("/api/proposals/{similar_pid}/lessons"))
            .await
            .json();
        assert_eq!(after[0]["lessons"].as_array().unwrap().len(), 1);
        let audit: Value = request.get(&format!("/api/plans/{past_pid}/audit")).await.json();
        let text = audit.to_string();
        assert!(text.contains("lesson_recorded") && text.contains("lesson_withdrawn"), "{text}");
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// OF-15: a plan records adopted, adapted, or not_suitable_because for another plan's lesson, and
// GET /api/lessons/register shows which lessons travelled (leaving out deleted plans).
async fn plans_record_lesson_adoptions_and_register_shows_travelled_lessons() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let origin: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Origin clinic rollout" }))
            .await
            .json();
        let origin_pid = origin["pid"].as_str().expect("pid").to_string();

        let follower_a: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Follower North" }))
            .await
            .json();
        let follower_a_pid = follower_a["pid"].as_str().expect("pid").to_string();

        let follower_b: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Follower South" }))
            .await
            .json();
        let follower_b_pid = follower_b["pid"].as_str().expect("pid").to_string();

        let l1: Value = request
            .post(&format!("/api/plans/{origin_pid}/lessons"))
            .json(&json!({
                "occasion": "closure",
                "category": "recommendation",
                "summary": "Run parallel shadow shifts for two weeks"
            }))
            .await
            .json();
        let l1_pid = l1["pid"].as_str().expect("lesson pid").to_string();

        let l2: Value = request
            .post(&format!("/api/plans/{origin_pid}/lessons"))
            .json(&json!({
                "occasion": "g2_definition",
                "category": "went_well",
                "summary": "Co-design intake forms with ward clerks"
            }))
            .await
            .json();
        let l2_pid = l2["pid"].as_str().expect("lesson pid").to_string();

        // Self-adoption is refused 422.
        assert_eq!(
            request
                .post(&format!("/api/plans/{origin_pid}/lesson-adoptions"))
                .json(&json!({ "lesson_pid": l1_pid, "outcome": "adopted" }))
                .await
                .status_code(),
            422
        );

        // `not_suitable_because` without a note (or whitespace-only) is refused 422; unknown outcome is refused 422;
        // unknown lesson_pid is 404.
        for bad_body in [
            json!({ "lesson_pid": l1_pid, "outcome": "not_suitable_because" }),
            json!({ "lesson_pid": l1_pid, "outcome": "not_suitable_because", "note": " \t\n " }),
            json!({ "lesson_pid": l1_pid, "outcome": "ignored" }),
        ] {
            assert_eq!(
                request
                    .post(&format!("/api/plans/{follower_a_pid}/lesson-adoptions"))
                    .json(&bad_body)
                    .await
                    .status_code(),
                422,
                "{bad_body}"
            );
        }
        assert_eq!(
            request
                .post(&format!("/api/plans/{follower_a_pid}/lesson-adoptions"))
                .json(&json!({ "lesson_pid": uuid::Uuid::new_v4(), "outcome": "adopted" }))
                .await
                .status_code(),
            404
        );

        // Follower North adopts l1 and finds l2 not_suitable_because with a reason.
        let adopted: Value = request
            .post(&format!("/api/plans/{follower_a_pid}/lesson-adoptions"))
            .json(&json!({ "lesson_pid": l1_pid, "outcome": "adopted", "note": "Used verbatim" }))
            .await
            .json();
        assert_eq!(adopted["outcome"], "adopted");

        let rejected: Value = request
            .post(&format!("/api/plans/{follower_a_pid}/lesson-adoptions"))
            .json(&json!({
                "lesson_pid": l2_pid,
                "outcome": "not_suitable_because",
                "note": "No ward clerks on this programme"
            }))
            .await
            .json();
        assert_eq!(rejected["outcome"], "not_suitable_because");

        // Follower South adapts l1 (and updating the same pair replaces the outcome).
        request
            .post(&format!("/api/plans/{follower_b_pid}/lesson-adoptions"))
            .json(&json!({ "lesson_pid": l1_pid, "outcome": "adopted" }))
            .await
            .assert_status_ok();
        let adapted: Value = request
            .post(&format!("/api/plans/{follower_b_pid}/lesson-adoptions"))
            .json(&json!({
                "lesson_pid": l1_pid,
                "outcome": "adapted",
                "note": "Shortened shadow shift to one week"
            }))
            .await
            .json();
        assert_eq!(adapted["outcome"], "adapted");

        // Per-plan read returns Follower North's two adoption records.
        let list_a: Value = request
            .get(&format!("/api/plans/{follower_a_pid}/lesson-adoptions"))
            .await
            .json();
        assert_eq!(list_a.as_array().unwrap().len(), 2, "{list_a}");

        // Register lists travelled lessons first with accurate counts.
        let reg: Value = request.get("/api/lessons/register").await.json();
        let items = reg["lessons"].as_array().expect("lessons");
        assert_eq!(items.len(), 2, "{reg}");
        assert_eq!(items[0]["pid"], l1_pid.as_str());
        assert_eq!(items[0]["travelled"], true);
        assert_eq!(items[0]["adopted_count"], 1);
        assert_eq!(items[0]["adapted_count"], 1);
        assert_eq!(items[0]["not_suitable_count"], 0);
        assert_eq!(items[1]["pid"], l2_pid.as_str());
        assert_eq!(items[1]["travelled"], false);
        assert_eq!(items[1]["not_suitable_count"], 1);

        // Soft-deleting Follower South removes its adoption from the register counts.
        request
            .delete(&format!("/api/plans/{follower_b_pid}"))
            .await
            .assert_status_ok();
        let reg_after: Value = request.get("/api/lessons/register").await.json();
        assert_eq!(reg_after["lessons"][0]["adopted_count"], 1);
        assert_eq!(reg_after["lessons"][0]["adapted_count"], 0);

        // Audit records the adoption on the adopting plan.
        let audit: Value = request
            .get(&format!("/api/plans/{follower_a_pid}/audit"))
            .await
            .json();
        assert!(
            audit.to_string().contains("lesson_adoption_recorded"),
            "{audit}"
        );

        // Withdrawing l2 removes it from both the per-plan adoption list and the register,
        // and trying to adopt a withdrawn lesson returns 404.
        request
            .post(&format!(
                "/api/plans/{origin_pid}/lessons/{l2_pid}/withdraw"
            ))
            .await
            .assert_status_ok();
        assert_eq!(
            request
                .post(&format!("/api/plans/{follower_a_pid}/lesson-adoptions"))
                .json(&json!({ "lesson_pid": l2_pid, "outcome": "adopted" }))
                .await
                .status_code(),
            404
        );
        let list_after_withdraw: Value = request
            .get(&format!("/api/plans/{follower_a_pid}/lesson-adoptions"))
            .await
            .json();
        assert_eq!(
            list_after_withdraw.as_array().unwrap().len(),
            1,
            "{list_after_withdraw}"
        );
        let reg_after_withdraw: Value = request.get("/api/lessons/register").await.json();
        assert_eq!(
            reg_after_withdraw["lessons"].as_array().unwrap().len(),
            1,
            "{reg_after_withdraw}"
        );

        // Soft-deleting the source plan removes its lessons from both list_adoptions and register.
        request
            .delete(&format!("/api/plans/{origin_pid}"))
            .await
            .assert_status_ok();
        let list_after_origin_del: Value = request
            .get(&format!("/api/plans/{follower_a_pid}/lesson-adoptions"))
            .await
            .json();
        assert!(
            list_after_origin_del.as_array().unwrap().is_empty(),
            "{list_after_origin_del}"
        );
        let reg_after_origin_del: Value = request.get("/api/lessons/register").await.json();
        assert!(
            reg_after_origin_del["lessons"]
                .as_array()
                .unwrap()
                .is_empty(),
            "{reg_after_origin_del}"
        );
    })
    .await;
}
