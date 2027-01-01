//! The jobs the service schedules for itself (NC-5): two schedulers racing for a job give one run, a run is
//! recorded and counted, and with no job enabled nothing runs.
//!
//! `#[ignore]`d: needs PostgreSQL; run with `cargo test -- --ignored`.

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use project_portfolio_management::models::_entities::scheduled_job_runs;
use project_portfolio_management::scheduled_jobs::{Job, Ran, run_enabled, run_job};
use serde_json::{Value, json};
use serial_test::serial;

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn two_schedulers_run_a_job_once_and_a_disabled_scheduler_runs_nothing() {
    super::isolate_search_index();
    request::<App, _, _>(|_request, ctx| async move {
        // Coverage runs the request suites in one process. Earlier jobs can already have counted.
        let metrics = project_portfolio_management::metrics::Metrics::global().unwrap();
        let before = metrics
            .scheduled_job_runs_total
            .with_label_values(&["exception_breaches", "ok"])
            .get();

        // Nothing is enabled in the environment, so the ticker's pass runs nothing.
        run_enabled(&ctx).await;
        assert_eq!(
            sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM scheduled_job_runs")
                .fetch_one(project_portfolio_management::db::pool(&ctx))
                .await
                .unwrap(),
            0
        );

        // Two schedulers reach for the same job at the same moment: one runs it, one is told it has run.
        let now = project_portfolio_management::datetime::Timestamp::now();
        let (a, b) = tokio::join!(
            run_job(&ctx, Job::ExceptionBreaches, now),
            run_job(&ctx, Job::ExceptionBreaches, now)
        );
        let (a, b) = (a.unwrap(), b.unwrap());
        let ran = [&a, &b].iter().filter(|r| matches!(r, Ran::Ok(_))).count();
        let skipped = [&a, &b]
            .iter()
            .filter(|r| matches!(r, Ran::Skipped))
            .count();
        assert_eq!((ran, skipped), (1, 1), "{a:?} {b:?}");

        let rows =
            sqlx::query_as::<_, scheduled_job_runs::Model>("SELECT * FROM scheduled_job_runs")
                .fetch_all(project_portfolio_management::db::pool(&ctx))
                .await
                .unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(
            (rows[0].job.as_str(), rows[0].outcome.as_str()),
            ("exception_breaches", "ok")
        );
        assert!(rows[0].finished_at.is_some());

        // Started and finished are both audited, as the scheduler.
        for action in ["scheduled_job_started", "scheduled_job_finished"] {
            let n = sqlx::query_scalar::<_, i64>(
                "SELECT COUNT(*) FROM audit_logs WHERE action = $1 AND entity_pid = $2",
            )
            .bind(action)
            .bind(rows[0].pid)
            .fetch_one(project_portfolio_management::db::pool(&ctx))
            .await
            .unwrap();
            assert_eq!(n, 1, "{action}");
        }

        // Exactly one success must reach the exported series, including in a shared process.
        let text = metrics.render().unwrap();
        let expected = format!(
            r#"scheduled_job_runs_total{{job="exception_breaches",outcome="ok"}} {}"#,
            before + 1
        );
        assert!(text.lines().any(|line| line == expected), "{text}");

        // Within its interval it does not run again; a different job is not held back by it.
        assert_eq!(
            run_job(&ctx, Job::ExceptionBreaches, now).await.unwrap(),
            Ran::Skipped
        );
        assert!(matches!(
            run_job(&ctx, Job::ThresholdSweep, now).await.unwrap(),
            Ran::Ok(_)
        ));
        // After the interval it runs again.
        let later = now
            .checked_add_signed(project_portfolio_management::datetime::Duration::minutes(
                Job::ExceptionBreaches.interval_minutes() + 1,
            ))
            .unwrap();
        assert!(matches!(
            run_job(&ctx, Job::ExceptionBreaches, later).await.unwrap(),
            Ran::Ok(_)
        ));
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// Exercise every opt-in maintenance job against an empty throwaway estate.
async fn z_every_scheduled_job_runs_once_and_an_empty_estate_refreshes_flow_metrics() {
    super::isolate_search_index();
    request::<App, _, _>(|_request, ctx| async move {
        let flow = project_portfolio_management::flow_metrics::refresh_once(&ctx)
            .await
            .expect("refresh an empty estate");
        assert!(flow.rows.is_empty());
        let first_epoch = project_portfolio_management::response_cache::epoch(&ctx).await;
        assert_eq!(
            project_portfolio_management::response_cache::epoch(&ctx).await,
            first_epoch
        );
        project_portfolio_management::response_cache::bump(&ctx).await;
        assert_ne!(
            project_portfolio_management::response_cache::epoch(&ctx).await,
            first_epoch
        );

        let now = project_portfolio_management::datetime::Timestamp::now();
        for &job in project_portfolio_management::scheduled_jobs::ALL {
            let first = run_job(&ctx, job, now).await.unwrap();
            assert!(matches!(first, Ran::Ok(_)), "{}: {first:?}", job.name());
            assert_eq!(
                run_job(&ctx, job, now).await.unwrap(),
                Ran::Skipped,
                "{} must not run twice inside its interval",
                job.name()
            );
        }
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn the_ticker_starts_only_when_configured_and_one_pass_runs_every_sweep() {
    use project_portfolio_management::scheduler::{spawn_with, sweep_once};
    super::isolate_search_index();
    request::<App, _, _>(|_request, ctx| async move {
        // Off when unset, blank, zero or junk; on for a positive number of minutes (the loop then sleeps first).
        assert!(!spawn_with(ctx.clone(), None));
        assert!(!spawn_with(ctx.clone(), Some("  ")));
        assert!(!spawn_with(ctx.clone(), Some("0")));
        assert!(!spawn_with(ctx.clone(), Some("hourly")));
        assert!(spawn_with(ctx.clone(), Some("60")));
        // One pass over a healthy database: every sweep runs and none fails, and a second pass is just as quiet.
        assert_eq!(sweep_once(&ctx).await, 0);
        assert_eq!(sweep_once(&ctx).await, 0);
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn flow_metrics_read_plans_with_tasks_and_count_a_column_over_its_limit() {
    use project_portfolio_management::flow_metrics::{refresh_scanning, refresh_with, spawn_every};
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let plan = |name: &'static str| {
            let request = &request;
            async move {
                let plan: serde_json::Value = request
                    .post("/api/plans?force=true")
                    .json(&serde_json::json!({ "kind": "Project", "name": name }))
                    .await
                    .json();
                plan["pid"].as_str().expect("pid").to_string()
            }
        };
        let busy = plan("Flow with tasks").await;
        let _empty = plan("Flow without tasks").await;
        for title in ["One", "Two", "Three"] {
            request
                .post(&format!("/api/plans/{busy}/tasks"))
                .json(&serde_json::json!({ "title": title }))
                .await
                .assert_status_success();
        }

        // With no limits, and with a cap of one on the column the three tasks sit in: both passes succeed and
        // read the same plans.
        let unlimited = refresh_with(&ctx, None).await.unwrap();
        let limits = std::collections::BTreeMap::from([("todo".to_string(), 1)]);
        let capped = refresh_with(&ctx, Some(&limits)).await.unwrap();
        assert_eq!(unlimited.suppressed_plans, capped.suppressed_plans);
        assert_eq!(unlimited.rows.len(), capped.rows.len());

        // AU-35: a pass that cannot reach every plan with tasks says how many it left out, and plans without tasks do
        // not use up its limit.
        assert_eq!(unlimited.unscanned_plans, 0);
        let second = plan("Flow with tasks, again").await;
        request
            .post(&format!("/api/plans/{second}/tasks"))
            .json(&serde_json::json!({ "title": "One" }))
            .await
            .assert_status_success();
        let all = refresh_scanning(&ctx, None, 10_000).await.unwrap();
        assert_eq!(all.unscanned_plans, 0);
        let one = refresh_scanning(&ctx, None, 1).await.unwrap();
        let with_tasks: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM plans p WHERE p.deleted_at IS NULL
             AND EXISTS (SELECT 1 FROM tasks t WHERE t.plan_pid = p.pid AND t.deleted_at IS NULL)",
        )
        .fetch_one(project_portfolio_management::db::pool(&ctx))
        .await
        .unwrap();
        assert!(with_tasks >= 2);
        assert_eq!(
            one.unscanned_plans,
            usize::try_from(with_tasks - 1).unwrap()
        );

        // The loop refreshes at once on start, then every period.
        let ticking = spawn_every(&ctx, std::time::Duration::from_millis(20));
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        assert!(!ticking.is_finished(), "the loop keeps running");
        ticking.abort();
    })
    .await;
}

/// AU-171: a programme with more budget lines beneath it than one cost simulation takes is not computed, and says so; the
/// thresholds after it are still checked, by the endpoint and by the scheduled job.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_threshold_too_large_to_simulate_does_not_stop_the_sweep() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let programme = |name: &'static str| {
            let request = &request;
            async move {
                let plan: Value = request
                    .post("/api/plans?force=true")
                    .json(&json!({ "kind": "Program", "name": name }))
                    .await
                    .json();
                let p = plan["pid"].as_str().unwrap().to_string();
                request
                    .post(&format!("/api/plans/{p}/budget-lines"))
                    .json(&json!({
                        "category": "capex", "description": "Build", "currency": "GBP", "planned_minor": 100_000
                    }))
                    .await
                    .assert_status_success();
                request
                    .put(&format!("/api/plans/{p}/thresholds"))
                    .json(&json!({ "kind": "p80_cap", "cap_minor": 1, "currency": "GBP" }))
                    .await
                    .assert_status_ok();
                p
            }
        };
        let vast = programme("Vast").await;
        let small = programme("Small").await;
        // Euros that no total holds do not stop a cap in pounds, and pounds do (AU-210).
        let (euros, pounds) = (programme("Euros").await, programme("Pounds").await);
        for (plan, currency) in [(&euros, "EUR"), (&pounds, "GBP")] {
            request
                .post(&format!("/api/plans/{plan}/budget-lines"))
                .json(&json!({
                    "category": "capex", "description": "Vault", "currency": currency, "planned_minor": i64::MAX
                }))
                .await
                .assert_status_success();
        }
        // A thousand lines more: one past what 5,000 iterations may read.
        sqlx::query(
            "INSERT INTO budget_lines (pid, plan_pid, category, description, currency, planned_minor, actual_minor)
             SELECT gen_random_uuid(), plan_pid, category, description, currency, planned_minor, actual_minor
             FROM budget_lines, generate_series(1, 1000) WHERE plan_pid = $1::uuid",
        )
        .bind(&vast)
        .execute(project_portfolio_management::db::pool(&ctx))
        .await
        .unwrap();

        let Ran::Ok(said) = run_job(&ctx, Job::ThresholdSweep, project_portfolio_management::datetime::Timestamp::now()).await.unwrap() else {
            panic!("the scheduled sweep failed");
        };
        assert_eq!(said, "2 exception(s) opened, 2 threshold(s) not computed");

        let swept = request.post("/api/threshold-sweep").await;
        assert_eq!(swept.status_code(), 200, "{}", swept.text());
        let swept: Value = swept.json();
        let of = |p: &str| {
            let rows = swept["results"].as_array().unwrap();
            rows.iter().find(|r| r["plan_pid"] == p).unwrap().clone()
        };
        let row = of(&vast);
        assert_eq!(row["outcome"], "not_computed", "{row}");
        assert!(row["crossed"].is_null(), "neither crossed nor not: {row}");
        assert!(row["reason"].as_str().unwrap().contains("at most 1000"), "{row}");
        assert_eq!(of(&small)["outcome"], "already_open", "{swept}");
        assert_eq!(of(&euros)["outcome"], "already_open", "{swept}");
        let row = of(&pounds);
        assert_eq!(row["outcome"], "not_computed", "{row}");
        assert!(row["reason"].as_str().unwrap().contains("the GBP amounts are too large"), "{row}");
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL)"]
async fn short_jobs_keep_a_running_claim_for_six_hours() {
    use project_portfolio_management::datetime::{Duration, Timestamp};
    super::isolate_search_index();
    request::<App, _, _>(|_request, ctx| async move {
        let start = Timestamp::now();
        let at = |minutes| {
            start
                .checked_add_signed(Duration::minutes(minutes))
                .unwrap()
        };
        for job in [Job::ExceptionBreaches, Job::ThresholdSweep] {
            sqlx::query(
                "INSERT INTO scheduled_job_runs (pid, job, started_at, outcome)
                         VALUES (gen_random_uuid(), $1, $2, 'running')",
            )
            .bind(job.name())
            .bind(start)
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .unwrap();
            for minute in [job.interval_minutes(), 359] {
                assert_eq!(run_job(&ctx, job, at(minute)).await.unwrap(), Ran::Skipped);
            }
            assert!(matches!(
                run_job(&ctx, job, at(360)).await.unwrap(),
                Ran::Ok(_)
            ));
        }
    })
    .await;
}
