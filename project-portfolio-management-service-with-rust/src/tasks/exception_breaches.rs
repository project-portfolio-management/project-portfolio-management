//! `exception_breaches` task: tell people about delivery exceptions that were not completed within the
//! window (DP-3).
//!
//! ```text
//! cargo run -- task exception_breaches
//! ```
//!
//! Schedule it every few minutes (cron, a Kubernetes `CronJob`). Each breach is notified **once**
//! (`breach_notified_at`), to the exception's named owner or, when none was named, to whoever opened it;
//! the notice goes through the ordinary notification inbox and its sinks. Breaches also show in the pack
//! and in `GET /api/exceptions?breached=true` whether or not this task runs.

use crate::datetime::Timestamp;
use crate::prelude::*;

use crate::delivery_confidence as rules;
use crate::models::_entities::delivery_exceptions as exceptions;

/// The `exception_breaches` CLI task.
pub struct ExceptionBreaches;

/// Notify every open, breached, not-yet-notified exception. Returns how many were notified.
///
/// # Errors
///
/// When a database statement fails.
pub async fn run_once(ctx: &AppContext, now: crate::datetime::Timestamp) -> Result<usize> {
    let window = rules::window_hours();
    let Some(cutoff) = crate::datetime::Duration::try_hours(window)
        .and_then(|duration| now.checked_sub_signed(duration))
    else {
        return Ok(0);
    };
    let candidates: Vec<i64> = sqlx::query_scalar(
        "SELECT id FROM delivery_exceptions
         WHERE status = 'open' AND breach_notified_at IS NULL AND opened_at < $1
         AND (completed_at IS NULL OR completed_at - opened_at > $2::bigint * interval '1 hour')
         AND (owner_ref IS NOT NULL OR opened_by IS NOT NULL) ORDER BY opened_at, id",
    )
    .bind(cutoff)
    .bind(window)
    .fetch_all(crate::db::pool(ctx))
    .await?;
    let mut told = 0;
    for id in candidates {
        let mut tx = crate::db::begin(ctx).await?;
        // A concurrent sweep owns a locked row. Recheck eligibility on the version we lock.
        let Some(e): Option<exceptions::Model> = sqlx::query_as(
            "SELECT * FROM delivery_exceptions WHERE id = $1 AND status = 'open'
             AND breach_notified_at IS NULL FOR UPDATE SKIP LOCKED",
        )
        .bind(id)
        .fetch_optional(tx.conn())
        .await?
        else {
            continue;
        };
        if !rules::breached(
            e.opened_at.into(),
            e.completed_at.map(Into::into),
            now,
            window,
        ) {
            continue;
        }
        let Some(recipient) = e
            .owner_ref
            .or_else(|| e.opened_by.map(|s| format!("person:{s}")))
        else {
            continue;
        };
        let Some(sub) = crate::notification_prefs::recipient_sub(&recipient) else {
            continue;
        };
        let kind = if recipient.starts_with("worker:") {
            "worker"
        } else {
            "person"
        };
        let recipient = format!("{kind}:{sub}");
        let notice = crate::models::capabilities::notify_whole(
            &mut tx, &recipient, "plan", e.plan_pid, "delivery_exception_breach",
            &format!("A delivery exception has not been completed within {window} hours: it needs a cause, the decision needed, a named owner and a decide-by date."),
        ).await?;
        if notice.is_none() {
            continue;
        }
        sqlx::query_scalar::<_, i64>(
            "UPDATE delivery_exceptions SET breach_notified_at = $1 WHERE id = $2 RETURNING id",
        )
        .bind(crate::datetime::OffsetDateTime::from(now))
        .bind(id)
        .fetch_one(tx.conn())
        .await?;
        tx.commit().await?;
        told += 1;
    }
    Ok(told)
}

#[async_trait]
impl Task for ExceptionBreaches {
    /// Task metadata for the command line.
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "exception_breaches".to_string(),
            detail: "Notify the owner of each delivery exception not completed within the window. Run every few minutes.".to_string(),
        }
    }

    /// Notify and print how many.
    ///
    /// # Errors
    ///
    /// When a database statement fails.
    async fn run(&self, ctx: &AppContext, _vars: &task::Vars) -> Result<()> {
        let n = run_once(ctx, Timestamp::now()).await?;
        println!("exception breaches: {n} notified");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn run_once_returns_error_when_database_is_unreachable() {
        let pool = sqlx::postgres::PgPoolOptions::new()
            .acquire_timeout(std::time::Duration::from_millis(50))
            .connect_lazy("postgres://nobody:nothing@127.0.0.1:1/none")
            .unwrap();
        let env = axa::Environment::Test;
        let cfg = axa::config::Config::from_env(&env, &axa::config::Defaults::default()).unwrap();
        let ctx = AppContext::new(env, pool, cfg);
        assert_eq!(ExceptionBreaches.task().name, "exception_breaches");
        assert!(run_once(&ctx, Timestamp::now()).await.is_err());
        assert!(
            ExceptionBreaches
                .run(&ctx, &task::Vars::default())
                .await
                .is_err()
        );
    }
}
