//! The board move (AU-21): it takes the plan board's lock, then reads the task and the column's occupancy, so two moves
//! cannot both take the last place in a capped column, and a move decided on a stale status is refused.
//!
//! Its **own process** (`own_process!`): it sets the WIP limits and a pool of more than one connection.
//!
//! `#[ignore]`d — needs PostgreSQL via `DB_URL`. Run with `cargo test --test main board_moves:: -- --ignored`.

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use serde_json::{Value, json};

/// Take the board's lock as a move does.
async fn hold_board(ctx: &axa::AppContext, plan: &str) -> project_portfolio_management::db::Tx {
    let mut holder = project_portfolio_management::db::begin(ctx)
        .await
        .expect("begin");
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
        .bind(format!("task_board:{plan}"))
        .execute(holder.conn())
        .await
        .expect("lock");
    holder
}

/// Wait (at most 10 s) until `wanted` sessions wait for an advisory lock, then commit the holder.
async fn release_when_waiting(
    mut holder: project_portfolio_management::db::Tx,
    wanted: i64,
) -> i64 {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    let mut waiting = 0_i64;
    while waiting < wanted && std::time::Instant::now() < deadline {
        waiting = sqlx::query_scalar(
            "SELECT COUNT(*) FROM pg_locks WHERE locktype = 'advisory' AND NOT granted
               AND database = (SELECT oid FROM pg_database WHERE datname = current_database())",
        )
        .fetch_one(holder.conn())
        .await
        .expect("pg_locks");
    }
    holder.commit().await.expect("commit");
    waiting
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main board_moves:: -- --ignored`"]
async fn a_board_move_reads_the_task_and_the_column_under_the_boards_lock() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read these variables yet.
    unsafe {
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_WIP_LIMITS",
            r#"{"in_progress": 1}"#,
        );
        std::env::set_var("DB_MAX_CONNECTIONS", "8");
    }
    request::<App, _, _>(|request, ctx| async move {
        let plan: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Contended board" }))
            .await
            .json();
        let plan = plan["pid"].as_str().expect("pid").to_string();
        let mut tasks = Vec::new();
        for title in ["A", "B", "C"] {
            let task: Value = request
                .post(&format!("/api/plans/{plan}/tasks"))
                .json(&json!({ "title": title }))
                .await
                .json();
            tasks.push(task["pid"].as_str().expect("t pid").to_string());
        }
        let send = |task: &str, status: &'static str| {
            let call = request.patch(&format!("/api/plans/{plan}/tasks/{task}")).json(&json!({ "status": status }));
            async move { call.await.status_code().as_u16() }
        };

        // Two moves wait for the one place: one gets it.
        let holder = hold_board(&ctx, &plan).await;
        let (waiting, a, b) = tokio::join!(
            release_when_waiting(holder, 2),
            send(&tasks[0], "in_progress"),
            send(&tasks[1], "in_progress")
        );
        assert_eq!(waiting, 2, "both moves wait for the board's lock");
        let mut answers = [a, b];
        answers.sort_unstable();
        assert_eq!(answers, [200, 422], "one move takes the place, the other finds the column full");

        // A task changed while the move waits: the move was judged on a status that is gone.
        let c = uuid::Uuid::parse_str(&tasks[2]).expect("uuid");
        let mut holder = hold_board(&ctx, &plan).await;
        sqlx::query("UPDATE tasks SET status = 'done' WHERE pid = $1")
            .bind(c)
            .execute(holder.conn())
            .await
            .expect("moved underneath");
        let (waiting, moved) =
            tokio::join!(release_when_waiting(holder, 1), send(&tasks[2], "blocked"));
        assert_eq!((waiting, moved), (1, 409));
        let (status, transitions): (String, i64) = sqlx::query_as(
            "SELECT status, (SELECT COUNT(*) FROM task_transitions WHERE task_pid = $1 AND to_status = 'blocked')
             FROM tasks WHERE pid = $1",
        )
        .bind(c)
        .fetch_one(project_portfolio_management::db::pool(&ctx))
        .await
        .expect("task");
        assert_eq!((status.as_str(), transitions), ("done", 0), "a refused move changes and records nothing");

        // A task moved to another plan while the move waits is no longer on this board.
        let other: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Another board" }))
            .await
            .json();
        let mut holder = hold_board(&ctx, &plan).await;
        sqlx::query("UPDATE tasks SET plan_pid = $1 WHERE pid = $2")
            .bind(uuid::Uuid::parse_str(other["pid"].as_str().expect("pid")).expect("uuid"))
            .bind(c)
            .execute(holder.conn())
            .await
            .expect("moved away");
        let (waiting, moved) =
            tokio::join!(release_when_waiting(holder, 1), send(&tasks[2], "blocked"));
        assert_eq!((waiting, moved), (1, 404));
    })
    .await;
}
