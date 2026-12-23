//! Email through the sender trait, one delivery row per recipient: success, a transient failure that is
//! retried, a permanent failure (no mailer at all is unit-tested: the test config has a stub mailer), an address that is refused before any attempt, no mailer at all, and a
//! repeated dispatch that does not send twice.
//!
//! `#[ignore]`d: needs PostgreSQL; run with `cargo test -- --ignored`. The sender and the sender address are
//! process-wide, so the test restores both.

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use project_portfolio_management::controllers::email_deliveries::{Delivered, deliver, run_due};
use project_portfolio_management::email::{self, RecordingSender, SendError};
use serde_json::Value;
use serial_test::serial;
use sqlx::Row;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use uuid::Uuid;

/// A sender whose first message waits until `release` is notified; every later one goes at once.
#[derive(Default)]
struct SlowFirst {
    /// The recipients, in the order their messages were handed over.
    to: Mutex<Vec<String>>,
    /// Whether the first message has been handed over.
    started: AtomicBool,
    /// The first message has been handed over.
    arrived: tokio::sync::Notify,
    /// Lets the first message go.
    release: tokio::sync::Notify,
    /// Whether the first message then fails for now.
    fails: bool,
    /// How the messages after the first fail, if they do.
    others_fail: Option<SendError>,
}

#[async_trait::async_trait]
impl email::Sender for SlowFirst {
    fn name(&self) -> &'static str {
        "slow-first"
    }

    async fn send(&self, message: &email::Message) -> Result<(), SendError> {
        self.to.lock().unwrap().push(message.to.clone());
        if !self.started.swap(true, Ordering::SeqCst) {
            self.arrived.notify_one();
            self.release.notified().await;
            if self.fails {
                return Err(SendError::Transient("too late".into()));
            }
            return Ok(());
        }
        self.others_fail.clone().map_or(Ok(()), Err)
    }
}

/// AU-133: each email is claimed just before it is sent, on a first attempt as on a retry, so two senders and a slow
/// mail server do not send one twice.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn two_senders_and_a_slow_server_send_each_email_once() {
    super::isolate_search_index();
    request::<App, _, _>(|_request, ctx| async move {
        // SAFETY: serial test; the setting is removed below.
        unsafe { std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_EMAIL_FROM", "ppm@example.org") };
        let db = project_portfolio_management::db::pool(&ctx);
        let subject = Uuid::new_v4();
        let rec = RecordingSender::new();
        email::override_sender(Some(rec.clone()));
        let people = ["one@example.com", "three@example.com", "two@example.com"];
        for who in people {
            rec.fail_next(SendError::Transient("connection refused".into()));
            deliver(&ctx, "test", subject, who, "Hello", "Body").await.unwrap();
        }
        let sooner = |by: &'static str| async move {
            sqlx::query("UPDATE email_deliveries SET next_attempt_at = next_attempt_at - $1::text::interval")
                .bind(by)
                .execute(db)
                .await
                .unwrap();
        };
        sooner("1 hour").await;

        // Retries: while the first is under way, 61 seconds pass and a second sender starts.
        let slow = Arc::new(SlowFirst::default());
        email::override_sender(Some(slow.clone()));
        let first = tokio::spawn({
            let ctx = ctx.clone();
            async move { run_due(&ctx, 10).await.unwrap() }
        });
        slow.arrived.notified().await;
        sooner("61 seconds").await;
        let second = run_due(&ctx, 10).await.unwrap();
        slow.release.notify_one();
        let first = first.await.unwrap();
        let mut to = slow.to.lock().unwrap().clone();
        to.sort();
        assert_eq!(to, people, "each email is sent once");
        assert_eq!((first, second), (1, 2));

        // A first attempt: the same message asked for again while it is being sent.
        let slow = Arc::new(SlowFirst::default());
        email::override_sender(Some(slow.clone()));
        let first = tokio::spawn({
            let ctx = ctx.clone();
            async move { deliver(&ctx, "test", subject, "four@example.com", "Hello", "Body").await.unwrap() }
        });
        slow.arrived.notified().await;
        let again = deliver(&ctx, "test", subject, "four@example.com", "Hello", "Body").await.unwrap();
        slow.release.notify_one();
        assert_eq!(first.await.unwrap(), Delivered::Sent);
        assert!(matches!(&again, Delivered::Retry(why) if why.contains("being sent")), "{again:?}");
        assert_eq!(slow.to.lock().unwrap().len(), 1);

        // A sender that stopped before it recorded the result: tried again once its claim runs out, and given up
        // on after the last attempt.
        let stopped = |attempts: i32| async move {
            sqlx::query(
                "UPDATE email_deliveries SET status = 'queued', sent_at = NULL, attempts = $1,
                        next_attempt_at = now() - interval '1 second'
                 WHERE recipient = 'four@example.com'",
            )
            .bind(attempts)
            .execute(db)
            .await
            .unwrap();
        };
        stopped(1).await;
        assert_eq!(run_due(&ctx, 10).await.unwrap(), 1);
        stopped(email::MAX_ATTEMPTS).await;
        assert_eq!(run_due(&ctx, 10).await.unwrap(), 0);
        let status: String = sqlx::query_scalar("SELECT status FROM email_deliveries WHERE recipient = 'four@example.com'")
            .fetch_one(db)
            .await
            .unwrap();
        assert_eq!(status, "failed");
        assert_eq!(slow.to.lock().unwrap().len(), 2);

        // SAFETY: serial test.
        unsafe { std::env::remove_var("PROJECT_PORTFOLIO_MANAGEMENT_EMAIL_FROM") };
        email::override_sender(None);
    })
    .await;
}

/// AU-133: a sender whose claim ran out does not write over the `sent` of the one that took over.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_sender_that_lost_its_claim_does_not_undo_what_the_next_one_recorded() {
    super::isolate_search_index();
    request::<App, _, _>(|_request, ctx| async move {
        // SAFETY: serial test; the setting is removed below.
        unsafe { std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_EMAIL_FROM", "ppm@example.org") };
        let db = project_portfolio_management::db::pool(&ctx);
        let slow = Arc::new(SlowFirst { fails: true, ..SlowFirst::default() });
        email::override_sender(Some(slow.clone()));
        let subject = Uuid::new_v4();
        let first = tokio::spawn({
            let ctx = ctx.clone();
            async move { deliver(&ctx, "test", subject, "ada@example.com", "Hello", "Body").await.unwrap() }
        });
        slow.arrived.notified().await;
        // By the database's clock, to the microsecond, so hosts whose clocks differ agree on when it runs out.
        let claimed_for: String =
            sqlx::query_scalar("SELECT (next_attempt_at - updated_at)::text FROM email_deliveries WHERE subject_ref = $1")
                .bind(subject)
                .fetch_one(db)
                .await
                .unwrap();
        assert_eq!(claimed_for, "00:05:00");
        let later = "UPDATE email_deliveries SET next_attempt_at = now() - interval '1 second' WHERE next_attempt_at IS NOT NULL";
        sqlx::query(later).execute(db).await.unwrap();
        assert_eq!(run_due(&ctx, 10).await.unwrap(), 1, "the second sender sends it");
        slow.release.notify_one();
        assert_eq!(first.await.unwrap(), Delivered::Sent, "what the row says, not this sender's failure");
        let (status, attempts): (String, i32) =
            sqlx::query_as("SELECT status, attempts FROM email_deliveries WHERE subject_ref = $1")
                .bind(subject)
                .fetch_one(db)
                .await
                .unwrap();
        assert_eq!((status.as_str(), attempts), ("sent", 2));
        sqlx::query(later).execute(db).await.unwrap();
        assert_eq!(run_due(&ctx, 10).await.unwrap(), 0);
        assert_eq!(slow.to.lock().unwrap().len(), 2, "not a third time");
        // SAFETY: serial test.
        unsafe { std::env::remove_var("PROJECT_PORTFOLIO_MANAGEMENT_EMAIL_FROM") };
        email::override_sender(None);
    })
    .await;
}

/// AU-133: a message that was sent is recorded as sent, though its sender's claim ran out and the next sender failed:
/// it does not go out again, and does not stay `failed`.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_late_success_is_recorded_over_a_failure_of_the_next_sender() {
    super::isolate_search_index();
    request::<App, _, _>(|_request, ctx| async move {
        // SAFETY: serial test; the setting is removed below.
        unsafe { std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_EMAIL_FROM", "ppm@example.org") };
        let db = project_portfolio_management::db::pool(&ctx);
        let later = "UPDATE email_deliveries SET next_attempt_at = now() - interval '1 second' WHERE next_attempt_at IS NOT NULL";
        for (error, meanwhile) in [
            (SendError::Transient("busy".into()), "retry"),
            (SendError::Permanent("refused".into()), "failed"),
        ] {
            let slow = Arc::new(SlowFirst { others_fail: Some(error), ..SlowFirst::default() });
            email::override_sender(Some(slow.clone()));
            let subject = Uuid::new_v4();
            let first = tokio::spawn({
                let ctx = ctx.clone();
                async move { deliver(&ctx, "test", subject, "ada@example.com", "Hello", "Body").await.unwrap() }
            });
            slow.arrived.notified().await;
            sqlx::query(later).execute(db).await.unwrap();
            assert_eq!(run_due(&ctx, 10).await.unwrap(), 0, "the second sender fails");
            let row = || async move {
                sqlx::query_as::<_, (String, i32, bool, bool, Option<String>)>(
                    "SELECT status, attempts, sent_at IS NOT NULL, next_attempt_at IS NOT NULL, last_error
                     FROM email_deliveries WHERE subject_ref = $1",
                )
                .bind(subject)
                .fetch_one(db)
                .await
                .unwrap()
            };
            assert_eq!(row().await.0, meanwhile);
            slow.release.notify_one();
            assert_eq!(first.await.unwrap(), Delivered::Sent);
            assert_eq!(row().await, ("sent".to_string(), 2, true, false, None));
            sqlx::query(later).execute(db).await.unwrap();
            assert_eq!(run_due(&ctx, 10).await.unwrap(), 0);
            assert_eq!(slow.to.lock().unwrap().len(), 2, "not a third time");
        }
        // SAFETY: serial test.
        unsafe { std::env::remove_var("PROJECT_PORTFOLIO_MANAGEMENT_EMAIL_FROM") };
        email::override_sender(None);
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn each_recipient_has_a_delivery_row_and_a_failure_is_recorded_not_lost() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let rec = RecordingSender::new();
        email::override_sender(Some(rec.clone()));
        // SAFETY: serial test; the setting is restored below.
        unsafe { std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_EMAIL_FROM", "ppm@example.org") };
        let subject = Uuid::new_v4();
        let status = |who: String| {
            let db = project_portfolio_management::db::pool(&ctx);
            async move {
                let r = sqlx::query(sqlx::AssertSqlSafe(format!("SELECT status, attempts, sender, coalesce(last_error, '') AS err FROM email_deliveries WHERE recipient = '{who}'"))).fetch_optional(db).await.unwrap().unwrap();
                (r.try_get::<String, _>("status").unwrap(), r.try_get::<i32, _>("attempts").unwrap(), r.try_get::<Option<String>, _>("sender").unwrap(), r.try_get::<String, _>("err").unwrap())
            }
        };

        // Three recipients, three rows; one succeeds, one is down for now, one is refused for good.
        assert_eq!(deliver(&ctx, "test", subject, "ada@example.com", "Hello", "Body").await.unwrap(), Delivered::Sent);
        rec.fail_next(SendError::Transient("connection refused".into()));
        assert_eq!(deliver(&ctx, "test", subject, "bob@example.com", "Hello", "Body").await.unwrap(), Delivered::Retry("connection refused".into()));
        rec.fail_next(SendError::Permanent("550 no such user".into()));
        assert_eq!(deliver(&ctx, "test", subject, "cy@example.com", "Hello", "Body").await.unwrap(), Delivered::Failed("550 no such user".into()));
        assert_eq!(status("ada@example.com".into()).await, ("sent".into(), 1, Some("recording".into()), String::new()));
        assert_eq!(status("bob@example.com".into()).await.0, "retry");
        assert_eq!(status("cy@example.com".into()).await.0, "failed");
        assert_eq!(rec.sent().len(), 1, "only Ada's was sent");

        // Asking again for a message already sent sends nothing more.
        assert_eq!(deliver(&ctx, "test", subject, "ADA@example.com", "Hello", "Body").await.unwrap(), Delivered::Sent);
        assert_eq!(rec.sent().len(), 1, "no second email, even with the address in another case");

        // Bob's retry is not due yet; make it due and run the retry pass.
        assert_eq!(run_due(&ctx, 10).await.unwrap(), 0);
        sqlx::raw_sql("UPDATE email_deliveries SET next_attempt_at = now() - interval '1 minute' WHERE status = 'retry'").execute(project_portfolio_management::db::pool(&ctx)).await.unwrap();
        assert_eq!(run_due(&ctx, 10).await.unwrap(), 1);
        assert_eq!(status("bob@example.com".into()).await, ("sent".into(), 2, Some("recording".into()), String::new()), "two attempts; the error belongs to the last attempt, which succeeded");
        assert_eq!(rec.sent().len(), 2);

        // A malformed address is refused before any attempt, and says so.
        let bad = deliver(&ctx, "test", subject, "dee@example.com\r\nBcc: x@y.z", "Hello", "Body").await.unwrap();
        assert!(matches!(&bad, Delivered::Failed(w) if w.contains("malformed")), "{bad:?}");
        assert_eq!(rec.sent().len(), 2);

        // Without a sender address nothing is attempted.
        unsafe { std::env::remove_var("PROJECT_PORTFOLIO_MANAGEMENT_EMAIL_FROM") };
        let nofrom = deliver(&ctx, "test", Uuid::new_v4(), "fay@example.com", "Hello", "Body").await.unwrap();
        assert!(matches!(&nofrom, Delivered::Failed(w) if w.contains("EMAIL_FROM")), "{nofrom:?}");

        // The list is for administrators; auth is off in this test, so the caller is one.
        let list: Value = request.get("/api/email-deliveries?status=failed").await.json();
        assert!(list["deliveries"].as_array().unwrap().len() >= 3, "{list}");
        request.get("/api/email-deliveries?status=lost").await.assert_status(axum::http::StatusCode::UNPROCESSABLE_ENTITY);
        email::override_sender(None);
    })
    .await;
}
