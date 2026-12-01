//! The deployment's name, `PROJECT_PORTFOLIO_MANAGEMENT_DEPLOYMENT_ID` (supplier assurance SA-R13, SA-21).
//!
//! A supplier hosting several customers runs one deployment per customer, each with its own database. The name says
//! which customer a running service belongs to. Production, and any environment not set up for development, refuses to
//! start without a valid one. Development, test and `container-dev` start without it, with a warning.
//!
//! On first start against a migrated database, [`verify_or_bind`] writes the configured name into the one-row
//! `deployment` table and audits `deployment_bound`. On every later start it compares the configured name against the
//! stored one before migrations, scheduled jobs, relays, or HTTP routes run, refusing to start on mismatch without
//! printing database credentials. Deliberate renaming goes through the `deployment_rename` CLI task ([`rename`]).

use axa::{AppContext, Environment};
use uuid::Uuid;

use crate::models::audit_logs::Model as AuditModel;

/// The setting that names the deployment.
pub const DEPLOYMENT_ID_ENV: &str = "PROJECT_PORTFOLIO_MANAGEMENT_DEPLOYMENT_ID";

/// The longest name allowed (a DNS label's length).
pub const MAX_LEN: usize = 63;

/// Whether `name` is a deployment name: 1 to 63 lowercase ASCII letters, digits and hyphens, starting with a letter.
#[must_use]
pub fn is_valid(name: &str) -> bool {
    let mut chars = name.chars();
    name.len() <= MAX_LEN
        && chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// The deployment's name from the setting's value `raw`, for `environment`.
///
/// `Ok(Some(name))` for a valid name in any environment. `Ok(None)` when it is unset or blank in an environment that
/// opts out of the production guards ([`crate::app::opts_out_of_guards`]).
///
/// # Errors
///
/// A message naming the setting when it is set but not a valid name (in every environment), or unset or blank where
/// the production guards apply.
pub fn resolve(environment: &Environment, raw: Option<&str>) -> Result<Option<String>, String> {
    match raw.map(str::trim).filter(|v| !v.is_empty()) {
        Some(name) if is_valid(name) => Ok(Some(name.to_string())),
        Some(_) => Err(format!(
            "refusing to start: {DEPLOYMENT_ID_ENV} must be 1 to {MAX_LEN} lowercase letters, digits and hyphens, \
             starting with a letter (for example acme-example)"
        )),
        None if crate::app::opts_out_of_guards(environment) => Ok(None),
        None => Err(format!(
            "refusing to start: {DEPLOYMENT_ID_ENV} is required in this environment; name the deployment, for \
             example acme-example (one name per customer)"
        )),
    }
}

/// [`resolve`] from the process environment, warning when a development environment runs without a name.
///
/// # Errors
///
/// As [`resolve`].
pub fn from_env(environment: &Environment) -> Result<Option<String>, String> {
    let name = resolve(
        environment,
        std::env::var(DEPLOYMENT_ID_ENV).ok().as_deref(),
    )?;
    if name.is_none() {
        tracing::warn!("{DEPLOYMENT_ID_ENV} is not set; production refuses to start without it");
    }
    Ok(name)
}

/// Extract a log-safe `host[:port]/database` label from a PostgreSQL connection URI without ever
/// including the username or password.
#[must_use]
pub fn safe_db_label(uri: &str) -> String {
    let without_query = uri.split('?').next().unwrap_or(uri);
    let after_scheme = without_query
        .split_once("://")
        .map_or(without_query, |(_, rest)| rest);
    // Drop `user[:password]@` using the *last* `@` before the first `/` so `@` inside passwords is never leaked.
    let (authority, path) = after_scheme
        .split_once('/')
        .map_or((after_scheme, ""), |(a, p)| (a, p));
    let host_port = authority
        .rsplit_once('@')
        .map_or(authority, |(_, h)| h)
        .trim();
    let db_name = path.trim_matches('/');
    match (host_port.is_empty(), db_name.is_empty()) {
        (false, false) => format!("{host_port}/{db_name}"),
        (false, true) => host_port.to_string(),
        (true, false) => format!("(local)/{db_name}"),
        (true, true) => "(unknown database)".to_string(),
    }
}

/// Format the refusal message when the configured deployment name disagrees with the database's stored name.
#[must_use]
pub fn mismatch_message(configured: &str, stored: &str, uri: &str) -> String {
    format!(
        "refusing to start: {DEPLOYMENT_ID_ENV} is {configured:?}, but database {} belongs to deployment {stored:?} \
         (check DB_URL and {DEPLOYMENT_ID_ENV}; to rename intentionally run `task deployment_rename old:{stored} new:{configured}`)",
        safe_db_label(uri)
    )
}

/// Internal error carrier for deployment identity DB operations, converting `sqlx`/`axa` errors to
/// `String` once at the public boundary.
enum OpError {
    Msg(String),
    Db(String),
}

impl From<sqlx::Error> for OpError {
    fn from(e: sqlx::Error) -> Self {
        Self::Db(format!("deployment identity database error: {e}"))
    }
}

impl From<axa::Error> for OpError {
    fn from(e: axa::Error) -> Self {
        Self::Db(format!("deployment identity database error: {e}"))
    }
}

impl From<OpError> for String {
    fn from(e: OpError) -> Self {
        match e {
            OpError::Msg(s) | OpError::Db(s) => s,
        }
    }
}

/// Bind this database to `configured` on first start (SA-R13 rule 2) or refuse to start when it
/// belongs to another deployment (rule 3). When `configured` is `None` (development/test), writes
/// nothing (rule 4). When the `deployment` table does not exist yet (pre-migration database),
/// returns `Ok(())` so `db migrate` can create it first.
///
/// # Errors
///
/// A message naming both deployment IDs and the redacted database host/name on mismatch, or a
/// database error if the check cannot run.
pub async fn verify_or_bind(ctx: &AppContext, configured: Option<&str>) -> Result<(), String> {
    let Some(configured) = configured else {
        return Ok(());
    };
    verify_or_bind_inner(ctx, configured)
        .await
        .map_err(String::from)
}

async fn verify_or_bind_inner(ctx: &AppContext, configured: &str) -> Result<(), OpError> {
    let table_exists: bool =
        sqlx::query_scalar("SELECT to_regclass('public.deployment') IS NOT NULL")
            .fetch_one(crate::db::pool(ctx))
            .await?;
    if !table_exists {
        return Ok(());
    }
    let db_uri = ctx.config.database.uri.clone();
    let mut tx = crate::db::begin(ctx).await?;
    // Serialize concurrent first-starts across replicas on the same database.
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext('ppm:deployment_identity'))")
        .execute(tx.conn())
        .await?;
    let stored: Option<String> =
        sqlx::query_scalar("SELECT deployment_id FROM deployment WHERE id = 1 FOR UPDATE")
            .fetch_optional(tx.conn())
            .await?;
    match stored {
        Some(existing) if existing == configured => {
            tx.commit().await?;
            Ok(())
        }
        Some(existing) => Err(OpError::Msg(mismatch_message(
            configured, &existing, &db_uri,
        ))),
        None => {
            sqlx::query("INSERT INTO deployment (id, deployment_id) VALUES (1, $1)")
                .bind(configured)
                .execute(tx.conn())
                .await?;
            AuditModel::record_on(
                tx.conn(),
                Uuid::nil(),
                "deployment_bound",
                None,
                Some(serde_json::json!({ "deployment_id": configured })),
            )
            .await?;
            tx.commit().await?;
            tracing::info!(
                deployment_id = configured,
                "bound database to deployment identity"
            );
            Ok(())
        }
    }
}

/// Deliberately rename the database's stored deployment identity from `old` to `new` (SA-R13 rule 5).
///
/// # Errors
///
/// When either name is malformed, identical, the database has no bound identity yet, `old` does not
/// match the stored name, or a database error occurs.
pub async fn rename(ctx: &AppContext, old: &str, new: &str) -> Result<(), String> {
    if !is_valid(old) {
        return Err(format!("invalid old deployment name {old:?}"));
    }
    if !is_valid(new) {
        return Err(format!("invalid new deployment name {new:?}"));
    }
    if old == new {
        return Err(format!("old and new deployment names are both {old:?}"));
    }
    rename_inner(ctx, old, new).await.map_err(String::from)
}

async fn rename_inner(ctx: &AppContext, old: &str, new: &str) -> Result<(), OpError> {
    let db_label = safe_db_label(&ctx.config.database.uri);
    let mut tx = crate::db::begin(ctx).await?;
    let stored: Option<String> =
        sqlx::query_scalar("SELECT deployment_id FROM deployment WHERE id = 1 FOR UPDATE")
            .fetch_optional(tx.conn())
            .await?;
    match stored.as_deref() {
        None => Err(OpError::Msg(format!(
            "database {db_label} has no deployment identity bound yet"
        ))),
        Some(existing) if existing != old => Err(OpError::Msg(format!(
            "refusing to rename: database {db_label} is bound to {existing:?}, not {old:?}"
        ))),
        Some(_) => {
            sqlx::query(
                "UPDATE deployment SET deployment_id = $1, recorded_at = NOW() WHERE id = 1",
            )
            .bind(new)
            .execute(tx.conn())
            .await?;
            AuditModel::record_on(
                tx.conn(),
                Uuid::nil(),
                "deployment_renamed",
                None,
                Some(serde_json::json!({ "from": old, "to": new })),
            )
            .await?;
            tx.commit().await?;
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_db_label_redacts_credentials_and_query_string() {
        assert_eq!(
            safe_db_label("postgres://ppm:super@secret!@db.internal:5432/ppm_prod?sslmode=require"),
            "db.internal:5432/ppm_prod"
        );
        assert_eq!(
            safe_db_label("postgres://localhost/ppm_dev"),
            "localhost/ppm_dev"
        );
        let msg = mismatch_message(
            "cust-b",
            "cust-a",
            "postgres://ppm:TOPSECRET@db.example:5432/cust_a_db?sslmode=require",
        );
        assert!(msg.contains("cust-b"));
        assert!(msg.contains("cust-a"));
        assert!(msg.contains("db.example:5432/cust_a_db"));
        assert!(!msg.contains("TOPSECRET"));
    }

    #[test]
    fn a_name_is_lowercase_letters_digits_and_hyphens_starting_with_a_letter() {
        for good in ["acme-example", "a", "nhs-wales-2", &"a".repeat(MAX_LEN)] {
            assert!(is_valid(good), "{good}");
        }
        for bad in [
            "",
            "Acme",
            "1acme",
            "-acme",
            "acme_example",
            "acme example",
            "acmé",
            &"a".repeat(MAX_LEN + 1),
        ] {
            assert!(!is_valid(bad), "{bad}");
        }
    }

    #[test]
    fn production_requires_a_valid_name_and_development_does_not() {
        let production = Environment::Production;
        let staging = Environment::Other("staging".to_string());
        for guarded in [&production, &staging] {
            for unset in [None, Some(""), Some("   ")] {
                let refusal = resolve(guarded, unset).unwrap_err();
                assert!(refusal.contains(DEPLOYMENT_ID_ENV) && refusal.contains("required"));
            }
            assert_eq!(
                resolve(guarded, Some(" acme-example ")),
                Ok(Some("acme-example".to_string()))
            );
        }
        for open in [
            Environment::Development,
            Environment::Test,
            Environment::Other("container-dev".to_string()),
        ] {
            assert_eq!(resolve(&open, None), Ok(None));
            assert_eq!(
                resolve(&open, Some("dev-box")),
                Ok(Some("dev-box".to_string()))
            );
            // A bad name is refused everywhere, so a typo is caught before it reaches production.
            assert!(resolve(&open, Some("Not Valid")).is_err());
        }
        assert!(
            resolve(&production, Some("Not Valid"))
                .unwrap_err()
                .contains("lowercase")
        );
    }

    #[test]
    fn op_error_converts_db_and_axa_errors_to_string() {
        let s1: String = OpError::from(sqlx::Error::RowNotFound).into();
        let s2: String = OpError::from(axa::Error::NotFound).into();
        let s3: String = OpError::Msg("custom".into()).into();
        assert!(s1.contains("deployment identity"));
        assert!(s2.contains("deployment identity"));
        assert_eq!(s3, "custom");
    }
}
