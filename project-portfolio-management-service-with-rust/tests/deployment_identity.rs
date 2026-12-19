//! Database integration tests for DB-bound deployment identity (SA-21, SA-R13 rules 2, 3, 4 & 5).
//!
//! `#[ignore]`d: needs PostgreSQL (`DB_URL`). Run with:
//! `cargo test --test main deployment_identity:: -- --ignored`

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use project_portfolio_management::deployment_id;
use project_portfolio_management_migration::MIGRATOR;

use crate::migrations::{Scratch, server_url, with_database};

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

#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main deployment_identity:: -- --ignored`"]
async fn concurrent_first_starts_bind_exactly_one_name() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process. A pool of more than one connection, so the two
    // starts' transactions really overlap (with the default pool of one, the second waits for the first).
    unsafe {
        std::env::set_var("DB_MAX_CONNECTIONS", "4");
    }
    request::<App, _, _>(|_request, ctx| async move {
        let pool = project_portfolio_management::db::pool(&ctx);
        for round in 0..5 {
            sqlx::raw_sql("DELETE FROM deployment")
                .execute(pool)
                .await
                .unwrap();
            // Two different names race: the advisory lock lets exactly one bind, and the other is refused naming both.
            let (a, b) = tokio::join!(
                deployment_id::verify_or_bind(&ctx, Some("race-one")),
                deployment_id::verify_or_bind(&ctx, Some("race-two")),
            );
            assert!(a.is_ok() != b.is_ok(), "round {round}: {a:?} {b:?}");
            let stored: String =
                sqlx::query_scalar("SELECT deployment_id FROM deployment WHERE id = 1")
                    .fetch_one(pool)
                    .await
                    .unwrap();
            let (winner, loser) = if a.is_ok() {
                ("race-one", b)
            } else {
                ("race-two", a)
            };
            assert_eq!(stored, winner, "round {round}");
            let loser = loser.unwrap_err();
            assert!(
                loser.contains("race-one") && loser.contains("race-two"),
                "{loser}"
            );

            // The same name twice at once: both start, and one row holds it.
            sqlx::raw_sql("DELETE FROM deployment")
                .execute(pool)
                .await
                .unwrap();
            let (a, b) = tokio::join!(
                deployment_id::verify_or_bind(&ctx, Some("race-same")),
                deployment_id::verify_or_bind(&ctx, Some("race-same")),
            );
            assert!(a.is_ok() && b.is_ok(), "round {round}: {a:?} {b:?}");
            let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM deployment")
                .fetch_one(pool)
                .await
                .unwrap();
            assert_eq!(rows, 1, "round {round}");
        }
        sqlx::raw_sql("DELETE FROM deployment")
            .execute(pool)
            .await
            .unwrap();
    })
    .await;
}

/// Run the service's own program on `db` as the deployment `name`: whether it succeeded, and all it printed.
fn run_as(name: &str, db: &Scratch, args: &[&str]) -> (bool, String) {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_project-portfolio-management"))
        .args(args)
        .env("APP_ENV", "test")
        .env("AXA_DESTROY_DATA", "true")
        .env("OTLP_ENDPOINT", "")
        // As in production: the queue makes its own tables when it connects.
        .env("WORKER_MODE", "BackgroundQueue")
        .env("DB_URL", with_database(&server_url(), &db.name))
        .env(deployment_id::DEPLOYMENT_ID_ENV, name)
        .env(
            "PROJECT_PORTFOLIO_MANAGEMENT_SEARCH_INDEX_PATH",
            std::env::temp_dir().join(&db.name),
        )
        .output()
        .unwrap_or_else(|e| panic!("run {args:?}: {e}"));
    let said = [out.stdout, out.stderr].concat();
    (
        out.status.success(),
        String::from_utf8_lossy(&said).into_owned(),
    )
}

/// As [`run_as`], for a run that must succeed.
fn runs_as(name: &str, db: &Scratch, args: &[&str]) {
    let (ok, said) = run_as(name, db, args);
    assert!(ok, "{name} {args:?}: {said}");
}

async fn stored_name(db: &Scratch) -> Option<String> {
    sqlx::query_scalar("SELECT deployment_id FROM deployment")
        .fetch_optional(&db.pool)
        .await
        .unwrap()
}

/// Any command that reaches the database and changes nothing in it.
const HARMLESS_TASK: &[&str] = &["task", "reconcile_approvals"];

/// PR-4: a database from before names were kept is named by the first run after its upgrade, with its data.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL) and the right to create a database; run with `cargo test --test main deployment_identity:: -- --ignored`"]
async fn an_unmarked_database_is_named_after_its_upgrade() {
    let db = Scratch::new().await;
    let versions: Vec<i64> = MIGRATOR
        .iter()
        .filter(|m| m.migration_type.is_up_migration())
        .map(|m| m.version)
        .collect();
    let names_begin = versions
        .iter()
        .position(|v| *v == 20_261_130_000_121)
        .expect("the migration that adds the name");
    MIGRATOR
        .run_to(versions[names_begin - 1], &db.pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO plans (pid, name, data, active) VALUES (gen_random_uuid(), 'Kept', '{}', TRUE)")
        .execute(&db.pool)
        .await
        .unwrap();

    runs_as("acme-one", &db, &["db", "migrate"]);
    runs_as("acme-one", &db, HARMLESS_TASK);
    assert_eq!(stored_name(&db).await.as_deref(), Some("acme-one"));
    let (ok, said) = run_as("acme-two", &db, HARMLESS_TASK);
    assert!(
        !ok && said.contains("acme-one") && said.contains("acme-two"),
        "{said}"
    );
    let kept: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM plans WHERE name = 'Kept'")
        .fetch_one(&db.pool)
        .await
        .unwrap();
    assert_eq!(kept, 1);
    db.drop_it().await;
}

/// PR-4: two customers' deployments, each with a database of its own. The program of one refuses the other's before it
/// migrates or writes anything, whatever it was asked to do, and a rename is the only way to change that.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL) and the right to create a database; run with `cargo test --test main deployment_identity:: -- --ignored`"]
async fn one_customers_service_refuses_the_others_database() {
    let (north, south) = (Scratch::new().await, Scratch::new().await);
    for (name, db) in [("north", &north), ("south", &south)] {
        runs_as(name, db, &["db", "migrate"]);
        runs_as(name, db, HARMLESS_TASK);
        assert_eq!(stored_name(db).await.as_deref(), Some(name));
    }

    // A migration is waiting, and the queue has no tables, so a run that went on would leave a trace.
    runs_as("south", &south, &["db", "down", "1"]);
    sqlx::raw_sql("DROP TABLE axa_job_acts, axa_schedule, axa_queue CASCADE")
        .execute(&south.pool)
        .await
        .unwrap();
    let state = async || -> (i64, i64, bool) {
        sqlx::query_as(
            "SELECT (SELECT COUNT(*) FROM _sqlx_migrations), (SELECT COUNT(*) FROM audit_logs), to_regclass('axa_queue') IS NULL",
        )
        .fetch_one(&south.pool)
        .await
        .unwrap()
    };
    let before = state().await;
    for args in [&["db", "migrate"][..], HARMLESS_TASK, &["start"]] {
        let (ok, said) = run_as("north", &south, args);
        assert!(!ok, "{args:?} went on: {said}");
        assert!(
            said.contains("refusing to start") && said.contains("north") && said.contains("south"),
            "{args:?}: {said}"
        );
    }
    // The rename names the old customer itself, so a slip in the setting cannot take a database over.
    let rename = |old: &str| {
        run_as(
            "south-east",
            &south,
            &[
                "task",
                "deployment_rename",
                &format!("old:{old}"),
                "new:south-east",
            ],
        )
    };
    let (ok, said) = rename("north");
    assert!(!ok && said.contains("refusing to rename"), "{said}");
    assert_eq!(state().await, before);
    assert_eq!(stored_name(&south).await.as_deref(), Some("south"));
    runs_as("south", &south, &["db", "migrate"]);

    let (ok, said) = rename("south");
    assert!(ok, "{said}");
    runs_as("south-east", &south, HARMLESS_TASK);
    assert!(!run_as("south", &south, HARMLESS_TASK).0);
    north.drop_it().await;
    south.drop_it().await;
}
