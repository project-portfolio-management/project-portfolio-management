//! The `search_reindex` task's rebuild, in process: every active plan is replayed into the index page by page, a row
//! whose payload will not read is skipped and counted, and the boot-time rebuild runs only over an index that is empty or not complete.

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use project_portfolio_management::models::plans::Model as PlanModel;
use project_portfolio_management::streaming::{create_and_emit, delete_and_emit};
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
                   AND query LIKE 'SELECT * FROM plans WHERE id > $1 AND id <= $2 ORDER BY id ASC LIMIT%')",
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

/// AU-137: a rebuild leaves the service free to answer. It runs here on one thread with another task, which is never kept
/// waiting for a page of plans to be written.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with: cargo test -- --ignored"]
async fn a_rebuild_does_not_hold_up_the_service() {
    super::isolate_search_index();
    request::<App, _, _>(|_request, ctx| async move {
        let mut txn = project_portfolio_management::db::begin(&ctx).await.unwrap();
        for n in 0..300 {
            PlanModel::create(&mut txn, &Plan::new(format!("Many {n}")))
                .await
                .unwrap();
        }
        txn.commit().await.unwrap();
        let mut rebuild = std::pin::pin!(reindex(&ctx, 300));
        let mut longest = std::time::Duration::ZERO;
        let report = loop {
            let turn = std::time::Instant::now();
            let done =
                std::future::poll_fn(|cx| std::task::Poll::Ready(rebuild.as_mut().poll(cx))).await;
            longest = longest.max(turn.elapsed());
            if let std::task::Poll::Ready(report) = done {
                break report.unwrap();
            }
            tokio::task::yield_now().await;
        };
        assert_eq!(report.indexed, 300);
        assert!(
            longest < std::time::Duration::from_millis(500),
            "held for {longest:?}"
        );
    })
    .await;
}

/// AU-137: a plan deleted while the index is filled does not push another past the reader.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with: cargo test -- --ignored"]
async fn a_plan_deleted_during_a_rebuild_does_not_hide_another() {
    super::isolate_search_index();
    request::<App, _, _>(|_request, ctx| async move {
        use sqlx::Connection;
        let mut txn = project_portfolio_management::db::begin(&ctx).await.unwrap();
        let first = PlanModel::create(&mut txn, &Plan::new("Chrysanthemum"))
            .await
            .unwrap();
        let second = PlanModel::create(&mut txn, &Plan::new("Bougainvillea"))
            .await
            .unwrap();
        PlanModel::create(&mut txn, &Plan::new("Agapanthus"))
            .await
            .unwrap();
        txn.commit().await.unwrap();
        let mut other = sqlx::PgConnection::connect(&std::env::var("DB_URL").expect("DB_URL"))
            .await
            .unwrap();
        let engine = project_portfolio_management::search::engine().unwrap();
        engine.clear().unwrap();
        {
            let mut rebuild = std::pin::pin!(reindex(&ctx, 1));
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
            // Until the first page is in the index; the next is not asked for before the rebuild is polled again.
            while engine.stats().unwrap().num_docs == 0 {
                assert!(std::time::Instant::now() < deadline, "nothing was written");
                std::future::poll_fn(|cx| {
                    assert!(rebuild.as_mut().poll(cx).is_pending(), "it ended too soon");
                    std::task::Poll::Ready(())
                })
                .await;
                tokio::task::yield_now().await;
            }
            sqlx::query("UPDATE plans SET deleted_at = now(), active = false WHERE pid = $1")
                .bind(first.pid)
                .execute(&mut other)
                .await
                .unwrap();
            rebuild.await.unwrap();
        }
        assert!(engine.is_complete());
        assert_eq!(
            engine.candidates(&Plan::new("Bougainvillea"), 10).unwrap(),
            [second.pid.to_string()]
        );
    })
    .await;
}

/// AU-137: an index that missed a write does not stay marked complete, so the next start fills it; nor does a rebuild that
/// was under way mark it.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with: cargo test -- --ignored"]
async fn an_index_that_missed_a_write_is_filled_at_the_next_start() {
    axa_test::own_process!();
    super::isolate_search_index();
    request::<App, _, _>(|_request, ctx| async move {
        let engine = project_portfolio_management::search::engine().unwrap();
        create_and_emit(&ctx, &Plan::new("Wisteria"), None)
            .await
            .unwrap();
        let gone = create_and_emit(&ctx, &Plan::new("Delphinium"), None)
            .await
            .unwrap();
        reindex(&ctx, 500).await.unwrap();
        assert!(engine.is_complete());
        // The index's list of its parts cannot be replaced, so no write to it can end; the directory can be written.
        let list = std::path::Path::new(&engine.index_path).join("meta.json");
        let aside = std::path::Path::new(&engine.index_path).join("meta.aside");
        std::fs::rename(&list, &aside).unwrap();
        std::fs::create_dir_all(list.join("in the way")).unwrap();
        create_and_emit(&ctx, &Plan::new("Hydrangea"), None)
            .await
            .unwrap();
        delete_and_emit(&ctx, gone.clone(), None).await.unwrap();
        assert!(!engine.is_complete(), "it has not got every plan");
        std::fs::remove_dir_all(&list).unwrap();
        std::fs::rename(&aside, &list).unwrap();
        // This process still holds the change it could not write; one that starts again finds the entry as it was.
        engine
            .index_plan(gone.pid, &Plan::new("Delphinium"))
            .unwrap();

        let report = reindex_if_incomplete(&ctx)
            .await
            .unwrap()
            .expect("it is filled");
        assert_eq!(report.indexed, 2);
        assert!(
            engine
                .candidates(&Plan::new("Delphinium"), 10)
                .unwrap()
                .is_empty(),
            "a deleted plan leaves it too"
        );
        assert_eq!(
            engine
                .candidates(&Plan::new("Hydrangea"), 10)
                .unwrap()
                .len(),
            1
        );
        assert!(engine.is_complete());
    })
    .await;
}

/// Whether the file that says the index is complete is there, as the next start finds it.
fn marked_complete() -> bool {
    let engine = project_portfolio_management::search::engine().unwrap();
    std::path::Path::new(&engine.index_path)
        .join("complete")
        .exists()
}

/// Let the index directory be written, or not.
fn writable(yes: bool) {
    use std::os::unix::fs::PermissionsExt;
    let engine = project_portfolio_management::search::engine().unwrap();
    let mode = std::fs::Permissions::from_mode(if yes { 0o755 } else { 0o555 });
    std::fs::set_permissions(&engine.index_path, mode).unwrap();
}

/// AU-137: when the index directory cannot be written, a write to the index fails and the file `complete` cannot be removed.
/// The next write that finds the directory writable removes it, though it works itself.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with: cargo test -- --ignored"]
async fn an_index_that_could_not_be_marked_is_marked_at_a_later_write() {
    axa_test::own_process!();
    super::isolate_search_index();
    request::<App, _, _>(|_request, ctx| async move {
        create_and_emit(&ctx, &Plan::new("Wisteria"), None)
            .await
            .unwrap();
        reindex(&ctx, 500).await.unwrap();
        writable(false);
        create_and_emit(&ctx, &Plan::new("Hydrangea"), None)
            .await
            .unwrap();
        assert!(marked_complete(), "it cannot be removed");
        writable(true);
        create_and_emit(&ctx, &Plan::new("Camellia"), None)
            .await
            .unwrap();
        assert!(!marked_complete(), "it has not got every plan");
    })
    .await;
}

/// AU-137: nor does a clean stop leave the file, when the directory can be written by then.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with: cargo test -- --ignored"]
async fn an_index_that_could_not_be_marked_is_marked_at_a_clean_stop() {
    axa_test::own_process!();
    super::isolate_search_index();
    request::<App, _, _>(|_request, ctx| async move {
        create_and_emit(&ctx, &Plan::new("Wisteria"), None)
            .await
            .unwrap();
        reindex(&ctx, 500).await.unwrap();
        App::on_shutdown();
        assert!(marked_complete(), "it has every plan");
        writable(false);
        create_and_emit(&ctx, &Plan::new("Hydrangea"), None)
            .await
            .unwrap();
        writable(true);
        App::on_shutdown();
        assert!(!marked_complete(), "it has not got every plan");
    })
    .await;
}

/// AU-137: a rebuild ends although a plan is created after each page of it; such a plan reaches the index by itself.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with: cargo test -- --ignored"]
async fn a_rebuild_ends_while_plans_are_created() {
    super::isolate_search_index();
    request::<App, _, _>(|_request, ctx| async move {
        use sqlx::Connection;
        let mut txn = project_portfolio_management::db::begin(&ctx).await.unwrap();
        for n in 0..3 {
            PlanModel::create(&mut txn, &Plan::new(format!("Before {n}")))
                .await
                .unwrap();
        }
        txn.commit().await.unwrap();
        let mut other = sqlx::PgConnection::connect(&std::env::var("DB_URL").expect("DB_URL"))
            .await
            .unwrap();
        let engine = project_portfolio_management::search::engine().unwrap();
        engine.clear().unwrap();
        let mut rebuild = std::pin::pin!(reindex(&ctx, 1));
        let (mut seen, mut created) = (0, 0);
        let report = loop {
            let turn =
                std::future::poll_fn(|cx| std::task::Poll::Ready(rebuild.as_mut().poll(cx))).await;
            if let std::task::Poll::Ready(report) = turn {
                break report.unwrap();
            }
            // A page is in the index: another plan, before the next page is asked for.
            let docs = engine.stats().unwrap().num_docs;
            if docs > seen {
                seen = docs;
                created += 1;
                assert!(created <= 20, "it does not end");
                sqlx::query(
                    "INSERT INTO plans (pid, name, data, active)
                     SELECT gen_random_uuid(), name, data, true FROM plans ORDER BY id LIMIT 1",
                )
                .execute(&mut other)
                .await
                .unwrap();
            }
            tokio::task::yield_now().await;
        };
        assert_eq!(report.indexed, 3);
        assert!(created >= 2, "{created}");
        assert!(engine.is_complete());
    })
    .await;
}
