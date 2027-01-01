//! The migration runner on real databases: the bridge from the old migrator's history to sqlx's, and rollback.
//!
//! Each test makes its own throwaway database on the server `DB_URL` names and drops it after. A database "the
//! old migrator built" is made the way that migrator left one: the frozen files applied (they are what its
//! migrations ran; SQ-1 (b) compared the two schemas and data with `pg_dump`), no `_sqlx_migrations`, and
//! `seaql_migrations` as that migrator created and filled it.
//!
//! `#[ignore]`d: needs PostgreSQL via `DB_URL`, and the right to create a database. Run with
//! `cargo test --test main migrations:: -- --ignored --test-threads=1`.

use crate::otlp_collector::wait_for;
use project_portfolio_management::metrics::Metrics;
use project_portfolio_management::relay;
use project_portfolio_management_migration::{self as migrations, Bridged, Error, MIGRATOR};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{AssertSqlSafe, PgPool};
use std::str::FromStr;
use std::sync::Arc;
use std::time::Duration;

/// The server's own database, from which the throwaway ones are made.
pub(crate) fn server_url() -> String {
    std::env::var("DB_URL").unwrap_or_else(|_| {
        "postgres://postgres:postgres@localhost:5432/project_portfolio_management_test".to_string()
    })
}

/// `url` with its database replaced by `name`.
pub(crate) fn with_database(url: &str, name: &str) -> String {
    let (base, query) = url
        .split_once('?')
        .map_or((url, None), |(b, q)| (b, Some(q)));
    let base = &base[..=base.rfind('/').expect("a database URL has a path")];
    match query {
        Some(query) => format!("{base}{name}?{query}"),
        None => format!("{base}{name}"),
    }
}

/// A throwaway database, dropped by [`Scratch::drop_it`].
pub(crate) struct Scratch {
    pub(crate) name: String,
    pub(crate) pool: PgPool,
}

impl Scratch {
    pub(crate) async fn new() -> Self {
        let name = format!("ppm_migrations_{}", uuid::Uuid::new_v4().simple());
        let admin = PgPool::connect(&server_url())
            .await
            .expect("connect to DB_URL");
        sqlx::query(AssertSqlSafe(format!("CREATE DATABASE {name}")))
            .execute(&admin)
            .await
            .expect("create a throwaway database");
        admin.close().await;
        let pool = PgPool::connect(&with_database(&server_url(), &name))
            .await
            .expect("connect to the throwaway database");
        Self { name, pool }
    }

    pub(crate) async fn drop_it(self) {
        self.pool.close().await;
        let admin = PgPool::connect(&server_url())
            .await
            .expect("connect to DB_URL");
        sqlx::query(AssertSqlSafe(format!(
            "DROP DATABASE IF EXISTS {} WITH (FORCE)",
            self.name
        )))
        .execute(&admin)
        .await
        .expect("drop the throwaway database");
    }
}

/// The version of the `n`-th migration (1-based).
fn nth(n: usize) -> i64 {
    MIGRATOR
        .iter()
        .filter(|m| m.migration_type.is_up_migration())
        .nth(n - 1)
        .expect("that many migrations")
        .version
}

/// How many migrations there are.
fn count() -> usize {
    MIGRATOR
        .iter()
        .filter(|m| m.migration_type.is_up_migration())
        .count()
}

/// Leave the database as the old migrator would have after its first `n` migrations.
async fn as_the_old_migrator_left_it(pool: &PgPool, n: usize) {
    MIGRATOR
        .run_to(nth(n), pool)
        .await
        .expect("apply the frozen files");
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("DROP TABLE _sqlx_migrations")
        .execute(&mut *tx)
        .await
        .unwrap();
    // The statement the old migrator's `install` ran.
    sqlx::query(
        r#"CREATE TABLE IF NOT EXISTS "seaql_migrations" ( "version" varchar NOT NULL PRIMARY KEY, "applied_at" bigint NOT NULL )"#,
    )
    .execute(&mut *tx)
    .await
    .unwrap();
    for (i, migration) in MIGRATOR
        .iter()
        .filter(|m| m.migration_type.is_up_migration())
        .take(n)
        .enumerate()
    {
        sqlx::query(r#"INSERT INTO "seaql_migrations" ("version", "applied_at") VALUES ($1, $2)"#)
            .bind(migrations::old_name(migration))
            .bind(1_794_380_615_i64 + i64::try_from(i).unwrap())
            .execute(&mut *tx)
            .await
            .unwrap();
    }
    tx.commit().await.unwrap();
}

/// The schema, as sorted lines: columns, constraints, indexes, triggers and functions, outside the history tables.
async fn schema(pool: &PgPool) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT line FROM (
           SELECT 'col ' || table_name || '.' || column_name || ' ' || data_type || ' ' || is_nullable || ' '
                  || coalesce(column_default, '') AS line
           FROM information_schema.columns
           WHERE table_schema = current_schema() AND table_name NOT IN ('_sqlx_migrations', 'seaql_migrations')
         UNION ALL
           SELECT 'con ' || conrelid::regclass::text || ' ' || conname || ' ' || pg_get_constraintdef(oid)
           FROM pg_constraint
           WHERE connamespace = current_schema()::regnamespace
             AND conrelid::regclass::text NOT IN ('_sqlx_migrations', 'seaql_migrations')
         UNION ALL
           SELECT 'idx ' || indexdef FROM pg_indexes
           WHERE schemaname = current_schema() AND tablename NOT IN ('_sqlx_migrations', 'seaql_migrations')
         UNION ALL
           SELECT 'trg ' || tgenabled::text || ' ' || pg_get_triggerdef(oid) FROM pg_trigger WHERE NOT tgisinternal
         UNION ALL
           SELECT 'fn ' || proname || ' ' || prosecdef::text || ' '
                  || coalesce(array_to_string(proconfig, ','), '') || ' ' || md5(prosrc) FROM pg_proc
           WHERE pronamespace = current_schema()::regnamespace
         ) lines ORDER BY line",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

/// `_sqlx_migrations`, every column.
async fn history(pool: &PgPool) -> Vec<(i64, String, String, bool, Vec<u8>, i64)> {
    sqlx::query_as(
        "SELECT version, description, installed_on::text, success, checksum, execution_time
         FROM _sqlx_migrations ORDER BY version",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

/// `seaql_migrations`, every column.
async fn old_history(pool: &PgPool) -> Vec<(String, i64)> {
    sqlx::query_as("SELECT version, applied_at FROM seaql_migrations ORDER BY version")
        .fetch_all(pool)
        .await
        .unwrap()
}

async fn exists(pool: &PgPool, table: &str) -> bool {
    sqlx::query_scalar("SELECT to_regclass($1) IS NOT NULL")
        .bind(table)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// The schema every migration gives, applied by sqlx from nothing.
async fn the_whole_schema() -> Vec<String> {
    let reference = Scratch::new().await;
    migrations::up(&reference.pool).await.unwrap();
    let lines = schema(&reference.pool).await;
    reference.drop_it().await;
    lines
}

#[tokio::test]
#[ignore = "needs PostgreSQL via DB_URL"]
async fn a_database_the_old_migrator_built_is_bridged_and_nothing_runs_again() {
    let whole = the_whole_schema().await;
    let db = Scratch::new().await;
    // Everything the old migrator ever ran; what came after the freeze is sqlx's own (RE-7 was the first).
    as_the_old_migrator_left_it(&db.pool, migrations::FROZEN).await;
    let old_before = old_history(&db.pool).await;

    migrations::up(&db.pool).await.unwrap();

    assert_eq!(schema(&db.pool).await, whole);
    let rows = history(&db.pool).await;
    assert_eq!(rows.len(), count());
    for (i, ((version, description, _, success, checksum, took), migration)) in rows
        .iter()
        .zip(
            MIGRATOR
                .iter()
                .filter(|m| m.migration_type.is_up_migration()),
        )
        .enumerate()
    {
        assert_eq!(*version, migration.version);
        assert_eq!(description, &*migration.description);
        assert!(success);
        assert_eq!(checksum.as_slice(), &*migration.checksum, "{version}");
        if i < migrations::FROZEN {
            assert_eq!(*took, 0, "{version} was copied, not run");
        } else {
            assert!(
                *took > 0,
                "{version} came after the freeze and was run by sqlx"
            );
        }
    }
    assert_eq!(
        old_history(&db.pool).await,
        old_before,
        "seaql_migrations is left as it was"
    );
    assert!(
        migrations::status(&db.pool)
            .await
            .unwrap()
            .iter()
            .all(|m| m.applied)
    );
    db.drop_it().await;
}

#[tokio::test]
#[ignore = "needs PostgreSQL via DB_URL"]
async fn a_database_the_old_migrator_built_part_way_gets_the_rest_from_sqlx() {
    let whole = the_whole_schema().await;
    let db = Scratch::new().await;
    // Up to the one before `oxford_spelling`, with a risk in the spelling it rewrites.
    let applied = 82;
    assert_eq!(
        migrations::old_name(
            MIGRATOR
                .iter()
                .find(|m| m.version == nth(applied + 1))
                .unwrap()
        ),
        "m20261009_000049_oxford_spelling"
    );
    as_the_old_migrator_left_it(&db.pool, applied).await;
    sqlx::query(
        "INSERT INTO risks (pid, plan_pid, title, probability, impact, status)
         VALUES (gen_random_uuid(), gen_random_uuid(), 'a risk', 3, 3, 'materialised')",
    )
    .execute(&db.pool)
    .await
    .unwrap();
    let status = migrations::status(&db.pool).await.unwrap();
    assert_eq!(
        status.iter().filter(|m| m.applied).count(),
        applied,
        "status reads the old history"
    );

    migrations::up(&db.pool).await.unwrap();

    assert_eq!(schema(&db.pool).await, whole);
    let rows = history(&db.pool).await;
    assert_eq!(rows.len(), count());
    assert!(rows[..applied].iter().all(|row| row.5 == 0), "copied");
    assert!(rows[applied..].iter().all(|row| row.5 > 0), "run by sqlx");
    let status: String = sqlx::query_scalar("SELECT status FROM risks")
        .fetch_one(&db.pool)
        .await
        .unwrap();
    assert_eq!(status, "materialized", "the data migration ran");
    assert_eq!(
        old_history(&db.pool).await.len(),
        applied,
        "seaql_migrations is left as it was"
    );
    db.drop_it().await;
}

#[tokio::test]
#[ignore = "needs PostgreSQL via DB_URL"]
async fn a_second_run_changes_nothing() {
    let db = Scratch::new().await;
    as_the_old_migrator_left_it(&db.pool, 120).await;
    migrations::up(&db.pool).await.unwrap();
    let (schema_after, rows, old) = (
        schema(&db.pool).await,
        history(&db.pool).await,
        old_history(&db.pool).await,
    );

    migrations::up(&db.pool).await.unwrap();
    let mut conn = db.pool.acquire().await.unwrap();
    assert_eq!(migrations::bridge(&mut conn).await.unwrap(), Bridged(0));
    drop(conn);

    assert_eq!(schema(&db.pool).await, schema_after);
    assert_eq!(history(&db.pool).await, rows);
    assert_eq!(old_history(&db.pool).await, old);
    db.drop_it().await;
}

#[tokio::test]
#[ignore = "needs PostgreSQL via DB_URL"]
async fn an_old_history_naming_a_migration_this_binary_does_not_know_is_refused() {
    let db = Scratch::new().await;
    as_the_old_migrator_left_it(&db.pool, count()).await;
    sqlx::query("INSERT INTO seaql_migrations (version, applied_at) VALUES ('m20991231_000999_from_a_newer_binary', 1)")
        .execute(&db.pool)
        .await
        .unwrap();
    let before = (schema(&db.pool).await, old_history(&db.pool).await);

    let refused = migrations::up(&db.pool).await.unwrap_err();
    assert!(
        matches!(&refused, Error::Unknown(names) if names == &["m20991231_000999_from_a_newer_binary"]),
        "{refused}"
    );
    assert!(
        refused.to_string().contains("migrated by a newer version"),
        "{refused}"
    );
    assert!(
        !exists(&db.pool, "_sqlx_migrations").await,
        "nothing was copied"
    );
    assert_eq!(
        (schema(&db.pool).await, old_history(&db.pool).await),
        before
    );
    assert!(matches!(
        migrations::status(&db.pool).await,
        Err(Error::Unknown(_))
    ));
    assert!(matches!(
        migrations::down(&db.pool, 1).await,
        Err(Error::Unknown(_))
    ));

    // Once bridged, too: the name is checked on every run.
    sqlx::query("DELETE FROM seaql_migrations WHERE version LIKE 'm2099%'")
        .execute(&db.pool)
        .await
        .unwrap();
    migrations::up(&db.pool).await.unwrap();
    sqlx::query("INSERT INTO seaql_migrations (version, applied_at) VALUES ('m20991231_000999_from_a_newer_binary', 1)")
        .execute(&db.pool)
        .await
        .unwrap();
    assert!(matches!(
        migrations::up(&db.pool).await,
        Err(Error::Unknown(_))
    ));
    db.drop_it().await;
}

#[tokio::test]
#[ignore = "needs PostgreSQL via DB_URL"]
async fn a_rollback_refused_before_is_refused_still() {
    let db = Scratch::new().await;
    // Up to the last frozen migration, the refused one; what came after the freeze rolls back on its own.
    MIGRATOR
        .run_to(nth(migrations::FROZEN), &db.pool)
        .await
        .unwrap();
    let (before, rows) = (schema(&db.pool).await, history(&db.pool).await);

    let refused = migrations::down(&db.pool, 1).await.unwrap_err();
    match &refused {
        Error::Refused { name, reason } => {
            assert_eq!(name, "m20261109_000109_axa_outbox_record");
            assert_eq!(
                reason,
                "the event record cannot be rolled back: its tables refuse every change. axa_outbox is unchanged"
            );
        }
        other => panic!("not refused: {other}"),
    }
    assert_eq!(schema(&db.pool).await, before);
    assert_eq!(history(&db.pool).await, rows);
    db.drop_it().await;
}

#[tokio::test]
#[ignore = "needs PostgreSQL via DB_URL"]
async fn a_rollback_that_worked_before_works_still_and_is_not_undone_by_the_bridge() {
    // On a database sqlx built: through `axa_outbox`, then back one.
    let db = Scratch::new().await;
    MIGRATOR.run_to(nth(141), &db.pool).await.unwrap();
    let at_141 = schema(&db.pool).await;
    MIGRATOR.run_to(nth(142), &db.pool).await.unwrap();
    assert!(exists(&db.pool, "axa_outbox").await);
    migrations::down(&db.pool, 1).await.unwrap();
    assert!(!exists(&db.pool, "axa_outbox").await, "the down file ran");
    assert_eq!(schema(&db.pool).await, at_141);
    assert_eq!(history(&db.pool).await.len(), 141);
    db.drop_it().await;

    // On one the old migrator built: the bridge copies 142, the rollback removes 108 from sqlx's history only, and the
    // next run applies 108 again rather than taking the old history's word for it.
    let whole = the_whole_schema().await;
    let db = Scratch::new().await;
    as_the_old_migrator_left_it(&db.pool, 142).await;
    migrations::down(&db.pool, 1).await.unwrap();
    assert!(!exists(&db.pool, "axa_outbox").await);
    assert_eq!(history(&db.pool).await.len(), 141);
    assert_eq!(
        old_history(&db.pool).await.len(),
        142,
        "seaql_migrations is left as it was"
    );
    migrations::up(&db.pool).await.unwrap();
    assert_eq!(schema(&db.pool).await, whole);
    let rows = history(&db.pool).await;
    assert!(rows[141..].iter().all(|row| row.5 > 0), "108 and 109 ran");
    db.drop_it().await;
}

/// The relay connects to the tables the migrations made, and refuses ones that lack what its version of the outbox
/// needs. So an upgrade of the outbox crate that needs a new column fails here until a migration adds it.
#[tokio::test]
#[ignore = "needs PostgreSQL via DB_URL"]
async fn the_relay_accepts_the_outbox_the_migrations_made() {
    project_portfolio_management::tls::install_provider();
    let db = Scratch::new().await;
    migrations::up(&db.pool).await.unwrap();
    let url = with_database(&server_url(), &db.name);
    let connected =
        axa::outbox::Outbox::connect_existing(&url, project_portfolio_management::relay::options())
            .await
            .map(|_| ())
            .map_err(|e| e.to_string());
    db.drop_it().await;
    assert_eq!(connected, Ok(()));
}

/// AU-268: a relay that refuses the schema exports `ppm_event_relay_running 0`, which an alert reads, and 1 once the
/// migrations are run and it connects.
#[tokio::test]
#[ignore = "needs PostgreSQL via DB_URL"]
async fn a_relay_that_refuses_the_schema_says_it_is_not_running() {
    axa_test::own_process!();
    project_portfolio_management::tls::install_provider();
    let db = Scratch::new().await;
    // The outbox as it was before migration 148, which axa 0.31's relay refuses.
    MIGRATOR.run_to(20_261_225_000_147, &db.pool).await.unwrap();
    let url = with_database(&server_url(), &db.name);
    assert!(
        axa::outbox::Outbox::connect_existing(&url, relay::options())
            .await
            .is_err(),
        "the crate refuses the older guards"
    );

    let (stop, stopped) = tokio::sync::watch::channel(false);
    let sink: Arc<dyn relay::EventSink> = Arc::new(relay::LoggingSink);
    let uri = url.clone();
    let task = tokio::spawn(async move { relay::serve(&uri, async { Some(sink) }, stopped).await });
    let says = |line: &'static str| {
        move || {
            Metrics::global()
                .and_then(|m| m.render().ok())
                .is_some_and(|text| text.lines().any(|l| l == line))
        }
    };
    let not_running = wait_for(Duration::from_secs(20), says("ppm_event_relay_running 0")).await;

    migrations::up(&db.pool).await.unwrap();
    // It tries again every 5 s.
    let running = wait_for(Duration::from_secs(60), says("ppm_event_relay_running 1")).await;
    stop.send(true).unwrap();
    task.await.unwrap();
    db.drop_it().await;
    assert!(not_running, "0 while the schema is refused");
    assert!(running, "1 once it connects");
}

/// The migrations make the outbox as the crate's own statements do, so an upgrade of the crate that changes a column, a
/// check, an index, a trigger or a function fails here until a migration brings it. The crate's are run on a database of
/// their own: on the migrated one `IF NOT EXISTS` would pass over an object that has the name and not the definition.
#[tokio::test]
#[ignore = "needs PostgreSQL via DB_URL"]
async fn the_migrations_make_the_outbox_that_the_crate_would() {
    let (db, alone) = (Scratch::new().await, Scratch::new().await);
    migrations::up(&db.pool).await.unwrap();
    for statement in axa::outbox::SETUP_STATEMENTS {
        sqlx::raw_sql(statement).execute(&alone.pool).await.unwrap();
    }
    let (made, wanted) = (schema(&db.pool).await, schema(&alone.pool).await);
    for kind in ["col", "con", "idx", "trg", "fn"] {
        assert!(
            wanted
                .iter()
                .any(|line| line.starts_with(kind) && line.contains("axa_outbox_")),
            "the crate makes a {kind}"
        );
    }
    let missing: Vec<&String> = wanted.iter().filter(|line| !made.contains(line)).collect();
    assert_eq!(missing, Vec::<&String>::new());
    // These two run with their owner's rights, so nobody else may attach them to a table.
    let open: Vec<String> = sqlx::query_scalar(
        "SELECT p.proname::text FROM pg_proc p, aclexplode(coalesce(p.proacl, acldefault('f', p.proowner))) a
         WHERE p.pronamespace = current_schema()::regnamespace AND p.prosecdef AND a.grantee = 0",
    )
    .fetch_all(&db.pool)
    .await
    .unwrap();
    assert_eq!(open, Vec::<String>::new());
    db.drop_it().await;
    alone.drop_it().await;
}

#[tokio::test]
#[ignore = "needs PostgreSQL via DB_URL"]
async fn rolling_back_the_outbox_functions_restores_those_before_them() {
    let db = Scratch::new().await;
    // axa 0.26's two functions, axa 0.28's guard of the payloads, and axa 0.31's index and guards.
    for (last, step) in [
        (20_261_219_000_132, 20_261_219_000_133),
        (20_261_223_000_146, 20_261_225_000_147),
        (20_261_225_000_147, 20_261_230_000_148),
    ] {
        MIGRATOR.run_to(last, &db.pool).await.unwrap();
        let before = schema(&db.pool).await;
        MIGRATOR.run_to(step, &db.pool).await.unwrap();
        assert_ne!(schema(&db.pool).await, before, "{step}");
        migrations::down(&db.pool, 1).await.unwrap();
        assert_eq!(schema(&db.pool).await, before, "{step}");
    }
    db.drop_it().await;
}

#[tokio::test]
#[ignore = "needs PostgreSQL via DB_URL"]
async fn the_attempts_table_rolls_back_and_a_draft_without_its_origin_gets_it() {
    let db = Scratch::new().await;
    MIGRATOR.run_to(20_261_219_000_133, &db.pool).await.unwrap();
    let before = schema(&db.pool).await;
    sqlx::raw_sql(
        "INSERT INTO director_packs (pid, period, audience, version, status, cut_off, body, drafted_by)
         VALUES (gen_random_uuid(), '2026-10', 'board', 1, 'draft', now(), '{}', 'schedule'),
                (gen_random_uuid(), '2026-10', 'executive', 1, 'draft', now(), '{}', 'someone')",
    )
    .execute(&db.pool)
    .await
    .unwrap();
    MIGRATOR.run_to(20_261_223_000_134, &db.pool).await.unwrap();
    let origins: Vec<String> =
        sqlx::query_scalar("SELECT origin FROM director_packs ORDER BY audience")
            .fetch_all(&db.pool)
            .await
            .unwrap();
    assert_eq!(origins, ["scheduled", "manual"]);
    migrations::down(&db.pool, 1).await.unwrap();
    assert_eq!(schema(&db.pool).await, before);
    db.drop_it().await;
}

/// AU-135: the reads of the audit trail by record, and by action and time, do not walk the whole table.
#[tokio::test]
#[ignore = "needs PostgreSQL via DB_URL"]
async fn the_audit_trail_is_read_through_an_index() {
    let db = Scratch::new().await;
    migrations::up(&db.pool).await.unwrap();
    sqlx::raw_sql(
        "INSERT INTO audit_logs (created_at, updated_at, entity_pid, action, actor, snapshot)
         SELECT now() - n * interval '1 minute', now(), md5((n % 2000)::text)::uuid, 'action_' || n % 50, 'someone',
                jsonb_build_object('text', repeat(md5(n::text), 5))
         FROM generate_series(1, 20000) n;
         ANALYZE audit_logs",
    )
    .execute(&db.pool)
    .await
    .unwrap();
    for (query, index) in [
        (
            "EXPLAIN SELECT * FROM audit_logs WHERE entity_pid = md5('7')::uuid ORDER BY id DESC",
            "audit_logs_by_entity",
        ),
        (
            "EXPLAIN SELECT * FROM audit_logs WHERE action = 'action_7' AND created_at >= now() - interval '1 day'
             AND created_at <= now()",
            "audit_logs_by_action",
        ),
        (
            "EXPLAIN SELECT entity_pid, created_at FROM audit_logs WHERE action = 'action_7'",
            "audit_logs_by_action",
        ),
    ] {
        let plan = sqlx::query_scalar::<_, String>(query)
            .fetch_all(&db.pool)
            .await
            .unwrap()
            .join("\n");
        assert!(plan.contains(index), "{query}\n{plan}");
    }
    db.drop_it().await;
}

#[tokio::test]
#[ignore = "needs PostgreSQL via DB_URL"]
async fn rolling_back_the_publishing_mark_restores_the_schema_before_it() {
    let db = Scratch::new().await;
    MIGRATOR.run_to(20_261_204_000_122, &db.pool).await.unwrap();
    let before = schema(&db.pool).await;
    MIGRATOR.run_to(20_261_207_000_124, &db.pool).await.unwrap();
    assert_ne!(schema(&db.pool).await, before);
    let idx: String = sqlx::query_scalar(
        "SELECT indexdef FROM pg_indexes WHERE schemaname = current_schema() AND indexname = 'axa_outbox_owed_line'",
    )
    .fetch_one(&db.pool)
    .await
    .unwrap();
    assert!(
        idx.contains("(topic, key, tenant, id)"),
        "expected four-column index on axa_outbox_owed, got: {idx}"
    );
    migrations::down(&db.pool, 2).await.unwrap();
    assert_eq!(schema(&db.pool).await, before);
    db.drop_it().await;
}

#[tokio::test]
#[ignore = "needs PostgreSQL via DB_URL"]
async fn reset_drops_both_histories_and_builds_from_nothing() {
    let whole = the_whole_schema().await;
    let db = Scratch::new().await;
    as_the_old_migrator_left_it(&db.pool, 60).await;
    migrations::fresh(&db.pool).await.unwrap();
    assert!(!exists(&db.pool, "seaql_migrations").await);
    assert_eq!(schema(&db.pool).await, whole);
    assert!(history(&db.pool).await.iter().all(|row| row.5 > 0));
    db.drop_it().await;
}

/// Column names that would let one database hold several customers (SA-R1, SA-1): a tenant, customer or account
/// discriminator. `organization_pid` is not one: an organization here is a delivery partner within the one customer
/// (migration 66), not a second customer.
const TENANT_COLUMNS: &[&str] = &[
    "tenant",
    "tenant_id",
    "tenant_pid",
    "tenant_ref",
    "tenant_key",
    "customer",
    "customer_id",
    "customer_pid",
    "customer_ref",
    "org_id",
    "organization_id",
    "organisation_id",
    "account_id",
    "workspace_id",
];

/// The only tenant columns allowed: axa's outbox (migration 114) carries one for services that serve several, and this
/// service always leaves it empty (`src/models/event_outbox.rs`, checked by
/// [`the_service_never_names_an_outbox_tenant`]).
const AXA_OUTBOX_TENANT: &[(&str, &str)] = &[
    ("axa_outbox_events", "tenant"),
    ("axa_outbox_owed", "tenant"),
];

#[tokio::test]
#[ignore = "needs PostgreSQL via DB_URL"]
async fn no_table_has_a_tenant_column() {
    let db = Scratch::new().await;
    migrations::up(&db.pool).await.unwrap();
    let columns: Vec<(String, String)> = sqlx::query_as(
        "SELECT table_name::text, column_name::text FROM information_schema.columns \
         WHERE table_schema = 'public' ORDER BY 1, 2",
    )
    .fetch_all(&db.pool)
    .await
    .unwrap();
    db.drop_it().await;

    assert!(columns.len() > 100, "the whole schema was read");
    let found: Vec<(&str, &str)> = columns
        .iter()
        .map(|(table, column)| (table.as_str(), column.as_str()))
        .filter(|(_, column)| TENANT_COLUMNS.contains(&column.to_ascii_lowercase().as_str()))
        .collect();
    assert_eq!(
        found, AXA_OUTBOX_TENANT,
        "one deployment serves one customer (SA-R1): give each customer its own deployment, never a tenant column"
    );
}

#[test]
fn the_service_never_names_an_outbox_tenant() {
    fn visit(dir: &std::path::Path, out: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).expect("read src") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                visit(&path, out);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let text = std::fs::read_to_string(&path).expect("read a source file");
                let compact: String = text.split_whitespace().collect();
                if compact.contains("tenant:Some") || compact.contains(".tenant(") {
                    out.push(path.display().to_string());
                }
            }
        }
    }
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut naming = Vec::new();
    visit(&src, &mut naming);
    assert!(
        naming.is_empty(),
        "outbox events name a tenant in {naming:?} (SA-R1)"
    );
    let outbox = std::fs::read_to_string(src.join("models/event_outbox.rs")).unwrap();
    assert!(
        outbox
            .split_whitespace()
            .collect::<String>()
            .contains("tenant:None"),
        "the outbox write states that it has no tenant"
    );
}

#[tokio::test]
#[ignore = "needs PostgreSQL via DB_URL"]
async fn migration_error_branches_and_postgres_datetime_extremes() {
    use sqlx::{Executor, Row};
    let db = Scratch::new().await;

    // Empty database: neither _sqlx_migrations nor seaql_migrations exists yet (migration L419).
    let empty_status = migrations::status(&db.pool).await.unwrap();
    assert!(!empty_status.is_empty() && empty_status.iter().all(|m| !m.applied));

    // Apply all migrations, then create a custom enum type and run `fresh` so type dropping runs (L363-364).
    migrations::up(&db.pool).await.unwrap();
    sqlx::query("CREATE TYPE w7_temp_enum AS ENUM ('a', 'b')")
        .execute(&db.pool)
        .await
        .unwrap();
    migrations::fresh(&db.pool).await.unwrap();

    // Unknown applied migration version in _sqlx_migrations -> status returns Error::Unknown (L401)
    // and down returns MigrateError::VersionMissing (L297).
    sqlx::query(
        "INSERT INTO _sqlx_migrations (version, description, installed_on, success, checksum, execution_time)
         VALUES (999999999, 'unknown_test', NOW(), true, E'\\\\x00', 1)",
    )
    .execute(&db.pool)
    .await
    .unwrap();
    assert!(migrations::status(&db.pool).await.is_err());
    assert!(migrations::down(&db.pool, 1).await.is_err());

    // Dirty migration row -> down returns MigrateError::Dirty (L288).
    sqlx::query("UPDATE _sqlx_migrations SET success = false WHERE version = 999999999")
        .execute(&db.pool)
        .await
        .unwrap();
    assert!(migrations::down(&db.pool, 1).await.is_err());

    // Postgres datetime decode extremes: binary `infinity` timestamptz/date + text without tz (postgres.rs L36, L44, L141).
    let inf_ts: Result<project_portfolio_management::datetime::OffsetDateTime, _> =
        sqlx::query_scalar("SELECT 'infinity'::timestamptz")
            .fetch_one(&db.pool)
            .await;
    assert!(inf_ts.is_err());
    let inf_date: Result<project_portfolio_management::datetime::Date, _> =
        sqlx::query_scalar("SELECT 'infinity'::date")
            .fetch_one(&db.pool)
            .await;
    assert!(inf_date.is_err());

    // Text format decode via sqlx::Executor::fetch_one with raw/simple query (unprepared).
    let mut conn = db.pool.acquire().await.unwrap();
    let row = conn
        .fetch_one("SELECT '2026-06-01 12:00:00+00'::timestamptz AS ts, '2026-06-01'::date AS d")
        .await
        .unwrap();
    let _ts: project_portfolio_management::datetime::OffsetDateTime = row.try_get("ts").unwrap();
    let _d: project_portfolio_management::datetime::Date = row.try_get("d").unwrap();
    let bad_row = conn
        .fetch_one("SELECT '20260601 12:00:00'::text AS ts")
        .await
        .unwrap();
    let _err: Result<project_portfolio_management::datetime::OffsetDateTime, _> =
        bad_row.try_get("ts");
    drop(conn);

    db.drop_it().await;
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main migrations:: -- --ignored`"]
async fn cli_db_commands_health_and_background_queue_context() {
    use std::process::Command;

    let db = Scratch::new().await;
    let url = with_database(&server_url(), &db.name);
    let executable = env!("CARGO_BIN_EXE_project-portfolio-management");
    let search_path = std::env::temp_dir().join(format!("ppm-mig-cli-{}", std::process::id()));

    let run = |args: &[&str]| {
        Command::new(executable)
            .args(args)
            .env("APP_ENV", "test")
            .env("AXA_DESTROY_DATA", "true")
            .env("OTLP_ENDPOINT", "")
            .env("DB_URL", &url)
            .env(
                "PROJECT_PORTFOLIO_MANAGEMENT_SEARCH_INDEX_PATH",
                &search_path,
            )
            .output()
            .unwrap_or_else(|e| panic!("run {args:?}: {e}"))
    };

    // 1. Migrate up, roll back 1 step, check status (prints "Pending"), truncate, reset.
    let out = run(&["db", "migrate"]);
    assert!(
        out.status.success(),
        "migrate: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let out = run(&["db", "down", "1"]);
    assert!(
        out.status.success(),
        "down: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let out = run(&["db", "status"]);
    assert!(
        out.status.success(),
        "status: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let out = run(&["db", "migrate"]);
    assert!(
        out.status.success(),
        "re-migrate: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let out = run(&["db", "truncate"]);
    assert!(
        out.status.success(),
        "truncate: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let out = run(&["db", "reset"]);
    assert!(
        out.status.success(),
        "reset: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    // 2. CLI health command against an unused port returns non-zero without connecting to DB.
    let health = run(&["health", "--port", "1"]);
    assert!(!health.status.success());

    // 3. App::context with WorkerMode::BackgroundQueue registers DownloadWorker & BulkWorker (app.rs L228-230, L700-703).
    let mut cfg = axa::config::Config::from_env(
        &axa::environment::Environment::Test,
        &axa::config::Defaults::default(),
    )
    .unwrap();
    cfg.database.uri = url.clone();
    cfg.workers = axa::worker::WorkerMode::BackgroundQueue;
    let ctx =
        project_portfolio_management::app::App::context(axa::environment::Environment::Test, cfg)
            .await
            .unwrap();
    assert!(ctx.queue_provider.is_some());
    drop(ctx);

    let _ = std::fs::remove_dir_all(&search_path);
    db.drop_it().await;
}

/// A pool of one connection on `scratch` with a `statement_timeout` of 200 ms, as a service's has its own.
async fn limited_to_200ms(scratch: &Scratch) -> PgPool {
    PgPoolOptions::new()
        .max_connections(1)
        .connect_with(
            PgConnectOptions::from_str(&with_database(&server_url(), &scratch.name))
                .expect("a database URL")
                .options([("statement_timeout", "200")]),
        )
        .await
        .expect("connect with a limit")
}

/// AU-67: the statement limit bounds a request's statements, not a migration's, here made to wait for another
/// process's migration lock for longer than the limit. The pool's connections keep their limit.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL) and the right to create a database"]
async fn the_statement_timeout_does_not_apply_to_migrations() {
    use sqlx::migrate::Migrate;
    let scratch = Scratch::new().await;
    migrations::up(&scratch.pool).await.expect("migrate");
    let limited = limited_to_200ms(&scratch).await;
    let mut holder = scratch.pool.acquire().await.expect("acquire");
    holder.lock().await.expect("take the migration lock");
    // Release it once the runner has waited well past the limit (or give up, if it was cancelled).
    let release = async {
        let started = std::time::Instant::now();
        while started.elapsed() < std::time::Duration::from_secs(5) {
            let waited: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM pg_stat_activity WHERE datname = current_database()
                 AND wait_event = 'advisory' AND query_start < now() - interval '500 milliseconds')",
            )
            .fetch_one(&scratch.pool)
            .await
            .expect("look for the waiter");
            if waited {
                break;
            }
            tokio::task::yield_now().await;
        }
        holder.unlock().await.expect("release");
    };
    let (up, ()) = tokio::join!(migrations::up(&limited), release);
    up.expect("migrations wait past the statement limit");

    let after: String = sqlx::query_scalar("SHOW statement_timeout")
        .fetch_one(&limited)
        .await
        .expect("show");
    assert_eq!(after, "200ms", "the pool's connections keep their limit");
    limited.close().await;
    drop(holder);
    scratch.drop_it().await;
}

/// AU-67: a migration waiting for a table another transaction holds still gives up after the limit, so the service's
/// own statements do not stay queued behind it.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL) and the right to create a database"]
async fn the_statement_timeout_still_bounds_a_migrations_wait_for_a_table() {
    let scratch = Scratch::new().await;
    migrations::up(&scratch.pool).await.expect("migrate");
    // Back to before the migration that indexes `plans`.
    let since = MIGRATOR
        .iter()
        .filter(|m| m.migration_type.is_up_migration() && m.version >= 20_261_204_000_122)
        .count();
    migrations::down(&scratch.pool, u32::try_from(since).expect("a few"))
        .await
        .expect("roll back");
    let limited = limited_to_200ms(&scratch).await;
    let mut holder = scratch.pool.begin().await.expect("begin");
    sqlx::query("LOCK TABLE plans IN ACCESS EXCLUSIVE MODE")
        .execute(&mut *holder)
        .await
        .expect("hold the table");
    let gave_up =
        tokio::time::timeout(std::time::Duration::from_secs(10), migrations::up(&limited))
            .await
            .expect("the wait is bounded")
            .expect_err("the table is held");
    assert!(gave_up.to_string().contains("lock timeout"), "{gave_up}");
    holder.rollback().await.expect("release");
    migrations::up(&limited).await.expect("then it runs");
    limited.close().await;
    scratch.drop_it().await;
}
