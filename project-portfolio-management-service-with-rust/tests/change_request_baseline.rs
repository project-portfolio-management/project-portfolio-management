//! The baseline taken for a change request (AU-23): the baseline, its link and the audit rows commit together, and a
//! request gets one baseline however many callers ask at once.
//!
//! Its **own process** (`own_process!`): it sets a pool of more than one connection.
//!
//! `#[ignore]`d — needs PostgreSQL via `DB_URL`. Run with `cargo test --test main change_request_baseline:: -- --ignored`.

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use serde_json::{Value, json};

#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main change_request_baseline:: -- --ignored`"]
#[expect(clippy::too_many_lines)] // one story: a refused link, two callers, then two plain baselines
async fn a_change_request_gets_one_baseline_linked_or_none() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read this variable yet.
    unsafe { std::env::set_var("DB_MAX_CONNECTIONS", "8") };
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let plan: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "One baseline" }))
            .await
            .json();
        let p = plan["pid"].as_str().expect("pid").to_string();
        request
            .post(&format!("/api/plans/{p}/tasks"))
            .json(&json!({ "title": "A", "duration_days": 3, "start_date": "2026-11-02" }))
            .await
            .assert_status_ok();
        let base = format!("/api/plans/{p}/change-requests");
        let cr: Value = request
            .post(&base)
            .json(&json!({ "title": "Re-plan", "description": "d", "reason": "r" }))
            .await
            .json();
        let c = cr["pid"].as_str().expect("cr").to_string();
        let one = format!("{base}/{c}");
        request
            .post(&format!("{one}/submit"))
            .json(&json!({ "approver_ref": "person:3f2c6b7e-0000-4000-8000-0000000000b1" }))
            .await
            .assert_status_ok();
        request
            .post(&format!("{one}/decision"))
            .json(&json!({ "decision": "approve", "reason": "Agreed by the board" }))
            .await
            .assert_status_ok();
        let baselines = || async {
            sqlx::query_scalar::<_, i64>(
                "SELECT COUNT(*) FROM schedule_baselines WHERE plan_pid = $1::uuid",
            )
            .bind(p.as_str())
            .fetch_one(db)
            .await
            .expect("count")
        };
        let (p_ref, c_ref) = (p.as_str(), c.as_str());
        let everywhere = |action: &'static str| async move {
            sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM audit_logs WHERE action = $1")
                .bind(action)
                .fetch_one(db)
                .await
                .expect("audits")
        };
        let audits = |action: &'static str| async move {
            sqlx::query_scalar::<_, i64>(
                "SELECT COUNT(*) FROM audit_logs a WHERE a.action = $1 AND a.entity_pid IN (
                     SELECT pid FROM schedule_baselines WHERE plan_pid = $2::uuid UNION SELECT $3::uuid)",
            )
            .bind(action)
            .bind(p_ref)
            .bind(c_ref)
            .fetch_one(db)
            .await
            .expect("audits")
        };
        let take = || async { request.post(&format!("{one}/baseline")).await.status_code().as_u16() };

        // The link cannot be written: no baseline is left behind.
        let taken_before = everywhere("schedule_baselined").await;
        sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
            "CREATE OR REPLACE FUNCTION au23_refuse() RETURNS trigger LANGUAGE plpgsql AS
               $$ BEGIN RAISE EXCEPTION 'au23'; END $$;
             CREATE TRIGGER au23_link BEFORE UPDATE ON change_requests FOR EACH ROW
               WHEN (NEW.pid = '{c}' AND NEW.baseline_pid IS NOT NULL) EXECUTE FUNCTION au23_refuse();"
        )))
        .execute(db)
        .await
        .expect("trigger");
        let failed = take().await;
        let left = baselines().await;
        sqlx::raw_sql("DROP TRIGGER au23_link ON change_requests")
            .execute(db)
            .await
            .expect("drop");
        assert_eq!((failed, left), (500, 0));
        assert_eq!(everywhere("schedule_baselined").await, taken_before, "nor its audit row");

        // Two callers at once, held at the request's row until both wait there.
        let mut holder = project_portfolio_management::db::begin(&ctx).await.expect("begin");
        sqlx::query("SELECT 1 FROM change_requests WHERE pid = $1::uuid FOR UPDATE")
            .bind(c.as_str())
            .execute(holder.conn())
            .await
            .expect("lock");
        // Counted outside the holder's transaction (the activity view is frozen inside one), for this database only.
        let waiting_for = |wanted: i64| async move {
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
            let mut waiting = 0_i64;
            while waiting < wanted && std::time::Instant::now() < deadline {
                waiting = sqlx::query_scalar(
                    "SELECT COUNT(*) FROM pg_stat_activity
                     WHERE datname = current_database() AND wait_event_type = 'Lock'",
                )
                .fetch_one(db)
                .await
                .expect("activity");
            }
            waiting
        };
        let release = async move {
            let waiting = waiting_for(2).await;
            holder.commit().await.expect("commit");
            waiting
        };
        let (waiting, a, b) = tokio::join!(release, take(), take());
        assert_eq!(waiting, 2, "both callers wait");
        let mut answers = [a, b];
        answers.sort_unstable();
        assert_eq!(answers, [200, 409]);
        assert_eq!(baselines().await, 1);
        let linked: bool = sqlx::query_scalar(
            "SELECT baseline_pid = (SELECT pid FROM schedule_baselines WHERE plan_pid = $2::uuid)
             FROM change_requests WHERE pid = $1::uuid",
        )
        .bind(c.as_str())
        .bind(p.as_str())
        .fetch_one(db)
        .await
        .expect("link");
        assert!(linked, "the one baseline is the one linked");
        assert_eq!(
            (audits("schedule_baselined").await, audits("change_request_baselined").await),
            (1, 1)
        );

        // Two plain baselines at once take their turn on the plan's lock and get two versions.
        let mut holder = project_portfolio_management::db::begin(&ctx).await.expect("begin");
        sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
            .bind(format!("schedule_baseline:{p}"))
            .execute(holder.conn())
            .await
            .expect("lock");
        let unprompted = || async {
            request
                .post(&format!("/api/plans/{p}/schedule-baselines"))
                .json(&json!({ "reason": "again" }))
                .await
                .status_code()
                .as_u16()
        };
        let release = async move {
            let waiting = waiting_for(2).await;
            holder.commit().await.expect("commit");
            waiting
        };
        let (waiting, a, b) = tokio::join!(release, unprompted(), unprompted());
        assert_eq!((waiting, a, b), (2, 200, 200));
        assert_eq!(baselines().await, 3);
    })
    .await;
}
