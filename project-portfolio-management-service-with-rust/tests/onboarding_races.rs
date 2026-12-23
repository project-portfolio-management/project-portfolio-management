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
