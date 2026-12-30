//! The **set-and-forget** ticker: an optional in-process loop that
//! sweeps due [scheduled actions](crate::controllers::automation) and
//! overdue [`milestone_due` automations](crate::controllers::automation::sweep_milestone_due)
//! so a deadline configured once fires without anyone poking an
//! endpoint.
//!
//! Gated by `PROJECT_PORTFOLIO_MANAGEMENT_SCHEDULER_MINUTES` (unset /
//! `0` ⇒ off, the default; parse failure ⇒ off with a warning) —
//! the same posture as the estate-snapshot ticker in
//! [`crate::snapshots`]. With the ticker off, `POST
//! /api/scheduled-actions/sweep` and `POST
//! /api/automations/milestones/sweep` still work, so a deployment can
//! drive both sweeps from its own cron instead.
//!
//! Both sweeps are claim-based (see
//! [`crate::controllers::automation::sweep_due`] and
//! [`crate::controllers::automation::sweep_milestone_due`]), so running
//! the ticker *and* an external cron cannot double-fire a deadline.

use axa::prelude::AppContext;

/// Smallest sweep period, in minutes. A tighter loop would poll the
/// database far more often than deadlines actually arrive.
pub const MIN_PERIOD_MINUTES: u64 = 1;

/// Read the configured sweep period in minutes; `None` ⇒ ticker off.
#[must_use]
pub fn configured_period_minutes(raw: Option<&str>) -> Option<u64> {
    let raw = raw?.trim();
    if raw.is_empty() {
        return None;
    }
    let minutes = raw.parse::<u64>().ok()?;
    if minutes < MIN_PERIOD_MINUTES {
        return None;
    }
    Some(minutes)
}

/// Start the sweep loop when configured. A no-op by default.
pub fn spawn(ctx: AppContext) {
    let raw = std::env::var("PROJECT_PORTFOLIO_MANAGEMENT_SCHEDULER_MINUTES").ok();
    spawn_with(ctx, raw.as_deref());
}

/// [`spawn`] with the setting's value given, so a test need not set the process's environment. Returns whether the
/// loop was started: `false` when `raw` is unset or blank (quietly) or not a positive whole number (with a warning).
pub fn spawn_with(ctx: AppContext, raw: Option<&str>) -> bool {
    let Some(minutes) = configured_period_minutes(raw) else {
        if raw.is_some_and(|v| !v.trim().is_empty()) {
            tracing::warn!(
                "PROJECT_PORTFOLIO_MANAGEMENT_SCHEDULER_MINUTES is not a positive whole \
                 number of minutes; the scheduled-action ticker stays off"
            );
        }
        return false;
    };
    // A period past `u64` seconds is a configuration defect, not a long period: no ticker, said aloud (RCA-IN-4).
    let Some(seconds) = minutes.checked_mul(60) else {
        tracing::error!(
            "PROJECT_PORTFOLIO_MANAGEMENT_SCHEDULER_MINUTES is too large; the scheduled-action ticker stays off"
        );
        return false;
    };
    let period = std::time::Duration::from_secs(seconds);
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(period).await;
            let _ = sweep_once(&ctx).await;
        }
    });
    true
}

/// One pass of the loop: every sweep in turn. A sweep that fails is logged and the next one still runs, so one broken
/// sweep cannot stop the others. Returns how many of the six fallible sweeps failed (the scheduled jobs report their
/// own runs in `scheduled_job_runs`).
pub async fn sweep_once(ctx: &AppContext) -> usize {
    let mut failed = 0;
    match crate::controllers::automation::sweep_due(ctx).await {
        Ok((fired, skipped, capped)) if fired > 0 || capped => {
            tracing::info!(
                "scheduled-action sweep fired {fired} action(s) \
                 (skipped {skipped}, capped {capped})"
            );
        }
        Ok(_) => {}
        Err(err) => {
            failed += 1;
            tracing::warn!("scheduled-action sweep failed: {err}");
        }
    }
    match crate::controllers::report_schedules::run_due(ctx, 200).await {
        Ok(r) if r.ran > 0 || r.failed > 0 => {
            tracing::info!("report-schedule sweep ran {} (failed {})", r.ran, r.failed);
        }
        Ok(_) => {}
        Err(err) => {
            failed += 1;
            tracing::warn!("report-schedule sweep failed: {err}");
        }
    }
    match crate::controllers::pack_rhythm::run_due(ctx, crate::tz::deployment_today()).await {
        Ok(r) if !r.drafted.is_empty() => {
            tracing::info!("director-pack schedule drafted {} pack(s)", r.drafted.len());
        }
        Ok(_) => {}
        Err(err) => {
            failed += 1;
            tracing::warn!("director-pack schedule failed: {err}");
        }
    }
    if let Err(err) = crate::controllers::earned_value::snapshot_all(ctx).await {
        failed += 1;
        tracing::warn!("earned-value snapshot pass failed: {err}");
    }
    crate::scheduled_jobs::run_enabled(ctx).await;
    match crate::controllers::status_updates::remind_due(ctx).await {
        Ok(r) if r.sent > 0 || r.unaddressed > 0 => {
            tracing::info!(
                "status-update reminders: {} sent, {} with nobody to tell",
                r.sent,
                r.unaddressed
            );
        }
        Ok(_) => {}
        Err(err) => {
            failed += 1;
            tracing::warn!("status-update reminder sweep failed: {err}");
        }
    }
    match crate::controllers::automation::sweep_milestone_due(ctx).await {
        Ok((fired, already_claimed, capped)) if fired > 0 || capped => {
            tracing::info!(
                "milestone-due sweep fired {fired} rule(s) \
                 (already claimed {already_claimed}, capped {capped})"
            );
        }
        Ok(_) => {}
        Err(err) => {
            failed += 1;
            tracing::warn!("milestone-due sweep failed: {err}");
        }
    }
    failed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ticker_is_off_by_default() {
        assert_eq!(configured_period_minutes(None), None);
        assert_eq!(configured_period_minutes(Some("")), None);
        assert_eq!(configured_period_minutes(Some("   ")), None);
        assert_eq!(configured_period_minutes(Some("0")), None);
    }

    #[test]
    fn junk_configuration_leaves_the_ticker_off_rather_than_guessing() {
        assert_eq!(configured_period_minutes(Some("hourly")), None);
        assert_eq!(configured_period_minutes(Some("-5")), None);
        assert_eq!(configured_period_minutes(Some("1.5")), None);
    }

    #[test]
    fn a_positive_period_is_accepted() {
        assert_eq!(configured_period_minutes(Some("5")), Some(5));
        assert_eq!(configured_period_minutes(Some(" 60 ")), Some(60));
        assert_eq!(
            configured_period_minutes(Some("1")),
            Some(MIN_PERIOD_MINUTES)
        );
    }

    #[tokio::test]
    async fn spawn_with_rejects_bad_or_overflowing_values_and_sweep_counts_failures() {
        use tracing::instrument::WithSubscriber;
        let subscriber = tracing_subscriber::fmt()
            .with_max_level(tracing::Level::TRACE)
            .with_writer(std::io::sink)
            .finish();
        async {
            tracing_core::callsite::rebuild_interest_cache();
            let pool = sqlx::postgres::PgPoolOptions::new()
                .acquire_timeout(std::time::Duration::from_millis(50))
                .connect_lazy("postgres://nobody:nothing@127.0.0.1:1/none")
                .unwrap();
            let env = axa::Environment::Test;
            let cfg =
                axa::config::Config::from_env(&env, &axa::config::Defaults::default()).unwrap();
            let ctx = AppContext::new(env, pool, cfg);
            assert!(!spawn_with(ctx.clone(), None));
            assert!(!spawn_with(ctx.clone(), Some("bogus")));
            assert!(!spawn_with(ctx.clone(), Some("18446744073709551615")));
            assert!(spawn_with(ctx.clone(), Some("1")));
            assert_eq!(sweep_once(&ctx).await, 6);
        }
        .with_subscriber(subscriber)
        .await;
    }
}
