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

/// Walk the whole list. A 500-row page can hide an incorrect cap on a longer list.
async fn assert_listed(request: &axum_test::TestServer, path: &str, expected: usize, cut: bool) {
    let mut next = Some(path.to_owned());
    let mut total = 0;
    let mut entries = std::collections::HashSet::new();
    while let Some(url) = next {
        let answer = request.get(&url).await;
        answer.assert_status_ok();
        assert_eq!(
            answer
                .maybe_header("x-list-truncated")
                .as_ref()
                .map(|v| v.to_str().unwrap()),
            cut.then_some("true"),
            "{url}"
        );
        let rows = answer.json::<Vec<Value>>();
        assert_eq!(rows.len(), (expected - total).min(500), "{url}");
        if path.ends_with("/time-entries") {
            for row in &rows {
                let pid = row["pid"].as_str().unwrap();
                assert!(entries.insert(pid.to_owned()), "repeated entry {pid}");
            }
        }
        total += rows.len();
        next = super::next_page(&answer);
        assert_eq!(next.is_some(), total < expected, "{url}");
    }
    assert_eq!(total, expected, "{path}");
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_scheduled_action_sweep_that_left_nothing_out_is_not_capped() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        for (rows, sweeps) in [(500, &[(500, false)][..]), (501, &[(500, true), (1, false)][..])] {
            sqlx::query(
                "INSERT INTO scheduled_actions (pid, subject_kind, subject_pid, action_kind, payload, due_at)
                 SELECT gen_random_uuid(), 'plan', gen_random_uuid(), 'notify',
                        '{\"recipient_ref\": \"person:77777777-7777-7777-7777-777777777777\"}', now() - interval '1 day'
                 FROM generate_series(1, $1)",
            )
            .bind(rows)
            .execute(db::pool(&ctx))
            .await
            .expect("scheduled actions");
            for (fired, capped) in sweeps {
                let swept: Value = request.post("/api/scheduled-actions/sweep").await.json();
                assert_eq!(
                    (&swept["fired"], &swept["capped"]),
                    (&json!(fired), &json!(capped)),
                    "{swept}"
                );
            }
        }
    })
    .await;
}

/// Each list with a fixed limit, stored below, at and one past the limit. At the limit nothing was left out.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_bare_list_that_stopped_says_so_in_a_header() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let plan = plan_of(&request, "Project", "Long lists").await;
        for (path, limit, sql) in [
            (
                "/api/ideas".to_string(),
                200,
                "INSERT INTO ideas (pid, title, tags, votes, status)
                 SELECT gen_random_uuid(), 'Idea ' || n, '[]', 0, 'open' FROM generate_series(1, $2) AS n WHERE $1 <> ''",
            ),
            (
                "/api/proposals".to_string(),
                200,
                "INSERT INTO proposals (pid, title, kind_target, status)
                 SELECT gen_random_uuid(), 'Ask ' || n, 'Project', 'draft' FROM generate_series(1, $2) AS n WHERE $1 <> ''",
            ),
            (
                "/api/plans/bulk-jobs".to_string(),
                200,
                "INSERT INTO bulk_jobs (pid, entity, kind, status, format, params, rows_total, rows_created, rows_updated,
                                        rows_unchanged, rows_queued_for_review, rows_failed, rows_omitted)
                 SELECT gen_random_uuid(), 'plans', 'import', 'completed', 'jsonl', '{}', 0, 0, 0, 0, 0, 0, 0
                 FROM generate_series(1, $2) WHERE $1 <> ''",
            ),
            (
                "/api/plans/review-queue".to_string(),
                500,
                "INSERT INTO review_queue_items (pid, status, provenance, candidate, matches, source_line)
                 SELECT gen_random_uuid(), 'pending', 'import', '{}', '[]', n FROM generate_series(1, $2) AS n WHERE $1 <> ''",
            ),
            (
                "/api/dependencies".to_string(),
                500,
                "INSERT INTO plan_dependencies (pid, predecessor_pid, successor_pid, lag_days, kind)
                 SELECT gen_random_uuid(), $1::uuid, gen_random_uuid(), 0, 'fs' FROM generate_series(1, $2)",
            ),
            (
                format!("/api/plans/{plan}/time-entries"),
                5000,
                "INSERT INTO time_entries (pid, plan_pid, actor_ref, spent_on, minutes)
                 SELECT gen_random_uuid(), $1::uuid, 'person:77777777-7777-7777-7777-777777777777', '2026-01-05', 1
                 FROM generate_series(1, $2)",
            ),
        ] {
            for (rows, expected, cut) in [(limit - 1, limit - 1, false), (1, limit, false), (1, limit, true)] {
                sqlx::query(sql)
                    .bind(&plan)
                    .bind(rows)
                    .execute(db::pool(&ctx))
                    .await
                    .unwrap_or_else(|e| panic!("{path}: {e}"));
                assert_listed(&request, &path, usize::try_from(expected).unwrap(), cut).await;
            }
        }
    })
    .await;
}

/// The same for the answers that have a field for it.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn an_answer_that_stopped_says_so_in_a_field() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let plan = plan_of(&request, "Project", "Long answers").await;
        let task: Value = request
            .post(&format!("/api/plans/{plan}/tasks"))
            .json(&json!({ "title": "Followed" }))
            .await
            .json();
        let task = pid_of(&task);
        for (path, field, limit, sql) in [
            (
                format!("/api/plans/{plan}/change-requests"),
                "/truncated",
                1000,
                "INSERT INTO change_requests (pid, plan_pid, title, description, reason, kind, status, requested_by, requested_on)
                 SELECT gen_random_uuid(), $1::uuid, 'Change ' || n, 'd', 'r', 'scope', 'draft', 'someone', '2026-01-05'
                 FROM generate_series(1, $3) AS n WHERE $2 <> ''",
            ),
            (
                "/api/devops/releases".to_string(),
                "/truncated",
                200,
                "INSERT INTO devops_events (pid, plan_pid, kind) SELECT gen_random_uuid(), $1::uuid, 'deploy'
                 FROM generate_series(1, $3) WHERE $2 <> ''",
            ),
            (
                "/api/board/investments".to_string(),
                "/truncated",
                100,
                "INSERT INTO proposals (pid, title, kind_target, status)
                 SELECT gen_random_uuid(), 'Ask ' || n, 'Project', 'approved' FROM generate_series(1, $3) AS n
                 WHERE $1 <> '' AND $2 <> ''",
            ),
            (
                format!("/api/plans/{plan}/value-realization"),
                "/truncated",
                5000,
                "INSERT INTO value_points (pid, plan_pid, value) SELECT gen_random_uuid(), $1::uuid, 1
                 FROM generate_series(1, $3) WHERE $2 <> ''",
            ),
            (
                format!("/api/plans/{plan}/performance"),
                "/stakeholder/truncated",
                5000,
                "INSERT INTO satisfaction_responses (pid, plan_pid, instrument, score, respondent_role)
                 SELECT gen_random_uuid(), $1::uuid, 'nps', 9, 'user' FROM generate_series(1, $3) WHERE $2 <> ''",
            ),
            (
                format!("/api/plans/{plan}/tasks/{task}/transitions"),
                "/truncated",
                5000,
                "INSERT INTO task_transitions (pid, task_pid, plan_pid, to_status, at)
                 SELECT gen_random_uuid(), $2::uuid, $1::uuid, 'todo', now() - interval '1 year' + n * interval '1 second'
                 FROM generate_series(1, $3) AS n",
            ),
        ] {
            let stored: Value = request.get(&path).await.json();
            // What the making of the task itself stored.
            let first = stored["transitions"].as_array().map_or(0, Vec::len);
            for (rows, cut) in [(limit - 1 - i32::try_from(first).unwrap(), false), (1, false), (1, true)] {
                sqlx::query(sql)
                    .bind(&plan)
                    .bind(&task)
                    .bind(rows)
                    .execute(db::pool(&ctx))
                    .await
                    .unwrap_or_else(|e| panic!("{path}: {e}"));
                let answer = request.get(&path).await;
                answer.assert_status_ok();
                let v: Value = answer.json();
                assert_eq!(v.pointer(field), Some(&json!(cut)), "{path}");
            }
        }
        let v: Value = request
            .get(&format!("/api/plans/{plan}/change-requests"))
            .await
            .json();
        assert_eq!(v["change_requests"].as_array().map(Vec::len), Some(1000));
        assert_eq!(v["total"], 1001, "the total is of all of them");
        let v: Value = request
            .get(&format!("/api/plans/{plan}/tasks/{task}/time-analysis"))
            .await
            .json();
        assert_eq!(v["truncated"], true, "the figures were read from a cut log: {v}");
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn an_embedded_list_that_stopped_is_named() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let plan = plan_of(&request, "Project", "Embedded").await;
        let parent: Value = request
            .post(&format!("/api/plans/{plan}/tasks"))
            .json(&json!({ "title": "Parent" }))
            .await
            .json();
        let parent = pid_of(&parent);
        for (rows, named) in [(199, json!([])), (2, json!(["tasks"]))] {
            sqlx::query(
                "INSERT INTO tasks (pid, plan_pid, parent_task_pid, title)
                 SELECT gen_random_uuid(), $1::uuid, $2::uuid, 'Child ' || n FROM generate_series(1, $3) AS n",
            )
            .bind(&plan)
            .bind(&parent)
            .bind(rows)
            .execute(db::pool(&ctx))
            .await
            .expect("tasks");
            let v: Value = request
                .get(&format!("/api/plans/{plan}?include=tasks,risks"))
                .await
                .json();
            assert_eq!(v["included"]["tasks"].as_array().map(Vec::len), Some(200));
            assert_eq!(v["truncated"], named);
        }
        let v: Value = request
            .get(&format!("/api/plans/{plan}/tasks/{parent}?include=children"))
            .await
            .json();
        assert_eq!(v["included"]["children"].as_array().map(Vec::len), Some(200));
        assert_eq!(v["truncated"], json!(["children"]));
        // The figures of a parent are of a thousand subtasks at most.
        for (rows, cut) in [(799, false), (1, true)] {
            sqlx::query(
                "INSERT INTO tasks (pid, plan_pid, parent_task_pid, title)
                 SELECT gen_random_uuid(), $1::uuid, $2::uuid, 'More ' || n FROM generate_series(1, $3) AS n",
            )
            .bind(&plan)
            .bind(&parent)
            .bind(rows)
            .execute(db::pool(&ctx))
            .await
            .expect("more tasks");
            let v: Value = request
                .get(&format!("/api/plans/{plan}/tasks/{parent}/rollup"))
                .await
                .json();
            assert_eq!(v["truncated"], cut, "{v}");
        }
    })
    .await;
}

/// The limit of the work that is counted falls after the window, and an answer that stopped says so.
/// The whole-life forecast of a programme adds up at most 2,000 of the plans beneath it.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_programmes_forecast_says_when_it_left_plans_out() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let programme: uuid::Uuid = sqlx::query_scalar(
            "INSERT INTO plans (pid, kind, name, data) VALUES (gen_random_uuid(), 'Program', 'Wide', '{\"name\": \"Wide\"}') RETURNING pid",
        )
        .fetch_one(db)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO plans (pid, name, data, parent_pid)
             SELECT gen_random_uuid(), 'Part ' || n, jsonb_build_object('name', 'Part ' || n, 'parent_ref', $1::text), $1
             FROM generate_series(1, 2000) n",
        )
        .bind(programme)
        .execute(db)
        .await
        .unwrap();
        let truncated = async || {
            let money: Value = request.get("/api/portfolio-money").await.json();
            let shown = money["programmes"].as_array().unwrap().iter();
            shown.clone().find(|p| p["name"] == "Wide").unwrap()["whole_life_forecast"]["truncated"].clone()
        };
        assert_eq!(truncated().await, json!(false), "every plan was reached");
        // One beneath the last of them is not.
        sqlx::query(
            "INSERT INTO plans (pid, name, data, parent_pid)
             SELECT gen_random_uuid(), 'Deeper', '{\"name\": \"Deeper\"}', pid FROM plans WHERE name = 'Part 2000'",
        )
        .execute(db)
        .await
        .unwrap();
        assert_eq!(truncated().await, json!(true));
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn the_flow_distribution_counts_the_window_and_says_when_it_stopped() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let plan = plan_of(&request, "Project", "Mixed work").await;
        let path = format!("/api/plans/{plan}/flow-distribution");
        // Work of long ago, more of it than is read.
        run(
            &ctx,
            "INSERT INTO tasks (pid, plan_pid, title, flow_type, done_at)
             SELECT gen_random_uuid(), $1::uuid, 'Old ' || n, 'defect', now() - interval '2 years'
             FROM generate_series(1, 5001) AS n",
            &plan,
        )
        .await;
        run(
            &ctx,
            "INSERT INTO tasks (pid, plan_pid, title, flow_type, done_at)
             VALUES (gen_random_uuid(), $1::uuid, 'New', 'feature', now() - interval '1 day')",
            &plan,
        )
        .await;
        let v: Value = request.get(&path).await.json();
        assert_eq!(v["distribution"]["total"], 1, "{v}");
        assert_eq!(v["truncated"], false, "{v}");
        run(
            &ctx,
            "UPDATE tasks SET done_at = now() - interval '2 days' WHERE plan_pid = $1::uuid",
            &plan,
        )
        .await;
        let v: Value = request.get(&path).await.json();
        assert_eq!(v["distribution"]["total"], 5000, "{v}");
        assert_eq!(v["truncated"], true, "{v}");
    })
    .await;
}

/// The records that point at one, and the plans a proposal is compared with.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn what_is_looked_up_says_when_it_was_cut() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let plan = plan_of(&request, "Project", "Looked up").await;
        let risk: Value = request
            .post(&format!("/api/plans/{plan}/risks"))
            .json(&json!({ "title": "Late", "probability": 3, "impact": 3 }))
            .await
            .json();
        let risk = pid_of(&risk);
        let asked: Value = request
            .post("/api/proposals")
            .json(&json!({ "title": "Look up", "kind_target": "Project" }))
            .await
            .json();
        let asked = pid_of(&asked);
        // `$1` is the plan, `$2` the record, `$3` how many.
        let store = |sql: &'static str, record: String, rows: i32| {
            let (ctx, plan) = (ctx.clone(), plan.clone());
            async move {
                sqlx::query(sql)
                    .bind(plan)
                    .bind(record)
                    .bind(rows)
                    .execute(db::pool(&ctx))
                    .await
                    .unwrap_or_else(|e| panic!("{sql}: {e}"));
            }
        };
        for (rows, cut) in [(100, false), (1, true)] {
            store(
                "INSERT INTO lessons (pid, plan_pid, occasion, category, summary, link_kind, link_pid)
                 SELECT gen_random_uuid(), $1::uuid, 'closure', 'went_well', 'Lesson ' || n, 'risk', $2::uuid
                 FROM generate_series(1, $3) AS n",
                risk.clone(),
                rows,
            )
            .await;
            let v: Value = request
                .get(&format!("/api/plans/{plan}/references?kind=risk&pid={risk}"))
                .await
                .json();
            assert_eq!(v["truncated"], cut, "{v}");
            assert_eq!(v["count"], 100, "{v}");

            store(
                "INSERT INTO risks (pid, plan_pid, title, probability, impact, status, review_date)
                 SELECT gen_random_uuid(), $1::uuid, 'Unseen ' || n, 1, 1, 'open', '2026-01-05'
                 FROM generate_series(1, $3) AS n WHERE $2 <> ''",
                risk.clone(),
                rows,
            )
            .await;
        }
        let v: Value = request.get("/api/risk/heatmap").await.json();
        assert_eq!(v["overdue_reviews"].as_array().map(Vec::len), Some(10));
        assert_eq!(v["overdue_reviews_total"], 101, "{v}");

        // One plan is stored already, and it has lessons.
        for (rows, compared, scanned) in [(499, false, false), (1, true, false), (500, true, true)] {
            store(
                "WITH made AS (
                     INSERT INTO plans (pid, kind, name, data)
                     SELECT gen_random_uuid(), 'Project', 'Other ' || n, data
                     FROM plans, generate_series(1, $3) AS n WHERE pid = $1::uuid AND $2 <> '' RETURNING pid)
                 INSERT INTO lessons (pid, plan_pid, occasion, category, summary)
                 SELECT gen_random_uuid(), pid, 'closure', 'went_well', 'Lesson' FROM made",
                risk.clone(),
                rows,
            )
            .await;
            for (what, cut) in [("lessons", compared), ("duplicates", scanned)] {
                let answer = request.get(&format!("/api/proposals/{asked}/{what}")).await;
                answer.assert_status_ok();
                assert_eq!(
                    answer.headers().contains_key("x-list-truncated"),
                    cut,
                    "{what} after {rows} more"
                );
            }
        }
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL)"]
async fn an_expiry_sweep_reports_only_files_left_for_the_next_sweep() {
    use project_portfolio_management::controllers::bulk::run_sweep;
    super::isolate_search_index();
    request::<App, _, _>(|_request, ctx| async move {
        for (rows, deleted, cut) in [(1000, 1000, false), (1001, 1000, true), (0, 1, false)] {
            // The keys represent files already absent. Their tombstones must still be recorded.
            sqlx::query(
                "INSERT INTO artifacts (pid, kind, filename, content_type, size_bytes, sha256, storage_key, expires_at)
                 SELECT gen_random_uuid(), 'export', 'test', 'text/plain', 0, repeat('0',64),
                        'ab/cd/' || gen_random_uuid(), now() - interval '1 day' FROM generate_series(1,$1)",
            )
            .bind(rows)
            .execute(db::pool(&ctx))
            .await.unwrap();
            let result = run_sweep(&ctx).await.unwrap();
            assert_eq!(result["artifacts_deleted"], deleted);
            assert_eq!(result["artifacts_capped"], cut);
        }
    }).await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL)"]
async fn unlink_counts_only_positive_figures_and_reports_withdrawals_left_out() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let pool = pid_of(&request.post("/api/skill-pools")
            .json(&json!({"name":"Engineering","roles":["developer"],"skills":["rust"]})).await.json());
        let path = format!("/api/skill-pools/{pool}/peer-link");
        for (rows, cut) in [(2400, false), (2401, true)] {
            let peer = uuid::Uuid::new_v4().to_string();
            request.put(&path).json(&json!({"peer_pool_ref":peer})).await.assert_status_ok();
            sqlx::query(
                "INSERT INTO peer_demand_sends (pid, pool_pid, plan_pid, month, peer_pool_ref, fte_centi,
                                              peer_event_id, version_at, outcome)
                 SELECT gen_random_uuid(), $1::uuid, gen_random_uuid(), '2026-01-01', $2, n,
                        gen_random_uuid()::text, now() - interval '1 day', 'sent' FROM generate_series(0,$3) n",
            )
            .bind(&pool).bind(&peer).bind(rows)
            .execute(db::pool(&ctx)).await.unwrap();
            // No caller token, so the fixture cannot contact a workforce service.
            let answer = request.put(&path).json(&json!({"peer_pool_ref":null})).await;
            answer.assert_status_ok();
            let body: Value = answer.json();
            assert_eq!(body["peer_demand_withdrawals"].as_array().unwrap().len(), 2400);
            assert_eq!(body["peer_demand_withdrawals_truncated"], cut);
        }
    }).await;
}
