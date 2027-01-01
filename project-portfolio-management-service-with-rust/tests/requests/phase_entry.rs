//! Phase entry criteria and post-transition follow-up reviews (OF-10).
//!
//! Verifies EX-6 frozen criteria + evidence-digest co-signing on phase entry, DB immutability
//! triggers, non-gating phase transitions that schedule follow-up reviews, portfolio readiness
//! findings, and versioning.
//!
//! `#[ignore]`d: requires PostgreSQL (`DB_URL`).

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use serde_json::{Value, json};
use serial_test::serial;

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn phase_entry_criteria_freeze_cosign_schedule_review_and_never_gate_writes() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let plan: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Phase Entry Alpha" }))
            .await
            .json();
        let pid = plan["pid"].as_str().expect("plan pid").to_string();

        // 1. Draft creation, duplicate refusal, and criteria editing while draft.
        let created = request
            .post(&format!("/api/plans/{pid}/phase-entry"))
            .json(&json!({
                "target_phase": "executing",
                "criteria": ["Funding confirmed", "Delivery team staffed"],
                "follow_up_days": 14
            }))
            .await;
        assert_eq!(created.status_code(), 200, "{}", created.text());
        let a: Value = created.json();
        let aid = a["pid"].as_str().expect("assessment pid").to_string();
        assert_eq!(a["status"], "draft");
        assert_eq!(a["version"], 1);
        assert_eq!(a["follow_up_days"], 14);
        assert_eq!(a["ready"], false);
        assert_eq!(a["phase_gates_writes"], false);

        // Second active assessment for the same target_phase is refused with 409.
        let dup = request
            .post(&format!("/api/plans/{pid}/phase-entry"))
            .json(&json!({
                "target_phase": "executing",
                "criteria": ["Another criterion"]
            }))
            .await;
        assert_eq!(dup.status_code(), 409, "{}", dup.text());

        // Replace criteria while draft succeeds.
        let replaced = request
            .put(&format!("/api/plans/{pid}/phase-entry/{aid}/criteria"))
            .json(&json!({
                "criteria": ["Funding confirmed", "Safety case signed off"]
            }))
            .await;
        assert_eq!(replaced.status_code(), 200, "{}", replaced.text());
        assert_eq!(
            replaced.json::<Value>()["criteria"][1]["criterion"],
            "Safety case signed off"
        );

        // Marking before publish is refused with 409.
        let early_mark = request
            .put(&format!(
                "/api/plans/{pid}/phase-entry/{aid}/criteria/1/mark"
            ))
            .json(&json!({ "met": true, "evidence": "Early" }))
            .await;
        assert_eq!(early_mark.status_code(), 409, "{}", early_mark.text());

        // 2. Publish freezes criteria; edits and direct SQL mutations are refused.
        let published = request
            .post(&format!("/api/plans/{pid}/phase-entry/{aid}/publish"))
            .await;
        assert_eq!(published.status_code(), 200, "{}", published.text());
        let pub_body: Value = published.json();
        assert_eq!(pub_body["status"], "published");
        assert!(pub_body["published_on"].is_string());

        let frozen_edit = request
            .put(&format!("/api/plans/{pid}/phase-entry/{aid}/criteria"))
            .json(&json!({ "criteria": ["Changed after publish"] }))
            .await;
        assert_eq!(frozen_edit.status_code(), 409, "{}", frozen_edit.text());

        // DB triggers enforce immutability directly.
        let db = project_portfolio_management::db::pool(&ctx);
        assert!(
            sqlx::query("UPDATE phase_entry_criteria SET criterion = 'Tampered' WHERE assessment_pid = $1::uuid")
                .bind(&aid)
                .execute(db)
                .await
                .is_err(),
            "DB trigger must block criterion edit after publish"
        );
        assert!(
            sqlx::query("DELETE FROM phase_entry_assessments WHERE pid = $1::uuid")
                .bind(&aid)
                .execute(db)
                .await
                .is_err(),
            "DB trigger must block deleting a phase entry assessment"
        );

        // 3. Mark both criteria met and co-sign with both default roles -> ready = true.
        for n in [1, 2] {
            let marked = request
                .put(&format!(
                    "/api/plans/{pid}/phase-entry/{aid}/criteria/{n}/mark"
                ))
                .json(&json!({ "met": true, "evidence": format!("Verified item {n}") }))
                .await;
            assert_eq!(marked.status_code(), 200, "{}", marked.text());
        }
        for role in ["accountable_professional_lead", "delivery_organization"] {
            let signed = request
                .post(&format!("/api/plans/{pid}/phase-entry/{aid}/cosign"))
                .json(&json!({ "role": role }))
                .await;
            assert_eq!(signed.status_code(), 200, "{}", signed.text());
        }
        let listed: Value = request
            .get(&format!("/api/plans/{pid}/phase-entry"))
            .await
            .json();
        assert_eq!(listed["assessments"][0]["ready"], true, "{listed}");
        assert_eq!(
            listed["assessments"][0]["readiness_problems"],
            json!([]),
            "{listed}"
        );

        // Changing a criterion mark invalidates prior co-signatures (EX-6a evidence binding).
        let unmarked = request
            .put(&format!(
                "/api/plans/{pid}/phase-entry/{aid}/criteria/2/mark"
            ))
            .json(&json!({ "met": false, "evidence": "Pending external review" }))
            .await;
        assert_eq!(unmarked.status_code(), 200, "{}", unmarked.text());
        let after_change: Value = unmarked.json();
        assert_eq!(after_change["ready"], false, "{after_change}");
        assert_eq!(
            after_change["stale_signers"].as_array().map(Vec::len),
            Some(2),
            "{after_change}"
        );

        // 4. Phase transitions are NEVER refused by unmet criteria; entering `executing`
        //    automatically schedules a follow-up review with `entered_ready: false`.
        for phase in ["initiating", "planning"] {
            let mv = request
                .put(&format!("/api/plans/{pid}/phase"))
                .json(&json!({ "phase": phase }))
                .await;
            assert_eq!(mv.status_code(), 200, "{}", mv.text());
            assert!(mv.json::<Value>()["follow_up_review"].is_null());
        }
        let enter_exec = request
            .put(&format!("/api/plans/{pid}/phase"))
            .json(&json!({ "phase": "executing" }))
            .await;
        assert_eq!(
            enter_exec.status_code(),
            200,
            "phase entry must never gate phase transition: {}",
            enter_exec.text()
        );
        let exec_json: Value = enter_exec.json();
        let review_pid = exec_json["follow_up_review"]["review_pid"]
            .as_str()
            .expect("scheduled review_pid")
            .to_string();
        assert_eq!(exec_json["follow_up_review"]["entered_ready"], false);

        // Portfolio readiness surfaces both the entered-without-readiness finding and pending review.
        let readiness: Value = request
            .get(&format!("/api/phase-entry/readiness?plan={pid}&phase=executing"))
            .await
            .json();
        assert_eq!(readiness["phase_gates_writes"], false);
        assert_eq!(readiness["counts"]["entered_without_readiness"], 1, "{readiness}");
        assert_eq!(readiness["counts"]["pending_reviews"], 1, "{readiness}");
        assert_eq!(readiness["findings"][0]["entered_without_readiness"], true);
        assert_eq!(readiness["pending_reviews"][0]["review_pid"], review_pid);

        // 5. Complete the follow-up review once; invalid reviewed_on dates are refused (422),
        //    and a second completion is refused (409).
        let future_date = request
            .put(&format!(
                "/api/plans/{pid}/phase-entry/{aid}/reviews/{review_pid}"
            ))
            .json(&json!({ "findings": "Too early", "reviewed_on": "2099-01-01" }))
            .await;
        assert_eq!(future_date.status_code(), 422, "{}", future_date.text());
        let before_transition = request
            .put(&format!(
                "/api/plans/{pid}/phase-entry/{aid}/reviews/{review_pid}"
            ))
            .json(&json!({ "findings": "Too old", "reviewed_on": "1999-01-01" }))
            .await;
        assert_eq!(
            before_transition.status_code(),
            422,
            "{}",
            before_transition.text()
        );

        let done = request
            .put(&format!(
                "/api/plans/{pid}/phase-entry/{aid}/reviews/{review_pid}"
            ))
            .json(&json!({ "findings": "Safety case signed 5 calendar days after transition." }))
            .await;
        assert_eq!(done.status_code(), 200, "{}", done.text());
        assert!(done.json::<Value>()["reviewed_on"].is_string());

        let repeat = request
            .put(&format!(
                "/api/plans/{pid}/phase-entry/{aid}/reviews/{review_pid}"
            ))
            .json(&json!({ "findings": "Attempted overwrite" }))
            .await;
        assert_eq!(repeat.status_code(), 409, "{}", repeat.text());

        let readiness_after: Value = request
            .get(&format!("/api/phase-entry/readiness?plan={pid}"))
            .await
            .json();
        assert_eq!(readiness_after["counts"]["pending_reviews"], 0, "{readiness_after}");

        // 6. Creating a new version supersedes v1 and opens v2 draft carrying its criteria.
        let v2 = request
            .post(&format!("/api/plans/{pid}/phase-entry/{aid}/new-version"))
            .await;
        assert_eq!(v2.status_code(), 200, "{}", v2.text());
        let v2_json: Value = v2.json();
        let v2_aid = v2_json["pid"].as_str().expect("v2 pid").to_string();
        assert_eq!(v2_json["version"], 2);
        assert_eq!(v2_json["status"], "draft");
        assert_eq!(v2_json["supersedes_pid"], aid);
        assert_eq!(v2_json["criteria"].as_array().map(Vec::len), Some(2));

        // Co-signing a draft assessment returns 409 (not 422), and DB BEFORE INSERT trigger blocks raw SQL insert.
        let draft_cosign = request
            .post(&format!("/api/plans/{pid}/phase-entry/{v2_aid}/cosign"))
            .json(&json!({ "role": "not_even_a_role" }))
            .await;
        assert_eq!(draft_cosign.status_code(), 409, "{}", draft_cosign.text());
        assert!(
            sqlx::query(
                "INSERT INTO phase_entry_cosignatures (pid, assessment_pid, role, evidence_digest, signed_on)
                 VALUES (gen_random_uuid(), $1::uuid, 'lead', 'deadbeef', CURRENT_DATE)"
            )
            .bind(&v2_aid)
            .execute(db)
            .await
            .is_err(),
            "DB trigger must block co-signature INSERT on a draft assessment"
        );

        // 7. RG-6 pseudonymisation succeeds on actor columns across all 4 tables, and invalid phase filter returns 422.
        let mut ptx = project_portfolio_management::db::begin(&ctx)
            .await
            .expect("begin");
        sqlx::query("SET LOCAL ppm.audit_pseudonymise = 'on'")
            .execute(ptx.conn())
            .await
            .expect("set pseudonymise");
        sqlx::query("UPDATE phase_entry_assessments SET created_by = 'erased:1', published_by = 'erased:1' WHERE pid = $1::uuid")
            .bind(&aid)
            .execute(ptx.conn())
            .await
            .expect("pseudonymise assessment");
        sqlx::query("UPDATE phase_entry_criteria SET marked_by = 'erased:1' WHERE assessment_pid = $1::uuid")
            .bind(&aid)
            .execute(ptx.conn())
            .await
            .expect("pseudonymise criteria");
        sqlx::query("UPDATE phase_entry_cosignatures SET signed_by = 'erased:1' WHERE assessment_pid = $1::uuid")
            .bind(&aid)
            .execute(ptx.conn())
            .await
            .expect("pseudonymise cosignatures");
        sqlx::query("UPDATE phase_entry_reviews SET reviewed_by = 'erased:1' WHERE pid = $1::uuid")
            .bind(&review_pid)
            .execute(ptx.conn())
            .await
            .expect("pseudonymise reviews");
        ptx.commit().await.expect("commit pseudonymise");

        let bad_filter = request.get("/api/phase-entry/readiness?phase=bogus").await;
        assert_eq!(bad_filter.status_code(), 422, "{}", bad_filter.text());
    })
    .await;
}
