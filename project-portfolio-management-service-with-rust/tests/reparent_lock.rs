//! Reparenting (AU-75): merge and bulk update check for a containment cycle and write under the lock an edit takes, so
//! two writes cannot link two plans into a loop.
//!
//! Its **own process** (`own_process!`): it needs a pool of more than one connection.
//!
//! `#[ignore]`d — needs PostgreSQL via `DB_URL`. Run with `cargo test --test main reparent_lock:: -- --ignored`.

use axa_test::prelude::*;
use axum::body::Bytes;
use project_portfolio_management::app::App;
use serde_json::{Value, json};
use uuid::Uuid;

/// Take the lock a reparenting takes.
async fn hold(ctx: &axa::AppContext) -> project_portfolio_management::db::Tx {
    let mut holder = project_portfolio_management::db::begin(ctx)
        .await
        .expect("begin");
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
        .bind(format!("plan_reparent:{}", Uuid::nil()))
        .execute(holder.conn())
        .await
        .expect("lock");
    holder
}

/// Hold the lock, and as such a write put `child` under `parent`, not yet committed.
async fn hold_and_reparent(
    ctx: &axa::AppContext,
    child: &str,
    parent: &str,
) -> project_portfolio_management::db::Tx {
    let mut holder = hold(ctx).await;
    sqlx::query("UPDATE plans SET parent_pid = $2, data = jsonb_set(data, '{parent_ref}', to_jsonb($3::text)) WHERE pid = $1")
        .bind(Uuid::parse_str(child).expect("child"))
        .bind(Uuid::parse_str(parent).expect("parent"))
        .bind(parent)
        .execute(holder.conn())
        .await
        .expect("reparent");
    holder
}

/// Wait for a session to want the lock, or for the write to have finished without it; then commit the holder.
async fn release<T>(
    mut holder: project_portfolio_management::db::Tx,
    write: impl Future<Output = T>,
) -> (T, bool) {
    let mut write = std::pin::pin!(write);
    let waited = loop {
        let waiting = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM pg_locks WHERE NOT granted AND (locktype = 'transactionid'
               OR (locktype = 'advisory' AND database = (SELECT oid FROM pg_database WHERE datname = current_database())))",
        )
        .fetch_one(holder.conn());
        tokio::select! {
            biased;
            done = &mut write => {
                holder.commit().await.expect("commit");
                return (done, false);
            }
            count = waiting => if count.expect("pg_locks") > 0 {
                break true;
            }
        }
    };
    holder.commit().await.expect("commit");
    (write.await, waited)
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main reparent_lock:: -- --ignored`"]
async fn merge_and_bulk_update_check_for_a_cycle_under_the_reparent_lock() {
    axa_test::own_process!();
    let dir = tempfile::tempdir().expect("tempdir");
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read these variables yet.
    unsafe {
        std::env::set_var("DB_MAX_CONNECTIONS", "8");
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR", dir.path());
    }
    request::<App, _, _>(|request, ctx| async move {
        let make = async |body: Value| {
            let created: Value = request.post("/api/plans").json(&body).await.json();
            created["pid"].as_str().expect("pid").to_string()
        };
        let parent_of = async |pid: &str| {
            let read: Value = request.get(&format!("/api/plans/{pid}")).await.json();
            read["parent_ref"].clone()
        };

        // Merge: the survivor would take the duplicate's parent, which is meanwhile put under the survivor.
        let main = make(json!({ "name": "Loop survivor" })).await;
        let above = make(json!({ "name": "Loop above" })).await;
        let duplicate = make(json!({ "name": "Loop duplicate", "parent_ref": above })).await;
        let holder = hold_and_reparent(&ctx, &above, &main).await;
        let merge = request
            .post("/api/plans/merge")
            .json(&json!({ "main_pid": main, "duplicate_pid": duplicate }));
        let (merged, waited) = release(holder, async move { merge.await }).await;
        assert!(waited, "the merge waits for the lock: {}", merged.text());
        // Taking that parent would close a loop, so the survivor keeps its place and the merge goes ahead (AU-82).
        assert_eq!(merged.status_code(), 200, "{}", merged.text());
        assert_eq!(parent_of(&main).await, Value::Null);
        assert_eq!(parent_of(&above).await, json!(main));

        // The merge works from the plans as they are once it has the lock, not as it first read them.
        let kept = make(json!({ "name": "Stale name" })).await;
        let folded = make(json!({ "name": "Folded in" })).await;
        let mut holder = hold(&ctx).await;
        sqlx::query("UPDATE plans SET name = 'Fresh name', data = jsonb_set(data, '{name}', '\"Fresh name\"') WHERE pid = $1")
            .bind(Uuid::parse_str(&kept).expect("pid"))
            .execute(holder.conn())
            .await
            .expect("renamed underneath");
        let merge = request.post("/api/plans/merge").json(&json!({ "main_pid": kept, "duplicate_pid": folded }));
        let (merged, waited) = release(holder, async move { merge.await }).await;
        assert!(waited, "{}", merged.text());
        assert_eq!(merged.status_code(), 200, "{}", merged.text());
        let read: Value = request.get(&format!("/api/plans/{kept}")).await.json();
        assert_eq!(read["name"], "Fresh name", "{read}");

        // Bulk update: one row puts A under B while B is put under A.
        let a = make(json!({ "name": "Loop A" })).await;
        let b = make(json!({ "name": "Loop B" })).await;
        let holder = hold_and_reparent(&ctx, &b, &a).await;
        let row = json!({ "pid": a, "name": "Loop A", "parent_ref": b }).to_string();
        let import = request
            .post("/api/plans/import?format=jsonl&on_keyless=review")
            .content_type("text/plain")
            .bytes(Bytes::from(row));
        let (queued, waited) = release(holder, async move { import.await }).await;
        assert!(waited, "the row waits for the lock: {}", queued.text());
        let id = queued.json::<Value>()["job_id"]
            .as_str()
            .expect("job")
            .to_string();
        let job: Value = request.get(&format!("/api/plans/import/{id}")).await.json();
        let errors = request
            .get(&format!("/api/plans/bulk-jobs/{id}/errors"))
            .await
            .text();
        assert!(errors.contains("cycle"), "{job}\n{errors}");
        assert_eq!(parent_of(&a).await, Value::Null);
    })
    .await;
}

/// AU-80: an edit that keeps the parent it read does not write that parent over a reparenting made at the same moment.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main reparent_lock:: -- --ignored`"]
async fn a_plain_edit_does_not_overwrite_a_reparenting_made_meanwhile() {
    axa_test::own_process!();
    let dir = tempfile::tempdir().expect("tempdir");
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read these variables yet.
    unsafe {
        std::env::set_var("DB_MAX_CONNECTIONS", "8");
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR", dir.path());
    }
    request::<App, _, _>(|request, ctx| async move {
        let make = async |body: Value| {
            let created: Value = request.post("/api/plans").json(&body).await.json();
            created["pid"].as_str().expect("pid").to_string()
        };
        let child = make(json!({ "name": "Edited child" })).await;
        let parent = make(json!({ "name": "New parent" })).await;
        let holder = hold_and_reparent(&ctx, &child, &parent).await;
        let edit = request
            .put(&format!("/api/plans/{child}"))
            .json(&json!({ "name": "Edited child, renamed" }));
        let (edited, waited) = release(holder, async move { edit.await }).await;
        assert!(waited, "the edit waits for the plan: {}", edited.text());
        assert_eq!(edited.status_code(), 409, "{}", edited.text());
        let read: Value = request.get(&format!("/api/plans/{child}")).await.json();
        assert_eq!(read["parent_ref"], json!(parent), "{read}");
        assert_eq!(read["name"], "Edited child", "{read}");
    })
    .await;
}

/// AU-80: a bulk-import row that keeps the parent it read does not write it over a reparenting made at the same moment.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main reparent_lock:: -- --ignored`"]
async fn a_bulk_update_does_not_overwrite_a_reparenting_made_meanwhile() {
    axa_test::own_process!();
    let dir = tempfile::tempdir().expect("tempdir");
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read these variables yet.
    unsafe {
        std::env::set_var("DB_MAX_CONNECTIONS", "8");
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR", dir.path());
    }
    request::<App, _, _>(|request, ctx| async move {
        let make = async |body: Value| {
            let created: Value = request.post("/api/plans").json(&body).await.json();
            created["pid"].as_str().expect("pid").to_string()
        };
        let child = make(json!({ "name": "Imported child" })).await;
        let parent = make(json!({ "name": "Imported new parent" })).await;
        let holder = hold_and_reparent(&ctx, &child, &parent).await;
        let row = json!({ "pid": child, "name": "Imported child renamed" }).to_string();
        let import = request
            .post("/api/plans/import?format=jsonl&on_keyless=review")
            .content_type("text/plain")
            .bytes(Bytes::from(row));
        let (queued, waited) = release(holder, async move { import.await }).await;
        assert!(waited, "the row waits for the plan: {}", queued.text());
        let id = queued.json::<Value>()["job_id"]
            .as_str()
            .expect("job")
            .to_string();
        let errors = request
            .get(&format!("/api/plans/bulk-jobs/{id}/errors"))
            .await
            .text();
        assert!(errors.contains("moved"), "{errors}");
        let read: Value = request.get(&format!("/api/plans/{child}")).await.json();
        assert_eq!(read["parent_ref"], json!(parent), "{read}");
        assert_eq!(read["name"], "Imported child", "{read}");
    })
    .await;
}

/// AU-80: adding a goal does not write the plan's old parent over a reparenting made at the same moment.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main reparent_lock:: -- --ignored`"]
async fn a_goal_edit_does_not_overwrite_a_reparenting_made_meanwhile() {
    axa_test::own_process!();
    let dir = tempfile::tempdir().expect("tempdir");
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read these variables yet.
    unsafe {
        std::env::set_var("DB_MAX_CONNECTIONS", "8");
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR", dir.path());
    }
    request::<App, _, _>(|request, ctx| async move {
        let make = async |body: Value| {
            let created: Value = request.post("/api/plans").json(&body).await.json();
            created["pid"].as_str().expect("pid").to_string()
        };
        let child = make(json!({ "name": "Goal child" })).await;
        let parent = make(json!({ "name": "Goal new parent" })).await;
        let holder = hold_and_reparent(&ctx, &child, &parent).await;
        let add = request
            .post(&format!("/api/plans/{child}/goals"))
            .json(&json!({ "title": "A goal" }));
        let (added, waited) = release(holder, async move { add.await }).await;
        assert!(waited, "the goal waits for the plan: {}", added.text());
        assert_eq!(added.status_code(), 200, "{}", added.text());
        let read: Value = request.get(&format!("/api/plans/{child}")).await.json();
        assert_eq!(read["parent_ref"], json!(parent), "{read}");
        assert_eq!(read["goals"].as_array().map(Vec::len), Some(1), "{read}");
    })
    .await;
}
