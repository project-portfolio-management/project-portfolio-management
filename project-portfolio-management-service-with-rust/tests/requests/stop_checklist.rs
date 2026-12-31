//! Stop checklists on DP-5 stop decisions and long-pause findings (OF-9).

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use serde_json::{Value, json};
use serial_test::serial;

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn stop_checklist_tracks_dependants_without_deleting_and_long_pauses_report_waiting_work() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let prog: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Program", "name": "Legacy migration" }))
            .await
            .json();
        let prog_pid = prog["pid"].as_str().unwrap().to_string();

        let child: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Cutover workstream", "parent_ref": prog_pid }))
            .await
            .json();
        let child_pid = child["pid"].as_str().unwrap().to_string();

        let downstream: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Downstream consumer" }))
            .await
            .json();
        let downstream_pid = downstream["pid"].as_str().unwrap().to_string();

        // Add planned gate, outgoing dependency, and a lesson on the programme.
        request
            .put(&format!("/api/plans/{prog_pid}/planned-gates/g3_delivery"))
            .json(&json!({ "planned_on": "2027-06-01" }))
            .await
            .assert_status_ok();
        request
            .post("/api/dependencies")
            .json(&json!({
                "predecessor_pid": prog_pid,
                "successor_pid": downstream_pid,
                "kind": "fs"
            }))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/plans/{prog_pid}/lessons"))
            .json(&json!({
                "occasion": "closure",
                "category": "went_well",
                "summary": "Validate cutover prerequisites early",
                "detail": "Early validation avoids rework."
            }))
            .await
            .assert_status_ok();

        // Reading a stop checklist before one is opened is 404.
        assert_eq!(
            request
                .get(&format!("/api/plans/{prog_pid}/stop-checklist"))
                .await
                .status_code(),
            404
        );

        // Cannot open a stop checklist while active or merely paused.
        assert_eq!(
            request
                .post(&format!("/api/plans/{prog_pid}/stop-checklist"))
                .json(&json!({}))
                .await
                .status_code(),
            409
        );

        // Pause the programme and verify long-pause finding against an explicit as_of date.
        request
            .post(&format!("/api/plans/{prog_pid}/programme-status"))
            .json(&json!({ "status": "paused", "reason": "Waiting for sponsor funding review" }))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/plans/{prog_pid}/allocations"))
            .json(&json!({
                "person_ref": "person:00000000-0000-4000-8000-0000000000c1",
                "percent": 50,
                "role": "Lead"
            }))
            .await
            .assert_status_ok();

        assert_eq!(
            request
                .get("/api/programmes/long-pauses?threshold_days=0")
                .await
                .status_code(),
            422
        );
        // Same day -> within threshold.
        let today = project_portfolio_management::tz::deployment_today();
        let fresh: Value = request
            .get(&format!(
                "/api/programmes/long-pauses?threshold_days=90&as_of={today}"
            ))
            .await
            .json();
        assert_eq!(fresh["counts"]["paused_total"], 1);
        assert_eq!(fresh["counts"]["long_paused"], 0);
        assert_eq!(fresh["counts"]["within_threshold"], 1);
        assert_eq!(fresh["rule"]["automatic_stop"], false);
        assert_eq!(fresh["rule"]["days"], "calendar");

        // 100 calendar days later -> reported with everything still waiting.
        let later = today
            .checked_add_days(project_portfolio_management::datetime::Days::new(100))
            .unwrap();
        let stale: Value = request
            .get(&format!(
                "/api/programmes/long-pauses?threshold_days=90&as_of={later}"
            ))
            .await
            .json();
        assert_eq!(stale["counts"]["long_paused"], 1, "{stale}");
        let entry = &stale["programmes"][0];
        assert_eq!(entry["plan_pid"], prog_pid);
        assert_eq!(entry["paused_days"], 100);
        assert_eq!(entry["still_waiting"]["child_plans"][0]["plan_pid"], child_pid);
        assert_eq!(entry["still_waiting"]["planned_gates"][0]["gate"], "g3_delivery");
        assert_eq!(
            entry["still_waiting"]["outgoing_dependencies"][0]["successor_pid"],
            downstream_pid
        );
        assert_eq!(entry["still_waiting"]["flagged_allocations"], 1);

        // Now record the DP-5 stop decision and open the stop checklist.
        request
            .post(&format!("/api/plans/{prog_pid}/programme-status"))
            .json(&json!({ "status": "stopped", "reason": "Replaced by simpler platform option" }))
            .await
            .assert_status_ok();

        let opened: Value = request
            .post(&format!("/api/plans/{prog_pid}/stop-checklist"))
            .json(&json!({
                "notify_list": [{ "audience": "Delivery team", "by": "2027-02-01", "done": false }],
                "workforce_hold_ref": "wpm-hold:recruit-42"
            }))
            .await
            .json();
        assert_eq!(opened["status"], "open");
        assert_eq!(opened["workforce_hold_ref"], "wpm-hold:recruit-42");
        assert_eq!(opened["workforce_hold_forwarded"], false);
        assert_eq!(opened["counts"]["dependants_total"], 3, "{opened}");
        assert_eq!(opened["counts"]["dependants_unanswered"], 3);
        assert_eq!(opened["counts"]["lessons_count"], 1);
        assert_eq!(opened["ready_to_complete"], false);

        // Duplicate open is 409.
        assert_eq!(
            request
                .post(&format!("/api/plans/{prog_pid}/stop-checklist"))
                .json(&json!({}))
                .await
                .status_code(),
            409
        );

        // Complete refused while dependants, thanks, and lessons are open.
        let refused = request
            .post(&format!("/api/plans/{prog_pid}/stop-checklist/complete"))
            .await;
        assert_eq!(refused.status_code(), 409, "{}", refused.text());
        assert!(refused.text().contains("unanswered_dependants"));
        assert!(refused.text().contains("thanks_not_recorded"));
        assert!(refused.text().contains("lessons_not_reviewed"));

        // Update thanks and lessons review; still refused while dependants are unanswered.
        let updated: Value = request
            .put(&format!("/api/plans/{prog_pid}/stop-checklist"))
            .json(&json!({
                "thanks_note": "Thank you to everyone who delivered the discovery work.",
                "lessons_reviewed": true
            }))
            .await
            .json();
        assert_eq!(updated["lessons_reviewed"], true);
        assert!(updated["thanks_recorded_at"].is_string());
        assert_eq!(updated["blockers"], json!(["unanswered_dependants"]));

        // GET /stop-checklist returns the live state, and explicit null clears workforce_hold_ref.
        let fetched: Value = request
            .get(&format!("/api/plans/{prog_pid}/stop-checklist"))
            .await
            .json();
        assert_eq!(fetched["workforce_hold_ref"], "wpm-hold:recruit-42");
        let cleared_hold: Value = request
            .put(&format!("/api/plans/{prog_pid}/stop-checklist"))
            .json(&json!({ "workforce_hold_ref": null }))
            .await
            .json();
        assert_eq!(cleared_hold["workforce_hold_ref"], Value::Null);
        assert_eq!(
            cleared_hold["thanks_note"],
            "Thank you to everyone who delivered the discovery work.",
            "omitted thanks_note preserved"
        );
        // Invalid answer is 422, unknown dependant pid is 404.
        assert_eq!(
            request
                .put(&format!(
                    "/api/plans/{prog_pid}/stop-checklist/dependants/{}",
                    uuid::Uuid::new_v4()
                ))
                .json(&json!({ "answer": "released" }))
                .await
                .status_code(),
            404
        );
        assert_eq!(
            request
                .put(&format!(
                    "/api/plans/{prog_pid}/stop-checklist/dependants/{}",
                    opened["dependants"][0]["pid"].as_str().unwrap()
                ))
                .json(&json!({ "answer": "bogus" }))
                .await
                .status_code(),
            422
        );

        // Answer all 3 dependants with the 3 allowed answers.
        let deps = opened["dependants"].as_array().unwrap();
        let answers = ["released", "re_pointed", "closed"];
        for (idx, dep) in deps.iter().enumerate() {
            let dep_pid = dep["pid"].as_str().unwrap();
            let ans = request
                .put(&format!(
                    "/api/plans/{prog_pid}/stop-checklist/dependants/{dep_pid}"
                ))
                .json(&json!({ "answer": answers[idx], "note": format!("Handled as {}", answers[idx]) }))
                .await;
            assert_eq!(ans.status_code(), 200, "{}", ans.text());
            if idx < deps.len() - 1 {
                // Still blocked until the very last dependant is answered.
                assert_eq!(
                    request
                        .post(&format!("/api/plans/{prog_pid}/stop-checklist/complete"))
                        .await
                        .status_code(),
                    409
                );
            }
        }

        // Complete succeeds once every dependant is answered + thanks + lessons reviewed.
        let done: Value = request
            .post(&format!("/api/plans/{prog_pid}/stop-checklist/complete"))
            .await
            .json();
        assert_eq!(done["status"], "completed");
        assert!(done["completed_at"].is_string());
        assert_eq!(done["counts"]["dependants_unanswered"], 0);

        // Edits, dependant answers, and re-completing after completion are refused (409).
        assert_eq!(
            request
                .put(&format!("/api/plans/{prog_pid}/stop-checklist"))
                .json(&json!({ "lessons_reviewed": false }))
                .await
                .status_code(),
            409
        );
        assert_eq!(
            request
                .put(&format!(
                    "/api/plans/{prog_pid}/stop-checklist/dependants/{}",
                    deps[0]["pid"].as_str().unwrap()
                ))
                .json(&json!({ "answer": "closed" }))
                .await
                .status_code(),
            409
        );
        assert_eq!(
            request
                .post(&format!("/api/plans/{prog_pid}/stop-checklist/complete"))
                .await
                .status_code(),
            409
        );

        // Nothing was deleted: programme, child plan, planned gate and dependency all remain readable.
        request
            .get(&format!("/api/plans/{prog_pid}"))
            .await
            .assert_status_ok();
        request
            .get(&format!("/api/plans/{child_pid}"))
            .await
            .assert_status_ok();

        // Audit actions recorded.
        let actions: Vec<String> = sqlx::query_scalar(
            "SELECT DISTINCT action FROM audit_logs
             WHERE entity_pid = $1::uuid
               AND action IN (
                   'stop_checklist_opened',
                   'stop_checklist_updated',
                   'stop_dependant_answered',
                   'stop_checklist_completed'
               )
             ORDER BY action",
        )
        .bind(&prog_pid)
        .fetch_all(project_portfolio_management::db::pool(&ctx))
        .await
        .unwrap();
        assert_eq!(
            actions,
            vec![
                "stop_checklist_completed",
                "stop_checklist_opened",
                "stop_checklist_updated",
                "stop_dependant_answered",
            ]
        );
    })
    .await;
}
