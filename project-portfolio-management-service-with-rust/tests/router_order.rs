//! The order of the router: this service's layers inside `axa`'s stack, through the real router.
//! Outside it, a refusal had no request id, and with compression on the layers read gzip.
//!
//! Its **own test binary** because the limits, the origins and the proxies are read from the
//! environment at boot.
//!
//! `#[ignore]`d — boots the app, so it needs `PostgreSQL` via `DATABASE_URL`. Run with
//! `cargo test --test router_order -- --ignored`.

use axa::testing::prelude::*;
use axum::http::{Method, StatusCode};
use project_portfolio_management::app::App;
use serde_json::json;
use serial_test::serial;

const ORIGIN: &str = "https://app.example.com";

/// What these tests vary. `burst` is a limit of that many requests: a refill of one a minute will
/// not arrive during a test. Safe: `#[serial]`, and set before the app boots.
fn boot_with(burst: &str, proxies: &str, compression: &str) {
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_RATE_LIMIT", "on");
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_RATE_LIMIT_GENERAL_BURST",
            burst,
        );
        std::env::set_var(
            "PROJECT_PORTFOLIO_MANAGEMENT_RATE_LIMIT_GENERAL_PER_MINUTE",
            "1",
        );
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_CORS_ORIGINS", ORIGIN);
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_TRUSTED_PROXIES", proxies);
        std::env::set_var("HTTP_COMPRESSION", compression);
    }
}

/// Both of this service's refusals, from layers `after_routes` adds, carry what `axa`'s stack adds
/// to a response as well as what this service does.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test --test router_order -- --ignored`"]
async fn a_refusal_carries_the_request_id_and_the_security_headers() {
    boot_with("2", "", "false");
    request::<App, _, _>(|request, _ctx| async move {
        let unknown_version = request
            .get("/api/plans")
            .add_header("accepts-version", "9.9")
            .add_header("origin", ORIGIN)
            .await;
        request.get("/api/plans").await.assert_status_ok();
        let over_the_limit = request.get("/api/plans").add_header("origin", ORIGIN).await;
        over_the_limit.assert_status(StatusCode::TOO_MANY_REQUESTS);
        for refused in [unknown_version, over_the_limit] {
            assert!(refused.status_code().is_client_error());
            let headers = refused.headers();
            assert!(headers.contains_key("x-request-id"), "{headers:?}");
            assert_eq!(headers["x-content-type-options"], "nosniff");
            assert_eq!(headers["x-frame-options"], "DENY");
            assert_eq!(
                headers["content-security-policy"],
                "default-src 'none'; frame-ancestors 'none'"
            );
            assert_eq!(
                headers["referrer-policy"],
                "strict-origin-when-cross-origin"
            );
            assert_eq!(headers["access-control-allow-origin"], ORIGIN);
        }
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test --test router_order -- --ignored`"]
async fn a_preflight_is_answered_by_the_cors_layer_and_uses_no_budget() {
    boot_with("1", "", "false");
    request::<App, _, _>(|request, _ctx| async move {
        for _ in 0..3 {
            let preflight = request
                .method(Method::OPTIONS, "/api/plans")
                .add_header("origin", ORIGIN)
                .add_header("access-control-request-method", "POST")
                .await;
            preflight.assert_status(StatusCode::NO_CONTENT);
            let headers = preflight.headers();
            assert_eq!(headers["access-control-allow-origin"], ORIGIN);
            assert!(headers.contains_key("access-control-allow-methods"));
            assert!(headers.contains_key("x-request-id"));
        }
        request.get("/api/plans").await.assert_status_ok();
    })
    .await;
}

/// The rate limiter reads the socket peer and the forwarded header off the request itself, with
/// `axa`'s stack now around it. The test client is the proxy here, so the last entry is the client.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test --test router_order -- --ignored`"]
async fn the_limit_counts_the_client_behind_a_trusted_proxy() {
    boot_with("1", "127.0.0.1", "false");
    request::<App, _, _>(|request, _ctx| async move {
        let from = |forwarded: &'static str| {
            request
                .get("/api/plans")
                .add_header("x-forwarded-for", forwarded)
        };
        from("198.51.100.1").await.assert_status_ok();
        // The first entry is the caller's to write, so a new one buys nothing.
        for forged in ["192.0.2.1, 198.51.100.1", "192.0.2.2, 198.51.100.1"] {
            from(forged)
                .await
                .assert_status(StatusCode::TOO_MANY_REQUESTS);
        }
        from("198.51.100.2").await.assert_status_ok();
    })
    .await;
}

/// With no trusted proxy the header counts for nothing, so every caller here is the socket peer.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test --test router_order -- --ignored`"]
async fn the_header_is_ignored_with_no_trusted_proxy() {
    boot_with("1", "", "false");
    request::<App, _, _>(|request, _ctx| async move {
        let from = |forwarded: &'static str| {
            request
                .get("/api/plans")
                .add_header("x-forwarded-for", forwarded)
        };
        from("198.51.100.1").await.assert_status_ok();
        from("198.51.100.2")
            .await
            .assert_status(StatusCode::TOO_MANY_REQUESTS);
    })
    .await;
}

/// Paging reads the body, so outside compression it read gzip, took it for something other than a
/// list, and passed it on: the count was gone and `limit` did nothing.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test --test router_order -- --ignored`"]
async fn a_compressed_list_is_still_paged() {
    boot_with("100", "", "true");
    request::<App, _, _>(|request, _ctx| async move {
        for title in ["The first idea, long enough to compress", "The second idea"] {
            let created = request
                .post("/api/ideas")
                .json(&json!({ "title": title }))
                .await;
            assert!(created.status_code().is_success(), "{}", created.text());
        }
        let list = request
            .get("/api/ideas?limit=1")
            .add_header("accept-encoding", "gzip")
            .await;
        list.assert_status_ok();
        let headers = list.headers();
        assert_eq!(headers["content-encoding"], "gzip");
        assert_eq!(headers["x-total-count"], "2", "{headers:?}");
        assert_eq!(headers["x-limit"], "1");
    })
    .await;
}
