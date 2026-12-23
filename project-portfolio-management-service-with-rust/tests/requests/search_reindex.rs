//! The `search_reindex` task's rebuild, in process: every active plan is replayed into the index page by page, a row
//! whose payload will not read is skipped and counted, and the boot-time rebuild runs only over an index that is empty or not complete.

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use project_portfolio_management::models::plans::Model as PlanModel;
use project_portfolio_management::search::SearchEngine;
use project_portfolio_management::streaming::{create_and_emit, delete_and_emit};
use project_portfolio_management::tasks::search::{Follower, reindex, reindex_if_incomplete};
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
        engine.set_complete(None).unwrap();
        let report = reindex_if_incomplete(&ctx).await.unwrap().unwrap();
        assert_eq!((report.indexed, docs()), (20, 20));
        assert!(engine.complete_through().is_some());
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
        assert!(engine.complete_through().is_some());
        assert_eq!(
            engine.candidates(&Plan::new("Bougainvillea"), 10).unwrap(),
            [second.pid.to_string()]
        );
    })
    .await;
}

/// Another index, as another replica has.
fn another_index(name: &str) -> &'static SearchEngine {
    let dir = std::env::temp_dir().join(format!("ppm-replica-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    Box::leak(Box::new(SearchEngine::new(&dir).unwrap()))
}

/// The plans that an index finds by a name.
fn found(engine: &SearchEngine, name: &str) -> Vec<String> {
    engine.candidates(&Plan::new(name), 10).unwrap()
}

/// AU-190: what is saved, renamed and deleted through one replica reaches the index of another.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with: cargo test -- --ignored"]
async fn a_replica_finds_the_plans_that_another_saved() {
    super::isolate_search_index();
    request::<App, _, _>(|_request, ctx| async move {
        let replica = another_index("follows");
        let mut follower = Follower::start(&ctx, replica).await.unwrap();
        let plan = create_and_emit(&ctx, &Plan::new("Foxglove"), None)
            .await
            .unwrap();
        assert!(found(replica, "Foxglove").is_empty(), "not by itself");
        follower.look(&ctx).await.unwrap();
        assert_eq!(found(replica, "Foxglove"), [plan.pid.to_string()]);
        assert_eq!(follower.look(&ctx).await.unwrap(), 0, "nothing changed");

        sqlx::query("UPDATE plans SET name = 'Larkspur', data = jsonb_set(data, '{name}', '\"Larkspur\"') WHERE pid = $1")
            .bind(plan.pid)
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .unwrap();
        follower.look(&ctx).await.unwrap();
        assert_eq!(found(replica, "Larkspur"), [plan.pid.to_string()]);
        assert!(found(replica, "Foxglove").is_empty());

        delete_and_emit(&ctx, plan, None).await.unwrap();
        follower.look(&ctx).await.unwrap();
        assert!(found(replica, "Larkspur").is_empty());
        assert_eq!(
            replica.complete_through(),
            None,
            "it was never filled, so the next start does that"
        );

        // More than one page, all of one transaction.
        let mut txn = project_portfolio_management::db::begin(&ctx).await.unwrap();
        for n in 0..501 {
            PlanModel::create(&mut txn, &Plan::new(format!("Together {n}")))
                .await
                .unwrap();
        }
        txn.commit().await.unwrap();
        follower.look(&ctx).await.unwrap();
        assert_eq!(replica.stats().unwrap().num_docs, 501);
    })
    .await;
}

/// AU-190: the running service looks by itself, and fills an index that is not complete, as after a fill at its start failed.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with: cargo test -- --ignored"]
async fn the_running_service_finds_a_plan_that_another_replica_saved() {
    axa_test::own_process!();
    super::isolate_search_index();
    // SAFETY: `own_process!` runs this test alone in its process.
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_SEARCH_FOLLOW_SECS", "1");
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_SEARCH_BOOT_REINDEX", "1");
    }
    request::<App, _, _>(|_request, ctx| async move {
        // As another replica does: the row, and nothing written to this one's index.
        let mut txn = project_portfolio_management::db::begin(&ctx).await.unwrap();
        let plan = PlanModel::create(&mut txn, &Plan::new("Honeysuckle"))
            .await
            .unwrap();
        txn.commit().await.unwrap();
        let engine = project_portfolio_management::search::engine().unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        let until_found = async |name| {
            while found(engine, name) != [plan.pid.to_string()] {
                assert!(std::time::Instant::now() < deadline, "{name} is not found");
                tokio::time::sleep(std::time::Duration::from_millis(100)).await;
            }
        };
        until_found("Honeysuckle").await;
        // The first fill can still be under way, and says that the index is complete when it ends.
        while engine.complete_through().is_none() {
            assert!(std::time::Instant::now() < deadline, "it is not filled");
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }

        // A change without a number, as of a plan from before the number was kept: only a fill finds it.
        for statement in [
            "ALTER TABLE plans DISABLE TRIGGER plans_changed_in",
            "UPDATE plans SET name = 'Woodbine', data = jsonb_set(data, '{name}', '\"Woodbine\"'), changed_in = NULL",
            "ALTER TABLE plans ENABLE TRIGGER plans_changed_in",
        ] {
            sqlx::query(statement)
                .execute(project_portfolio_management::db::pool(&ctx))
                .await
                .unwrap();
        }
        engine.set_complete(None).unwrap();
        until_found("Woodbine").await;
    })
    .await;
}

/// AU-190: a transaction that began before a look and commits after a later one is not passed over.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with: cargo test -- --ignored"]
async fn a_plan_whose_transaction_ends_late_is_not_passed_over() {
    super::isolate_search_index();
    request::<App, _, _>(|_request, ctx| async move {
        use sqlx::Connection;
        let replica = another_index("late");
        create_and_emit(&ctx, &Plan::new("Snapdragon"), None)
            .await
            .unwrap();
        let mut follower = Follower::start(&ctx, replica).await.unwrap();
        let mut other = sqlx::PgConnection::connect(&std::env::var("DB_URL").expect("DB_URL"))
            .await
            .unwrap();
        let mut late = other.begin().await.unwrap();
        sqlx::query("UPDATE plans SET name = 'Periwinkle', data = jsonb_set(data, '{name}', '\"Periwinkle\"') WHERE name = 'Snapdragon'")
            .execute(&mut *late)
            .await
            .unwrap();
        create_and_emit(&ctx, &Plan::new("Celandine"), None)
            .await
            .unwrap();
        follower.look(&ctx).await.unwrap();
        assert_eq!(found(replica, "Celandine").len(), 1);
        assert!(found(replica, "Periwinkle").is_empty());
        assert_eq!(
            follower.look(&ctx).await.unwrap(),
            0,
            "what was read is not written again while the other is open"
        );
        late.commit().await.unwrap();
        follower.look(&ctx).await.unwrap();
        assert_eq!(found(replica, "Periwinkle").len(), 1);
    })
    .await;
}

/// A change whose own write to the index failed is written at the next look, also by a process that starts again, and the
/// index does not say before that it has it. `fault` keeps every write from ending, or with `false` lets them again.
async fn what_a_fault_kept_out_is_written_after_it(ctx: &axa::AppContext, fault: impl Fn(bool)) {
    let engine = project_portfolio_management::search::engine().unwrap();
    let gone = create_and_emit(ctx, &Plan::new("Delphinium"), None)
        .await
        .unwrap();
    create_and_emit(ctx, &Plan::new("Wisteria"), None)
        .await
        .unwrap();
    reindex(ctx, 500).await.unwrap();
    let through = engine.complete_through().unwrap();
    let mut follower = Follower::start(ctx, engine).await.unwrap();
    fault(true);
    create_and_emit(ctx, &Plan::new("Hydrangea"), None)
        .await
        .unwrap();
    delete_and_emit(ctx, gone, None).await.unwrap();
    assert!(follower.look(ctx).await.is_err(), "it cannot write either");
    assert_eq!(
        engine.complete_through(),
        Some(through),
        "and does not say that it has"
    );
    fault(false);
    assert_eq!(
        reindex_if_incomplete(ctx).await.unwrap(),
        None,
        "no need to fill it"
    );
    follower.look(ctx).await.unwrap();
    assert!(found(engine, "Delphinium").is_empty());
    assert_eq!(found(engine, "Hydrangea").len(), 1);
    assert_eq!(found(engine, "Wisteria").len(), 1);
    // And the service's own writes work again.
    create_and_emit(ctx, &Plan::new("Camellia"), None)
        .await
        .unwrap();
    assert_eq!(found(engine, "Camellia").len(), 1);
    // As a process that starts again finds it: a copy of what is on the disk.
    follower.look(ctx).await.unwrap();
    let copy = another_index("restart");
    let to = std::path::Path::new(&copy.index_path).with_extension("copy");
    let _ = std::fs::remove_dir_all(&to);
    std::fs::create_dir_all(&to).unwrap();
    for file in std::fs::read_dir(&engine.index_path).unwrap().flatten() {
        std::fs::copy(file.path(), to.join(file.file_name())).unwrap();
    }
    let again = SearchEngine::new(&to).unwrap();
    assert!(again.complete_through().is_some());
    for name in ["Hydrangea", "Wisteria", "Camellia"] {
        assert_eq!(found(&again, name).len(), 1, "{name}");
    }
}

/// AU-137, AU-190: the index's list of its parts cannot be replaced, so a write fails at its last step.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with: cargo test -- --ignored"]
async fn a_change_that_did_not_reach_the_index_is_written_at_the_next_look() {
    axa_test::own_process!();
    super::isolate_search_index();
    request::<App, _, _>(|_request, ctx| async move {
        let engine = project_portfolio_management::search::engine().unwrap();
        let list = std::path::Path::new(&engine.index_path).join("meta.json");
        let aside = std::path::Path::new(&engine.index_path).join("meta.aside");
        what_a_fault_kept_out_is_written_after_it(&ctx, |yes| {
            if yes {
                std::fs::rename(&list, &aside).unwrap();
                std::fs::create_dir_all(list.join("in the way")).unwrap();
            } else {
                std::fs::remove_dir_all(&list).unwrap();
                std::fs::rename(&aside, &list).unwrap();
            }
        })
        .await;
    })
    .await;
}

/// AU-190: no file can be made in the directory, as with a full disk, so a write fails in a worker of the index writer. That
/// writer would take later writes, drop them and say that they are done.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with: cargo test -- --ignored"]
async fn a_change_that_met_a_directory_that_cannot_be_written_is_written_at_the_next_look() {
    axa_test::own_process!();
    super::isolate_search_index();
    request::<App, _, _>(|_request, ctx| async move {
        use std::os::unix::fs::PermissionsExt;
        let engine = project_portfolio_management::search::engine().unwrap();
        what_a_fault_kept_out_is_written_after_it(&ctx, |yes| {
            let mode = std::fs::Permissions::from_mode(if yes { 0o555 } else { 0o755 });
            std::fs::set_permissions(&engine.index_path, mode).unwrap();
        })
        .await;
    })
    .await;
}

/// AU-190: a request that writes its text to the index after a look has written a later one, saved through another replica,
/// does not leave the older one there.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with: cargo test -- --ignored"]
async fn an_older_text_written_late_is_replaced_at_the_next_look() {
    super::isolate_search_index();
    request::<App, _, _>(|_request, ctx| async move {
        let engine = project_portfolio_management::search::engine().unwrap();
        let mut follower = Follower::start(&ctx, engine).await.unwrap();
        let old = Plan::new("Hollyhock");
        let plan = create_and_emit(&ctx, &old, None).await.unwrap();
        sqlx::query("UPDATE plans SET name = 'Gladiolus', data = jsonb_set(data, '{name}', '\"Gladiolus\"') WHERE pid = $1")
            .bind(plan.pid)
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .unwrap();
        follower.look(&ctx).await.unwrap();
        assert_eq!(found(engine, "Gladiolus").len(), 1);
        engine.write_own(plan.pid, Some(&old)).unwrap();
        assert!(found(engine, "Gladiolus").is_empty(), "the older text");
        follower.look(&ctx).await.unwrap();
        assert_eq!(found(engine, "Gladiolus").len(), 1);
        assert!(found(engine, "Hollyhock").is_empty());
        assert_eq!(follower.look(&ctx).await.unwrap(), 0, "once is enough");
        engine.remember_own_writes(false);
    })
    .await;
}

/// AU-190: a look ends while plans go on being changed, so that the index says how far it is.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with: cargo test -- --ignored"]
async fn a_look_ends_while_plans_are_being_changed() {
    super::isolate_search_index();
    request::<App, _, _>(|_request, ctx| async move {
        use sqlx::Connection;
        let amaryllis = Plan::new("Amaryllis");
        let plan = create_and_emit(&ctx, &amaryllis, None).await.unwrap();
        let replica = another_index("busy");
        let mut follower = Follower::start(&ctx, replica).await.unwrap();
        // So that the look reads the plan, whatever number it has by then.
        replica.write_own(plan.pid, Some(&amaryllis)).unwrap();
        let mut other = sqlx::PgConnection::connect(&std::env::var("DB_URL").expect("DB_URL"))
            .await
            .unwrap();
        let (changing, begun) = tokio::sync::oneshot::channel();
        let writer = tokio::spawn(async move {
            let mut changing = Some(changing);
            loop {
                sqlx::query(
                    "UPDATE plans SET data = jsonb_set(data, '{code}', to_jsonb(random()::text))",
                )
                .execute(&mut other)
                .await
                .unwrap();
                if let Some(changing) = changing.take() {
                    changing.send(()).unwrap();
                }
            }
        });
        begun.await.unwrap();
        let ended =
            tokio::time::timeout(std::time::Duration::from_secs(15), follower.look(&ctx)).await;
        writer.abort();
        ended.expect("it ends").unwrap();
    })
    .await;
}

/// AU-190: an index that is ahead of the database belongs to another one, and one from before the number says nothing: both
/// are filled. A plan with a number that this server has not handed out yet, as a backup of another brings, is not read at
/// each look.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with: cargo test -- --ignored"]
async fn an_index_of_another_database_is_filled() {
    super::isolate_search_index();
    request::<App, _, _>(|_request, ctx| async move {
        let engine = project_portfolio_management::search::engine().unwrap();
        create_and_emit(&ctx, &Plan::new("Edelweiss"), None)
            .await
            .unwrap();
        reindex(&ctx, 500).await.unwrap();
        assert_eq!(reindex_if_incomplete(&ctx).await.unwrap(), None);
        engine.set_complete(Some(i64::MAX)).unwrap();
        assert!(reindex_if_incomplete(&ctx).await.unwrap().is_some());
        std::fs::write(
            std::path::Path::new(&engine.index_path).join("complete"),
            "",
        )
        .unwrap();
        assert!(reindex_if_incomplete(&ctx).await.unwrap().is_some());

        // The same while the service runs: a server that took over with an older copy of the database.
        engine.set_complete(Some(i64::MAX)).unwrap();
        let mut follower = Follower::start(&ctx, engine).await.unwrap();
        follower.look(&ctx).await.unwrap();
        assert_eq!(engine.complete_through(), None, "it is to be filled");
        assert!(reindex_if_incomplete(&ctx).await.unwrap().is_some());

        let mut follower = Follower::start(&ctx, engine).await.unwrap();
        follower.look(&ctx).await.unwrap();
        for statement in [
            "ALTER TABLE plans DISABLE TRIGGER plans_changed_in",
            "UPDATE plans SET changed_in = '9000000000000'",
            "ALTER TABLE plans ENABLE TRIGGER plans_changed_in",
        ] {
            sqlx::query(statement)
                .execute(project_portfolio_management::db::pool(&ctx))
                .await
                .unwrap();
        }
        assert_eq!(follower.look(&ctx).await.unwrap(), 0);
        sqlx::query("UPDATE plans SET active = active")
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .unwrap();
        assert!(follower.look(&ctx).await.unwrap() >= 1);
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
        assert!(engine.complete_through().is_some());
    })
    .await;
}
