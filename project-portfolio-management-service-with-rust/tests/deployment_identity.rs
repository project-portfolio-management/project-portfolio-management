//! Database integration tests for DB-bound deployment identity (SA-21, SA-R13 rules 2, 3, 4 & 5).
//!
//! `#[ignore]`d: needs PostgreSQL (`DB_URL`). Run with:
//! `cargo test --test main deployment_identity:: -- --ignored`

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use project_portfolio_management::deployment_id;

#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main deployment_identity:: -- --ignored`"]
async fn first_start_binds_mismatch_refuses_and_rename_audits() {
    axa_test::own_process!();
    request::<App, _, _>(|_request, ctx| async move {
        let pool = project_portfolio_management::db::pool(&ctx);
        sqlx::raw_sql("DELETE FROM deployment")
            .execute(pool)
            .await
            .unwrap();

        // Rule 4: development/test with no configured deployment ID writes nothing.
        deployment_id::verify_or_bind(&ctx, None).await.unwrap();
        let stored: Option<String> =
            sqlx::query_scalar("SELECT deployment_id FROM deployment WHERE id = 1")
                .fetch_optional(pool)
                .await
                .unwrap();
        assert_eq!(stored, None);

        // Rule 2: first start binds the configured name and writes a `deployment_bound` audit row.
        deployment_id::verify_or_bind(&ctx, Some("acme-alpha"))
            .await
            .unwrap();
        let stored: Option<String> =
            sqlx::query_scalar("SELECT deployment_id FROM deployment WHERE id = 1")
                .fetch_optional(pool)
                .await
                .unwrap();
        assert_eq!(stored.as_deref(), Some("acme-alpha"));
        let bound_audits: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM audit_logs WHERE action = 'deployment_bound'")
                .fetch_one(pool)
                .await
                .unwrap();
        assert!(bound_audits >= 1);

        // Rule 3: matching start succeeds; mismatched start refuses and names both IDs.
        deployment_id::verify_or_bind(&ctx, Some("acme-alpha"))
            .await
            .unwrap();
        let err = deployment_id::verify_or_bind(&ctx, Some("acme-beta"))
            .await
            .unwrap_err();
        assert!(
            err.contains("acme-beta") && err.contains("acme-alpha"),
            "{err}"
        );

        // Rule 5: rename refuses a wrong old name and leaves the stored name untouched.
        let wrong = deployment_id::rename(&ctx, "acme-wrong", "acme-gamma")
            .await
            .unwrap_err();
        assert!(wrong.contains("acme-alpha"), "{wrong}");

        // Rule 5: rename with matching old name updates the row and audits `deployment_renamed`.
        deployment_id::rename(&ctx, "acme-alpha", "acme-gamma")
            .await
            .unwrap();
        deployment_id::verify_or_bind(&ctx, Some("acme-gamma"))
            .await
            .unwrap();
        assert!(
            deployment_id::verify_or_bind(&ctx, Some("acme-alpha"))
                .await
                .is_err()
        );
        let renamed_audits: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM audit_logs WHERE action = 'deployment_renamed'",
        )
        .fetch_one(pool)
        .await
        .unwrap();
        assert!(renamed_audits >= 1);

        // Leave the shared test database unbound for other suites.
        sqlx::raw_sql("DELETE FROM deployment")
            .execute(pool)
            .await
            .unwrap();
    })
    .await;
}
