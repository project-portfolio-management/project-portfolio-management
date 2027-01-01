//! A review's step acts on the review as it is when it writes (AU-257): two steps that both read the same status
//! cannot both be taken, so a final verdict is not replaced or withdrawn.
//!
//! Its **own process** (`own_process!`): it sets a pool of more than one connection.
//!
//! `#[ignore]`d — needs PostgreSQL via `DB_URL`. Run with `cargo test --test main review_verdict_races:: -- --ignored`.

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use serde_json::{Value, json};

/// Wait until `count` sessions of this database wait for a lock; `false` if they never do.
async fn waiting_for_a_lock(ctx: &axa::AppContext, count: i64) -> bool {
    let db = project_portfolio_management::db::pool(ctx);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while std::time::Instant::now() < deadline {
        let waiting: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM pg_stat_activity
             WHERE datname = current_database() AND wait_event_type = 'Lock'",
        )
        .fetch_one(db)
        .await
        .expect("activity");
        if waiting >= count {
            return true;
        }
    }
    false
}

/// Run `first` and then `second` while the review's row is held, so that both have read it before either writes;
/// then let it go. `change`, when given, is made to the row and committed with the release.
async fn both<A, B>(
    ctx: &axa::AppContext,
    review: &str,
    first: impl Future<Output = A>,
    second: impl Future<Output = B>,
) -> (A, B) {
    let mut holder = project_portfolio_management::db::begin(ctx)
        .await
        .expect("begin");
    sqlx::query("SELECT id FROM reviews WHERE pid = $1::uuid FOR UPDATE")
        .bind(review)
        .execute(holder.conn())
        .await
        .expect("hold");
    let second = async {
        assert!(waiting_for_a_lock(ctx, 1).await, "the first step waits");
        second.await
    };
    let release = async {
        let waited = waiting_for_a_lock(ctx, 2).await;
        holder.commit().await.expect("commit");
        assert!(waited, "both steps wait for the row");
    };
    let (first, second, ()) = tokio::join!(first, second, release);
    (first, second)
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main review_verdict_races:: -- --ignored`"]
#[expect(clippy::too_many_lines)] // one case after another, on one app
async fn only_one_of_two_steps_on_a_review_is_taken() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read this variable yet.
    unsafe { std::env::set_var("DB_MAX_CONNECTIONS", "8") };
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let plan: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Verdict races" }))
            .await
            .json();
        let plan = plan["pid"].as_str().expect("pid").to_string();
        let mut invited = 0_u8;
        // A fresh review, accepted unless the case is about the answer to the invitation.
        let mut review = async |accept: bool| {
            invited += 1;
            let created: Value = request
                .post("/api/reviews")
                .json(&json!({
                    "subject_kind": "plan", "subject_pid": plan,
                    "reviewer_ref": format!("person:3f2c6b7e-0000-4000-8000-0000000000{invited:02}"),
                }))
                .await
                .json();
            let pid = created["pid"].as_str().expect("pid").to_string();
            if accept {
                request
                    .post(&format!("/api/reviews/{pid}/respond"))
                    .json(&json!({ "response": "accept" }))
                    .await
                    .assert_status_ok();
            }
            pid
        };
        let stored = async |pid: &str| -> (String, Option<i32>, bool, i64) {
            sqlx::query_as(
                "SELECT status, score, deleted_at IS NOT NULL,
                        (SELECT COUNT(*) FROM audit_logs a WHERE a.entity_pid = r.pid
                          AND a.action IN ('review_submitted', 'review_withdrawn', 'review_declined'))
                 FROM reviews r WHERE pid = $1::uuid",
            )
            .bind(pid)
            .fetch_one(db)
            .await
            .expect("row")
        };
        let verdict = |pid: &str, score: i32, recommendation: &str| {
            request
                .post(&format!("/api/reviews/{pid}/submit"))
                .json(&json!({ "score": score, "recommendation": recommendation }))
        };
        let mut seen = Vec::new();

        let pid = review(true).await;
        let (first, second) = both(
            &ctx,
            &pid,
            async { verdict(&pid, 90, "advance").await },
            async { verdict(&pid, 5, "reject").await },
        )
        .await;
        seen.push(("two verdicts", first.status_code().as_u16(), second.status_code().as_u16(), stored(&pid).await));

        let pid = review(true).await;
        let (first, second) = both(
            &ctx,
            &pid,
            async { verdict(&pid, 90, "advance").await },
            async { request.delete(&format!("/api/reviews/{pid}")).await },
        )
        .await;
        seen.push(("verdict, withdrawal", first.status_code().as_u16(), second.status_code().as_u16(), stored(&pid).await));

        let pid = review(true).await;
        let (first, second) = both(
            &ctx,
            &pid,
            async { request.delete(&format!("/api/reviews/{pid}")).await },
            async { verdict(&pid, 5, "reject").await },
        )
        .await;
        seen.push(("withdrawal, verdict", first.status_code().as_u16(), second.status_code().as_u16(), stored(&pid).await));

        let pid = review(false).await;
        let respond = |response: &str| {
            request
                .post(&format!("/api/reviews/{pid}/respond"))
                .json(&json!({ "response": response }))
        };
        let (first, second) = both(
            &ctx,
            &pid,
            async { respond("decline").await },
            async { respond("accept").await },
        )
        .await;
        seen.push(("decline, accept", first.status_code().as_u16(), second.status_code().as_u16(), stored(&pid).await));

        let row = |status: &str, score, deleted, audited| (status.to_string(), score, deleted, audited);
        assert_eq!(
            seen,
            [
                ("two verdicts", 200, 409, row("submitted", Some(90), false, 1)),
                ("verdict, withdrawal", 200, 409, row("submitted", Some(90), false, 1)),
                ("withdrawal, verdict", 200, 409, row("withdrawn", None, true, 1)),
                ("decline, accept", 200, 409, row("declined", None, false, 1)),
            ]
        );
    })
    .await;
}
