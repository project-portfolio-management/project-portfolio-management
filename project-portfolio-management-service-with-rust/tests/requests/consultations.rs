//! Consultation records on a plan: "what we heard, what we decided" (OF-11).

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use serde_json::{Value, json};
use serial_test::serial;

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn consultations_enforce_theme_answers_before_close_and_mask_small_groups() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let plan_a: Value = request
            .post("/api/plans")
            .json(&json!({ "name": "Service redesign" }))
            .await
            .json();
        let pid_a = plan_a["pid"].as_str().unwrap().to_string();
        let plan_b: Value = request
            .post("/api/plans")
            .json(&json!({ "name": "Unrelated plan" }))
            .await
            .json();
        let pid_b = plan_b["pid"].as_str().unwrap().to_string();

        // Validation errors on create.
        assert_eq!(
            request
                .post(&format!("/api/plans/{pid_a}/consultations"))
                .json(&json!({ "question": "   " }))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .post(&format!("/api/plans/{pid_a}/consultations"))
                .json(&json!({
                    "question": "Valid?",
                    "groups": [{ "group": "Team", "asked_count": -1 }]
                }))
                .await
                .status_code(),
            422
        );

        // Open a consultation with one group >= 5 and one small group (< 5) -> FR-36 masks small group and total.
        let created: Value = request
            .post(&format!("/api/plans/{pid_a}/consultations"))
            .json(&json!({
                "question": "How should we stage the rollout?",
                "groups": [
                    { "group": "Frontline staff", "asked_count": 14 },
                    { "group": "Specialist team", "asked_count": 3 }
                ],
                "themes": ["Training window is too short", "Keep existing shortcut keys"]
            }))
            .await
            .json();
        let c_pid = created["pid"].as_str().unwrap().to_string();
        assert_eq!(created["status"], "open");
        assert_eq!(created["ready_to_close"], false);
        assert_eq!(created["counts"]["themes_total"], 2);
        assert_eq!(created["counts"]["themes_unanswered"], 2);
        assert_eq!(created["groups_summary"]["suppressed_groups"], 1);
        assert_eq!(
            created["groups_summary"]["total_asked"],
            Value::Null,
            "FR-36: total withheld when any group is suppressed"
        );
        assert_eq!(created["groups_summary"]["groups"][0]["asked_count"], 14);
        assert_eq!(created["groups_summary"]["groups"][0]["suppressed"], false);
        assert_eq!(
            created["groups_summary"]["groups"][1]["asked_count"],
            Value::Null
        );
        assert_eq!(created["groups_summary"]["groups"][1]["suppressed"], true);

        // Cross-plan read is 404; own-plan GET returns the consultation with masked groups.
        assert_eq!(
            request
                .get(&format!("/api/plans/{pid_b}/consultations/{c_pid}"))
                .await
                .status_code(),
            404
        );
        let fetched: Value = request
            .get(&format!("/api/plans/{pid_a}/consultations/{c_pid}"))
            .await
            .json();
        assert_eq!(fetched["pid"], c_pid);
        assert_eq!(fetched["groups_summary"]["total_asked"], Value::Null);
        assert_eq!(fetched["groups_summary"]["groups"][1]["suppressed"], true);

        // Blank theme on create is 422, unknown theme pid on answer is 404.
        assert_eq!(
            request
                .post(&format!("/api/plans/{pid_a}/consultations"))
                .json(&json!({ "question": "Any themes?", "themes": ["   "] }))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .put(&format!(
                    "/api/plans/{pid_a}/consultations/{c_pid}/themes/{}",
                    uuid::Uuid::new_v4()
                ))
                .json(&json!({ "answer": "still_open" }))
                .await
                .status_code(),
            404
        );

        // Add a third theme while open.
        let added: Value = request
            .post(&format!("/api/plans/{pid_a}/consultations/{c_pid}/themes"))
            .json(&json!({ "theme": "Provide offline fallback" }))
            .await
            .json();
        let t3_pid = added["pid"].as_str().unwrap().to_string();
        let t1_pid = created["themes"][0]["pid"].as_str().unwrap().to_string();
        let t2_pid = created["themes"][1]["pid"].as_str().unwrap().to_string();

        // Closing while themes are unanswered is refused (409).
        let refused = request
            .post(&format!("/api/plans/{pid_a}/consultations/{c_pid}/close"))
            .await;
        assert_eq!(refused.status_code(), 409, "{}", refused.text());

        // `not_changed_because` requires `detail` (422 without it).
        assert_eq!(
            request
                .put(&format!(
                    "/api/plans/{pid_a}/consultations/{c_pid}/themes/{t2_pid}"
                ))
                .json(&json!({ "answer": "not_changed_because" }))
                .await
                .status_code(),
            422
        );

        // Answer all three themes with each allowed outcome.
        request
            .put(&format!(
                "/api/plans/{pid_a}/consultations/{c_pid}/themes/{t1_pid}"
            ))
            .json(&json!({
                "answer": "changed",
                "detail": "Extended training window from one week to three weeks"
            }))
            .await
            .assert_status_ok();
        request
            .put(&format!(
                "/api/plans/{pid_a}/consultations/{c_pid}/themes/{t2_pid}"
            ))
            .json(&json!({
                "answer": "not_changed_because",
                "detail": "Browser accessibility rules reserve those keys"
            }))
            .await
            .assert_status_ok();
        // Still refused with 1 unanswered theme remaining.
        assert_eq!(
            request
                .post(&format!("/api/plans/{pid_a}/consultations/{c_pid}/close"))
                .await
                .status_code(),
            409
        );
        request
            .put(&format!(
                "/api/plans/{pid_a}/consultations/{c_pid}/themes/{t3_pid}"
            ))
            .json(&json!({
                "answer": "still_open",
                "detail": "Technical spike scheduled for next quarter"
            }))
            .await
            .assert_status_ok();

        // Close succeeds once every theme has an answer.
        let closed: Value = request
            .post(&format!("/api/plans/{pid_a}/consultations/{c_pid}/close"))
            .await
            .json();
        assert_eq!(closed["status"], "closed");
        assert!(closed["closed_at"].is_string());
        assert_eq!(closed["counts"]["themes_unanswered"], 0);

        // Adding a theme, answering a theme, or closing again after close are all refused (409).
        assert_eq!(
            request
                .post(&format!("/api/plans/{pid_a}/consultations/{c_pid}/themes"))
                .json(&json!({ "theme": "Late theme" }))
                .await
                .status_code(),
            409
        );
        assert_eq!(
            request
                .put(&format!(
                    "/api/plans/{pid_a}/consultations/{c_pid}/themes/{t3_pid}"
                ))
                .json(&json!({ "answer": "changed" }))
                .await
                .status_code(),
            409
        );
        assert_eq!(
            request
                .post(&format!("/api/plans/{pid_a}/consultations/{c_pid}/close"))
                .await
                .status_code(),
            409
        );

        // Second consultation where all groups >= 5 publishes total_asked cleanly.
        let large: Value = request
            .post(&format!("/api/plans/{pid_a}/consultations"))
            .json(&json!({
                "question": "Preferred support hours?",
                "groups": [
                    { "group": "North", "asked_count": 6 },
                    { "group": "South", "asked_count": 9 }
                ]
            }))
            .await
            .json();
        assert_eq!(large["groups_summary"]["suppressed_groups"], 0);
        assert_eq!(large["groups_summary"]["total_asked"], 15);

        let listed: Value = request
            .get(&format!("/api/plans/{pid_a}/consultations"))
            .await
            .json();
        assert_eq!(listed["total"], 2);
        assert_eq!(listed["truncated"], false);
        assert_eq!(
            listed["consultations"][0]["groups_summary"]["total_asked"],
            Value::Null
        );
        assert_eq!(
            listed["consultations"][1]["groups_summary"]["total_asked"],
            15
        );

        // Empty groups list returns total_asked: null (OF-P2: unknown is never zero).
        let no_groups: Value = request
            .post(&format!("/api/plans/{pid_a}/consultations"))
            .json(&json!({ "question": "Open call?" }))
            .await
            .json();
        assert_eq!(no_groups["groups_summary"]["total_asked"], Value::Null);

        // DB immutability triggers block direct SQL insert/update/delete on closed consultation/themes.
        let pool = project_portfolio_management::db::pool(&ctx);
        assert!(
            sqlx::query(
                "INSERT INTO consultation_themes (pid, consultation_pid, plan_pid, theme)
                 VALUES (gen_random_uuid(), $1::uuid, $2::uuid, 'Sneak theme')"
            )
            .bind(&c_pid)
            .bind(&pid_a)
            .execute(pool)
            .await
            .is_err(),
            "DB trigger must block inserting a theme into a closed consultation"
        );
        assert!(
            sqlx::query("DELETE FROM consultations WHERE pid = $1::uuid")
                .bind(&c_pid)
                .execute(pool)
                .await
                .is_err(),
            "DB trigger must block deleting a closed consultation"
        );

        // Verify all four audit actions were written.
        let actions: Vec<String> = sqlx::query_scalar(
            "SELECT DISTINCT action FROM audit_logs
             WHERE entity_pid = $1::uuid
               AND action IN (
                   'consultation_opened',
                   'consultation_theme_added',
                   'consultation_theme_answered',
                   'consultation_closed'
               )
             ORDER BY action",
        )
        .bind(&pid_a)
        .fetch_all(project_portfolio_management::db::pool(&ctx))
        .await
        .unwrap();
        assert_eq!(
            actions,
            vec![
                "consultation_closed",
                "consultation_opened",
                "consultation_theme_added",
                "consultation_theme_answered",
            ]
        );
    })
    .await;
}
