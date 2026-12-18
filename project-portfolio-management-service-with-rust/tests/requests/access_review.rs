//! The access review (RG-9): standing grants only, longest unreviewed first, flagged by age in calendar days,
//! filtered by plan, and available as a spreadsheet.
//!
//! `#[ignore]`d: needs PostgreSQL; run with `cargo test -- --ignored`.

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use project_portfolio_management::db;
use serde_json::{Value, json};
use serial_test::serial;

const ADA: &str = "person:3f2c6b7e-0000-4000-8000-00000000000a";
const BOB: &str = "person:3f2c6b7e-0000-4000-8000-00000000000b";

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn the_review_lists_only_standing_grants_oldest_first() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let plan: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Apollo" }))
            .await
            .json();
        let p = plan["pid"].as_str().unwrap().to_string();
        let record = |person: &str, access: &str, action: &str, on: &str| {
            json!({ "person_ref": person, "access": access, "action": action,
                    "recorded_on": on, "note": "=SUM(1)" })
        };
        for body in [
            record(ADA, "repo write", "granted", "2025-01-10"),
            record(BOB, "repo write", "granted", "2026-10-01"),
            record(BOB, "wiki editor", "granted", "2025-06-01"),
            record(BOB, "wiki editor", "revoked", "2026-02-01"),
        ] {
            request
                .post(&format!("/api/plans/{p}/access-records"))
                .json(&body)
                .await
                .assert_status_ok();
        }

        let review: Value = request
            .get(&format!("/api/access-review?plan={p}"))
            .await
            .json();
        assert_eq!(review["standing"], 2, "{review}");
        assert_eq!(review["review_due"], 1);
        let grants = review["grants"].as_array().unwrap();
        assert_eq!(grants[0]["person_ref"], ADA, "oldest first");
        assert_eq!(grants[0]["review_due"], true);
        assert!(grants[0]["age_calendar_days"].as_i64().unwrap() > 365);
        assert_eq!(grants[1]["person_ref"], BOB);
        assert_eq!(grants[1]["review_due"], false);

        // A stricter threshold flags both.
        let strict: Value = request
            .get(&format!("/api/access-review?plan={p}&older_than_days=0"))
            .await
            .json();
        assert_eq!(strict["review_due"], 2);

        // The spreadsheet defuses a formula and leaves a decision column.
        let csv = request
            .get(&format!("/api/access-review?plan={p}&format=csv"))
            .await;
        csv.assert_status_ok();
        let text = csv.text();
        assert!(text.starts_with("plan_pid,person_ref,access,"), "{text}");
        assert!(text.contains("decision (keep/revoke)"));
        assert!(text.contains("'=SUM(1)"), "formula not defused: {text}");
        assert!(!text.contains(",=SUM(1)"));

        // Bad parameters are refused.
        assert_eq!(
            request
                .get("/api/access-review?older_than_days=-1")
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .get("/api/access-review?format=xml")
                .await
                .status_code(),
            422
        );
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_confirmation_resets_the_review_clock_and_only_a_standing_grant_can_be_confirmed() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let plan: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Gemini" }))
            .await
            .json();
        let p = plan["pid"].as_str().unwrap().to_string();
        for (person, action) in [(ADA, "granted"), (BOB, "granted"), (BOB, "revoked")] {
            request
                .post(&format!("/api/plans/{p}/access-records"))
                .json(&json!({ "person_ref": person, "access": "repo write", "action": action, "recorded_on": "2024-01-10" }))
                .await
                .assert_status_ok();
        }
        let review = || async {
            request
                .get(&format!("/api/access-review?plan={p}"))
                .await
                .json::<Value>()
        };
        let before = review().await;
        assert_eq!(before["review_due"], 1, "{before}");
        assert_eq!(before["grants"][0]["last_confirmed_on"], Value::Null);

        // A grant that was revoked cannot be confirmed; neither can one never recorded; a bad reference is refused.
        let confirm = |person: &str, access: &str| {
            request
                .post("/api/access-review/confirmations")
                .json(&json!({ "plan_pid": p, "person_ref": person, "access": access }))
        };
        assert_eq!(confirm(BOB, "repo write").await.status_code(), 409);
        assert_eq!(confirm(ADA, "wiki editor").await.status_code(), 409);
        assert_eq!(confirm("ada", "repo write").await.status_code(), 422);

        // Confirmed (access compared without case): no longer due, with who and when, and the grant's own age is unchanged.
        let ok = confirm(ADA, "Repo Write").await;
        ok.assert_status_ok();
        let after = review().await;
        assert_eq!(after["review_due"], 0, "{after}");
        let grant = &after["grants"][0];
        assert_eq!(grant["review_age_calendar_days"], 0);
        assert!(grant["age_calendar_days"].as_i64().unwrap() > 365);
        assert_eq!(grant["last_confirmed_on"], ok.json::<Value>()["confirmed_on"]);
        assert_eq!(grant["last_confirmed_by"], "(authentication off)");

        // The spreadsheet carries the confirmation.
        let text = request
            .get(&format!("/api/access-review?plan={p}&format=csv"))
            .await
            .text();
        assert!(text.contains("last_confirmed_on,last_confirmed_by"), "{text}");

        // Every confirmation is audited.
        let audit: Value = request.get("/api/auditor/trail").await.json();
        assert!(audit.to_string().contains("access_confirmed"), "{audit}");
    })
    .await;
}

/// AG-26: a record says what happened, so it is never dated after today. An older row that is counts from the day it was
/// written, so it can be confirmed and revoked like any other.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn access_dated_after_today_is_refused_and_an_older_row_counts_from_the_day_it_was_written() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let plan: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Voskhod" }))
            .await
            .json();
        let p = plan["pid"].as_str().unwrap().to_string();
        let today = project_portfolio_management::tz::deployment_today();
        let tomorrow = today.succ_opt().unwrap();
        for action in ["granted", "revoked"] {
            for (on, status) in [(tomorrow, 422), (today, 200)] {
                let answer = request
                    .post(&format!("/api/plans/{p}/access-records"))
                    .json(&json!({ "person_ref": ADA, "access": "repo write", "action": action, "recorded_on": on.to_string() }))
                    .await;
                assert_eq!(answer.status_code(), status, "{action} on {on}: {}", answer.text());
            }
        }

        sqlx::query(
            "INSERT INTO access_records (pid, plan_pid, person_ref, access, action, recorded_on, created_at)
             VALUES (gen_random_uuid(), $1::uuid, $2, 'wiki editor', 'granted', $3, now() - interval '10 days')",
        )
        .bind(&p)
        .bind(BOB)
        .bind(tomorrow)
        .execute(db::pool(&ctx))
        .await
        .unwrap();
        let confirmed = request
            .post("/api/access-review/confirmations")
            .json(&json!({ "plan_pid": p, "person_ref": BOB, "access": "wiki editor" }))
            .await;
        confirmed.assert_status_ok();
        let review = || async {
            request
                .get(&format!("/api/access-review?plan={p}"))
                .await
                .json::<Value>()
        };
        let kept = review().await;
        assert_eq!(kept["standing"], 1, "{kept}");
        assert_eq!(kept["grants"][0]["last_confirmed_on"], today.to_string(), "{kept}");
        assert_eq!(kept["grants"][0]["age_calendar_days"], 10, "{kept}");
        // Dated after the day the grant was written, and before today.
        let since = today.checked_sub_days(project_portfolio_management::datetime::Days::new(5)).unwrap();
        request
            .post(&format!("/api/plans/{p}/access-records"))
            .json(&json!({ "person_ref": BOB, "access": "wiki editor", "action": "revoked", "recorded_on": since.to_string() }))
            .await
            .assert_status_ok();
        let gone = review().await;
        assert_eq!(gone["standing"], 0, "{gone}");
        let ledger: Value = request
            .get(&format!("/api/plans/{p}/access-records"))
            .await
            .json();
        assert_eq!(ledger["outstanding"], json!([]), "{ledger}");
    })
    .await;
}
