//! AU-132 and AU-172: a limit cuts the answer after the filters, never before them, and an answer that was cut says so.
//! Each test first stores more rows of the kind that must not count than the limit takes.
//!
//! `#[ignore]`d: needs PostgreSQL; run with `cargo test -- --ignored`.

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use project_portfolio_management::db;
use serde_json::{Value, json};
use serial_test::serial;

/// Create a plan of `kind` and return its pid.
async fn plan_of(request: &axum_test::TestServer, kind: &str, name: &str) -> String {
    let made: Value = request
        .post("/api/plans")
        .json(&json!({ "kind": kind, "name": name }))
        .await
        .json();
    pid_of(&made)
}

fn pid_of(v: &Value) -> String {
    v["pid"]
        .as_str()
        .unwrap_or_else(|| panic!("{v}"))
        .to_string()
}

/// Run one statement with `pid` as `$1`.
async fn run(
    ctx: &project_portfolio_management::prelude::AppContext,
    sql: &'static str,
    pid: &str,
) {
    sqlx::query(sql)
        .bind(pid)
        .execute(db::pool(ctx))
        .await
        .unwrap_or_else(|e| panic!("{sql}: {e}"));
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn the_standup_reads_its_own_plan_on_a_busy_day() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let plan = plan_of(&request, "Project", "Quiet").await;
        request
            .post(&format!("/api/plans/{plan}/tasks"))
            .json(&json!({ "title": "Mine" }))
            .await
            .assert_status_ok();
        // Someone else's busy day.
        run(
            &ctx,
            "INSERT INTO audit_logs (entity_pid, action) SELECT gen_random_uuid(), 'task_moved'
             FROM generate_series(1, 600) WHERE $1 <> ''",
            &plan,
        )
        .await;
        let v: Value = request
            .get(&format!("/api/plans/{plan}/standup"))
            .await
            .json();
        assert_eq!(v["tasks_created"][0]["task"], "Mine", "{v}");
        assert_eq!(v["truncated"], false, "{v}");
        // Its own busy day is cut, and says so.
        run(
            &ctx,
            "INSERT INTO audit_logs (entity_pid, action) SELECT t.pid, 'task_moved'
             FROM tasks t, generate_series(1, 600) WHERE t.plan_pid = $1::uuid",
            &plan,
        )
        .await;
        let v: Value = request
            .get(&format!("/api/plans/{plan}/standup"))
            .await
            .json();
        assert_eq!(v["tasks_moved"].as_array().map(Vec::len), Some(500));
        assert_eq!(v["truncated"], true);
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn the_milestone_sweep_reaches_a_new_one_behind_many_old_ones() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let plan = plan_of(&request, "Project", "Swept").await;
        let rule = pid_of(
            &request
                .post("/api/automations")
                .json(&json!({
                    "plan_pid": plan, "name": "Tell", "trigger_kind": "milestone_due",
                    "actions": [{ "kind": "notify",
                        "value": { "recipient_ref": "person:77777777-7777-7777-7777-777777777777" } }],
                }))
                .await
                .json(),
        );
        let task: Value = request
            .post(&format!("/api/plans/{plan}/tasks"))
            .json(&json!({ "title": "Done" }))
            .await
            .json();
        run(&ctx, "UPDATE tasks SET status = 'done', done_at = now() WHERE pid = $1::uuid", &pid_of(&task)).await;
        // 520 that fired long ago and are still open, and 520 that their one task has achieved.
        run(
            &ctx,
            "INSERT INTO milestones (pid, plan_pid, name, due, completion_mode)
             SELECT gen_random_uuid(), $1::uuid, 'Old ' || n, '2020-01-01',
                    CASE WHEN n <= 520 THEN 'manual' ELSE 'linked' END
             FROM generate_series(1, 1040) AS n",
            &plan,
        )
        .await;
        run(
            &ctx,
            "INSERT INTO automation_milestone_fires (automation_pid, milestone_pid)
             SELECT $1::uuid, pid FROM milestones WHERE completion_mode = 'manual'",
            &rule,
        )
        .await;
        run(
            &ctx,
            "INSERT INTO milestone_tasks (pid, milestone_pid, task_pid)
             SELECT gen_random_uuid(), pid, $1::uuid FROM milestones WHERE completion_mode = 'linked'",
            &pid_of(&task),
        )
        .await;
        let new = pid_of(
            &request
                .post(&format!("/api/plans/{plan}/milestones"))
                .json(&json!({ "name": "New", "due": "2026-01-01" }))
                .await
                .json(),
        );
        let swept: Value = request.post("/api/automations/milestones/sweep").await.json();
        assert_eq!(swept["fired"], 1, "{swept}");
        assert_eq!(swept["already_claimed"], 520, "{swept}");
        assert_eq!(swept["capped"], false, "{swept}");
        let runs: Value = request.get(&format!("/api/automations/runs?automation={rule}")).await.json();
        assert_eq!(runs[0]["subject_pid"], json!(new), "{runs}");
        let again: Value = request.post("/api/automations/milestones/sweep").await.json();
        assert_eq!((&again["fired"], &again["already_claimed"]), (&json!(0), &json!(521)), "{again}");
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_milestone_sweep_that_left_nothing_out_is_not_capped() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let plan = plan_of(&request, "Project", "Swept to the limit").await;
        request
            .post("/api/automations")
            .json(&json!({
                "plan_pid": plan, "name": "Tell", "trigger_kind": "milestone_due",
                "actions": [{ "kind": "notify",
                    "value": { "recipient_ref": "person:77777777-7777-7777-7777-777777777777" } }],
            }))
            .await
            .assert_status_ok();
        for (more, sweeps) in [
            ("SELECT gen_random_uuid(), $1::uuid, 'Due ' || n, '2026-01-05' FROM generate_series(1, 500) AS n",
             &[(500, false)][..]),
            ("SELECT gen_random_uuid(), $1::uuid, 'Late ' || n, '2026-01-06' FROM generate_series(1, 501) AS n",
             &[(500, true), (1, false)][..]),
        ] {
            let sql = format!("INSERT INTO milestones (pid, plan_pid, name, due) {more}");
            sqlx::query(sqlx::AssertSqlSafe(sql))
                .bind(&plan)
                .execute(project_portfolio_management::db::pool(&ctx))
                .await
                .expect("milestones");
            for (fired, capped) in sweeps {
                let swept: Value = request.post("/api/automations/milestones/sweep").await.json();
                assert_eq!((&swept["fired"], &swept["capped"]), (&json!(fired), &json!(capped)), "{swept}");
            }
        }
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn the_longest_open_exception_is_listed_behind_many_newer_ones() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let plan = plan_of(&request, "Project", "Excepted").await;
        run(
            &ctx,
            "INSERT INTO delivery_exceptions
                 (pid, plan_pid, status, opened_at, opened_value, worst_value, worsened_count, closed_at, decision, decided_by)
             SELECT gen_random_uuid(), $1::uuid, CASE WHEN n = 0 THEN 'open' ELSE 'closed' END,
                    now() - interval '1 year' + n * interval '1 minute', 'red', 'red', 0,
                    CASE WHEN n > 0 THEN now() END, CASE WHEN n > 0 THEN 'Carry on as planned' END,
                    CASE WHEN n > 0 THEN 'someone' END
             FROM generate_series(0, 1100) AS n",
            &plan,
        )
        .await;
        let open: Value = request.get("/api/exceptions?status=open").await.json();
        assert_eq!(open["exceptions"].as_array().map(Vec::len), Some(1), "{open}");
        assert_eq!((&open["matching"], &open["truncated"]), (&json!(1), &json!(false)));
        let all: Value = request.get("/api/exceptions").await.json();
        let rows = all["exceptions"].as_array().expect("exceptions");
        assert_eq!((rows.len(), &all["matching"], &all["truncated"]), (1000, &json!(1101), &json!(true)));
        assert_eq!(rows[999]["status"], "open", "newest first, and the open one is kept");
        assert_eq!(rows[0]["status"], "closed");
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn an_evidence_pack_that_was_cut_says_so() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let whole = request.get("/api/auditor/evidence-pack?format=csv").await;
        assert!(whole.maybe_header("x-report-truncated").is_none());
        run(
            &ctx,
            "INSERT INTO audit_logs (entity_pid, action) SELECT gen_random_uuid(), 'plan_updated'
             FROM generate_series(1, 2100) WHERE $1 = ''",
            "",
        )
        .await;
        let cut = request.get("/api/auditor/evidence-pack?format=csv").await;
        assert_eq!(
            cut.text().lines().count(),
            2001,
            "the heading and 2,000 rows"
        );
        assert_eq!(
            cut.maybe_header("x-report-truncated").expect("said"),
            "true"
        );
        let name = cut.header("content-disposition");
        assert!(
            name.to_str()
                .unwrap()
                .contains("evidence-pack-truncated.csv"),
            "{name:?}"
        );
        let pack: Value = request.get("/api/auditor/evidence-pack").await.json();
        assert_eq!(pack["truncated"], true);
        assert_eq!(pack["audit_rows"].as_array().map(Vec::len), Some(2000));
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn the_commitments_list_keeps_the_latest_months() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let plan = plan_of(&request, "Program", "Committed").await;
        run(
            &ctx,
            "INSERT INTO capacity_commitments (pid, pool_pid, plan_pid, kind, month, committed_milli_fte)
             SELECT gen_random_uuid(), $1::uuid, $1::uuid, 'supply',
                    (date '1940-01-01' + n * interval '1 month')::date, 1000
             FROM generate_series(0, 1040) AS n",
            &plan,
        )
        .await;
        let v: Value = request.get("/api/capacity-commitments").await.json();
        let months: Vec<&str> = v["commitments"]
            .as_array()
            .expect("commitments")
            .iter()
            .map(|c| c["month"].as_str().unwrap())
            .collect();
        assert_eq!((months.len(), &v["truncated"]), (1000, &json!(true)));
        assert_eq!(months.last(), Some(&"2026-09"), "the latest month is kept");
        assert!(months.is_sorted(), "oldest first");
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn the_tolerance_board_measures_the_plans_that_have_one() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        run(
            &ctx,
            "INSERT INTO plans (pid, name, data, active, updated_at)
             SELECT gen_random_uuid(), 'Filler ' || n, jsonb_build_object('name', 'Filler ' || n), true, now()
             FROM generate_series(1, 220) AS n WHERE $1 = ''",
            "",
        )
        .await;
        let parent = plan_of(&request, "Program", "With a limit").await;
        let child: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Below it", "parent_ref": parent }))
            .await
            .json();
        let child = pid_of(&child);
        request
            .put(&format!("/api/plans/{parent}/tolerances/risk"))
            .json(&json!({ "limit": 5 }))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/plans/{child}/risks"))
            .json(&json!({ "title": "Severe", "probability": 5, "impact": 5 }))
            .await
            .assert_status_ok();
        for url in ["/api/tolerances", "/api/tolerances?dimension=risk", "/api/tolerances?status=red"] {
            let v: Value = request.get(url).await.json();
            assert_eq!(v["plans"][0]["plan_pid"], json!(child), "{url}: {v}");
            assert_eq!((&v["plans"][0]["overall"], &v["truncated"]), (&json!("red"), &json!(false)), "{url}");
        }
        let none: Value = request.get("/api/tolerances?dimension=cost").await.json();
        assert_eq!(none["plans"], json!([]));
        let digest: Value = request.get("/api/exceptions/digest").await.json();
        assert_eq!(digest["digest"]["counts"]["tolerance"], 1, "{digest}");
        assert_eq!(digest["digest"]["plans_not_measured"], false);
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn flow_figures_read_the_work_of_today_and_say_what_they_left_out() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let plan = plan_of(&request, "Project", "Long lived").await;
        run(
            &ctx,
            "INSERT INTO tasks (pid, plan_pid, title, status, created_at, done_at)
             SELECT gen_random_uuid(), $1::uuid, 'Old ' || n, 'done', now() - interval '800 days', now() - interval '700 days'
             FROM generate_series(1, 1010) AS n",
            &plan,
        )
        .await;
        run(
            &ctx,
            "INSERT INTO tasks (pid, plan_pid, title, status, created_at, done_at)
             VALUES (gen_random_uuid(), $1::uuid, 'Lately done', 'done', now() - interval '9 days', now() - interval '2 days'),
                    (gen_random_uuid(), $1::uuid, 'Under way', 'in_progress', now() - interval '5 days', NULL)",
            &plan,
        )
        .await;
        run(
            &ctx,
            "INSERT INTO task_transitions (pid, task_pid, plan_pid, from_status, to_status, at)
             SELECT gen_random_uuid(), pid, plan_pid, 'todo', 'in_progress', now() - interval '4 days'
             FROM tasks WHERE plan_pid = $1::uuid AND title = 'Under way'",
            &plan,
        )
        .await;
        let read = |path: &'static str| {
            let (request, plan) = (&request, &plan);
            async move { request.get(&format!("/api/plans/{plan}/{path}")).await.json::<Value>() }
        };
        // The unfinished one, and the last 1,000 finished.
        let said = json!({ "tasks": 1012, "tasks_read": 1001, "truncated": true });
        let forecast = read("forecast").await;
        assert_eq!(forecast["open_items"], 1, "{forecast}");
        assert_eq!(forecast["board"], said);
        let done: i64 = forecast["throughput_history"]
            .as_array()
            .expect("history")
            .iter()
            .filter_map(Value::as_i64)
            .sum();
        assert_eq!(done, 1, "what was finished in the window: {forecast}");
        for path in ["time-analysis", "constraints", "aging-wip", "flow", "cumulative-flow"] {
            assert_eq!(read(path).await["board"], said, "{path}");
        }
        assert_eq!(read("aging-wip").await["aging"].as_array().map(Vec::len), Some(1));
        let rollup = read("rollup").await;
        assert_eq!(rollup["by_plan"][0]["board"], said, "{rollup}");
        // A plan within the limit was read whole.
        let small = plan_of(&request, "Project", "Small").await;
        let v: Value = request.get(&format!("/api/plans/{small}/flow")).await.json();
        assert_eq!(v["board"], json!({ "tasks": 0, "tasks_read": 0, "truncated": false }));
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn unfinished_and_finished_tasks_have_a_limit_each() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        // Much is under way, and the 40 that were finished lately are still read.
        let busy = plan_of(&request, "Project", "Busy").await;
        run(
            &ctx,
            "INSERT INTO tasks (pid, plan_pid, title, status, created_at, done_at)
             SELECT gen_random_uuid(), $1::uuid, 'Task ' || n, CASE WHEN n <= 1000 THEN 'todo' ELSE 'done' END,
                    now() - interval '60 days', CASE WHEN n > 1000 THEN now() - interval '10 days' END
             FROM generate_series(1, 1040) AS n",
            &busy,
        )
        .await;
        let forecast: Value = request.get(&format!("/api/plans/{busy}/forecast")).await.json();
        assert_eq!(forecast["open_items"], 1000);
        assert_eq!(
            forecast["board"],
            json!({ "tasks": 1040, "tasks_read": 1040, "truncated": false })
        );
        let done: i64 = forecast["throughput_history"]
            .as_array()
            .expect("history")
            .iter()
            .filter_map(Value::as_i64)
            .sum();
        assert_eq!(done, 40, "{forecast}");
        let flow: Value = request.get(&format!("/api/plans/{busy}/flow")).await.json();
        assert_eq!(flow["flow"]["completions"], 40, "{flow}");

        // A task that was reopened keeps the day it was first finished, and is unfinished all the same.
        let reopened = plan_of(&request, "Project", "Reopened").await;
        run(
            &ctx,
            "INSERT INTO tasks (pid, plan_pid, title, status, created_at, done_at)
             SELECT gen_random_uuid(), $1::uuid, 'Task ' || n, CASE WHEN n = 1 THEN 'todo' ELSE 'done' END,
                    now() - interval '800 days', now() - interval '700 days' + n * interval '1 minute'
             FROM generate_series(1, 1011) AS n",
            &reopened,
        )
        .await;
        let samples: Value = request
            .get(&format!("/api/plans/{reopened}/cumulative-flow?days=1"))
            .await
            .json();
        assert_eq!(
            samples["board"],
            json!({ "tasks": 1011, "tasks_read": 1001, "truncated": true })
        );
    })
    .await;
}
