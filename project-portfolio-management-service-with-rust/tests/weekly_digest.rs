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

/// AU-138, AU-178: whether a person has had this week's is judged by the days of the deployment's zone, not by those of UTC.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main weekly_digest:: -- --ignored`"]
async fn the_week_of_a_digest_is_the_week_in_the_deployments_zone() {
    axa_test::own_process!();
    request::<App, _, _>(|_request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let monday = "2026-12-21".parse().unwrap();
        for (zone, sent_at, sends) in [
            // Monday, five in the morning there; still Sunday in UTC. This week's is there.
            ("Pacific/Kiritimati", "2026-12-20T15:00:00Z", 0),
            // Sunday, seven in the evening there; Monday already in UTC. That was last week's.
            ("Pacific/Honolulu", "2026-12-21T05:00:00Z", 1),
        ] {
            // Stored, not only set: the refresher that starts with the service reads the table.
            sqlx::query(
                "INSERT INTO deployment_settings (key, value, updated_at) VALUES ('today_time_zone', $1, now())
                 ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value",
            )
            .bind(zone)
            .execute(db)
            .await
            .unwrap();
            project_portfolio_management::controllers::settings::refresh(&ctx)
                .await
                .unwrap();
            let who = [format!("person:{}", uuid::Uuid::new_v4())];
            assert_eq!(send_weekly(&ctx, &who, monday).await.unwrap().sent, 1);
            sqlx::query(
                "UPDATE notifications SET created_at = $1::timestamptz WHERE recipient_ref = $2",
            )
            .bind(sent_at)
            .bind(&who[0])
            .execute(db)
            .await
            .unwrap();
            let again = send_weekly(&ctx, &who, monday).await.unwrap();
            assert_eq!((again.sent, again.already), (sends, 1 - sends), "{zone}");
        }
        sqlx::query("DELETE FROM deployment_settings WHERE key = 'today_time_zone'")
            .execute(db)
            .await
            .unwrap();
    })
    .await;
}
