//! RE-27: a statement is bounded by `DB_STATEMENT_TIMEOUT_MS`, and what it answers is recorded.
//!
//! `axa` sets PostgreSQL's `statement_timeout` on every pooled connection from `DB_STATEMENT_TIMEOUT_MS` (default `0`, none).
//! This test sets 500 ms, shows the setting reaches the session, runs a 3 s statement through the service's own pool, and
//! shows PostgreSQL cancels it (SQLSTATE `57014`) after about half a second. It then records the answer a route gives today:
//! `axa` maps `57P…` and `08…` to `503` but not `57014`, so a cancelled statement is the service's `500`
//! (`server.internal_error`). That is a decision, not an accident: a statement that outran its limit is a fault to be
//! seen (an alert on `500`s), not a reason to ask a client to try again at the same cost. Revisit it with axa's mapping.
//!
//! Its **own process** (`own_process!`): the setting is read once, when the pool is made.
//! `#[ignore]`d: it needs PostgreSQL via `DB_URL`. Run with
//! `cargo nextest run --profile db --test main --run-ignored only -E 'test(/^statement_timeout::/)'`.

use std::time::{Duration, Instant};

use axa_test::prelude::*;
use axum::{http::StatusCode, response::IntoResponse};
use project_portfolio_management::{app::App, db};

#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo nextest run --profile db --test main --run-ignored only -E 'test(/^statement_timeout::/)'`"]
async fn a_statement_longer_than_the_limit_is_cancelled_and_a_route_answers_500() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process, so no other test reads the environment while it is set.
    unsafe {
        std::env::set_var("DB_STATEMENT_TIMEOUT_MS", "500");
    }
    request::<App, _, _>(|_request, ctx| async move {
        // The setting reaches the session.
        let shown: String = sqlx::query_scalar("SHOW statement_timeout")
            .fetch_one(db::pool(&ctx))
            .await
            .expect("show the setting");
        assert_eq!(
            shown, "500ms",
            "DB_STATEMENT_TIMEOUT_MS did not reach the session"
        );

        // A statement past the limit is cancelled by PostgreSQL, after about the limit, not after its own length.
        let started = Instant::now();
        let error = sqlx::query("SELECT pg_sleep(3)")
            .execute(db::pool(&ctx))
            .await
            .expect_err("a 3 s statement under a 500 ms limit must be cancelled");
        assert!(
            started.elapsed() < Duration::from_millis(2500),
            "cancelled after {:?}, not at the limit",
            started.elapsed()
        );
        let code = error
            .as_database_error()
            .and_then(|e| e.code().map(|c| c.to_string()));
        assert_eq!(
            code.as_deref(),
            Some("57014"),
            "query_canceled expected, got {error}"
        );

        // What a route answers today: not `503` (axa's list has `57P…` and `08…`, not `57014`), so `500`.
        let response = axa::Error::from(error).into_response();
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);

        // The connection is usable afterwards, and a statement inside the limit runs.
        let ok: i32 = sqlx::query_scalar("SELECT 1")
            .fetch_one(db::pool(&ctx))
            .await
            .expect("a short statement still runs");
        assert_eq!(ok, 1);
    })
    .await;
}
