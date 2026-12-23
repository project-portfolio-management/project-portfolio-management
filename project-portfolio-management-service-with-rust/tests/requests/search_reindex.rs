//! The `search_reindex` task's rebuild, in process: every active plan is replayed into the index page by page, a row
//! whose payload will not read is skipped and counted, and the boot-time rebuild runs only over an index that is empty or not complete.

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use project_portfolio_management::models::plans::Model as PlanModel;
use project_portfolio_management::tasks::search::{reindex, reindex_if_incomplete};
use project_portfolio_management_matcher::Plan;
use serial_test::serial;

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with: cargo test -- --ignored"]
async fn a_rebuild_replays_every_active_plan_and_skips_an_unreadable_one() {
    super::isolate_search_index();
    request::<App, _, _>(|_request, ctx| async move {
        let pool = project_portfolio_management::db::pool(&ctx);
        let mut txn = project_portfolio_management::db::begin(&ctx).await.unwrap();
        PlanModel::create(&mut txn, &Plan::new("Reindex alpha"))
            .await
            .unwrap();
        PlanModel::create(&mut txn, &Plan::new("Reindex beta"))
            .await
            .unwrap();
        let broken = PlanModel::create(&mut txn, &Plan::new("Reindex broken"))
            .await
            .unwrap();
        txn.commit().await.unwrap();
        sqlx::query("UPDATE plans SET data = '{\"not\": \"a plan\"}'::jsonb WHERE pid = $1")
            .bind(broken.pid)
            .execute(pool)
            .await
            .unwrap();
        let active: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM plans WHERE deleted_at IS NULL")
            .fetch_one(pool)
            .await
            .unwrap();
        let active = usize::try_from(active).unwrap();

        // A page of one row forces the loop through every page and the empty page that ends it.
        let report = reindex(&ctx, 1).await.unwrap();
        assert_eq!(report.scanned, active);
        assert!(
            report.skipped >= 1,
            "the unreadable row is skipped: {report:?}"
        );
        assert_eq!(report.indexed + report.skipped, report.scanned);
        // A batch of 0 is read as 1, not as an endless loop of empty pages.
        assert_eq!(reindex(&ctx, 0).await.unwrap(), report);

        // The index now holds documents, so the boot-time rebuild has nothing to do.
        assert_eq!(reindex_if_incomplete(&ctx).await.unwrap(), None);
        // Emptied, it rebuilds, with the same counts as the task.
        project_portfolio_management::search::engine()
            .unwrap()
            .clear()
            .unwrap();
        let rebuilt = reindex_if_incomplete(&ctx)
            .await
            .unwrap()
            .expect("an empty index over plans is rebuilt");
        assert_eq!(rebuilt.scanned, report.scanned);
        assert_eq!(rebuilt.indexed, report.indexed);

        sqlx::query("UPDATE plans SET deleted_at = now(), active = false WHERE pid = $1")
            .bind(broken.pid)
            .execute(pool)
            .await
            .unwrap();
    })
    .await;
}

/// AU-137: a rebuild that a restart interrupts leaves some plans in the index; the next start finishes it.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with: cargo test -- --ignored"]
async fn an_interrupted_rebuild_is_finished_at_the_next_start() {
    super::isolate_search_index();
    request::<App, _, _>(|_request, ctx| async move {
        let mut txn = project_portfolio_management::db::begin(&ctx).await.unwrap();
        for n in 0..20 {
            PlanModel::create(&mut txn, &Plan::new(format!("Interrupted {n}")))
                .await
                .unwrap();
        }
        txn.commit().await.unwrap();
        let engine = project_portfolio_management::search::engine().unwrap();
        let docs = || engine.stats().unwrap().num_docs;

        // The rebuild runs a step at a time and is dropped once it has written something, as a stopped process does.
        {
            let mut rebuild = std::pin::pin!(reindex(&ctx, 1));
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
            let mut started = false;
            while !started || docs() == 0 {
                assert!(std::time::Instant::now() < deadline, "nothing was written");
                std::future::poll_fn(|cx| {
                    let _ = rebuild.as_mut().poll(cx);
                    std::task::Poll::Ready(())
                })
                .await;
                started = started || docs() == 0;
                tokio::task::yield_now().await;
            }
        }
        let partial = docs();
        assert!((1..20).contains(&partial), "part of the plans: {partial}");

        let finished = reindex_if_incomplete(&ctx).await.unwrap();
        assert_eq!(docs(), 20, "every plan is in the index: {finished:?}");
        assert!(finished.is_some());
        assert_eq!(
            reindex_if_incomplete(&ctx).await.unwrap(),
            None,
            "a finished one is left alone"
        );
        // An index from before completeness was recorded is filled once, and keeps what it holds meanwhile.
        engine.set_complete(false).unwrap();
        let report = reindex_if_incomplete(&ctx).await.unwrap().unwrap();
        assert_eq!((report.indexed, docs()), (20, 20));
        assert!(engine.is_complete());
    })
    .await;
}

/// A plan renamed after the rebuild has read it and before it is indexed keeps its new name in the index.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with: cargo test -- --ignored"]
async fn a_change_made_while_the_index_is_filled_is_not_lost() {
    super::isolate_search_index();
    request::<App, _, _>(|_request, ctx| async move {
        use sqlx::Connection;
        let mut txn = project_portfolio_management::db::begin(&ctx).await.unwrap();
        let plan = PlanModel::create(&mut txn, &Plan::new("Heliotrope"))
            .await
            .unwrap();
        txn.commit().await.unwrap();
        // A second connection: the test pool has one, and the rebuild holds it.
        let mut other = sqlx::PgConnection::connect(&std::env::var("DB_URL").expect("DB_URL"))
            .await
            .unwrap();
        // Once through, so that the page's statement is prepared and the next run reads its rows in one exchange; then
        // another statement, so that the page's is the connection's latest only when it has run again.
        reindex(&ctx, 500).await.unwrap();
        sqlx::query("SELECT 1")
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .unwrap();
        let mut rebuild = std::pin::pin!(reindex(&ctx, 500));
        // Until the page has been read by the database and not yet by the rebuild.
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        loop {
            assert!(std::time::Instant::now() < deadline, "no page was read");
            std::future::poll_fn(|cx| {
                assert!(rebuild.as_mut().poll(cx).is_pending(), "it ended too soon");
                std::task::Poll::Ready(())
            })
            .await;
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
            let read: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM pg_stat_activity
                 WHERE datname = current_database() AND state = 'idle'
                   AND query LIKE 'SELECT * FROM plans WHERE deleted_at IS NULL ORDER BY id ASC LIMIT%')",
            )
            .fetch_one(&mut other)
            .await
            .unwrap();
            if read {
                break;
            }
        }
        sqlx::query("UPDATE plans SET name = 'Marmalade', data = jsonb_set(data, '{name}', '\"Marmalade\"') WHERE pid = $1")
            .bind(plan.pid)
            .execute(&mut other)
            .await
            .unwrap();
        rebuild.await.unwrap();
        let engine = project_portfolio_management::search::engine().unwrap();
        let found = |name: &str| engine.candidates(&Plan::new(name), 10).unwrap();
        assert_eq!(found("Marmalade"), [plan.pid.to_string()]);
        assert!(found("Heliotrope").is_empty(), "the old name is gone");
    })
    .await;
}
