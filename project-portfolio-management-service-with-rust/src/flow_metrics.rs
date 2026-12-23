//! The time-based-analysis **flow gauges** refresh loop (spec §15
//! TBA-10).
//!
//! Prometheus gauges are pull-based: something has to compute the value
//! before a scrape reads it. Of the three options — compute on scrape,
//! update on write, refresh periodically — periodic is the only one
//! that works here.
//!
//! Computing on scrape puts a rollup over every plan on the scrape
//! path, so a 15-second scrape interval quietly becomes a 15-second
//! full-estate query, and an unauthenticated endpoint that does real
//! database work is a denial-of-service lever. Updating on write cannot
//! work at all: these are *derived* figures, and an item's flow
//! efficiency changes as it sits in a column — precisely the case with
//! no write to hang an update on.
//!
//! The loop is **off unless configured**:
//!
//! | Variable | Default | Effect |
//! |---|---|---|
//! | `PROJECT_PORTFOLIO_MANAGEMENT_FLOW_METRICS_SECS` | unset | Refresh interval. Unset or `0` ⇒ the loop never starts and the gauges never appear. |
//! | `PROJECT_PORTFOLIO_MANAGEMENT_FLOW_METRICS_MAX_PLANS` | 50 | Cap on per-plan series. |
//! | `PROJECT_PORTFOLIO_MANAGEMENT_FLOW_METRICS_MIN_TASKS` | 5 | Boards below this are counted, never labelled. |
//!
//! See [`crate::metrics`] for why the cap and the suppression floor are
//! not optional, and [`crate::tba::flow_metric_rows`] for the selection.

use std::time::Duration;

use crate::prelude::*;

use crate::metrics::Metrics;
use crate::tba;

/// Plans with tasks scanned per pass, matching the insight views' own cap.
const MAX_PLANS_SCANNED: i64 = 1000;

/// Parse a refresh interval, or `None` when the loop is switched off.
///
/// A zero or unparsable value reads as **off**, not as "every instant":
/// a typo in a deployment variable must not become a busy loop against
/// the database. Pure, so the matrix is testable without touching the
/// process environment.
#[must_use]
pub fn parse_interval(raw: Option<&str>) -> Option<Duration> {
    let secs: u64 = raw?.trim().parse().ok()?;
    (secs > 0).then(|| Duration::from_secs(secs))
}

/// Parse a positive bound, falling back to `default`.
///
/// Zero falls back rather than applying: a cap of zero would export
/// nothing while looking configured.
#[must_use]
pub fn parse_bound(raw: Option<&str>, default: usize) -> usize {
    raw.and_then(|value| value.trim().parse::<usize>().ok())
        .filter(|value| *value > 0)
        .unwrap_or(default)
}

/// The refresh interval from the environment.
#[must_use]
pub fn interval_from_env() -> Option<Duration> {
    parse_interval(
        std::env::var("PROJECT_PORTFOLIO_MANAGEMENT_FLOW_METRICS_SECS")
            .ok()
            .as_deref(),
    )
}

/// The per-plan series cap.
#[must_use]
pub fn max_plans_from_env() -> usize {
    parse_bound(
        std::env::var("PROJECT_PORTFOLIO_MANAGEMENT_FLOW_METRICS_MAX_PLANS")
            .ok()
            .as_deref(),
        tba::DEFAULT_METRIC_MAX_PLANS,
    )
}

/// The board size below which a plan is counted but not labelled.
#[must_use]
pub fn min_tasks_from_env() -> usize {
    parse_bound(
        std::env::var("PROJECT_PORTFOLIO_MANAGEMENT_FLOW_METRICS_MIN_TASKS")
            .ok()
            .as_deref(),
        tba::DEFAULT_METRIC_MIN_TASKS,
    )
}

/// Run one refresh pass: roll every plan up, choose what may be
/// published, and write the gauges.
///
/// # Errors
///
/// Propagates a database error. The caller logs and retries on the next
/// tick rather than aborting the loop — a metrics refresh must never be
/// able to take the service down.
pub async fn refresh_once(ctx: &AppContext) -> Result<tba::FlowMetricSet> {
    let limits = crate::engineering::parse_wip_limits(
        std::env::var("PROJECT_PORTFOLIO_MANAGEMENT_WIP_LIMITS")
            .ok()
            .as_deref(),
    );
    refresh_with(ctx, limits.as_ref()).await
}

/// [`refresh_once`] with the WIP limits given (`None`: no limits), so a test need not change the process's
/// environment.
///
/// # Errors
///
/// As [`refresh_once`].
pub async fn refresh_with(
    ctx: &AppContext,
    limits: Option<&std::collections::BTreeMap<String, usize>>,
) -> Result<tba::FlowMetricSet> {
    refresh_scanning(ctx, limits, MAX_PLANS_SCANNED).await
}

/// The fallback for a plan count whose window total is below the rows it returned, which the database cannot give.
const NONE_UNSCANNED: usize = 0;

/// [`refresh_with`] reading at most `max_scanned` plans with tasks, so a test can reach the limit.
///
/// # Errors
///
/// As [`refresh_once`].
pub async fn refresh_scanning(
    ctx: &AppContext,
    limits: Option<&std::collections::BTreeMap<String, usize>>,
    max_scanned: i64,
) -> Result<tba::FlowMetricSet> {
    let as_of = crate::datetime::Timestamp::now();
    let as_of_ms = as_of.timestamp_millis();
    let classes = tba::classes_in_force();

    // Only plans with tasks, so the others do not use up the limit; in pid order, so each pass reads the same ones. The
    // window count is taken before the limit.
    let found: Vec<(uuid::Uuid, i64)> = sqlx::query_as(
        "SELECT p.pid, count(*) OVER () FROM plans p
         WHERE p.deleted_at IS NULL
           AND EXISTS (SELECT 1 FROM tasks t WHERE t.plan_pid = p.pid AND t.deleted_at IS NULL)
         ORDER BY p.pid
         LIMIT $1",
    )
    .bind(max_scanned)
    .fetch_all(crate::db::pool(ctx))
    .await?;
    // RCA-LEN-1: the window's total counts the rows it returned, so it is never below them (`NONE_UNSCANNED`).
    let unscanned = found.first().map_or(NONE_UNSCANNED, |(_, total)| {
        usize::try_from(*total)
            .unwrap_or(0)
            .checked_sub(found.len())
            .unwrap_or(NONE_UNSCANNED)
    });
    let plans: Vec<uuid::Uuid> = found.into_iter().map(|(pid, _)| pid).collect();

    let mut samples = Vec::with_capacity(plans.len());
    for &plan in &plans {
        let board = crate::controllers::tba::load_board(ctx, plan, None).await?;
        if board.tasks.is_empty() {
            continue;
        }
        if board.truncated() {
            tracing::warn!(%plan, "flow metrics read part of this plan: it has more tasks than one read takes");
        }
        let paired = crate::controllers::tba::analyze_board(
            &board.tasks,
            &board.transitions,
            &classes,
            as_of_ms,
        )?;
        let analyses: Vec<tba::TaskAnalysis> = paired.into_iter().map(|(_, a)| a).collect();
        let rollup = tba::plan(&analyses);
        let cycle_times: Vec<i64> = analyses
            .iter()
            .filter(|a| a.finished)
            .filter_map(|a| a.cycle_time_ms)
            .collect();
        let sle = tba::service_level_expectation(&cycle_times, 0.85, None);

        // Columns over their cap. The per-column detail is deliberately
        // not exported (see `tba::flow_metric_rows`); the count is the
        // alertable fact.
        let columns_over_limit = limits.map_or(0, |limits| {
            crate::engineering::TASK_STATUSES
                .iter()
                .filter(|status| {
                    limits.get(**status).is_some_and(|cap| {
                        board
                            .tasks
                            .iter()
                            .filter(|task| task.status == **status)
                            .count()
                            > *cap
                    })
                })
                .count()
        });

        samples.push(tba::PlanFlowSample {
            plan_pid: plan.to_string(),
            analysis: rollup,
            sle,
            columns_over_limit,
        });
    }

    let mut set = tba::flow_metric_rows(&samples, max_plans_from_env(), min_tasks_from_env());
    set.unscanned_plans = unscanned;
    #[expect(clippy::cast_precision_loss)] // seconds since the epoch
    Metrics::with(|m| m.publish_flow(&set, as_of.timestamp() as f64));
    Ok(set)
}

/// Spawn the refresh loop. A no-op unless
/// `PROJECT_PORTFOLIO_MANAGEMENT_FLOW_METRICS_SECS` is a positive
/// number.
pub fn spawn(ctx: &AppContext) {
    let Some(period) = interval_from_env() else {
        tracing::debug!(
            "flow metrics: PROJECT_PORTFOLIO_MANAGEMENT_FLOW_METRICS_SECS unset; \
             gauges not exported"
        );
        return;
    };
    // Detached: the loop runs for the life of the process.
    drop(spawn_every(ctx, period));
}

/// Refresh every `period`, the first time at once. Runs until the returned task is aborted; dropping the handle
/// leaves it running.
#[must_use = "the handle is how a caller stops the loop; drop it to leave the loop running"]
pub fn spawn_every(ctx: &AppContext, period: Duration) -> tokio::task::JoinHandle<()> {
    let ctx = ctx.clone();
    tokio::spawn(async move {
        let mut ticker = tokio::time::interval(period);
        // A missed tick is skipped rather than queued: falling behind
        // must not produce a burst of catch-up passes.
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            ticker.tick().await;
            match refresh_once(&ctx).await {
                Ok(set) => tracing::debug!(
                    exported = set.rows.len(),
                    suppressed = set.suppressed_plans,
                    dropped = set.dropped_plans,
                    "flow metrics refreshed"
                ),
                // Logged and retried next tick; the stale
                // `last_refresh_timestamp` is what a scraper alerts on.
                Err(error) => tracing::error!(%error, "flow metrics refresh failed"),
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The loop is off unless explicitly configured, and a nonsense
    /// value reads as off rather than as a busy loop.
    #[test]
    fn the_interval_is_off_by_default_and_on_bad_input() {
        assert_eq!(parse_interval(None), None, "unset ⇒ off");
        for raw in ["0", "", "   ", "nonsense", "-5", "1.5"] {
            assert_eq!(parse_interval(Some(raw)), None, "for {raw:?}");
        }
        assert_eq!(parse_interval(Some("60")), Some(Duration::from_mins(1)));
        assert_eq!(parse_interval(Some(" 90 ")), Some(Duration::from_secs(90)));
    }

    /// A bound falls back to its documented default rather than to zero
    /// — a cap of zero would export nothing while looking configured.
    #[test]
    fn a_bound_falls_back_rather_than_disabling_itself() {
        assert_eq!(parse_bound(None, 50), 50);
        assert_eq!(parse_bound(Some("0"), 50), 50, "zero falls back");
        assert_eq!(parse_bound(Some("oops"), 50), 50);
        assert_eq!(parse_bound(Some("-1"), 50), 50);
        assert_eq!(parse_bound(Some("12"), 50), 12);
    }

    /// The defaults are the ones the module docs promise.
    #[test]
    fn the_documented_defaults_hold() {
        assert_eq!(tba::DEFAULT_METRIC_MAX_PLANS, 50);
        assert_eq!(tba::DEFAULT_METRIC_MIN_TASKS, 5);
    }
}
