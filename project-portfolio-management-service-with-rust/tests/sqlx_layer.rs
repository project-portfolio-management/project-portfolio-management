//! The `sqlx` layer in `src/db.rs`: statements are counted, a transaction is one, and an audit row written on `sqlx` verifies
//! and leaves with its transaction.
//!
//! `#[ignore]`d: boots the app, so it needs PostgreSQL via `DB_URL`. Run with
//! `cargo test --test main sqlx_layer:: -- --ignored --test-threads=1`.

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use project_portfolio_management::compliance::audit_integrity::verify;
use project_portfolio_management::models::audit_logs::Model as AuditModel;
use project_portfolio_management::{db, query_count};
use serial_test::serial;
use uuid::Uuid;

#[tokio::test]
#[ignore = "needs PostgreSQL via DB_URL"]
#[serial]
async fn the_count_sees_a_statement_on_the_pool_and_in_a_transaction() {
    request::<App, _, _>(|_request, ctx| async move {
        // The boot's background tasks run statements of their own just after start, and the count is process-wide:
        // let them settle before either count.
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        let before = query_count::total();
        sqlx::query("SELECT 1")
            .execute(db::pool(&ctx))
            .await
            .unwrap();
        assert_eq!(query_count::total() - before, 1, "on the pool");

        let before = query_count::total();
        let mut tx = db::begin(&ctx).await.unwrap();
        sqlx::query("SELECT 1").execute(tx.conn()).await.unwrap();
        sqlx::query("SELECT 2").fetch_one(tx.conn()).await.unwrap();
        tx.commit().await.unwrap();
        assert_eq!(query_count::total() - before, 2, "in a transaction");
    })
    .await;
}

/// A request's own count (OA-1): `db::count_statements` sees the statements its work runs and none another task runs
/// meanwhile, where the process's total sees both.
#[tokio::test]
#[ignore = "needs PostgreSQL via DB_URL"]
#[serial]
async fn a_scoped_count_sees_its_own_statements_and_not_another_tasks() {
    request::<App, _, _>(|request, ctx| async move {
        let ((), none) = db::count_statements(async {}).await;
        assert_eq!(none, 0);

        let ((), two) = db::count_statements(async {
            sqlx::query("SELECT 1")
                .execute(db::pool(&ctx))
                .await
                .unwrap();
            sqlx::query("SELECT 2")
                .execute(db::pool(&ctx))
                .await
                .unwrap();
        })
        .await;
        assert_eq!(two, 2, "the scope's own statements");

        // Another task runs ten statements while the scope runs one: the scope counts one, the total at least eleven.
        let other_ctx = ctx.clone();
        let (go, wait) = tokio::sync::oneshot::channel::<()>();
        let other = tokio::spawn(async move {
            wait.await.unwrap();
            for _ in 0..10 {
                sqlx::query("SELECT 3")
                    .execute(db::pool(&other_ctx))
                    .await
                    .unwrap();
            }
        });
        let before = query_count::total();
        let ((), one) = db::count_statements(async {
            go.send(()).unwrap();
            other.await.unwrap();
            sqlx::query("SELECT 4")
                .execute(db::pool(&ctx))
                .await
                .unwrap();
        })
        .await;
        assert_eq!(one, 1, "another task's statements are not the scope's");
        assert!(
            query_count::total() - before >= 11,
            "the total still sees them all"
        );

        // A request is served on a task of its own; a debug build answers with that request's own count.
        let response = request.get("/api/plans").await;
        response.assert_status_ok();
        let served: u64 = response
            .header(db::STATEMENT_COUNT_HEADER)
            .to_str()
            .unwrap()
            .parse()
            .unwrap();
        assert!(served > 0, "a request's statements are in its header");
    })
    .await;
}

#[tokio::test]
#[ignore = "needs PostgreSQL via DB_URL"]
#[serial]
async fn an_audit_row_on_sqlx_verifies_and_leaves_with_its_transaction() {
    request::<App, _, _>(|_request, ctx| async move {
        let kept = Uuid::new_v4();
        let dropped = Uuid::new_v4();
        let snapshot = serde_json::json!({ "a": 1, "b": [true, null] });

        let row = AuditModel::record_on(
            db::pool(&ctx),
            kept,
            "tested",
            Some("someone"),
            Some(snapshot),
        )
        .await
        .unwrap();
        let report = verify(std::slice::from_ref(&row));
        assert_eq!((report.rows, report.intact), (1, 1), "{report:?}");
        assert_eq!(AuditModel::for_entity(&ctx, kept).await.unwrap(), vec![row]);

        let mut tx = db::begin(&ctx).await.unwrap();
        AuditModel::record_on(tx.conn(), dropped, "tested", None, None)
            .await
            .unwrap();
        drop(tx);
        assert!(
            AuditModel::for_entity(&ctx, dropped)
                .await
                .unwrap()
                .is_empty()
        );
    })
    .await;
}
