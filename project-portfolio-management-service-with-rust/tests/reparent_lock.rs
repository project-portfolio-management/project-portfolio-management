//! Reparenting (AU-75): merge and bulk update check for a containment cycle and write under the lock an edit takes, so
//! two writes cannot link two plans into a loop. A delete, too, acts on the plan as it is when it has the row, and the
//! decision on a held import row on the row as it is then (AU-110).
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

/// Run `write` until a session waits for a lock (`None`), or until it has finished without one.
pub(crate) async fn until_it_waits<T>(
    holder: &mut project_portfolio_management::db::Tx,
    mut write: std::pin::Pin<&mut impl Future<Output = T>>,
) -> Option<T> {
    loop {
        let waiting = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM pg_locks WHERE NOT granted AND (locktype = 'transactionid'
               OR (locktype = 'advisory' AND database = (SELECT oid FROM pg_database WHERE datname = current_database())))",
        )
        .fetch_one(holder.conn());
        tokio::select! {
            biased;
            done = &mut write => return Some(done),
            count = waiting => if count.expect("pg_locks") > 0 {
                return None;
            }
        }
    }
}

/// Wait for a session to want the lock, or for the write to have finished without it; then commit the holder.
pub(crate) async fn release<T>(
    mut holder: project_portfolio_management::db::Tx,
    write: impl Future<Output = T>,
) -> (T, bool) {
    let mut write = std::pin::pin!(write);
    let done = until_it_waits(&mut holder, write.as_mut()).await;
    holder.commit().await.expect("commit");
    match done {
        Some(done) => (done, false),
        None => (write.await, true),
    }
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

/// AU-80: a bulk-import row that names the parent it read does not write it over a reparenting made at the same moment.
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
        // The row names the parent it read: none.
        let row = json!({ "pid": child, "name": "Imported child renamed", "parent_ref": null })
            .to_string();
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

/// AU-250: a bulk-import row that names no parent has none to write over a reparenting made at the same moment, so
/// it is applied and the new parent stays.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main reparent_lock:: -- --ignored`"]
async fn a_bulk_row_that_names_no_parent_keeps_one_given_meanwhile() {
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
        let child = make(json!({ "name": "Partly imported child" })).await;
        let parent = make(json!({ "name": "Partly imported new parent" })).await;
        let holder = hold_and_reparent(&ctx, &child, &parent).await;
        let row = json!({ "pid": child, "name": "Partly imported child renamed" }).to_string();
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
        let job: Value = request.get(&format!("/api/plans/import/{id}")).await.json();
        assert_eq!(job["counts"]["updated"], 1, "{job}");
        let read: Value = request.get(&format!("/api/plans/{child}")).await.json();
        assert_eq!(read["parent_ref"], json!(parent), "{read}");
        assert_eq!(read["name"], "Partly imported child renamed", "{read}");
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

/// AU-84: a rule's shift of a dependent plan is worked out from the dates the plan has once the rule holds its row,
/// not from the dates read when the rule fired. An edit committed in between is moved, not written over.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main reparent_lock:: -- --ignored`"]
async fn a_rule_shifts_a_dependent_from_the_dates_it_has_under_the_lock() {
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
        let predecessor = make(json!({ "name": "Shift race predecessor", "target_date": "2026-03-01" })).await;
        let successor = make(json!({
            "name": "Shift race successor", "start_date": "2026-03-05", "target_date": "2026-03-20"
        }))
        .await;
        request
            .post("/api/dependencies")
            .json(&json!({ "predecessor_pid": predecessor, "successor_pid": successor }))
            .await
            .assert_status_ok();
        request
            .post("/api/automations")
            .json(&json!({
                "plan_pid": predecessor, "name": "Shift under the lock", "trigger_kind": "plan_timeframe_changed",
                "actions": [{ "kind": "shift_dependents", "value": {} }],
            }))
            .await
            .assert_status_ok();

        // Another writer moves the successor a month on and has not committed: it holds the row.
        let mut holder = project_portfolio_management::db::begin(&ctx).await.expect("begin");
        sqlx::query(
            "UPDATE plans SET data = jsonb_set(jsonb_set(data, '{start_date}', '\"2026-04-05\"'),
                                               '{target_date}', '\"2026-04-20\"') WHERE pid = $1",
        )
        .bind(Uuid::parse_str(&successor).expect("successor"))
        .execute(holder.conn())
        .await
        .expect("the other edit");

        // The predecessor slips five days; the rule fires and waits for the successor's row.
        let slip = request
            .put(&format!("/api/plans/{predecessor}"))
            .json(&json!({ "name": "Shift race predecessor", "target_date": "2026-03-06" }));
        let (slipped, waited) = release(holder, async move { slip.await }).await;
        assert!(waited, "the shift waits for the row: {}", slipped.text());
        assert_eq!(slipped.status_code(), 200, "{}", slipped.text());

        let read: Value = request.get(&format!("/api/plans/{successor}")).await.json();
        assert_eq!(
            (&read["start_date"], &read["target_date"]),
            (&json!("2026-04-10"), &json!("2026-04-25")),
            "five days on from the dates the other edit left, not from the ones first read: {read}"
        );
    })
    .await;
}

/// A delete waits for a change to the plan and acts on what that left: a plan deleted meanwhile is not deleted again.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main reparent_lock:: -- --ignored`"]
async fn a_delete_acts_on_the_plan_as_it_is_when_it_deletes() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read this variable yet.
    unsafe { std::env::set_var("DB_MAX_CONNECTIONS", "8") };
    request::<App, _, _>(|request, ctx| async move {
        let made: Value = request
            .post("/api/plans")
            .json(&json!({ "name": "Deleted twice" }))
            .await
            .json();
        let pid = made["pid"].as_str().expect("pid").to_string();
        let mut holder = project_portfolio_management::db::begin(&ctx)
            .await
            .expect("begin");
        sqlx::query("UPDATE plans SET deleted_at = now() WHERE pid = $1::uuid")
            .bind(&pid)
            .execute(holder.conn())
            .await
            .expect("deleted underneath");
        let delete = request.delete(&format!("/api/plans/{pid}"));
        let (deleted, waited) = release(holder, async move { delete.await }).await;
        assert!(waited, "the delete waits for the plan: {}", deleted.text());
        assert_eq!(deleted.status_code(), 404, "{}", deleted.text());
        let audited: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM audit_logs WHERE entity_pid = $1::uuid AND action = 'deleted'",
        )
        .bind(&pid)
        .fetch_one(project_portfolio_management::db::pool(&ctx))
        .await
        .expect("audit rows");
        assert_eq!(audited, 0, "a delete that did not happen is not on record");
    })
    .await;
}

/// Confirming a held import row makes the plan and marks the row together, and a row decided meanwhile makes none.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main reparent_lock:: -- --ignored`"]
async fn a_held_import_row_is_decided_once_and_its_plan_made_with_it() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read this variable yet.
    unsafe { std::env::set_var("DB_MAX_CONNECTIONS", "8") };
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let name = format!("Held {}", Uuid::new_v4());
        let held = async || -> Uuid {
            sqlx::query_scalar(
                "INSERT INTO review_queue_items (pid, provenance, candidate, matches, status, source_line)
                 VALUES ($1, 'import', $2, '[]', 'pending', 1) RETURNING pid",
            )
            .bind(Uuid::new_v4())
            .bind(json!({ "name": name }))
            .fetch_one(db)
            .await
            .expect("held row")
        };
        let made = async || -> i64 {
            sqlx::query_scalar("SELECT COUNT(*) FROM plans WHERE name = $1")
                .bind(&name)
                .fetch_one(db)
                .await
                .expect("plans")
        };
        for decision in ["confirm", "reject"] {
            let item = held().await;
            let mut holder = project_portfolio_management::db::begin(&ctx)
                .await
                .expect("begin");
            sqlx::query("UPDATE review_queue_items SET status = 'rejected' WHERE pid = $1")
                .bind(item)
                .execute(holder.conn())
                .await
                .expect("decided underneath");
            let decide = request.post(&format!("/api/plans/review-queue/{item}/{decision}"));
            let (answer, waited) = release(holder, async move { decide.await }).await;
            assert!(waited, "{decision} waits for the row: {}", answer.text());
            assert_eq!(answer.status_code(), 409, "{decision}: {}", answer.text());
            assert_eq!(made().await, 0, "{decision}");
        }

        // The row cannot be marked: there is no plan either, and confirming again makes one.
        let item = held().await;
        sqlx::raw_sql(
            "CREATE OR REPLACE FUNCTION au110() RETURNS trigger AS $$
             BEGIN RAISE EXCEPTION 'au110'; END; $$ LANGUAGE plpgsql;
             CREATE TRIGGER au110 BEFORE UPDATE ON review_queue_items FOR EACH ROW EXECUTE FUNCTION au110();",
        )
        .execute(db)
        .await
        .expect("trigger");
        let path = format!("/api/plans/review-queue/{item}/confirm");
        let refused = request.post(&path).await;
        sqlx::raw_sql("DROP TRIGGER au110 ON review_queue_items; DROP FUNCTION au110();")
            .execute(db)
            .await
            .expect("drop");
        assert_eq!(refused.status_code(), 500, "{}", refused.text());
        assert_eq!(made().await, 0, "no plan without the decision");
        request.post(&path).await.assert_status_ok();
        assert_eq!(made().await, 1);
    })
    .await;
}

/// A plan is not deleted under a link that is being made, and no link is made to a plan that is being deleted (AU-111).
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main reparent_lock:: -- --ignored`"]
async fn a_link_and_a_delete_of_its_plan_wait_for_each_other() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read this variable yet.
    unsafe { std::env::set_var("DB_MAX_CONNECTIONS", "8") };
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let plan_with_task = async |name: &str| -> (String, Uuid) {
            let plan: Value = request
                .post("/api/plans")
                .json(&json!({ "name": name }))
                .await
                .json();
            let plan = plan["pid"].as_str().expect("plan").to_string();
            let task: Value = request
                .post(&format!("/api/plans/{plan}/tasks"))
                .json(&json!({ "title": "Linked" }))
                .await
                .json();
            let task = task["pid"].as_str().unwrap_or_else(|| panic!("{task}"));
            (plan, Uuid::parse_str(task).expect("task"))
        };
        let (ours, here) = plan_with_task("Deleted under a link").await;
        let (_, there) = plan_with_task("Waits for the other").await;

        // A link is being made: the delete waits, then names the other plan.
        let mut holder = project_portfolio_management::db::begin(&ctx)
            .await
            .expect("begin");
        sqlx::query("SELECT 1 FROM plans WHERE pid = $1::uuid FOR SHARE")
            .bind(&ours)
            .execute(holder.conn())
            .await
            .expect("hold");
        sqlx::query(
            "INSERT INTO plan_dependencies (pid, predecessor_pid, successor_pid, lag_days, kind)
             VALUES ($1, $2, $3, 0, 'fs')",
        )
        .bind(Uuid::new_v4())
        .bind(here)
        .bind(there)
        .execute(holder.conn())
        .await
        .expect("link");
        let delete = request.delete(&format!("/api/plans/{ours}"));
        let (refused, waited) = release(holder, async move { delete.await }).await;
        assert!(waited, "the delete waits for the link: {}", refused.text());
        assert_eq!(refused.status_code(), 409, "{}", refused.text());
        assert!(
            refused.text().contains("Waits for the other"),
            "{}",
            refused.text()
        );

        // The plan is being deleted: the link waits, then finds no plan.
        sqlx::query("DELETE FROM plan_dependencies WHERE predecessor_pid = $1")
            .bind(here)
            .execute(db)
            .await
            .expect("unlink");
        let mut holder = project_portfolio_management::db::begin(&ctx)
            .await
            .expect("begin");
        sqlx::query("UPDATE plans SET deleted_at = now() WHERE pid = $1::uuid")
            .bind(&ours)
            .execute(holder.conn())
            .await
            .expect("deleted underneath");
        let link = request
            .post("/api/dependencies")
            .json(&json!({ "predecessor_pid": here, "successor_pid": there }));
        let (refused, waited) = release(holder, async move { link.await }).await;
        assert!(waited, "the link waits for the delete: {}", refused.text());
        assert_eq!(refused.status_code(), 404, "{}", refused.text());
        let links: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM plan_dependencies WHERE predecessor_pid = $1")
                .bind(here)
                .fetch_one(db)
                .await
                .expect("links");
        assert_eq!(links, 0);
    })
    .await;
}

/// A task is not put into a plan that is being deleted, and a move waits for a delete of the plan it leaves (AU-114).
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main reparent_lock:: -- --ignored`"]
async fn a_moved_or_copied_task_waits_for_a_delete_of_either_plan() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read this variable yet.
    unsafe { std::env::set_var("DB_MAX_CONNECTIONS", "8") };
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let plan = async |name: &str| -> String {
            let made: Value = request
                .post("/api/plans")
                .json(&json!({ "name": name }))
                .await
                .json();
            made["pid"].as_str().expect("plan").to_string()
        };
        // What is done, which plan is being deleted, whether the task goes through, and where it is afterwards.
        for (action, deleting, goes) in [
            ("copy", "to", false),
            ("move", "to", false),
            ("move", "from", true),
        ] {
            let (from, to) = (plan("Task leaves").await, plan("Task arrives").await);
            let task: Value = request
                .post(&format!("/api/plans/{from}/tasks"))
                .json(&json!({ "title": "Carried" }))
                .await
                .json();
            let gone = if deleting == "to" { &to } else { &from };
            let mut holder = project_portfolio_management::db::begin(&ctx)
                .await
                .expect("begin");
            sqlx::query("UPDATE plans SET deleted_at = now() WHERE pid = $1::uuid")
                .bind(gone)
                .execute(holder.conn())
                .await
                .expect("deleted underneath");
            let carry = request
                .post(&format!("/api/tasks/{action}"))
                .json(&json!({ "ids": [task["pid"]], "to_plan_pid": to }));
            let (answer, waited) = release(holder, async move { carry.await }).await;
            let case = format!("{action}, deleting {deleting}: {}", answer.text());
            assert!(waited, "{case}");
            assert_eq!(answer.text().contains("has been deleted"), !goes, "{case}");
            let arrived: i64 =
                sqlx::query_scalar("SELECT COUNT(*) FROM tasks WHERE plan_pid = $1::uuid")
                    .bind(&to)
                    .fetch_one(db)
                    .await
                    .expect("tasks");
            assert_eq!(arrived, i64::from(goes), "{case}");
        }
    })
    .await;
}

/// A move decides on the task as it is when it has it: one moved or deleted meanwhile is refused (AU-114).
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main reparent_lock:: -- --ignored`"]
async fn a_move_does_not_take_a_task_that_has_gone_meanwhile() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read this variable yet.
    unsafe { std::env::set_var("DB_MAX_CONNECTIONS", "8") };
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let plan = async |name: &str| -> String {
            let made: Value = request
                .post("/api/plans")
                .json(&json!({ "name": name }))
                .await
                .json();
            made["pid"].as_str().expect("plan").to_string()
        };
        let (from, to, other) = (plan("From").await, plan("To").await, plan("Other").await);
        for meanwhile in [
            "plan_pid = $2::uuid",
            "deleted_at = now() + 0 * length($2) * interval '1 day'",
        ] {
            let task: Value = request
                .post(&format!("/api/plans/{from}/tasks"))
                .json(&json!({ "title": "Wanted twice" }))
                .await
                .json();
            let mut holder = project_portfolio_management::db::begin(&ctx)
                .await
                .expect("begin");
            sqlx::query(sqlx::AssertSqlSafe(format!(
                "UPDATE tasks SET {meanwhile} WHERE pid = $1::uuid"
            )))
            .bind(task["pid"].as_str())
            .bind(&other)
            .execute(holder.conn())
            .await
            .expect("gone underneath");
            let carry = request
                .post("/api/tasks/move")
                .json(&json!({ "ids": [task["pid"]], "to_plan_pid": to }));
            let (answer, waited) = release(holder, async move { carry.await }).await;
            assert!(waited, "{meanwhile}: {}", answer.text());
            assert!(
                answer.text().contains("moved or deleted meanwhile"),
                "{meanwhile}: {}",
                answer.text()
            );
        }
        let arrived: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM tasks WHERE plan_pid = $1::uuid")
                .bind(&to)
                .fetch_one(db)
                .await
                .expect("tasks");
        assert_eq!(arrived, 0);
    })
    .await;
}

/// Two requests that move a milestone to the same date record one move, not two (OF-8 counts them).
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main reparent_lock:: -- --ignored`"]
async fn a_milestone_moved_twice_at_once_records_each_move_once() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read this variable yet.
    unsafe { std::env::set_var("DB_MAX_CONNECTIONS", "8") };
    request::<App, _, _>(|request, ctx| async move {
        let plan: Value = request
            .post("/api/plans")
            .json(&json!({ "name": "P" }))
            .await
            .json();
        let plan = plan["pid"].as_str().expect("plan");
        let made: Value = request
            .post(&format!("/api/plans/{plan}/milestones"))
            .json(&json!({ "name": "M", "due": "2027-01-01" }))
            .await
            .json();
        let mut holder = project_portfolio_management::db::begin(&ctx)
            .await
            .expect("begin");
        sqlx::query("UPDATE milestones SET due = '2027-02-01' WHERE pid = $1::uuid")
            .bind(made["pid"].as_str())
            .execute(holder.conn())
            .await
            .expect("moved underneath");
        let path = format!(
            "/api/plans/{plan}/milestones/{}",
            made["pid"].as_str().expect("pid")
        );
        let again = request.put(&path).json(&json!({ "due": "2027-02-01" }));
        let (answer, waited) = release(holder, async move { again.await }).await;
        assert!(waited, "{}", answer.text());
        assert_eq!(answer.status_code(), 200, "{}", answer.text());
        let slips: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM milestone_slips")
            .fetch_one(project_portfolio_management::db::pool(&ctx))
            .await
            .expect("slips");
        assert_eq!(slips, 0, "the date was that already");
    })
    .await;
}

/// The `pid` of what a request makes.
async fn made(request: &axa_test::TestServer, url: &str, body: Value) -> String {
    let answer = request.post(url).json(&body).await;
    answer.assert_status_ok();
    answer.json::<Value>()["pid"].as_str().unwrap().to_string()
}

async fn new_plan(request: &axa_test::TestServer, name: &str) -> String {
    made(
        request,
        "/api/plans",
        json!({ "kind": "Project", "name": name }),
    )
    .await
}

async fn new_task(request: &axa_test::TestServer, plan: &str, due: &str) -> String {
    let url = format!("/api/plans/{plan}/tasks");
    made(request, &url, json!({ "title": "Work", "due_date": due })).await
}

/// A plan is not deleted while it holds another plan's work: through the plan itself, or a `precedes` or `blocks` relation
/// between tasks, whichever end it is. A relation that constrains nothing does not stop it (AU-115).
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main reparent_lock:: -- --ignored`"]
async fn a_plan_that_holds_anothers_work_is_not_deleted() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read this variable yet.
    unsafe { std::env::set_var("DB_MAX_CONNECTIONS", "8") };
    request::<App, _, _>(|request, _ctx| async move {
        let plan = async |name: &str| new_plan(&request, name).await;
        let task = async |plan: &str, day: &str| new_task(&request, plan, day).await;
        let made = async |url: String, body: Value| made(&request, &url, body).await;
        let delete = async |plan: &str| request.delete(&format!("/api/plans/{plan}")).await;

        let other = plan("Held by another").await;
        let other_task = task(&other, "2026-11-20").await;
        // The whole plan, and a task of it, as either end of a dependency.
        for (mine_first, whole) in [(true, true), (false, true), (true, false), (false, false)] {
            let mine = plan("Has a link").await;
            let my_task = task(&mine, "2026-11-10").await;
            let theirs = if whole { &other } else { &other_task };
            let (first, second) = if mine_first {
                (&mine, theirs)
            } else {
                (theirs, &mine)
            };
            let link = made(
                "/api/dependencies".into(),
                json!({ "predecessor_pid": first, "successor_pid": second }),
            )
            .await;
            let refused = delete(&mine).await;
            assert_eq!(
                refused.status_code(),
                409,
                "mine first {mine_first}, whole {whole}"
            );
            assert!(
                refused.text().contains("Held by another"),
                "{}",
                refused.text()
            );
            request
                .delete(&format!("/api/dependencies/{link}"))
                .await
                .assert_status_ok();

            // A relation between tasks, the same way round.
            for (kind, holds) in [
                ("precedes", mine_first),
                ("blocks", true),
                ("related", false),
            ] {
                if kind == "precedes" && !mine_first {
                    continue; // the other task is due later, so it cannot come first
                }
                let (plan_of, from, to) = if mine_first {
                    (&mine, &my_task, &other_task)
                } else {
                    (&other, &other_task, &my_task)
                };
                let url = format!("/api/plans/{plan_of}/tasks/{from}/relations");
                let relation = made(url.clone(), json!({ "kind": kind, "to_task_pid": to })).await;
                if holds {
                    assert_eq!(
                        delete(&mine).await.status_code(),
                        409,
                        "{kind}, mine first {mine_first}"
                    );
                    request
                        .delete(&format!("{url}/{relation}"))
                        .await
                        .assert_status_ok();
                }
            }
            // Only `related` is left.
            delete(&mine).await.assert_status_ok();
        }
    })
    .await;
}

/// A relation that is being made while the other plan is deleted finds it gone (AU-115).
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main reparent_lock:: -- --ignored`"]
async fn a_relation_is_not_made_to_a_plan_being_deleted() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read this variable yet.
    unsafe { std::env::set_var("DB_MAX_CONNECTIONS", "8") };
    request::<App, _, _>(|request, ctx| async move {
        let mine = new_plan(&request, "Stays").await;
        let gone = new_plan(&request, "Goes").await;
        let from = new_task(&request, &mine, "2026-11-10").await;
        let to = new_task(&request, &gone, "2026-11-20").await;
        let status = crate::onboarding_races::after_change(
            &ctx,
            "UPDATE plans SET deleted_at = now() WHERE pid = $1::uuid",
            &gone,
            async {
                request
                    .post(&format!("/api/plans/{mine}/tasks/{from}/relations"))
                    .json(&json!({ "kind": "blocks", "to_task_pid": to }))
                    .await
                    .status_code()
                    .as_u16()
            },
        )
        .await;
        assert_eq!(status, 422);
        request
            .delete(&format!("/api/plans/{mine}"))
            .await
            .assert_status_ok();
    })
    .await;
}

/// AU-134: a link that would close a loop with one being added at the same moment waits, sees it, and is refused.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main reparent_lock:: -- --ignored`"]
async fn two_links_at_the_same_moment_do_not_close_a_loop() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read this variable yet.
    unsafe { std::env::set_var("DB_MAX_CONNECTIONS", "8") };
    request::<App, _, _>(|request, ctx| async move {
        let plan = new_plan(&request, "Loop").await;
        for through_relation in [false, true] {
            let a = new_task(&request, &plan, "2026-11-10").await;
            let b = new_task(&request, &plan, "2026-11-20").await;
            let mut holder = project_portfolio_management::db::begin(&ctx)
                .await
                .expect("begin");
            sqlx::query("SELECT pg_advisory_xact_lock(hashtext('schedule-links:all'))")
                .execute(holder.conn())
                .await
                .expect("lock");
            sqlx::query("INSERT INTO plan_dependencies (pid, predecessor_pid, successor_pid, lag_days, kind) VALUES (gen_random_uuid(), $1::uuid, $2::uuid, 0, 'fs')")
                .bind(&b)
                .bind(&a)
                .execute(holder.conn())
                .await
                .expect("link");
            let add = async {
                if through_relation {
                    request
                        .post(&format!("/api/plans/{plan}/tasks/{a}/relations"))
                        .json(&json!({ "kind": "precedes", "to_task_pid": b }))
                        .await
                } else {
                    request
                        .post("/api/dependencies")
                        .json(&json!({ "predecessor_pid": a, "successor_pid": b }))
                        .await
                }
            };
            let (answer, waited) = release(holder, add).await;
            assert!(waited, "it waits for the other link");
            assert_eq!(answer.status_code(), 422, "{}", answer.text());
        }
    })
    .await;
}

/// A merge deletes the duplicate, so what stops the delete stops the merge: another plan's work, the survivor's too. The links
/// are not moved, and nothing is changed by a refusal (AU-113).
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main reparent_lock:: -- --ignored`"]
async fn a_merge_is_refused_while_its_duplicate_holds_anothers_work() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read this variable yet.
    unsafe { std::env::set_var("DB_MAX_CONNECTIONS", "8") };
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let merge = |main: &str, duplicate: &str| {
            request
                .post("/api/plans/merge")
                .json(&json!({ "main_pid": main, "duplicate_pid": duplicate }))
        };
        let survivor = new_plan(&request, "Stays").await;
        let duplicate = new_plan(&request, "Folded in").await;
        let other = new_plan(&request, "Held by another").await;
        let here = new_task(&request, &duplicate, "2026-11-10").await;
        let there = new_task(&request, &other, "2026-11-20").await;
        let link = made(
            &request,
            "/api/dependencies",
            json!({ "predecessor_pid": here, "successor_pid": there }),
        )
        .await;

        // Into a third plan, and into the very plan it is linked to.
        for main in [&survivor, &other] {
            let refused = merge(main, &duplicate).await;
            assert_eq!(refused.status_code(), 409, "{}", refused.text());
            let said = refused.text();
            assert!(said.contains("linked to the duplicate"), "{said}");
            assert!(said.contains("Held by another"), "{said}");
        }
        for (plan, name) in [(&survivor, "Stays"), (&duplicate, "Folded in")] {
            let read: Value = request.get(&format!("/api/plans/{plan}")).await.json();
            assert_eq!(read["name"], name, "{read}");
            assert!(
                read["alternate_names"].as_array().is_none_or(Vec::is_empty),
                "{read}"
            );
        }
        let merges = async || -> i64 {
            sqlx::query_scalar("SELECT COUNT(*) FROM merge_records WHERE duplicate_pid = $1::uuid")
                .bind(&duplicate)
                .fetch_one(db)
                .await
                .expect("merge records")
        };
        assert_eq!(merges().await, 0);

        // The survivor's own links do not matter: it stays.
        let spare = new_plan(&request, "Spare").await;
        merge(&duplicate, &spare).await.assert_status_ok();

        // A link that is being made is waited for.
        request
            .delete(&format!("/api/dependencies/{link}"))
            .await
            .assert_status_ok();
        let mut holder = project_portfolio_management::db::begin(&ctx)
            .await
            .expect("begin");
        sqlx::query("SELECT 1 FROM plans WHERE pid = $1::uuid FOR SHARE")
            .bind(&duplicate)
            .execute(holder.conn())
            .await
            .expect("hold");
        sqlx::query(
            "INSERT INTO plan_dependencies (pid, predecessor_pid, successor_pid, lag_days, kind)
             VALUES ($1, $2::uuid, $3::uuid, 0, 'fs')",
        )
        .bind(Uuid::new_v4())
        .bind(&here)
        .bind(&there)
        .execute(holder.conn())
        .await
        .expect("link");
        let late = merge(&survivor, &duplicate);
        let (refused, waited) = release(holder, async move { late.await }).await;
        assert!(waited, "the merge waits for the link: {}", refused.text());
        assert_eq!(refused.status_code(), 409, "{}", refused.text());

        // Once the links are gone, it goes through.
        sqlx::query("DELETE FROM plan_dependencies WHERE predecessor_pid = $1::uuid")
            .bind(&here)
            .execute(db)
            .await
            .expect("unlink");
        merge(&survivor, &duplicate).await.assert_status_ok();
        assert_eq!(merges().await, 1);
    })
    .await;
}

/// AU-237: a different graph can still accept a link while the first writer is in its transaction.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL)"]
async fn unrelated_links_do_not_wait_for_one_global_writer() {
    axa_test::own_process!();
    // SAFETY: this test runs in its own process before the application reads its settings.
    unsafe { std::env::set_var("DB_MAX_CONNECTIONS", "8") };
    request::<App, _, _>(|request, ctx| async move {
        let plan = new_plan(&request, "Independent").await;
        let a = new_task(&request, &plan, "2026-11-10").await;
        let b = new_task(&request, &plan, "2026-11-20").await;
        let mut holder = project_portfolio_management::db::begin(&ctx).await.unwrap();
        sqlx::query("SELECT pg_advisory_xact_lock_shared(hashtext('schedule-links:all'))")
            .execute(holder.conn())
            .await
            .unwrap();
        let (response, waited) = release(holder, async {
            request
                .post("/api/dependencies")
                .json(&json!({"predecessor_pid":a, "successor_pid":b}))
                .await
        })
        .await;
        response.assert_status_ok();
        assert!(!waited, "unrelated graph writer stalled this request");
    })
    .await;
}

/// A → B must wait even when the other writer is at C, downstream of B.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL)"]
async fn a_downstream_writer_can_close_a_mixed_loop() {
    axa_test::own_process!();
    // SAFETY: this test runs in its own process before the application reads its settings.
    unsafe { std::env::set_var("DB_MAX_CONNECTIONS", "8") };
    request::<App, _, _>(|request, ctx| async move {
        let plan = new_plan(&request, "Downstream").await;
        let a = new_task(&request, &plan, "2026-11-10").await;
        let b = new_task(&request, &plan, "2026-11-20").await;
        let c = new_task(&request, &plan, "2026-11-30").await;
        request
            .post(&format!("/api/plans/{plan}/tasks/{b}/relations"))
            .json(&json!({"kind":"precedes","to_task_pid":c}))
            .await
            .assert_status_ok();
        let bucket = |pid: &str| i32::from_str_radix(&pid[pid.len() - 3..], 16).unwrap();
        // A new path into a bucket we did not lock must be retried. Choose a distinct bucket
        // even when the generated task ids happen to collide.
        let held = [bucket(&a), bucket(&b), bucket(&c)];
        let d = loop {
            let task = new_task(&request, &plan, "2026-12-10").await;
            if !held.contains(&bucket(&task)) {
                break task;
            }
        };
        // C → D expands the scope. Once D is visible, C → A closes a loop inside that scope.
        for (to, status) in [(&d, 409), (&a, 422)] {
            let mut tx = project_portfolio_management::db::begin(&ctx).await.unwrap();
            sqlx::query("SELECT pg_advisory_xact_lock(hashtext('schedule-node'), $1)")
                .bind(bucket(&c))
                .execute(tx.conn())
                .await
                .unwrap();
            sqlx::query(
                "INSERT INTO plan_dependencies (pid, predecessor_pid, successor_pid, lag_days, kind)
                 VALUES (gen_random_uuid(), $1::uuid, $2::uuid, 0, 'fs')",
            )
            .bind(&c)
            .bind(to)
            .execute(tx.conn())
            .await
            .unwrap();
            let (answer, waited) = release(tx, async {
                request
                    .post("/api/dependencies")
                    .json(&json!({"predecessor_pid":a, "successor_pid":b}))
                    .await
            })
            .await;
            assert!(waited, "the cycle check skipped the downstream writer");
            assert_eq!(answer.status_code(), status, "{}", answer.text());
            let saved: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT FROM plan_dependencies
                 WHERE predecessor_pid = $1::uuid AND successor_pid = $2::uuid)",
            )
            .bind(&a)
            .bind(&b)
            .fetch_one(project_portfolio_management::db::pool(&ctx))
            .await
            .unwrap();
            assert!(!saved);
        }
    })
    .await;
}

/// AU-252: a row without `lead_ref` keeps the lead the plan has when the row is written, not the one first read.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main reparent_lock:: -- --ignored`"]
async fn a_bulk_row_that_names_no_lead_keeps_one_given_meanwhile() {
    axa_test::own_process!();
    let dir = tempfile::tempdir().expect("tempdir");
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read these variables yet.
    unsafe {
        std::env::set_var("DB_MAX_CONNECTIONS", "8");
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR", dir.path());
    }
    request::<App, _, _>(|request, ctx| async move {
        let before = "person:3f2c6b7e-0000-4000-8000-000000000001";
        let after = "person:3f2c6b7e-0000-4000-8000-000000000002";
        let made: Value = request
            .post("/api/plans")
            .json(&json!({ "name": "Led meanwhile", "lead_ref": before }))
            .await
            .json();
        let pid = made["pid"].as_str().expect("pid").to_string();

        // Another writer changes the lead and has not committed: it holds the row.
        let mut holder = project_portfolio_management::db::begin(&ctx)
            .await
            .expect("begin");
        sqlx::query("UPDATE plans SET data = jsonb_set(data, '{lead_ref}', to_jsonb($2::text)) WHERE pid = $1")
            .bind(Uuid::parse_str(&pid).expect("pid"))
            .bind(after)
            .execute(holder.conn())
            .await
            .expect("the other edit");

        let row = json!({ "pid": pid, "name": "Led meanwhile, renamed" }).to_string();
        let import = request
            .post("/api/plans/import?format=jsonl&on_keyless=review")
            .content_type("text/plain")
            .bytes(Bytes::from(row));
        let (queued, waited) = release(holder, async move { import.await }).await;
        assert!(waited, "the row waits for the plan: {}", queued.text());
        let read: Value = request.get(&format!("/api/plans/{pid}")).await.json();
        assert_eq!(read["name"], "Led meanwhile, renamed", "{read}");
        assert_eq!(read["lead_ref"], after, "{read}");
    })
    .await;
}
