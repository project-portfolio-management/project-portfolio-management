//! The weekly exceptions digest when two processes send it at one moment (AU-138): each person has one.
//!
//! Its **own process** (`own_process!`): it sets a pool of more than one connection.
//!
//! `#[ignore]`d: needs PostgreSQL via `DB_URL`. Run with `cargo test --test main weekly_digest:: -- --ignored`.

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use project_portfolio_management::controllers::exceptions_digest::send_weekly;
use sqlx::Connection;

#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main weekly_digest:: -- --ignored`"]
async fn the_scheduler_and_a_cron_task_at_one_moment_send_one_digest() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read this variable yet.
    unsafe { std::env::set_var("DB_MAX_CONNECTIONS", "8") };
    request::<App, _, _>(|_request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let who = format!("person:{}", uuid::Uuid::new_v4());
        // While this is held a notification can be looked for and not written, so both senders have looked.
        let mut other = sqlx::PgConnection::connect(&std::env::var("DB_URL").expect("DB_URL"))
            .await
            .unwrap();
        let mut keeper = other.begin().await.unwrap();
        sqlx::query("LOCK TABLE notifications IN SHARE MODE")
            .execute(&mut *keeper)
            .await
            .unwrap();
        let sender = || {
            let (ctx, who) = (ctx.clone(), who.clone());
            let today = project_portfolio_management::tz::deployment_today();
            tokio::spawn(async move { send_weekly(&ctx, &[who], today).await.unwrap() })
        };
        let (scheduler, cron) = (sender(), sender());
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        loop {
            let waiting: i64 = sqlx::query_scalar(
                "SELECT count(DISTINCT a.pid) FROM pg_locks l JOIN pg_stat_activity a USING (pid)
                 WHERE NOT l.granted AND a.datname = current_database()",
            )
            .fetch_one(db)
            .await
            .unwrap();
            if waiting == 2 {
                break;
            }
            assert!(std::time::Instant::now() < deadline, "both are under way");
        }
        keeper.rollback().await.unwrap();
        let (scheduler, cron) = (scheduler.await.unwrap(), cron.await.unwrap());
        let had: i64 =
            sqlx::query_scalar("SELECT count(*) FROM notifications WHERE recipient_ref = $1")
                .bind(&who)
                .fetch_one(db)
                .await
                .unwrap();
        assert_eq!(had, 1, "{scheduler:?} {cron:?}");
        assert_eq!(
            (scheduler.sent + cron.sent, scheduler.already + cron.already),
            (1, 1)
        );
    })
    .await;
}
