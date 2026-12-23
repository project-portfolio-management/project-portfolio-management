//! An onboarding checklist's items do not change once it is closed (AG-3): each case holds an uncommitted change,
//! starts a request, waits until it blocks on the lock, then lets the change commit.
//!
//! Its **own process** (`own_process!`): it sets a pool of more than one connection.
//!
//! `#[ignore]`d — needs PostgreSQL via `DB_URL`. Run with `cargo test --test main onboarding_races:: -- --ignored`.

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use serde_json::{Value, json};

/// Run `request` while `sql`, with `pid` bound, is done but not committed; commit once something waits for the lock.
pub(crate) async fn after_change<T>(
    ctx: &axa::AppContext,
    sql: &'static str,
    pid: &str,
    request: impl Future<Output = T>,
) -> T {
    let db = project_portfolio_management::db::pool(ctx);
    let mut holder = project_portfolio_management::db::begin(ctx)
        .await
        .expect("begin");
    sqlx::query(sql)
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
        assert_eq!(waiting, 1, "the request waits for the lock");
    };
    let ((), answer) = tokio::join!(release, request);
    answer
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main onboarding_races:: -- --ignored`"]
async fn an_item_changes_before_its_checklist_closes_or_not_at_all() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read this variable yet.
    unsafe { std::env::set_var("DB_MAX_CONNECTIONS", "8") };
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let plan: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Checklist races" }))
            .await
            .json();
        let p = plan["pid"].as_str().expect("pid").to_string();
        let made = request
            .post(&format!("/api/plans/{p}/onboarding/cases"))
            .json(&json!({ "kind": "plan_intake", "effective_date": "2026-10-12" }))
            .await;
        made.assert_status_ok();
        let case: Value = made.json();
        let c = case["pid"].as_str().expect("case").to_string();
        let items: Vec<String> = case["items"]
            .as_array()
            .expect("items")
            .iter()
            .map(|i| i["pid"].as_str().expect("item").to_string())
            .collect();
        let edit = |item: &str, body: Value| {
            let call = request
                .put(&format!("/api/onboarding/cases/{c}/items/{item}"))
                .json(&body);
            async move { call.await.status_code().as_u16() }
        };
        let note = |item: String| async move {
            sqlx::query_scalar::<_, Option<String>>(
                "SELECT note FROM onboarding_items WHERE pid = $1::uuid",
            )
            .bind(item)
            .fetch_one(db)
            .await
            .expect("item")
        };

        // Two edits of one item: the second's audit row says what the first left.
        let status = after_change(
            &ctx,
            "UPDATE onboarding_items SET note = 'first' WHERE pid = $1::uuid",
            &items[0],
            edit(&items[0], json!({ "note": "second" })),
        )
        .await;
        assert_eq!(status, 200);
        let was: Option<String> = sqlx::query_scalar(
            "SELECT snapshot->'from'->>'note' FROM audit_logs
             WHERE action = 'onboarding_item_updated' AND entity_pid = $1::uuid",
        )
        .bind(&items[0])
        .fetch_one(db)
        .await
        .expect("audit");
        assert_eq!(was.as_deref(), Some("first"));

        // Completing waits for an edit that reopens an item, and is then refused.
        for item in &items {
            assert_eq!(edit(item, json!({ "resolution": "done" })).await, 200);
        }
        let complete = async {
            request
                .post(&format!("/api/onboarding/cases/{c}/complete"))
                .await
                .status_code()
                .as_u16()
        };
        let status = after_change(
            &ctx,
            "WITH held AS (SELECT c.pid FROM onboarding_cases c JOIN onboarding_items i ON i.case_pid = c.pid
                           WHERE i.pid = $1::uuid FOR SHARE OF c)
             UPDATE onboarding_items SET resolution = NULL WHERE pid = $1::uuid AND case_pid IN (SELECT pid FROM held)",
            &items[0],
            complete,
        )
        .await;
        assert_eq!(status, 422, "an item is open again");

        // An edit that read the checklist as open, and then waits for its close, is refused and writes nothing.
        let status = after_change(
            &ctx,
            "UPDATE onboarding_cases SET status = 'completed', closed_at = now() WHERE pid = $1::uuid",
            &c,
            edit(&items[0], json!({ "note": "late" })),
        )
        .await;
        assert_eq!(status, 409);
        assert_eq!(note(items[0].clone()).await.as_deref(), Some("second"));
    })
    .await;
}

/// AU-164: a change of a task's RACI waits for a handover of the same plan, which moves the same rows.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main onboarding_races:: -- --ignored`"]
async fn a_raci_change_waits_for_a_handover() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read this variable yet.
    unsafe { std::env::set_var("DB_MAX_CONNECTIONS", "8") };
    request::<App, _, _>(|request, ctx| async move {
        let plan: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Roles" }))
            .await
            .json();
        let p = plan["pid"].as_str().expect("plan pid").to_string();
        let task: Value = request
            .post(&format!("/api/plans/{p}/tasks"))
            .json(&json!({ "title": "Work" }))
            .await
            .json();
        let url = format!("/api/plans/{p}/tasks/{}/raci", task["pid"].as_str().expect("task pid"));
        let set = async {
            request
                .put(&url)
                .json(&json!({ "assignments": [{ "person_ref": "person:0c4f1e2a-0000-4000-8000-00000000000a", "roles": "R" }] }))
                .await
        };
        // What a handover holds until it commits.
        let held = "SELECT pg_advisory_xact_lock(hashtext('handover:' || $1))";
        after_change(&ctx, held, &p, set).await.assert_status_ok();
    })
    .await;
}

/// AU-175: two change requests that claim one issue at the same moment do not both get it.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main onboarding_races:: -- --ignored`"]
async fn an_issue_claimed_at_the_same_moment_goes_to_one_request() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read this variable yet.
    unsafe { std::env::set_var("DB_MAX_CONNECTIONS", "8") };
    request::<App, _, _>(|request, ctx| async move {
        let post = |url: String, body: Value| {
            let request = &request;
            async move { request.post(&url).json(&body).await.json::<Value>() }
        };
        let plan = post(
            "/api/plans".into(),
            json!({ "kind": "Project", "name": "Claims" }),
        )
        .await;
        let base = format!("/api/plans/{}", plan["pid"].as_str().expect("plan pid"));
        let issue = post(
            format!("{base}/issues"),
            json!({ "title": "Wanted", "kind": "concern" }),
        )
        .await;
        let draft = json!({ "title": "R", "description": "d", "reason": "r" });
        let first = post(format!("{base}/change-requests"), draft.clone()).await;
        let second = post(format!("{base}/change-requests"), draft).await;
        let url = format!(
            "{base}/change-requests/{}/links",
            second["pid"].as_str().expect("request pid")
        );
        let claim = async {
            request
                .put(&url)
                .json(&json!({ "issue_pids": [issue["pid"]] }))
                .await
        };
        // What the first request's claim holds until it commits.
        let held = "UPDATE issues SET change_request_pid = $1::uuid WHERE title = 'Wanted'";
        let answer = after_change(
            &ctx,
            held,
            first["pid"].as_str().expect("request pid"),
            claim,
        )
        .await;
        assert_eq!(answer.status_code(), 409, "{}", answer.text());
        let now: Value = request
            .get(&format!(
                "{base}/issues/{}",
                issue["pid"].as_str().expect("issue pid")
            ))
            .await
            .json();
        assert_eq!(now["change_request_pid"], first["pid"]);
    })
    .await;
}

/// AU-134: a what-if commit and an import that change the same task do not wait for each other for ever: both take the
/// task first, and the lock on the schedule links after it.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main onboarding_races:: -- --ignored`"]
async fn a_what_if_commit_takes_the_link_lock_after_the_tasks() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read this variable yet.
    unsafe { std::env::set_var("DB_MAX_CONNECTIONS", "8") };
    request::<App, _, _>(|request, ctx| async move {
        let plan: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Links" }))
            .await
            .json();
        let base = format!("/api/plans/{}", plan["pid"].as_str().expect("plan pid"));
        let mut tasks = Vec::new();
        for title in ["One", "Two"] {
            let task: Value = request
                .post(&format!("{base}/tasks"))
                .json(&json!({ "title": title }))
                .await
                .json();
            let pid = task["pid"].as_str().expect("task pid").to_string();
            request
                .put(&format!("{base}/tasks/{pid}/schedule"))
                .json(&json!({ "start_date": "2026-10-05", "duration_days": 2 }))
                .await
                .assert_status_ok();
            tasks.push(pid);
        }
        let edits = json!({ "edits": [
            { "op": "duration", "task_pid": tasks[0], "duration_days": 4 },
            { "op": "add_link", "predecessor_pid": tasks[0], "successor_pid": tasks[1] }
        ] });
        let shown = request
            .post(&format!("{base}/sandbox/preview"))
            .json(&edits)
            .await;
        shown.assert_status_ok();
        let etag = shown.header("etag");
        let db = project_portfolio_management::db::pool(&ctx);
        let mut import = project_portfolio_management::db::begin(&ctx)
            .await
            .expect("begin");
        // As an import does: the task first ...
        sqlx::query("UPDATE tasks SET description = 'imported' WHERE pid = $1::uuid")
            .bind(&tasks[0])
            .execute(import.conn())
            .await
            .expect("task");
        let import = async move {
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
            assert_eq!(waiting, 1, "the commit waits for the task");
            // ... and then the links. Held by the commit, this would be a deadlock.
            sqlx::query("SET LOCAL lock_timeout = '500ms'")
                .execute(import.conn())
                .await
                .expect("timeout");
            sqlx::query("SELECT pg_advisory_xact_lock(hashtext('schedule-links:all'))")
                .execute(import.conn())
                .await
                .expect("the commit does not hold the links while it waits for a task");
            import.commit().await.expect("commit");
        };
        let commit = async {
            request
                .post(&format!("{base}/sandbox/commit"))
                .add_header(axum::http::header::IF_MATCH, etag)
                .json(&edits)
                .await
        };
        let ((), done) = tokio::join!(import, commit);
        done.assert_status_ok();
    })
    .await;
}
