//! Writers of a task act on what is there when they write (AU-27): each case holds an uncommitted change to a task,
//! starts a request, waits until it blocks on the row, then lets the change commit.
//!
//! Its **own process** (`own_process!`): it sets a pool of more than one connection.
//!
//! `#[ignore]`d — needs PostgreSQL via `DB_URL`. Run with `cargo test --test main task_write_races:: -- --ignored`.

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use serde_json::{Value, json};

const ANA: &str = "person:3f2c6b7e-0000-4000-8000-0000000000a1";
const BEN: &str = "person:3f2c6b7e-0000-4000-8000-0000000000b1";
const CAT: &str = "person:3f2c6b7e-0000-4000-8000-0000000000c1";

/// Run `request` while `change` to task `task` is made but not committed; commit once something waits for the lock.
async fn after_change<T>(
    ctx: &axa::AppContext,
    change: &str,
    task: &str,
    request: impl Future<Output = T>,
) -> T {
    let sql = format!("UPDATE tasks SET {change} WHERE pid = $1::uuid");
    after_sql(ctx, sql, task, request).await
}

/// As [`after_change`], for any one statement about the row whose pid is `$1`.
async fn after_sql<T>(
    ctx: &axa::AppContext,
    sql: String,
    pid: &str,
    request: impl Future<Output = T>,
) -> T {
    let db = project_portfolio_management::db::pool(ctx);
    let mut holder = project_portfolio_management::db::begin(ctx)
        .await
        .expect("begin");
    sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(pid)
        .execute(holder.conn())
        .await
        .expect("change");
    let release = async move {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        let mut waiting = 0_i64;
        while waiting == 0 && std::time::Instant::now() < deadline {
            waiting = sqlx::query_scalar(
                "SELECT COUNT(*) FROM pg_stat_activity
                 WHERE datname = current_database() AND wait_event_type = 'Lock'",
            )
            .fetch_one(db)
            .await
            .expect("activity");
        }
        holder.commit().await.expect("commit");
        assert_eq!(waiting, 1, "the request waits for the row");
    };
    let ((), answer) = tokio::join!(release, request);
    answer
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main task_write_races:: -- --ignored`"]
#[expect(clippy::too_many_lines)] // one case after another, on one app
async fn a_task_writer_acts_on_the_task_as_it_is_when_it_writes() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read this variable yet.
    unsafe { std::env::set_var("DB_MAX_CONNECTIONS", "8") };
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let plan: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Races" }))
            .await
            .json();
        let p = plan["pid"].as_str().expect("pid").to_string();
        let task = || async {
            let t: Value = request
                .post(&format!("/api/plans/{p}/tasks"))
                .json(&json!({ "title": "Work", "assignee_ref": ANA }))
                .await
                .json();
            t["pid"].as_str().expect("task").to_string()
        };
        let stored = |t: String| async move {
            sqlx::query_as::<_, (Option<String>, Option<i32>, Option<i64>)>(
                "SELECT assignee_ref, units_percent, work_minutes FROM tasks WHERE pid = $1::uuid",
            )
            .bind(t)
            .fetch_one(db)
            .await
            .expect("task")
        };
        let to_cat = format!("assignee_ref = '{CAT}'");

        // A handover previewed before a reassignment is refused, and writes nothing.
        let t = task().await;
        let body = json!({ "from_person": ANA, "to_person": BEN });
        let preview = request
            .post(&format!("/api/plans/{p}/handover/preview"))
            .json(&body)
            .await;
        let etag = preview.header("etag").to_str().expect("etag").to_string();
        let commit = async {
            request
                .post(&format!("/api/plans/{p}/handover/commit"))
                .add_header("if-match", etag)
                .json(&body)
                .await
                .status_code()
                .as_u16()
        };
        let status = after_change(&ctx, &to_cat, &t, commit).await;
        assert_eq!((status, stored(t).await.0.as_deref()), (409, Some(CAT)), "handover");
        let handed: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM audit_logs WHERE action = 'task_handed_over'")
                .fetch_one(db)
                .await
                .expect("audits");
        assert_eq!(handed, 0);

        // A bulk edit of another field keeps the new assignee.
        let t = task().await;
        let edit = async {
            request
                .post("/api/tasks/bulk")
                .json(&json!({ "ids": [t], "set": { "due_date": "2027-01-15" } }))
                .await
                .assert_status_ok();
        };
        after_change(&ctx, &to_cat, &t, edit).await;
        assert_eq!(stored(t).await.0.as_deref(), Some(CAT), "bulk edit");

        // An assignment's audit entry names who held the task just before.
        let t = task().await;
        let assign = async {
            request
                .post(&format!("/api/plans/{p}/tasks/{t}/assign"))
                .json(&json!({ "assignee_ref": BEN }))
                .await
                .assert_status_ok();
        };
        after_change(&ctx, &to_cat, &t, assign).await;
        let from: String = sqlx::query_scalar(
            "SELECT snapshot->>'from' FROM audit_logs WHERE action = 'task_assigned' AND entity_pid = $1::uuid",
        )
        .bind(t.as_str())
        .fetch_one(db)
        .await
        .expect("audit");
        assert_eq!(from, CAT, "assign");

        // The work of an assignment is worked out from the units as they are.
        let t = task().await;
        let url = format!("/api/plans/{p}/tasks/{t}/assignment");
        request
            .put(&url)
            .json(&json!({ "rule": "fixed_units", "duration_days": 2, "units_percent": 50 }))
            .await
            .assert_status_ok();
        let longer = async {
            request
                .put(&url)
                .json(&json!({ "duration_days": 4 }))
                .await
                .assert_status_ok();
        };
        after_change(&ctx, "units_percent = 100, work_minutes = 960", &t, longer).await;
        let (_, units, work) = stored(t.clone()).await;
        assert_eq!((units, work), (Some(100), Some(1920)), "assignment");

        // So is the work a schedule change recomputes.
        let t = task().await;
        request
            .put(&format!("/api/plans/{p}/tasks/{t}/assignment"))
            .json(&json!({ "rule": "fixed_units", "duration_days": 2, "units_percent": 50 }))
            .await
            .assert_status_ok();
        let reschedule = async {
            request
                .put(&format!("/api/plans/{p}/tasks/{t}/schedule"))
                .json(&json!({ "duration_days": 4 }))
                .await
                .assert_status_ok();
        };
        after_change(&ctx, "units_percent = 100, work_minutes = 960", &t, reschedule).await;
        let (_, units, work) = stored(t.clone()).await;
        assert_eq!((units, work), (Some(100), Some(1920)), "schedule");

        // AU-40: a full update made from a stale copy is refused, also when the change lands while it waits.
        let t = task().await;
        let url = format!("/api/plans/{p}/tasks/{t}");
        let read = || async { request.get(&url).await.json::<Value>() };
        let put = |tag: String, title: &'static str| {
            request
                .put(&url)
                .add_header("If-Match", tag)
                .json(&json!({ "title": title }))
        };
        let tag_of = |view: &Value| view["edit_tag"].as_str().expect("edit_tag").to_owned();
        let first = tag_of(&read().await);
        put(first.clone(), "Mine").await.assert_status_ok();
        put(first.clone(), "Stale")
            .await
            .assert_status(axum::http::StatusCode::PRECONDITION_FAILED);
        assert_eq!(read().await["title"], "Mine", "a refused update writes nothing");
        // A stale copy is told it is stale, before anything it carries is judged (a sprint that is not there).
        request
            .put(&url)
            .add_header("If-Match", first.clone())
            .json(&json!({ "title": "Stale", "sprint_pid": "00000000-0000-4000-8000-00000000dead" }))
            .await
            .assert_status(axum::http::StatusCode::PRECONDITION_FAILED);
        // A change to what the update does not write (the status) leaves the tag as it was.
        let current = tag_of(&read().await);
        request
            .patch(&url)
            .json(&json!({ "status": "in_progress" }))
            .await
            .assert_status_ok();
        assert_eq!(tag_of(&read().await), current);
        let late = async { put(current.clone(), "Late").await.status_code() };
        let status = after_change(&ctx, "title = 'Theirs'", &t, late).await;
        assert_eq!(status, axum::http::StatusCode::PRECONDITION_FAILED);
        assert_eq!(read().await["title"], "Theirs");
    })
    .await;
}

/// AU-219: a writer that waited for a move must not restore a source-plan record.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL)"]
async fn old_plan_writers_wait_for_a_move_and_then_refuse_the_task() {
    axa_test::own_process!();
    // SAFETY: this test runs alone in a fresh process.
    unsafe { std::env::set_var("DB_MAX_CONNECTIONS", "8") };
    request::<App, _, _>(|request, ctx| async move {
        let create = |name| {
            request
                .post("/api/plans")
                .json(&json!({"kind":"Project", "name":name}))
        };
        let source: Value = create("Source").await.json();
        let target: Value = create("Target").await.json();
        let p = source["pid"].as_str().unwrap();
        let to = uuid::Uuid::parse_str(target["pid"].as_str().unwrap()).unwrap();
        let m: Value = request
            .post(&format!("/api/plans/{p}/milestones"))
            .json(&json!({"name":"Gate", "due":"2026-10-20"}))
            .await
            .json();
        let milestone = m["pid"].as_str().unwrap();
        for edit in ["ccpm-estimate", "raci", "milestone"] {
            let task: Value = request
                .post(&format!("/api/plans/{p}/tasks"))
                .json(&json!({"title":edit, "duration_days":7, "start_date":"2026-10-05"}))
                .await
                .json();
            let t = task["pid"].as_str().unwrap();
            let (url, body, expected) = match edit {
                "ccpm-estimate" => (
                    format!("tasks/{t}/{edit}"),
                    json!({"aggressive_days":5,"safe_days":9}),
                    404,
                ),
                "raci" => (
                    format!("tasks/{t}/{edit}"),
                    json!({"assignments":[{"person_ref":ANA,"roles":"R"}]}),
                    404,
                ),
                _ => (
                    format!("milestones/{milestone}/tasks"),
                    json!({"task_pids":[t]}),
                    422,
                ),
            };
            let write = async {
                request
                    .put(&format!("/api/plans/{p}/{url}"))
                    .json(&body)
                    .await
                    .status_code()
                    .as_u16()
            };
            let status = after_change(&ctx, &format!("plan_pid = '{to}'"), t, write).await;
            assert_eq!(status, expected, "{edit}");
        }
    })
    .await;
}

/// AU-129: an amount recorded while another is being recorded adds to it, and neither is lost.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main task_write_races:: -- --ignored`"]
async fn two_benefit_amounts_at_the_same_moment_both_count() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read this variable yet.
    unsafe { std::env::set_var("DB_MAX_CONNECTIONS", "8") };
    request::<App, _, _>(|request, ctx| async move {
        let plan: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Benefits" }))
            .await
            .json();
        let p = plan["pid"].as_str().expect("pid");
        let benefit: Value = request
            .post(&format!("/api/plans/{p}/benefits"))
            .json(&json!({ "title": "Saving", "category": "cost_saving", "currency": "GBP", "target_minor": 1000 }))
            .await
            .json();
        let b = benefit["pid"].as_str().expect("benefit");
        let realize = async {
            request
                .post(&format!("/api/plans/{p}/benefits/{b}/realize"))
                .json(&json!({ "amount_minor": 5 }))
                .await
                .json::<Value>()
        };
        let other = "UPDATE benefits SET realized_minor = realized_minor + 100 WHERE pid = $1::uuid";
        let row = after_sql(&ctx, other.to_string(), b, realize).await;
        assert_eq!(row["realized_minor"], 105);
    })
    .await;
}
