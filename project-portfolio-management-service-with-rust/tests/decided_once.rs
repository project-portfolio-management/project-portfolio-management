//! What a request decides holds when it writes (AU-134, AU-174): each case makes a change that is not committed yet,
//! starts a request that must take it into account, and commits the change once the request waits for it.
//!
//! Its **own process** (`own_process!`): it needs a pool of more than one connection.
//!
//! `#[ignore]`d — needs PostgreSQL via `DB_URL`. Run with `cargo test --test main decided_once:: -- --ignored`.

use crate::reparent_lock::{release, until_it_waits};
use axa_test::prelude::*;
use axum::body::Bytes;
use project_portfolio_management::app::App;
use project_portfolio_management::db::{self, Tx};
use serde_json::{Value, json};

/// Run `sql`, with `binds`, in a transaction that stays open.
async fn uncommitted(ctx: &axa::AppContext, steps: &[(&'static str, &[&str])]) -> Tx {
    let mut holder = db::begin(ctx).await.expect("begin");
    for (sql, binds) in steps {
        let mut statement = sqlx::query(*sql);
        for bind in *binds {
            statement = statement.bind(*bind);
        }
        statement.execute(holder.conn()).await.expect("change");
    }
    holder
}

/// The `pid` of what a request makes.
async fn made(request: &axa_test::TestServer, url: &str, body: Value) -> String {
    let answer = request.post(url).json(&body).await;
    answer.assert_status_ok();
    answer.json::<Value>()["pid"].as_str().expect("pid").into()
}

async fn count(ctx: &axa::AppContext, sql: &'static str, bind: &str) -> i64 {
    sqlx::query_scalar(sql)
        .bind(bind)
        .fetch_one(db::pool(ctx))
        .await
        .expect("count")
}

/// AU-174: two imports of one file at the same moment make each plan once. A row with a key changes the plan the other
/// import made; a row without one is held for review.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main decided_once:: -- --ignored`"]
async fn two_imports_of_one_file_make_each_plan_once() {
    axa_test::own_process!();
    let dir = tempfile::tempdir().expect("tempdir");
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read these variables yet.
    unsafe {
        std::env::set_var("DB_MAX_CONNECTIONS", "8");
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR", dir.path());
    }
    request::<App, _, _>(|request, ctx| async move {
        for (row, outcome) in [
            (
                json!({ "name": "Imported twice, with a key", "kind": "Project",
                        "identifiers": [{ "scheme": "JiraProjectKey", "value": "TWICE" }] }),
                "unchanged",
            ),
            (
                json!({ "name": "Imported twice, without a key", "kind": "Project" }),
                "queued_for_review",
            ),
        ] {
            let name = row["name"].as_str().expect("name").to_string();
            // What the other import does until it commits.
            let holder = uncommitted(
                &ctx,
                &[
                    ("SELECT pg_advisory_xact_lock(hashtext('plan-import:all'))", &[]),
                    (
                        "INSERT INTO plans (pid, kind, name, data) VALUES (gen_random_uuid(), 'Project', $1, $2::jsonb)",
                        &[&name, &row.to_string()],
                    ),
                ],
            )
            .await;
            let import = request
                .post("/api/plans/import?format=jsonl&on_keyless=review")
                .content_type("text/plain")
                .bytes(Bytes::from(row.to_string()));
            let (queued, waited) = release(holder, async move { import.await }).await;
            assert_eq!(
                count(&ctx, "SELECT COUNT(*) FROM plans WHERE name = $1", &name).await,
                1,
                "{name}"
            );
            assert!(waited, "{}", queued.text());
            let id = queued.json::<Value>()["job_id"].as_str().expect("job").to_string();
            let job: Value = request.get(&format!("/api/plans/import/{id}")).await.json();
            assert_eq!(
                count(
                    &ctx,
                    match outcome {
                        "unchanged" => "SELECT COUNT(*) FROM bulk_job_rows WHERE job_pid = $1::uuid AND outcome IN ('unchanged', 'updated')",
                        _ => "SELECT COUNT(*) FROM bulk_job_rows WHERE job_pid = $1::uuid AND outcome = 'queued_for_review'",
                    },
                    &id
                )
                .await,
                1,
                "{job}"
            );
        }
    })
    .await;
}

/// AU-174: of two bookings of one person made firm at the same moment, the second counts the first.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main decided_once:: -- --ignored`"]
async fn two_bookings_made_firm_at_once_do_not_pass_the_capacity_check_together() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read this variable yet.
    unsafe { std::env::set_var("DB_MAX_CONNECTIONS", "8") };
    request::<App, _, _>(|request, ctx| async move {
        let plan = made(
            &request,
            "/api/plans",
            json!({ "kind": "Project", "name": "Booked" }),
        )
        .await;
        let url = format!("/api/plans/{plan}/allocations");
        for (n, placeholder) in [(1, false), (2, true)] {
            let person = format!("person:0c4f1e2a-0000-4000-8000-00000000000{n}");
            let first = made(
                &request,
                &url,
                json!({ "person_ref": person, "percent": 60, "booking": "proposed",
                "start_date": "2026-10-05", "end_date": "2026-10-09" }),
            )
            .await;
            let mut second =
                json!({ "percent": 60, "start_date": "2026-10-05", "end_date": "2026-10-09" });
            if placeholder {
                second["placeholder"] = json!(true);
                second["role"] = json!("engineer");
            } else {
                second["person_ref"] = json!(person);
                second["booking"] = json!("proposed");
            }
            let second = made(&request, &url, second).await;
            let holder = uncommitted(
                &ctx,
                &[
                    (
                        "SELECT pg_advisory_xact_lock(hashtext('availability:' || $1))",
                        &[&person],
                    ),
                    (
                        "UPDATE allocations SET booking = 'committed' WHERE pid = $1::uuid",
                        &[&first],
                    ),
                ],
            )
            .await;
            let firm = async {
                if placeholder {
                    request
                        .post(&format!("{url}/{second}/resolve"))
                        .json(&json!({ "person_ref": person }))
                        .await
                } else {
                    request.post(&format!("{url}/{second}/commit")).await
                }
            };
            let (answer, _) = release(holder, firm).await;
            assert_eq!(answer.status_code(), 409, "{}", answer.text());
            assert!(answer.text().contains("over_capacity"), "{}", answer.text());
        }

        // A booking removed meanwhile is not made firm.
        let gone = made(
            &request,
            &url,
            json!({ "person_ref": "person:0c4f1e2a-0000-4000-8000-000000000003",
            "percent": 10, "booking": "proposed" }),
        )
        .await;
        let holder = uncommitted(
            &ctx,
            &[(
                "UPDATE allocations SET deleted_at = now() WHERE pid = $1::uuid",
                &[&gone],
            )],
        )
        .await;
        let (answer, waited) = release(holder, async {
            request.post(&format!("{url}/{gone}/commit")).await
        })
        .await;
        assert!(waited);
        assert_eq!(answer.status_code(), 404, "{}", answer.text());
    })
    .await;
}

/// AU-134: what another request decided at the same moment stands. Each case is refused, or counts on, and leaves nothing
/// of its own behind.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main decided_once:: -- --ignored`"]
async fn a_decision_made_at_the_same_moment_stands() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read this variable yet.
    unsafe { std::env::set_var("DB_MAX_CONNECTIONS", "8") };
    request::<App, _, _>(|request, ctx| async move {
        let made = async |url: &str, body: Value| made(&request, url, body).await;
        let idea = async |title: &str| made("/api/ideas", json!({ "title": title })).await;
        let plan = made("/api/plans", json!({ "kind": "Project", "name": "Decided" })).await;
        let p = format!("/api/plans/{plan}");

        let sprint = made(&format!("{p}/sprints"), json!({ "name": "S1", "starts_on": "2026-10-05",
            "ends_on": "2026-10-16" })).await;
        let notes = format!("{p}/sprints/{sprint}/notes");
        let note = made(&notes, json!({ "category": "action", "body": "Once" })).await;
        let control = made(&format!("{p}/controls"), json!({ "name": "Floor", "timing": "concurrent",
            "metric": "flow_efficiency", "target_value": 1500, "comparator": "at_least" })).await;
        let reading = made(&format!("/api/controls/{control}/readings"),
            json!({ "value": 600, "method": "automatic" })).await;
        let actions = format!("/api/readings/{reading}/actions");
        let act = json!({ "kind": "correct", "description": "Once" });
        let (first, second) = (made(&actions, act.clone()).await, made(&actions, act).await);
        let (dismissed, converted) =
            (idea("Dismissed").await, idea("Converted").await);
        let scenario = made("/api/scenarios", json!({ "name": "One", "plan_pids": [plan] })).await;
        let undone = made("/api/scenarios", json!({ "name": "Two", "plan_pids": [plan] })).await;
        request.post(&format!("/api/scenarios/{undone}/commit")).await.assert_status_ok();
        let task = made(&format!("{p}/tasks"), json!({ "title": "Blocked" })).await;
        let later = made("/api/scheduled-actions", json!({ "subject_kind": "task", "subject_pid": task,
            "action_kind": "notify", "in_days": 1, "message": "Later",
            "recipient_ref": "person:0c4f1e2a-0000-4000-8000-00000000000a" })).await;
        let rows = "SELECT (SELECT COUNT(*) FROM tasks) + (SELECT COUNT(*) FROM proposals)
                         + (SELECT COUNT(*) FROM issues) + (SELECT COUNT(*) FROM audit_logs)
                    WHERE $1 = ''";

        // (what the other request did, on which row, the request that comes second, its answer)
        let cases: Vec<(&'static str, &str, String, u16)> = vec![
            ("UPDATE sprint_notes SET task_pid = gen_random_uuid() WHERE pid = $1::uuid", &note,
             format!("POST {notes}/{note}/convert"), 422),
            ("UPDATE control_actions SET converted_task_pid = gen_random_uuid() WHERE pid = $1::uuid", &first,
             format!("POST /api/actions/{first}/convert"), 422),
            ("UPDATE control_actions SET converted_task_pid = gen_random_uuid() WHERE pid = $1::uuid", &second,
             format!("POST /api/actions/{second}/convert?to=issue"), 422),
            ("UPDATE ideas SET status = 'converted' WHERE pid = $1::uuid", &dismissed,
             format!("POST /api/ideas/{dismissed}/dismiss"), 422),
            ("UPDATE ideas SET status = 'dismissed' WHERE pid = $1::uuid", &converted,
             format!("POST /api/ideas/{converted}/convert"), 422),
            ("UPDATE scenarios SET status = 'committed', committed_at = now() WHERE pid = $1::uuid", &scenario,
             format!("POST /api/scenarios/{scenario}/commit"), 422),
            ("UPDATE scenarios SET status = 'draft', committed_at = NULL WHERE pid = $1::uuid", &undone,
             format!("POST /api/scenarios/{undone}/rollback"), 409),
            ("UPDATE scheduled_actions SET status = 'fired', fired_at = now() WHERE pid = $1::uuid", &later,
             format!("DELETE /api/scheduled-actions/{later}"), 422),
        ];
        let mut wrong = Vec::new();
        for (meanwhile, row, wanted, status) in cases {
            let before = count(&ctx, rows, "").await;
            let holder = uncommitted(&ctx, &[(meanwhile, &[row])]).await;
            let (method, url) = wanted.split_once(' ').expect("method");
            let (answer, waited) = release(holder, async {
                if method == "DELETE" {
                    request.delete(url).await
                } else {
                    request.post(url).json(&json!({ "kind_target": "Project" })).await
                }
            })
            .await;
            let written = count(&ctx, rows, "").await - before;
            if answer.status_code() != status || !waited || written != 0 {
                wrong.push(format!("{wanted}: {}, {written} rows", answer.status_code()));
            }
        }

        assert!(wrong.is_empty(), "{wrong:#?}");
    })
    .await;
}

/// AU-134: two votes at once are two votes, and two requests at once raise one issue from a risk or a blocked task.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main decided_once:: -- --ignored`"]
async fn no_vote_is_lost_and_a_source_raises_one_issue() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read this variable yet.
    unsafe { std::env::set_var("DB_MAX_CONNECTIONS", "8") };
    request::<App, _, _>(|request, ctx| async move {
        let made = async |url: &str, body: Value| made(&request, url, body).await;
        let plan = made("/api/plans", json!({ "kind": "Project", "name": "Raised" })).await;
        let p = format!("/api/plans/{plan}");
        let voted = made("/api/ideas", json!({ "title": "Voted" })).await;
        let risk = made(&format!("{p}/risks"), json!({ "title": "Fails", "probability": 4, "impact": 5 })).await;
        let task = made(&format!("{p}/tasks"), json!({ "title": "Blocked" })).await;
        sqlx::query("UPDATE tasks SET status = 'blocked' WHERE pid = $1::uuid")
            .bind(&task)
            .execute(db::pool(&ctx))
            .await
            .expect("blocked");
        let mut wrong = Vec::new();

        let holder = uncommitted(
            &ctx,
            &[("UPDATE ideas SET votes = votes + 1 WHERE pid = $1::uuid", &[&voted])],
        )
        .await;
        let (answer, _) =
            release(holder, async { request.post(&format!("/api/ideas/{voted}/vote")).await }).await;
        if answer.json::<Value>()["votes"] != 2 {
            wrong.push(format!("vote: {}", answer.text()));
        }

        // One open issue for each source.
        for (held, issue, source, url) in [
            ("SELECT 1 FROM risks WHERE pid = $1::uuid FOR UPDATE",
             "INSERT INTO issues (pid, plan_pid, title, kind, severity, status, status_category, raised_on, reported_at, source_risk_pid)
              VALUES (gen_random_uuid(), $1::uuid, 'Raised', 'risk', 'high', 'open', 'todo', '2026-10-05', now(), $2::uuid)",
             &risk, "from-risk"),
            ("SELECT 1 FROM tasks WHERE pid = $1::uuid FOR UPDATE",
             "INSERT INTO issues (pid, plan_pid, title, kind, severity, status, status_category, raised_on, reported_at, source_task_pid)
              VALUES (gen_random_uuid(), $1::uuid, 'Raised', 'blocker', 'med', 'open', 'todo', '2026-10-05', now(), $2::uuid)",
             &task, "from-task"),
        ] {
            let holder = uncommitted(&ctx, &[(held, &[source]), (issue, &[&plan, source])]).await;
            let (answer, _) = release(holder, async {
                request.post(&format!("{p}/issues/{url}/{source}")).await
            })
            .await;
            if answer.status_code() != 409 {
                wrong.push(format!("{url}: {}", answer.status_code()));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    })
    .await;
}

/// AU-134: of two programmes that start at the same moment, one takes the last place, and the other waits in the queue.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main decided_once:: -- --ignored`"]
async fn two_programmes_do_not_both_take_the_last_place() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read these variables yet.
    unsafe {
        std::env::set_var("DB_MAX_CONNECTIONS", "8");
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_WIP_LIMIT", "1");
    }
    request::<App, _, _>(|request, ctx| async move {
        let mut programmes = Vec::new();
        for name in ["First", "Second"] {
            let pid = made(&request, "/api/plans", json!({ "kind": "Program", "name": name })).await;
            for phase in ["initiating", "planning"] {
                request
                    .put(&format!("/api/plans/{pid}/phase"))
                    .json(&json!({ "phase": phase }))
                    .await
                    .assert_status_ok();
            }
            programmes.push(pid);
        }
        let holder = uncommitted(
            &ctx,
            &[
                ("SELECT pg_advisory_xact_lock(hashtext('programme-start:all'))", &[]),
                ("UPDATE plans SET phase = 'executing' WHERE pid = $1::uuid", &[&programmes[0]]),
            ],
        )
        .await;
        let url = format!("/api/plans/{}/phase", programmes[1]);
        let start = async |body: Value| request.put(&url).json(&body).await;
        let (answer, _) = release(holder, start(json!({ "phase": "executing" }))).await;
        assert_eq!(answer.status_code(), 422, "{}", answer.text());
        assert!(answer.text().contains("start_refused"), "{}", answer.text());
        let waiting = "SELECT COUNT(*) FROM start_queue_entries WHERE plan_pid = $1::uuid AND status = 'waiting'";
        assert_eq!(count(&ctx, waiting, &programmes[1]).await, 1);

        // An override starts it, is recorded with the move, and takes it out of the queue.
        start(json!({ "phase": "executing", "start_override_reason": "The board asked for it" }))
            .await
            .assert_status_ok();
        assert_eq!(count(&ctx, waiting, &programmes[1]).await, 0);
        let overrides = "SELECT COUNT(*) FROM start_overrides WHERE plan_pid = $1::uuid";
        assert_eq!(count(&ctx, overrides, &programmes[1]).await, 1);

        // A programme in delivery needs no place to go back a phase; one that was taken out of delivery meanwhile does.
        let first = format!("/api/plans/{}/phase", programmes[0]);
        request.put(&first).json(&json!({ "phase": "controlling" })).await.assert_status_ok();
        let holder = uncommitted(
            &ctx,
            &[("UPDATE plans SET phase = 'planning' WHERE pid = $1::uuid", &[&programmes[0]])],
        )
        .await;
        let back = json!({ "phase": "executing", "reason": "There is more to build" });
        let (answer, waited) = release(holder, async { request.put(&first).json(&back).await }).await;
        assert!(waited);
        assert_eq!(answer.status_code(), 422, "{}", answer.text());
        assert!(answer.text().contains("start_refused"), "{}", answer.text());
        assert_eq!(count(&ctx, waiting, &programmes[0]).await, 1);
    })
    .await;
}

/// What the other request did, the request that comes second, its body and its answer; then a count to find, of what, and
/// how many.
type Case<'a> = (
    Vec<(&'static str, Vec<&'a str>)>,
    String,
    Value,
    u16,
    &'static str,
    &'a str,
    i64,
);

/// Run each case, and tell those that went otherwise.
async fn overtake(
    request: &axa_test::TestServer,
    ctx: &axa::AppContext,
    cases: Vec<Case<'_>>,
) -> Vec<String> {
    let mut wrong = Vec::new();
    for (meanwhile, wanted, body, status, sql, of, found) in cases {
        let steps: Vec<(&'static str, &[&str])> =
            meanwhile.iter().map(|(s, b)| (*s, b.as_slice())).collect();
        let holder = uncommitted(ctx, &steps).await;
        let (method, url) = wanted.split_once(' ').expect("method");
        let (answer, _) = release(holder, async {
            let call = if method == "PUT" {
                request.put(url)
            } else {
                request.post(url)
            };
            call.json(&body).await
        })
        .await;
        let there = count(ctx, sql, of).await;
        if answer.status_code() != status || there != found {
            wrong.push(format!(
                "{wanted}: {} ({there} rows): {}",
                answer.status_code(),
                answer.text()
            ));
        }
    }
    wrong
}

/// AU-174: the smaller places. A request that another one overtook answers as it would have a moment later, and changes
/// only what it was asked to change.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main decided_once:: -- --ignored`"]
async fn a_request_that_was_overtaken_answers_as_if_it_came_later() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read this variable yet.
    unsafe { std::env::set_var("DB_MAX_CONNECTIONS", "8") };
    request::<App, _, _>(|request, ctx| async move {
        let made = async |url: &str, body: Value| made(&request, url, body).await;
        let plan = made("/api/plans", json!({ "kind": "Project", "name": "Overtaken" })).await;
        let p = format!("/api/plans/{plan}");
        let other = made("/api/plans", json!({ "kind": "Project", "name": "Follows" })).await;
        let mut tasks: Vec<String> = Vec::new();
        for (title, due) in [("A", "2026-10-05"), ("B", "2026-10-09"), ("C", "2026-10-12")] {
            let under = (title == "B").then(|| tasks[0].clone());
            let body = json!({ "title": title, "due_date": due, "parent_task_pid": under });
            tasks.push(made(&format!("{p}/tasks"), body).await);
        }
        let closing = "0c4f1e2a-0000-4000-8000-0000000000e1";
        sqlx::query(
            "INSERT INTO delivery_exceptions (pid, plan_pid, status, opened_at, opened_value, worst_value, worsened_count)
             VALUES ($1::uuid, $2::uuid, 'open', now(), 'red', 'red', 0)",
        )
        .bind(closing)
        .bind(&other)
        .execute(db::pool(&ctx))
        .await
        .expect("exception");
        let canvas = made("/api/canvases", json!({ "template": "swot", "title": "Moved" })).await;
        let item = made(&format!("/api/canvases/{canvas}/items"), json!({ "box": "strengths", "body": "Old" })).await;
        made(&format!("{p}/risks"), json!({ "title": "Fails", "probability": 4, "impact": 5 })).await;
        let framework = json!({ "name": "Shared", "decision_model": "steering_committee",
            "escalation_path": [{ "level": 1, "body": "Board", "trigger": "a tolerance is forecast to be exceeded" }] });
        let shared = made("/api/governance-frameworks", framework.clone()).await;
        request.put(&format!("{p}/tolerances/risk")).json(&json!({ "limit": 5 })).await.assert_status_ok();

        let lock = "SELECT pg_advisory_xact_lock(hashtext($1))";
        let (tree, opening, standard, escalating) = (format!("task-tree:{plan}"), format!("delivery-exception:{plan}"),
            format!("standard-controls:{plan}"), format!("tolerance-escalation:{plan}"));
        let exception = "SELECT COUNT(*) FROM delivery_exceptions WHERE plan_pid = $1::uuid AND worsened_count = 1";
        let cases: Vec<Case> = vec![
            // An order that leaves out a task which came under the parent meanwhile.
            (vec![(lock, vec![&tree]), ("UPDATE tasks SET parent_task_pid = NULL WHERE pid = $1::uuid", vec![&tasks[1]])],
             format!("PUT {p}/task-order"), json!({ "order": [tasks[2], tasks[0]] }), 409,
             "SELECT COUNT(*) FROM tasks WHERE plan_pid = $1::uuid AND sibling_position IS NOT NULL", &plan, 0),
            // Each task under the other.
            (vec![(lock, vec![&tree]),
                  ("UPDATE tasks SET parent_task_pid = $1::uuid WHERE pid = $2::uuid", vec![&tasks[0], &tasks[1]])],
             format!("PUT {p}/tasks/{}", tasks[0]),
             json!({ "title": "A", "due_date": "2026-10-05", "parent_task_pid": tasks[1] }), 422,
             "SELECT COUNT(*) FROM tasks WHERE plan_pid = $1::uuid AND parent_task_pid IS NOT NULL", &plan, 1),
            // A due date that a relation made meanwhile does not allow.
            (vec![("SELECT 1 FROM tasks WHERE pid IN ($1::uuid, $2::uuid) ORDER BY id FOR SHARE", vec![&tasks[1], &tasks[2]]),
                  ("INSERT INTO task_relations (pid, from_task_pid, to_task_pid, kind)
                    VALUES (gen_random_uuid(), $1::uuid, $2::uuid, 'precedes')", vec![&tasks[1], &tasks[2]])],
             format!("PUT {p}/tasks/{}", tasks[2]), json!({ "title": "C", "due_date": "2026-10-06" }), 422,
             "SELECT COUNT(*) FROM tasks WHERE pid = $1::uuid AND due_date = '2026-10-12'", &tasks[2], 1),
            // The text of an item that was moved to another box.
            (vec![("UPDATE canvas_items SET box_key = 'threats' WHERE pid = $1::uuid", vec![&item])],
             format!("PUT /api/canvases/{canvas}/items/{item}"), json!({ "body": "New" }), 200,
             "SELECT COUNT(*) FROM canvas_items WHERE pid = $1::uuid AND box_key = 'threats' AND body = 'New'", &item, 1),
            // A second assessment that finds the plan's exception open.
            (vec![(lock, vec![&opening]),
                  ("INSERT INTO delivery_exceptions (pid, plan_pid, status, opened_at, opened_value, worst_value, worsened_count)
                    VALUES (gen_random_uuid(), $1::uuid, 'open', now(), 'amber_red', 'amber_red', 0)", vec![&plan])],
             format!("PUT {p}/delivery-confidence"),
             json!({ "value": "red", "kind": "self", "rationale": "The supplier has stopped the work" }), 200,
             exception, &plan, 1),
            // The cause of an exception that was closed.
            (vec![("UPDATE delivery_exceptions SET status = 'closed', closed_at = now(), decided_by = 'someone',
                    decision = 'Decided by the board' WHERE pid = $1::uuid", vec![closing])],
             format!("PUT /api/exceptions/{closing}"), json!({ "cause": "Late" }), 409,
             "SELECT COUNT(*) FROM delivery_exceptions WHERE pid = $1::uuid AND cause IS NULL", closing, 1),
            // The four standard controls, one of which is there.
            (vec![(lock, vec![&standard]),
                  ("INSERT INTO controls (pid, plan_pid, name, timing, metric, target_value, comparator, source_kind)
                    VALUES (gen_random_uuid(), $1::uuid, 'Ready', 'feedforward', 'gate_readiness', 1, 'at_least', 'metric')",
                   vec![&plan])],
             format!("POST {p}/controls/register-standard"),
             json!({ "work_in_progress_limit": 6, "cycle_time_p85_days": 10 }), 200,
             "SELECT COUNT(*) FROM controls WHERE plan_pid = $1::uuid", &plan, 4),
            // A red tolerance that was escalated.
            (vec![(lock, vec![&escalating]),
                  ("INSERT INTO escalations (pid, plan_pid, title, reason_kind, tolerance_dimension, level, raised_on)
                    VALUES (gen_random_uuid(), $1::uuid, 'Raised', 'tolerance', 'risk', 1, '2026-10-05')", vec![&plan])],
             format!("POST {p}/tolerances/escalate"), json!({}), 200,
             "SELECT COUNT(*) FROM escalations WHERE plan_pid = $1::uuid", &plan, 1),
            // A limit that was set for the first time.
            (vec![("INSERT INTO plan_tolerances (pid, plan_pid, dimension, limit_value)
                    VALUES (gen_random_uuid(), $1::uuid, 'cost', 10)", vec![&plan])],
             format!("PUT {p}/tolerances/cost"), json!({ "limit": 20 }), 200,
             "SELECT COUNT(*) FROM plan_tolerances WHERE plan_pid = $1::uuid AND dimension = 'cost' AND limit_value = 20",
             &plan, 1),
            // An edit of a framework that was edited, and the removal of one that a plan began to follow.
            (vec![("UPDATE frameworks SET version = 2 WHERE pid = $1::uuid", vec![&shared]),
                  ("INSERT INTO framework_versions (framework_pid, version, name, body)
                    SELECT pid, 2, name, body FROM frameworks WHERE pid = $1::uuid", vec![&shared])],
             format!("PUT /api/governance-frameworks/{shared}"), framework, 200,
             "SELECT COUNT(*) FROM frameworks WHERE pid = $1::uuid AND version = 3", &shared, 1),
            (vec![("SELECT 1 FROM frameworks WHERE pid = $1::uuid FOR UPDATE", vec![&shared]),
                  ("INSERT INTO plan_frameworks (pid, plan_pid, family, framework_pid, version)
                    VALUES (gen_random_uuid(), $1::uuid, 'governance', $2::uuid, 1)", vec![&other, &shared])],
             format!("POST /api/governance-frameworks/{shared}/delete"), json!({}), 409,
             "SELECT COUNT(*) FROM frameworks WHERE pid = $1::uuid AND deleted_at IS NULL", &shared, 1),
        ];
        let wrong = overtake(&request, &ctx, cases).await;
        assert!(wrong.is_empty(), "{wrong:#?}");
    })
    .await;
}

/// AU-174: a `precedes` relation and the due dates of its two tasks agree, whichever of them is written last.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main decided_once:: -- --ignored`"]
async fn a_precedes_relation_and_the_due_dates_agree_whichever_comes_last() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read this variable yet.
    unsafe { std::env::set_var("DB_MAX_CONNECTIONS", "8") };
    request::<App, _, _>(|request, ctx| async move {
        let plan = made(&request, "/api/plans", json!({ "kind": "Project", "name": "Dated" })).await;
        let p = format!("/api/plans/{plan}/tasks");
        let mut t: Vec<String> = Vec::new();
        for (title, due) in [("A", "2026-10-05"), ("B", "2026-10-09"), ("C", "2026-10-12"), ("D", "2026-10-14")] {
            t.push(made(&request, &p, json!({ "title": title, "due_date": due })).await);
        }
        let due = "UPDATE tasks SET due_date = $1::date WHERE pid = $2::uuid";
        let relate = [
            ("SELECT 1 FROM tasks WHERE pid IN ($1::uuid, $2::uuid) ORDER BY id FOR SHARE", vec![t[2].as_str(), &t[3]]),
            ("SELECT pg_advisory_xact_lock(hashtext('schedule-links:all'))", vec![]),
            ("INSERT INTO task_relations (pid, from_task_pid, to_task_pid, kind)
              VALUES (gen_random_uuid(), $1::uuid, $2::uuid, 'precedes')", vec![&t[2], &t[3]]),
        ];
        let to = |kind: &str, other: &str| json!({ "kind": kind, "to_task_pid": other });
        let precedes = "SELECT COUNT(*) FROM task_relations WHERE from_task_pid = $1::uuid AND kind = 'precedes'";
        let on = "SELECT COUNT(*) FROM tasks WHERE pid = $1::uuid AND due_date = '2026-10-14'";
        let cases: Vec<Case> = vec![
            // The due date first: of the task before, then of the task after.
            (vec![(due, vec!["2026-10-20", &t[0]])], format!("POST {p}/{}/relations", t[0]), to("precedes", &t[1]), 422,
             precedes, &t[0], 0),
            (vec![(due, vec!["2026-10-01", &t[2]])], format!("POST {p}/{}/relations", t[1]), to("precedes", &t[2]), 422,
             precedes, &t[1], 0),
            // A due date that now allows it.
            (vec![(due, vec!["2026-10-13", &t[2]])], format!("POST {p}/{}/relations", t[1]), to("precedes", &t[2]), 200,
             precedes, &t[1], 1),
            // The relation first, then the due date: by an edit and by a bulk edit.
            (relate.to_vec(), format!("PUT {p}/{}", t[3]), json!({ "title": "D", "due_date": "2026-10-10" }), 422,
             on, &t[3], 1),
            (vec![relate[1].clone(), (due, vec!["2026-10-13", &t[2]])], "POST /api/tasks/bulk".into(),
             json!({ "ids": [t[3]], "set": { "due_date": "2026-10-12" } }), 200, on, &t[3], 1),
        ];
        let wrong = overtake(&request, &ctx, cases).await;
        assert!(wrong.is_empty(), "{wrong:#?}");
        // Only a task that has such a relation, and a date that changes, needs the lock on the schedule's links.
        let free = made(&request, &p, json!({ "title": "E", "due_date": "2026-10-05" })).await;
        for (task, title, date, waits) in [(&free, "E", "2026-10-06", false), (&t[3], "D2", "2026-10-14", false),
            (&t[3], "D2", "2026-10-15", true)] {
            for url in [format!("{p}/{task}"), "/api/tasks/bulk".to_string()] {
                let holder = uncommitted(&ctx, &relate[1..2].iter().map(|(s, b)| (*s, b.as_slice())).collect::<Vec<_>>()).await;
                let bulk = url.ends_with("bulk");
                let (answer, waited) = release(holder, async {
                    if bulk {
                        request.post(&url).json(&json!({ "ids": [task], "set": { "due_date": date } })).await
                    } else {
                        request.put(&url).json(&json!({ "title": title, "due_date": date })).await
                    }
                })
                .await;
                answer.assert_status_ok();
                // The second of the two finds the date set.
                assert_eq!(waited, waits && !bulk, "{url} {title} {date}");
            }
        }
    })
    .await;
}

/// AU-174: a crossed threshold opens no exception while an override of it is in force, also one that was recorded while
/// the thresholds were being assessed.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main decided_once:: -- --ignored`"]
async fn a_threshold_run_sees_the_override_that_was_just_recorded() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read this variable yet.
    unsafe { std::env::set_var("DB_MAX_CONNECTIONS", "8") };
    request::<App, _, _>(|request, ctx| async move {
        let plan = made(&request, "/api/plans", json!({ "kind": "Program", "name": "Capped" })).await;
        let line = json!({ "category": "capex", "description": "Build", "currency": "GBP", "planned_minor": 100_000 });
        made(&request, &format!("/api/plans/{plan}/budget-lines"), line).await;
        let cap = json!({ "kind": "p80_cap", "cap_minor": 1, "currency": "GBP" });
        request.put(&format!("/api/plans/{plan}/thresholds")).json(&cap).await.assert_status_success();
        let sweep = async || request.post("/api/threshold-sweep").await.json::<Value>()["results"][0].clone();
        let opened = async || {
            let row = sweep().await;
            assert_eq!(row["outcome"], "opened", "{row}");
            row["exception_pid"].as_str().expect("exception").to_string()
        };
        let lock: (&'static str, &[&str]) = (
            "SELECT pg_advisory_xact_lock(hashtext('delivery-exception:' || $1))",
            &[&plan],
        );
        // A decision takes the lock of the run, so one of the two is first.
        let url = format!("/api/exceptions/{}/threshold-decision", opened().await);
        let stop = json!({ "action": "stop", "reason": "The money is better spent elsewhere" });
        let holder = uncommitted(&ctx, &[lock]).await;
        let (decided, waited) = release(holder, async { request.post(&url).json(&stop).await }).await;
        decided.assert_status_ok();
        assert!(waited, "a decision waits for the run");

        let exception = opened().await;
        let holder = uncommitted(
            &ctx,
            &[
                lock,
                ("UPDATE delivery_exceptions SET status = 'closed', closed_at = now(), decided_by = 'someone',
                  decision = 'override: the sponsor accepts it' WHERE pid = $1::uuid", &[&exception]),
                ("INSERT INTO threshold_decisions
                      (pid, exception_pid, plan_pid, threshold_kind, action, expiry, reason, decided_by, decided_on)
                  VALUES (gen_random_uuid(), $1::uuid, $2::uuid, 'p80_cap', 'override', CURRENT_DATE + 60,
                          'The sponsor accepts it', 'someone', CURRENT_DATE)", &[&exception, &plan]),
            ],
        )
        .await;
        let (overtaken, waited) = release(holder, sweep()).await;
        assert_eq!((&overtaken["outcome"], waited), (&json!("suppressed_by_override"), true), "{overtaken}");
        let open = "SELECT COUNT(*) FROM delivery_exceptions WHERE plan_pid = $1::uuid AND status = 'open'";
        assert_eq!(count(&ctx, open, &plan).await, 0);
    })
    .await;
}

/// A Jira export of the items `(key, parent)`, and an MS Project file of the tasks `(uid, outline level)`.
fn jira(items: &[(&str, &str)]) -> String {
    let rows = items
        .iter()
        .map(|(key, parent)| format!("{key},{key},To Do,{parent}\n"));
    format!(
        "Issue key,Summary,Status,Parent\n{}",
        rows.collect::<String>()
    )
}

fn mspdi(tasks: &[(u8, u8)]) -> String {
    let tasks = tasks.iter().map(|(uid, level)| {
        format!(
            "<Task><UID>{uid}</UID><Name>M{uid}</Name><OutlineLevel>{level}</OutlineLevel></Task>"
        )
    });
    let tasks = tasks.collect::<String>();
    format!(
        "<Project xmlns=\"http://schemas.microsoft.com/project\"><Tasks>{tasks}</Tasks></Project>"
    )
}

/// AU-174: whatever changes several tasks of a plan takes their rows in one order, so that no two such requests wait for
/// each other. While the first row is held, the request waits and holds none of the others.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main decided_once:: -- --ignored`"]
async fn whatever_changes_several_tasks_takes_them_in_one_order() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read this variable yet.
    unsafe { std::env::set_var("DB_MAX_CONNECTIONS", "8") };
    request::<App, _, _>(|request, ctx| async move {
        let source = made(&request, "/api/plans", json!({ "kind": "Project", "name": "Source" })).await;
        let mut from: Vec<String> = Vec::new();
        for title in ["One", "Two", "Three"] {
            from.push(made(&request, &format!("/api/plans/{source}/tasks"), json!({ "title": title })).await);
        }
        let template = made(&request, &format!("/api/plans/{source}/save-as-template"), json!({ "name": "Tasks" })).await;
        let plan: Value = request
            .post(&format!("/api/plans/from-template/{template}"))
            .json(&json!({ "name": "Ordered" }))
            .await
            .json();
        let p = format!("/api/plans/{}", plan["root_pid"].as_str().expect("root_pid"));
        // The template now lacks the first task and has another second one.
        request.delete(&format!("/api/plans/{source}/tasks/{}", from[0])).await.assert_status_ok();
        let second = json!({ "title": "Two", "points": 5 });
        request.put(&format!("/api/plans/{source}/tasks/{}", from[1])).json(&second).await.assert_status_ok();
        made(&request, &format!("/api/plan-templates/{template}/revise"), json!({ "from_plan": source })).await;
        let diff: Value = request.get(&format!("{p}/template-diff")).await.json();
        let accept: Vec<&str> = diff["changes"].as_array().expect("changes").iter()
            .map(|c| c["id"].as_str().expect("id")).collect();

        let (csv, xml) = (format!("{p}/import/jira?dry_run=false"), format!("{p}/import/mspdi?dry_run=false"));
        request.post(&csv).text(jira(&[("J-1", ""), ("J-2", ""), ("J-3", "")])).await.assert_status_ok();
        request.post(&xml).text(mspdi(&[(1, 1), (2, 1), (3, 1)])).await.assert_status_ok();
        let all: Vec<String> = sqlx::query_scalar(
            "SELECT t.pid::text FROM tasks t JOIN plans p ON p.pid = t.plan_pid WHERE '/api/plans/' || p.pid = $1 ORDER BY t.id",
        )
        .bind(&p)
        .fetch_all(db::pool(&ctx))
        .await
        .expect("tasks");
        assert_eq!(all.len(), 9);
        let reversed: Vec<&String> = all.iter().rev().collect();
        let edits: Vec<Value> = all[3..6].iter().rev()
            .map(|t| json!({ "op": "duration", "task_pid": t, "duration_days": 4 })).collect();
        let preview = request.post(&format!("{p}/sandbox/preview")).json(&json!({ "edits": edits })).await;
        preview.assert_status_ok();
        let etag = preview.header("etag").to_str().expect("etag").to_string();

        let mut wrong: Vec<&str> = Vec::new();
        for (what, tasks, write) in [
            ("sandbox", &all[3..6], request.post(&format!("{p}/sandbox/commit"))
                .add_header("if-match", etag).json(&json!({ "edits": edits, "reason": "what if" }))),
            ("order", &all[..], request.put(&format!("{p}/task-order")).json(&json!({ "order": reversed }))),
            ("jira", &all[3..6], request.post(&csv).text(jira(&[("J-3", ""), ("J-2", ""), ("J-1", "")]))),
            ("mspdi", &all[6..], request.post(&xml).text(mspdi(&[(3, 1), (2, 1), (1, 1)]))),
            ("template", &all[..2], request.post(&format!("{p}/template-sync"))
                .json(&json!({ "accept": accept, "overwrite_local": accept }))),
        ] {
            let mut holder = uncommitted(
                &ctx,
                &[("SELECT 1 FROM tasks WHERE pid = $1::uuid FOR UPDATE", &[&tasks[0]])],
            )
            .await;
            let mut write = std::pin::pin!(async { write.await });
            assert!(until_it_waits(&mut holder, write.as_mut()).await.is_none(), "{what} does not wait");
            for task in &tasks[1..] {
                let free = sqlx::query("SELECT 1 FROM tasks WHERE pid = $1::uuid FOR UPDATE NOWAIT")
                    .bind(task)
                    .execute(holder.conn())
                    .await;
                if free.is_err() {
                    wrong.push(what);
                    break;
                }
            }
            holder.commit().await.expect("commit");
            let answer = write.await;
            assert_eq!(answer.status_code(), 200, "{what}: {}", answer.text());
        }
        assert!(wrong.is_empty(), "these hold a later task while they wait for the first: {wrong:?}");
    })
    .await;
}

/// AU-174: an import sets parents under the lock that a change of a parent takes, and puts no task under itself, also
/// not through a task that is not in the file.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main decided_once:: -- --ignored`"]
async fn an_import_puts_no_task_under_itself() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read this variable yet.
    unsafe { std::env::set_var("DB_MAX_CONNECTIONS", "8") };
    request::<App, _, _>(|request, ctx| async move {
        let plan = made(&request, "/api/plans", json!({ "kind": "Project", "name": "Nested" })).await;
        let p = format!("/api/plans/{plan}");
        let (csv, xml) = (format!("{p}/import/jira?dry_run=false"), format!("{p}/import/mspdi?dry_run=false"));
        request.post(&csv).text(jira(&[("J-1", ""), ("J-2", ""), ("J-3", "")])).await.assert_status_ok();
        let own = made(&request, &format!("{p}/tasks"), json!({ "title": "Own" })).await;
        let lock: (&'static str, &[&str]) = ("SELECT pg_advisory_xact_lock(hashtext('task-tree:' || $1))", &[&plan]);
        let under = "UPDATE tasks SET parent_task_pid = (SELECT pid FROM tasks WHERE title = $1 AND plan_pid = $3::uuid)
                     WHERE title = $2 AND plan_pid = $3::uuid";
        // The file puts J-2 under J-1; meanwhile J-1 comes under a task that is under J-2.
        let holder = uncommitted(
            &ctx,
            &[lock, (under, &["J-2", "Own", &plan]), (under, &["Own", "J-1", &plan])],
        )
        .await;
        let file = jira(&[("J-1", ""), ("J-2", "J-1"), ("J-3", "J-1")]);
        let (answer, waited) = release(holder, async { request.post(&csv).text(file).await }).await;
        answer.assert_status_ok();
        let said: Value = answer.json();
        let parents: Vec<(String, Option<String>)> = sqlx::query_as(
            "SELECT t.title, p.title FROM tasks t LEFT JOIN tasks p ON p.pid = t.parent_task_pid
             WHERE t.plan_pid = $1::uuid ORDER BY t.title",
        )
        .bind(&plan)
        .fetch_all(db::pool(&ctx))
        .await
        .expect("parents");
        let expected = [("J-1", Some("Own")), ("J-2", None), ("J-3", Some("J-1")), ("Own", Some("J-2"))];
        assert_eq!(parents, expected.map(|(t, p)| (t.to_string(), p.map(str::to_string))), "{said}");
        assert!(waited);
        let left: Vec<&Value> = said["unmapped"].as_array().expect("unmapped").iter()
            .filter(|u| u["what"] == "parent").collect();
        assert_eq!((left.len(), &left[0]["key"]), (1, &json!("J-2")), "{said}");

        // An MS Project file says the parent of each of its tasks, so it needs only the lock.
        let holder = uncommitted(&ctx, &[lock]).await;
        let file = mspdi(&[(1, 1), (2, 2)]);
        let (answer, waited) = release(holder, async { request.post(&xml).text(file).await }).await;
        answer.assert_status_ok();
        assert!(waited, "the import takes the lock on the tree");
        // Unchanged by all this: the task made here.
        assert_eq!(count(&ctx, "SELECT COUNT(*) FROM tasks WHERE pid = $1::uuid AND title = 'Own'", &own).await, 1);
    })
    .await;
}

/// AU-134, AU-139: a plan or a proposal that is deleted while a scenario is committed is a member that is missing.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main decided_once:: -- --ignored`"]
async fn a_scenario_is_not_committed_with_a_member_that_was_just_deleted() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read this variable yet.
    unsafe { std::env::set_var("DB_MAX_CONNECTIONS", "8") };
    request::<App, _, _>(|request, ctx| async move {
        let made = async |url: &str, body: Value| made(&request, url, body).await;
        let stays = made("/api/plans", json!({ "kind": "Project", "name": "Stays" })).await;
        let plan = made("/api/plans", json!({ "kind": "Project", "name": "Goes" })).await;
        let proposal = made(
            "/api/proposals",
            json!({ "title": "Goes too", "kind_target": "projects" }),
        )
        .await;
        let first = json!({ "name": "One", "plan_pids": [stays, plan] });
        let first = made("/api/scenarios", first).await;
        let second = json!({ "name": "Two", "plan_pids": [stays], "proposal_pids": [proposal] });
        let second = made("/api/scenarios", second).await;
        let drafts = "SELECT COUNT(*) FROM scenarios WHERE pid = $1::uuid AND status = 'draft'";
        let cases: Vec<Case> = vec![
            (
                vec![(
                    "UPDATE plans SET deleted_at = now() WHERE pid = $1::uuid",
                    vec![&plan],
                )],
                format!("POST /api/scenarios/{first}/commit"),
                json!({}),
                422,
                drafts,
                &first,
                1,
            ),
            (
                vec![(
                    "UPDATE proposals SET deleted_at = now() WHERE pid = $1::uuid",
                    vec![&proposal],
                )],
                format!("POST /api/scenarios/{second}/commit"),
                json!({}),
                422,
                drafts,
                &second,
                1,
            ),
        ];
        let wrong = overtake(&request, &ctx, cases).await;
        assert!(wrong.is_empty(), "{wrong:#?}");
    })
    .await;
}

/// AU-174: a plan has one live escalation of a tolerance, whether a person raises it or the tolerance check does.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main decided_once:: -- --ignored`"]
async fn a_tolerance_has_one_live_escalation_however_it_is_raised() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read this variable yet.
    unsafe { std::env::set_var("DB_MAX_CONNECTIONS", "8") };
    request::<App, _, _>(|request, ctx| async move {
        let plan = made(&request, "/api/plans", json!({ "kind": "Project", "name": "Escalated" })).await;
        let url = format!("/api/plans/{plan}/escalations");
        let by_hand = |dimension: &str| {
            json!({ "title": "Beyond its limit", "reason_kind": "tolerance", "tolerance_dimension": dimension })
        };
        let of = "SELECT COUNT(*) FROM escalations WHERE plan_pid = $1::uuid AND tolerance_dimension = 'risk'";
        let cases: Vec<Case> = vec![
            // The tolerance check raises one at the same moment.
            (vec![("SELECT pg_advisory_xact_lock(hashtext('tolerance-escalation:' || $1))", vec![&plan]),
                  ("INSERT INTO escalations (pid, plan_pid, title, reason_kind, tolerance_dimension, level, raised_on)
                    VALUES (gen_random_uuid(), $1::uuid, 'Raised', 'tolerance', 'risk', 1, '2026-10-05')", vec![&plan])],
             format!("POST {url}"), by_hand("risk"), 409, of, &plan, 1),
            // Another tolerance, and another reason, are their own.
            (vec![], format!("POST {url}"), by_hand("cost"), 200, of, &plan, 1),
            (vec![], format!("POST {url}"), json!({ "title": "Vendor", "reason_kind": "risk" }), 200, of, &plan, 1),
            // One that was answered does not stop the next.
            (vec![("SELECT pg_advisory_xact_lock(hashtext('tolerance-escalation:' || $1))", vec![&plan]),
                  ("UPDATE escalations SET status = 'withdrawn' WHERE plan_pid = $1::uuid
                    AND tolerance_dimension = 'risk'", vec![&plan])],
             format!("POST {url}"), by_hand("risk"), 200, of, &plan, 2),
        ];
        let wrong = overtake(&request, &ctx, cases).await;
        assert!(wrong.is_empty(), "{wrong:#?}");
    })
    .await;
}

/// AU-174: the audit row of a plan that follows another framework names the one it followed until then.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main decided_once:: -- --ignored`"]
async fn the_audit_row_names_the_framework_that_was_followed_until_then() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read this variable yet.
    unsafe { std::env::set_var("DB_MAX_CONNECTIONS", "8") };
    request::<App, _, _>(|request, ctx| async move {
        let plan = made(&request, "/api/plans", json!({ "kind": "Project", "name": "Follows" })).await;
        let mut frameworks: Vec<String> = Vec::new();
        for name in ["First", "Second"] {
            let body = json!({ "name": name, "decision_model": "steering_committee" });
            frameworks.push(made(&request, "/api/governance-frameworks", body).await);
        }
        let url = format!("PUT /api/plans/{plan}/governance-framework");
        let lock = "SELECT pg_advisory_xact_lock(hashtext('plan-framework:' || $1))";
        let follow = "INSERT INTO plan_frameworks (pid, plan_pid, family, framework_pid, version)
                      VALUES (gen_random_uuid(), $1::uuid, 'governance', $2::uuid, 1)";
        let named = "SELECT COUNT(*) FROM audit_logs WHERE action LIKE 'framework_%linked'
                     AND snapshot->'before'->>'framework_pid' = $1";
        let unlinked = "SELECT COUNT(*) FROM audit_logs WHERE action = 'framework_unlinked' AND entity_pid = $1::uuid";
        let cases: Vec<Case> = vec![
            (vec![(lock, vec![&plan]), (follow, vec![&plan, &frameworks[0]])],
             url.clone(), json!({ "framework_pid": frameworks[1] }), 200, named, &frameworks[0], 1),
            // The plan stopped following one meanwhile: there is nothing left to undo.
            (vec![(lock, vec![&plan]), ("DELETE FROM plan_frameworks WHERE plan_pid = $1::uuid", vec![&plan])],
             url.clone(), json!({ "framework_pid": null }), 200, unlinked, &plan, 0),
            (vec![(lock, vec![&plan]), (follow, vec![&plan, &frameworks[1]])],
             url, json!({ "framework_pid": null }), 200, unlinked, &plan, 1),
        ];
        let wrong = overtake(&request, &ctx, cases).await;
        assert!(wrong.is_empty(), "{wrong:#?}");
    })
    .await;
}
