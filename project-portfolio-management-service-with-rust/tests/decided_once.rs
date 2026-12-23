//! What a request decides holds when it writes (AU-134, AU-174): each case makes a change that is not committed yet,
//! starts a request that must take it into account, and commits the change once the request waits for it.
//!
//! Its **own process** (`own_process!`): it needs a pool of more than one connection.
//!
//! `#[ignore]`d — needs PostgreSQL via `DB_URL`. Run with `cargo test --test main decided_once:: -- --ignored`.

use crate::reparent_lock::release;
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
    })
    .await;
}
