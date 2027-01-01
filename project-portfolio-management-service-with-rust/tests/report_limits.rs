//! Row limits apply to what the caller may see, not to everything stored (AU-24): a private plan's rows never push a
//! visible plan's rows out of a report, and a capped roll-up says so.
//!
//! Its **own process** (`own_process!`), as it fills the database with more rows than the limits.
//!
//! `#[ignore]`d — needs PostgreSQL via `DB_URL`. Run with `cargo test --test main report_limits:: -- --ignored`.

use axa::AppContext;
use axa_test::prelude::*;
use project_portfolio_management::app::App;
use serde_json::{Value, json};

/// More visible plans than a run reads: the run of report `pid`, and of a grouped one, says it stopped.
async fn more_plans_than_a_run_reads(
    request: &axa_test::TestServer,
    db: project_portfolio_management::db::Counted<&sqlx::PgPool>,
    shown: &str,
    pid: &str,
) {
    sqlx::query(
        "INSERT INTO plans (created_at, updated_at, pid, kind, name, data, active)
         SELECT now(), now(), gen_random_uuid(), kind, name, data, active
         FROM plans, generate_series(1, 1000) WHERE pid = $1::uuid",
    )
    .bind(shown)
    .execute(db)
    .await
    .expect("more visible plans");
    let run: Value = request.get(&format!("/api/reports/{pid}/run")).await.json();
    assert_eq!(run["rows"], 1000);
    assert_eq!(run["truncated"], true);
    let grouped: Value = request
        .post("/api/reports")
        .json(
            &json!({ "name": "By kind", "collection": "", "fields": ["name"], "group_by": "kind" }),
        )
        .await
        .json();
    let grouped_pid = grouped["pid"].as_str().expect("grouped report");
    let run: Value = request
        .get(&format!("/api/reports/{grouped_pid}/run"))
        .await
        .json();
    assert_eq!(run["truncated"], true, "{run}");
    // A CSV has no field to say it in: the header and the file's name do (AU-56), listed or grouped.
    for pid in [pid, grouped_pid] {
        let csv = request
            .get(&format!("/api/reports/{pid}/run?format=csv"))
            .await;
        assert_eq!(csv.header("x-report-truncated"), "true");
        let name = csv.header("content-disposition");
        assert!(
            name.to_str().unwrap().contains("-truncated.csv"),
            "{name:?}"
        );
    }
}

/// A scheduled run that stopped names its stored file so (AU-56).
async fn a_stored_run_says_it_stopped(ctx: &AppContext, report: &str) {
    let db = project_portfolio_management::db::pool(ctx);
    for format in ["csv", "json"] {
        sqlx::query(
            "INSERT INTO report_schedules (pid, report_pid, owner, cadence, format, anchor_date, next_run_date, enabled)
             VALUES (gen_random_uuid(), $1::uuid, 'au56', 'daily', $2, current_date - 1, current_date - 1, true)",
        )
        .bind(report)
        .bind(format)
        .execute(db)
        .await
        .expect("schedule");
    }
    let swept = project_portfolio_management::controllers::report_schedules::run_due(ctx, 10)
        .await
        .expect("sweep");
    assert_eq!(swept.ran, 2, "{swept:?}");
    let names: Vec<String> =
        sqlx::query_scalar("SELECT filename FROM artifacts WHERE created_by = 'au56' ORDER BY 1")
            .fetch_all(db)
            .await
            .expect("artifacts");
    assert!(names[0].ends_with("-truncated.csv"), "{names:?}");
    assert!(names[1].ends_with("-truncated.json"), "{names:?}");
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main report_limits:: -- --ignored`"]
async fn hidden_rows_do_not_use_up_a_reports_row_limit() {
    axa_test::own_process!();
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let plan = |name: &'static str| {
            let request = &request;
            async move {
                let p: Value = request
                    .post("/api/plans")
                    .json(&json!({ "kind": "Project", "name": name }))
                    .await
                    .json();
                p["pid"].as_str().expect("pid").to_string()
            }
        };
        let shown = plan("Shown").await;
        let secret = plan("Secret").await;
        sqlx::query(
            "INSERT INTO plan_access_settings (pid, plan_pid, private, members)
             VALUES (gen_random_uuid(), $1::uuid, true, '[]')",
        )
        .bind(&secret)
        .execute(db)
        .await
        .expect("private");
        // The private plan's entries are stored first and outnumber every limit.
        let entries = |plan: String, n: i32| async move {
            sqlx::query(
                "INSERT INTO time_entries (created_at, updated_at, pid, plan_pid, actor_ref, spent_on, minutes, category, billable)
                 SELECT now(), now(), gen_random_uuid(), $1::uuid, 'person:3f2c6b7e-0000-4000-8000-0000000000a1',
                        current_date - 1, 60, 'opex', false
                 FROM generate_series(1, $2)",
            )
            .bind(plan)
            .bind(n)
            .execute(db)
            .await
            .expect("entries");
        };
        entries(secret.clone(), 20_001).await;
        entries(shown.clone(), 1).await;

        let report: Value = request.get("/api/time-reports?group_by=plan").await.json();
        assert_eq!(report["total_minutes"], 60, "{report}");
        assert_eq!(report["truncated"], false, "hidden rows are not counted");

        let used: Value = request.get("/api/capacity/utilization?by=person").await.json();
        assert_eq!(used["utilization"].as_array().map(Vec::len), Some(1), "{used}");

        assert_eq!(used["truncated"], false, "hidden rows are not counted: {used}");

        let hours: Value = request.get("/api/resource-plan/hours").await.json();
        assert!(hours.to_string().contains(&shown), "{hours}");

        // A roll-up that stops at its limit says so.
        let rollup: Value = request.get(&format!("/api/plans/{shown}/effort")).await.json();
        assert_eq!(rollup["truncated"], false, "{rollup}");
        entries(shown.clone(), 5_000).await;
        let rollup: Value = request.get(&format!("/api/plans/{shown}/effort")).await.json();
        assert_eq!(rollup["truncated"], true);
        assert_eq!(rollup["plan"]["minutes"], 300_000);
        // Utilization reads the same 5,000 entries, and says so for a person and for the team.
        for by in ["person", "team"] {
            let used: Value = request
                .get(&format!("/api/capacity/utilization?by={by}"))
                .await
                .json();
            assert_eq!(used["truncated"], true, "{used}");
        }

        // A saved report: newer private plans do not push the older visible one out.
        sqlx::query(
            "WITH made AS (
                 INSERT INTO plans (created_at, updated_at, pid, kind, name, data, active)
                 SELECT now(), now(), gen_random_uuid(), kind, name, data, active
                 FROM plans, generate_series(1, 1000) WHERE pid = $1::uuid
                 RETURNING pid)
             INSERT INTO plan_access_settings (pid, plan_pid, private, members)
             SELECT gen_random_uuid(), pid, true, '[]' FROM made",
        )
        .bind(&secret)
        .execute(db)
        .await
        .expect("more private plans");
        let saved: Value = request
            .post("/api/reports")
            .json(&json!({ "name": "Names", "collection": "", "fields": ["name"] }))
            .await
            .json();
        let pid = saved["pid"].as_str().expect("report");
        let run: Value = request.get(&format!("/api/reports/{pid}/run")).await.json();
        assert_eq!(run["data"], json!([{ "name": "Shown" }]));
        assert_eq!(run["truncated"], false, "hidden plans are not counted: {run}");
        let csv = request.get(&format!("/api/reports/{pid}/run?format=csv")).await;
        assert!(!csv.headers().contains_key("x-report-truncated"));
        assert!(!csv.headers().contains_key("content-disposition"));

        more_plans_than_a_run_reads(&request, db, &shown, pid).await;
        a_stored_run_says_it_stopped(&ctx, pid).await;
    })
    .await;
}

/// More of `secret`'s rows than each list's limit, each set placed to be read first, and one of `shown`'s.
async fn more_hidden_rows_than_each_limit(
    db: project_portfolio_management::db::Counted<&sqlx::PgPool>,
    shown: &str,
    secret: &str,
) {
    let person = "person:3f2c6b7e-0000-4000-8000-0000000000a8";
    sqlx::query(
        "INSERT INTO resource_roles (id, pid, person_ref, role)
         VALUES ((SELECT COALESCE(MAX(id), 0) + 1 FROM resource_roles), gen_random_uuid(), $1, 'au38')",
    )
    .bind(person)
    .execute(db)
    .await
    .expect("role");
    for (plan, n) in [(secret, 501), (shown, 1)] {
        sqlx::query(
            "INSERT INTO tasks (pid, plan_pid, title, assignee_ref)
             SELECT gen_random_uuid(), $1::uuid, 'au38 task', $2 FROM generate_series(1, $3)",
        )
        .bind(plan)
        .bind(person)
        .bind(n)
        .execute(db)
        .await
        .expect("tasks");
    }
    for (plan, n, age) in [(shown, 1, "1 day"), (secret, 200, "1 hour")] {
        sqlx::query(
            "INSERT INTO devops_events (pid, plan_pid, kind, version, occurred_at)
             SELECT gen_random_uuid(), $1::uuid, 'deploy', 'au38', now() - $3::interval
             FROM generate_series(1, $2)",
        )
        .bind(plan)
        .bind(n)
        .bind(age)
        .execute(db)
        .await
        .expect("deploys");
    }
    for (plan, n, from) in [(secret, 1000, "1900-01-01"), (shown, 1, "2030-01-01")] {
        sqlx::query(
            "INSERT INTO capacity_commitments (id, pid, pool_pid, plan_pid, kind, month, committed_milli_fte)
             SELECT (SELECT COALESCE(MAX(id), 0) FROM capacity_commitments) + n, gen_random_uuid(),
                    gen_random_uuid(), $1::uuid, 'demand', ($3::date + (n - 1) * interval '1 month')::date, 1000
             FROM generate_series(1, $2) AS n",
        )
        .bind(plan)
        .bind(n)
        .bind(from)
        .execute(db)
        .await
        .expect("commitments");
    }
}

/// AU-38: the role drill-down, the release register, the capacity commitments and the duplicate-demand check.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main report_limits:: -- --ignored`"]
async fn hidden_rows_do_not_use_up_a_lists_row_limit() {
    axa_test::own_process!();
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let plan = |name: &'static str| {
            let request = &request;
            async move {
                let p: Value = request
                    .post("/api/plans")
                    .json(&json!({ "kind": "Project", "name": name }))
                    .await
                    .json();
                p["pid"].as_str().expect("pid").to_string()
            }
        };
        let shown = plan("Zebra renewal").await;
        let secret = plan("Quiet matter").await;
        let hide = "INSERT INTO plan_access_settings (pid, plan_pid, private, members)
                    VALUES (gen_random_uuid(), $1::uuid, true, '[]')";
        sqlx::query(hide).bind(&secret).execute(db).await.expect("private");
        more_hidden_rows_than_each_limit(db, &shown, &secret).await;
        // Nor may a deleted plan's commitments, which are not listed either.
        let gone = plan("Gone").await;
        sqlx::query(
            "INSERT INTO capacity_commitments (id, pid, pool_pid, plan_pid, kind, month, committed_milli_fte)
             SELECT (SELECT COALESCE(MAX(id), 0) FROM capacity_commitments) + n, gen_random_uuid(),
                    gen_random_uuid(), $1::uuid, 'demand', ('1800-01-01'::date + (n - 1) * interval '1 month')::date, 1000
             FROM generate_series(1, 1000) AS n",
        )
        .bind(&gone)
        .execute(db)
        .await
        .expect("a deleted plan's commitments");
        request
            .delete(&format!("/api/plans/{gone}"))
            .await
            .assert_status_ok();

        let role: Value = request.get("/api/resource-plan/role-tasks?role=au38").await.json();
        assert_eq!(role["tasks"], 1, "{role}");
        // Hidden tasks are still counted, as the answer's note says, up to the limit.
        assert_eq!(role["omitted_unreadable"], 499, "{role}");
        assert_eq!(role["truncated"], true, "{role}");

        let releases: Value = request.get("/api/devops/releases").await.json();
        assert!(releases.to_string().contains(&shown), "{releases}");

        let commitments: Value = request.get("/api/capacity-commitments").await.json();
        assert_eq!(commitments["commitments"].as_array().map(Vec::len), Some(1), "{commitments}");

        // The duplicate-demand check reads the newest 1,000 plans: newer private ones must not fill it.
        sqlx::query(
            "WITH made AS (
                 INSERT INTO plans (created_at, updated_at, pid, kind, name, data, active)
                 SELECT now(), now(), gen_random_uuid(), kind, name, data, active
                 FROM plans, generate_series(1, 1000) WHERE pid = $1::uuid
                 RETURNING pid)
             INSERT INTO plan_access_settings (pid, plan_pid, private, members)
             SELECT gen_random_uuid(), pid, true, '[]' FROM made",
        )
        .bind(&secret)
        .execute(db)
        .await
        .expect("more private plans");
        let proposal: Value = request
            .post("/api/proposals")
            .json(&json!({ "title": "Zebra renewal", "kind_target": "projects" }))
            .await
            .json();
        let pid = proposal["pid"].as_str().expect("proposal");
        let hits: Value = request.get(&format!("/api/proposals/{pid}/duplicates")).await.json();
        assert!(hits.to_string().contains(&shown), "{hits}");
    })
    .await;
}

/// AU-271: the CSV time report has no field for what it left out, so its headers and file name say it.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main report_limits:: -- --ignored`"]
async fn a_cut_time_report_says_so_as_csv() {
    axa_test::own_process!();
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let plan: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Long report" }))
            .await
            .json();
        let plan = plan["pid"].as_str().expect("pid");
        let entries = |plan: &'static str, n: i32| async move {
            sqlx::query(
                "INSERT INTO time_entries (created_at, updated_at, pid, plan_pid, actor_ref, spent_on, minutes, category, billable)
                 SELECT now(), now(), gen_random_uuid(), $1::uuid, 'person:3f2c6b7e-0000-4000-8000-0000000000a1',
                        current_date - 1, 60, 'opex', false
                 FROM generate_series(1, $2)",
            )
            .bind(plan)
            .bind(n)
            .execute(db)
            .await
            .expect("entries");
        };
        let plan: &'static str = String::leak(plan.to_string());
        let url = "/api/time-reports?group_by=plan&format=csv";

        // What a CSV answer says about itself: cut, omitted, and the name of the file.
        let said = async || {
            let csv = request.get(url).await;
            ["x-report-truncated", "x-report-omitted-unreadable", "content-disposition"].map(|h| {
                csv.headers()
                    .get(h)
                    .map(|v| v.to_str().expect("header").to_string())
            })
        };

        entries(plan, 1).await;
        let whole = said().await;

        // An entry of a plan that cannot be read (here one that is not there) is left out and counted.
        entries("3f2c6b7e-0000-4000-8000-00000000dead", 1).await;
        let omitted = said().await;

        entries(plan, 20_000).await;
        let read: Value = request.get("/api/time-reports?group_by=plan").await.json();
        assert_eq!((&read["truncated"], &read["omitted_unreadable"]), (&json!(true), &json!(1)), "{read}");
        let cut = said().await;

        let some = |v: &str| Some(v.to_string());
        assert_eq!(
            [whole, omitted, cut],
            [
                [None, None, None],
                [None, some("1"), None],
                [some("true"), some("1"), some("attachment; filename=\"time-report-truncated.csv\"")],
            ]
        );
    })
    .await;
}
