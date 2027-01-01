//! Scheduled work is done when it is done (AU-138): a failure at any step leaves a status reminder, a scheduled
//! director pack, the weekly digest or a scheduled action to be tried again, a bounded number of times, and a pack the
//! schedule drafted is never issued without its review. The failures are made by triggers that refuse a write.
//!
//! `#[ignore]`d: needs PostgreSQL; run with `cargo test -- --ignored`.

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use project_portfolio_management::controllers::automation::sweep_due;
use project_portfolio_management::controllers::pack_rhythm;
use project_portfolio_management::controllers::status_updates::remind_due;
use project_portfolio_management::datetime::{Duration, Timestamp};
use project_portfolio_management::db;
use project_portfolio_management::scheduled_jobs::{Job, Ran, run_job};
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;

/// Runs statements that set the scene.
async fn sql(ctx: &axa::AppContext, text: &str) {
    sqlx::raw_sql(sqlx::AssertSqlSafe(text))
        .execute(db::pool(ctx))
        .await
        .unwrap_or_else(|e| panic!("{text}: {e}"));
}

/// Makes the database refuse `event` (`INSERT`, `UPDATE`) on `table` for the rows `condition` names.
async fn refuse(ctx: &axa::AppContext, event: &str, table: &str, condition: &str) {
    sql(
        ctx,
        &format!(
            "CREATE OR REPLACE FUNCTION au138_refuse() RETURNS trigger LANGUAGE plpgsql AS
               $$ BEGIN RAISE EXCEPTION 'au138'; END $$;
             CREATE TRIGGER au138 BEFORE {event} ON {table} FOR EACH ROW WHEN ({condition})
               EXECUTE FUNCTION au138_refuse();"
        ),
    )
    .await;
}

/// Lets the writes to `table` through again.
async fn allow(ctx: &axa::AppContext, table: &str) {
    sql(ctx, &format!("DROP TRIGGER au138 ON {table}")).await;
}

/// Lets the time until the next attempt pass.
async fn wait(ctx: &axa::AppContext) {
    sql(
        ctx,
        "UPDATE work_attempts SET next_attempt_at = now() - interval '1 second'",
    )
    .await;
}

/// One text column of one row.
async fn text(ctx: &axa::AppContext, query: &str) -> String {
    sqlx::query_scalar(sqlx::AssertSqlSafe(query))
        .fetch_one(db::pool(ctx))
        .await
        .unwrap_or_else(|e| panic!("{query}: {e}"))
}

/// One count.
async fn count(ctx: &axa::AppContext, query: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(query))
        .fetch_one(db::pool(ctx))
        .await
        .unwrap_or_else(|e| panic!("{query}: {e}"))
}

/// A person with a webhook, so that a notification to them also writes a delivery.
async fn person_with_a_sink(ctx: &axa::AppContext) -> String {
    let who = Uuid::new_v4();
    sql(
        ctx,
        &format!(
            "INSERT INTO notification_sinks (pid, sub, kind, destination, settings, enabled)
             VALUES ('{}', '{who}', 'webhook', 'https://hooks.example.com/x', '{{}}', true)",
            Uuid::new_v4()
        ),
    )
    .await;
    format!("person:{who}")
}

/// The writes a notification with its audit row makes, each of which can fail.
const STEPS: [(&str, &str); 3] = [
    ("notifications", "true"),
    ("sink_deliveries", "true"),
    (
        "audit_logs",
        "NEW.action IN ('scheduled_action_fired', 'status_update_reminded')",
    ),
];

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_scheduled_action_that_fails_is_tried_again_and_then_given_up_on() {
    super::isolate_search_index();
    request::<App, _, _>(|_request, ctx| async move {
        let who = person_with_a_sink(&ctx).await;
        let add = || {
            let pid = Uuid::new_v4();
            let statement = format!(
                "INSERT INTO scheduled_actions (pid, subject_kind, subject_pid, action_kind, payload, due_at)
                 VALUES ('{pid}', 'plan', '{pid}', 'notify', '{{\"recipient_ref\": \"{who}\"}}', now() - interval '1 hour')"
            );
            (pid, statement)
        };
        for (table, condition) in STEPS {
            let (pid, statement) = add();
            sql(&ctx, &statement).await;
            let status = format!("SELECT status FROM scheduled_actions WHERE pid = '{pid}'");
            let told = format!("SELECT count(*) FROM notifications WHERE subject_pid = '{pid}'");
            refuse(&ctx, "INSERT", table, condition).await;
            assert_eq!(sweep_due(&ctx).await.unwrap(), (0, 0, false), "{table}");
            allow(&ctx, table).await;
            assert_eq!(text(&ctx, &status).await, "pending", "{table}: still to be done");
            assert_eq!(count(&ctx, &told).await, 0, "{table}: nothing half done");
            assert_eq!(sweep_due(&ctx).await.unwrap(), (0, 0, false), "not before its next attempt");
            wait(&ctx).await;
            assert_eq!(sweep_due(&ctx).await.unwrap(), (1, 0, false), "{table}");
            assert_eq!(text(&ctx, &status).await, "fired");
            assert_eq!(count(&ctx, &told).await, 1, "{table}: told once");
        }

        // A failure that stays: five attempts, then it is closed and says why. A crash counts as an attempt.
        for crashed in [false, true] {
            let (pid, statement) = add();
            sql(&ctx, &statement).await;
            refuse(&ctx, "INSERT", "notifications", "true").await;
            for attempt in 1..=4 {
                assert_eq!(sweep_due(&ctx).await.unwrap(), (0, 0, false), "attempt {attempt}");
                wait(&ctx).await;
            }
            if crashed {
                // As if the fifth had been claimed and its process had stopped.
                sql(&ctx, "UPDATE work_attempts SET attempts = 5").await;
            }
            assert_eq!(sweep_due(&ctx).await.unwrap(), (1, 0, false), "the last attempt closes it");
            allow(&ctx, "notifications").await;
            assert_eq!(text(&ctx, &format!("SELECT status FROM scheduled_actions WHERE pid = '{pid}'")).await, "fired");
            let outcome = text(&ctx, &format!("SELECT outcome FROM scheduled_actions WHERE pid = '{pid}'")).await;
            assert!(outcome.starts_with("failed:"), "{outcome}");
            assert_eq!(sweep_due(&ctx).await.unwrap(), (0, 0, false));
        }
        assert_eq!(count(&ctx, "SELECT count(*) FROM work_attempts").await, 0, "nothing is left behind");
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_status_reminder_that_fails_is_tried_again_and_then_given_up_on() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        for (n, (table, condition)) in STEPS.into_iter().enumerate() {
            let who = person_with_a_sink(&ctx).await;
            let plan: serde_json::Value = request
                .post("/api/plans?force=true")
                .json(&json!({ "kind": "Project", "name": format!("Reminded {n}") }))
                .await
                .json();
            let p = plan["pid"].as_str().unwrap().to_string();
            sql(
                &ctx,
                &format!(
                    "INSERT INTO plan_status_cadences (plan_pid, cadence_days, set_on, set_by)
                     VALUES ('{p}', 7, current_date - 10, '{}')",
                    who.trim_start_matches("person:")
                ),
            )
            .await;
            let told = format!("SELECT count(*) FROM notifications WHERE subject_pid = '{p}'");
            refuse(&ctx, "INSERT", table, condition).await;
            let failed = remind_due(&ctx).await;
            allow(&ctx, table).await;
            assert_eq!(count(&ctx, &told).await, 0, "{table}");
            assert_eq!(
                count(&ctx, &format!("SELECT count(*) FROM plan_status_cadences WHERE plan_pid = '{p}' AND reminded_for IS NULL")).await,
                1,
                "{table}: still to be done"
            );
            let failed = failed.unwrap();
            assert_eq!((failed.sent, failed.failed), (0, 1), "{table}");
            wait(&ctx).await;
            if n < 2 {
                assert_eq!(remind_due(&ctx).await.unwrap().sent, 1, "{table}");
                assert_eq!(count(&ctx, &told).await, 1);
                assert_eq!(remind_due(&ctx).await.unwrap().sent, 0, "once for the due date");
                continue;
            }
            // The last one keeps failing: four attempts more, and no more reminders for this due date.
            refuse(&ctx, "INSERT", "notifications", "true").await;
            for _ in 2..=5 {
                assert_eq!(remind_due(&ctx).await.unwrap().failed, 1);
                sql(&ctx, "UPDATE work_attempts SET next_attempt_at = now() - interval '1 second'").await;
            }
            allow(&ctx, "notifications").await;
            let after = remind_due(&ctx).await.unwrap();
            assert_eq!((after.sent, after.failed), (0, 0));
            assert_eq!(
                count(&ctx, &format!("SELECT count(*) FROM audit_logs WHERE entity_pid = '{p}' AND action = 'status_update_reminder_failed'")).await,
                1
            );
        }
        assert_eq!(count(&ctx, "SELECT count(*) FROM work_attempts").await, 0);
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_scheduled_pack_that_fails_is_tried_again_and_never_loses_its_review() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let today = project_portfolio_management::tz::deployment_today();
        sql(
            &ctx,
            &format!(
                "INSERT INTO director_pack_schedules (pid, audience, day_of_month, next_run_date, enabled)
                 VALUES ('{}', 'board', 5, current_date - 1, true)",
                Uuid::new_v4()
            ),
        )
        .await;
        let due = "SELECT count(*) FROM director_pack_schedules WHERE next_run_date < current_date";
        let open = "SELECT count(*) FROM director_packs WHERE origin = 'manual'";

        // The draft, its audit row, or a later change to it (what a stop between two writes would leave out) fails.
        for (event, table, condition) in [
            ("INSERT", "director_packs", "true"),
            ("INSERT", "audit_logs", "NEW.action = 'director_pack_drafted_by_schedule'"),
        ] {
            refuse(&ctx, event, table, condition).await;
            let swept = pack_rhythm::run_due(&ctx, today).await.unwrap();
            allow(&ctx, table).await;
            assert_eq!(count(&ctx, due).await, 1, "{table}: still due");
            assert_eq!((swept.drafted.len(), swept.failed), (0, 1), "{table}");
            assert_eq!(count(&ctx, "SELECT count(*) FROM director_packs").await, 0, "{table}");
            let said = text(&ctx, "SELECT last_result FROM director_pack_schedules").await;
            assert!(said.starts_with("failed ") && said.ends_with("it will be tried again"), "{said}");
            assert_eq!(pack_rhythm::run_due(&ctx, today).await.unwrap().failed, 0, "not before its next attempt");
            wait(&ctx).await;
        }
        refuse(&ctx, "UPDATE", "director_packs", "true").await;
        let swept = pack_rhythm::run_due(&ctx, today).await.unwrap();
        allow(&ctx, "director_packs").await;
        assert_eq!(count(&ctx, open).await, 0, "a pack the schedule drafted says so from its first moment");
        assert_eq!(swept.drafted.len(), 1);
        assert_eq!(count(&ctx, due).await, 0);
        let pid = swept.drafted[0];
        request
            .post(&format!("/api/director-packs/{pid}/issue"))
            .await
            .assert_status(axum::http::StatusCode::CONFLICT);
        let direct = sqlx::query(
            "UPDATE director_packs SET status = 'issued', issued_by = 'x', issued_at = now() WHERE pid = $1",
        )
        .bind(pid)
        .execute(db::pool(&ctx))
        .await;
        assert!(direct.is_err(), "the database refuses it too");
        request.post(&format!("/api/director-packs/{pid}/review")).await.assert_status_ok();
        request.post(&format!("/api/director-packs/{pid}/issue")).await.assert_status_ok();

        // A failure that stays: five attempts, and the schedule moves on to its next month and says so.
        sql(&ctx, "UPDATE director_pack_schedules SET audience = 'executive', next_run_date = current_date - 1").await;
        refuse(&ctx, "INSERT", "director_packs", "true").await;
        for _ in 1..=5 {
            assert_eq!(count(&ctx, due).await, 1);
            assert_eq!(pack_rhythm::run_due(&ctx, today).await.unwrap().failed, 1);
            wait(&ctx).await;
        }
        allow(&ctx, "director_packs").await;
        assert_eq!(count(&ctx, due).await, 0, "given up on");
        let said = text(&ctx, "SELECT last_result FROM director_pack_schedules").await;
        assert!(said.ends_with("given up after 5 attempts"), "{said}");
        assert_eq!(count(&ctx, "SELECT count(*) FROM work_attempts").await, 0);
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_weekly_digest_that_fails_is_tried_again_within_the_week_a_bounded_number_of_times() {
    super::isolate_search_index();
    request::<App, _, _>(|_request, ctx| async move {
        let (one, two) = (person_with_a_sink(&ctx).await, person_with_a_sink(&ctx).await);
        // SAFETY: serial test; the setting is removed below.
        unsafe {
            std::env::set_var(
                "PROJECT_PORTFOLIO_MANAGEMENT_DIGEST_RECIPIENTS",
                format!("{one},{two}"),
            );
        }
        let told = "SELECT count(*) FROM notifications WHERE kind = 'exceptions_digest'";
        let start = Timestamp::now();
        let at = |minutes: i32| start.checked_add_signed(Duration::minutes(minutes)).unwrap();

        // One person's delivery fails: the other has theirs, and the next run sends only what is missing.
        refuse(&ctx, "INSERT", "sink_deliveries", "true").await;
        assert!(matches!(run_job(&ctx, Job::ExceptionsDigest, at(0)).await.unwrap(), Ran::Failed(_)));
        allow(&ctx, "sink_deliveries").await;
        assert_eq!(count(&ctx, told).await, 0, "a digest whose delivery failed is not marked as had");
        refuse(&ctx, "INSERT", "notifications", &format!("NEW.recipient_ref = '{one}'")).await;
        assert_eq!(run_job(&ctx, Job::ExceptionsDigest, at(0)).await.unwrap(), Ran::Skipped, "not at once");
        assert!(matches!(run_job(&ctx, Job::ExceptionsDigest, at(2)).await.unwrap(), Ran::Failed(_)));
        assert_eq!(count(&ctx, told).await, 1, "the other person has theirs");
        allow(&ctx, "notifications").await;
        assert_eq!(
            run_job(&ctx, Job::ExceptionsDigest, at(10)).await.unwrap(),
            Ran::Ok("1 sent, 1 already had it".to_string())
        );
        assert_eq!(count(&ctx, told).await, 2);
        assert_eq!(run_job(&ctx, Job::ExceptionsDigest, at(1_000)).await.unwrap(), Ran::Skipped, "done for the week");

        // A failure that stays: five runs in the week, then none until the week is over.
        sql(&ctx, "DELETE FROM scheduled_job_runs; DELETE FROM notifications").await;
        refuse(&ctx, "INSERT", "notifications", "true").await;
        let mut runs = 0;
        for minutes in (0..10_000).step_by(400) {
            if run_job(&ctx, Job::ExceptionsDigest, at(minutes)).await.unwrap() != Ran::Skipped {
                runs += 1;
            }
        }
        allow(&ctx, "notifications").await;
        assert_eq!(runs, 5);
        assert!(matches!(run_job(&ctx, Job::ExceptionsDigest, at(7 * 24 * 60 + 1)).await.unwrap(), Ran::Ok(_)));

        // A run whose process stopped is not waited for all week, and is not run beside at once.
        sql(&ctx, "DELETE FROM scheduled_job_runs; DELETE FROM notifications").await;
        sqlx::query("INSERT INTO scheduled_job_runs (pid, job, started_at) VALUES ($1, 'exceptions_digest', $2)")
            .bind(Uuid::new_v4())
            .bind(start)
            .execute(db::pool(&ctx))
            .await
            .unwrap();
        assert_eq!(run_job(&ctx, Job::ExceptionsDigest, at(60)).await.unwrap(), Ran::Skipped);
        assert!(matches!(run_job(&ctx, Job::ExceptionsDigest, at(6 * 60 + 1)).await.unwrap(), Ran::Ok(_)));

        // The first run is on a Sunday, five minutes before midnight, and one person's fails. The run that tries it again on
        // Monday is still for the week that ended: the other person, who has it, gets no second one.
        sql(&ctx, "DELETE FROM scheduled_job_runs; DELETE FROM notifications").await;
        let today = project_portfolio_management::tz::deployment_today();
        let monday = today.minus_days(i64::from(today.weekday().num_days_from_monday())).unwrap();
        let sunday = monday.and_hms_opt(0, 0, 0).unwrap().and_utc();
        let sunday = sunday.checked_sub_signed(Duration::minutes(5)).unwrap();
        refuse(&ctx, "INSERT", "notifications", &format!("NEW.recipient_ref = '{one}'")).await;
        assert!(matches!(run_job(&ctx, Job::ExceptionsDigest, sunday).await.unwrap(), Ran::Failed(_)));
        allow(&ctx, "notifications").await;
        sqlx::query("UPDATE notifications SET created_at = $1").bind(sunday).execute(db::pool(&ctx)).await.unwrap();
        let again = sunday.checked_add_signed(Duration::minutes(10)).unwrap();
        assert_eq!(
            run_job(&ctx, Job::ExceptionsDigest, again).await.unwrap(),
            Ran::Ok("1 sent, 1 already had it".to_string())
        );
        // SAFETY: serial test.
        unsafe { std::env::remove_var("PROJECT_PORTFOLIO_MANAGEMENT_DIGEST_RECIPIENTS") };
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL)"]
async fn breach_notice_and_marker_commit_once_together() {
    use project_portfolio_management::tasks::exception_breaches::run_once;
    super::isolate_search_index();
    request::<App, _, _>(|_request, ctx| async move {
        let who = person_with_a_sink(&ctx).await;
        let opted_out = Uuid::new_v4();
        sqlx::query("INSERT INTO notification_prefs (pid, sub, kind, channel, enabled, digest)
            VALUES (gen_random_uuid(), $1, 'delivery_exception_breach', 'in_app', false, 'instant')")
            .bind(opted_out.to_string()).execute(db::pool(&ctx)).await.unwrap();
        let seed = async |owner: Option<String>| {
            sqlx::query("INSERT INTO delivery_exceptions
                (pid, plan_pid, status, opened_at, opened_value, worst_value, worsened_count, owner_ref)
                VALUES (gen_random_uuid(), gen_random_uuid(), 'open', now() - interval '49 hours', 'red', 'red', 0, $1)")
                .bind(owner).execute(db::pool(&ctx)).await.unwrap();
        };
        seed(None).await;
        seed(Some("person:unknown".to_string())).await;
        seed(Some(format!("person:{opted_out}"))).await;
        let now = Timestamp::now();
        assert_eq!(run_once(&ctx, now).await.unwrap(), 0);
        seed(Some(who)).await;
        let rows = async || (
            count(&ctx, "SELECT COUNT(*) FROM notifications WHERE kind = 'delivery_exception_breach'").await,
            count(&ctx, "SELECT COUNT(*) FROM sink_deliveries").await,
            count(&ctx, "SELECT COUNT(*) FROM delivery_exceptions WHERE breach_notified_at IS NOT NULL").await,
        );
        for (event, table) in [("INSERT", "sink_deliveries"), ("UPDATE", "delivery_exceptions")] {
            refuse(&ctx, event, table, "true").await;
            let failed = run_once(&ctx, now).await;
            allow(&ctx, table).await;
            assert!(failed.is_err());
            assert_eq!(rows().await, (0,0,0));
        }
        let other = App::context(ctx.environment.clone(), (*ctx.config).clone()).await.unwrap();
        let (a,b) = tokio::join!(run_once(&ctx, now), run_once(&other, now));
        assert_eq!(a.unwrap() + b.unwrap(), 1);
        assert_eq!(run_once(&ctx, now).await.unwrap(), 0);
        assert_eq!(rows().await, (1,1,1));
    }).await;
}
