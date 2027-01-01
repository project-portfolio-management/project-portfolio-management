//! The jobs the service can run for itself (NC-5), opt-in. Until now these were tasks for a cron or a
//! Kubernetes `CronJob`; a deployment without either can switch them on here.
//!
//! * **Off by default.** `PROJECT_PORTFOLIO_MANAGEMENT_SCHEDULED_JOBS` names the jobs to run (comma-separated;
//!   unset or empty runs none), and they run only when the scheduler ticker is on
//!   (`PROJECT_PORTFOLIO_MANAGEMENT_SCHEDULER_MINUTES`, see [`crate::scheduler`]). An unknown name is logged and
//!   ignored.
//! * **One run across replicas.** A job is claimed in a short transaction that takes a PostgreSQL advisory lock
//!   for the job and writes a `scheduled_job_runs` row; a replica that finds a row started within the job's
//!   interval skips it. The lock guards the claim, not the run, so a long job does not hold a connection.
//! * **A run that failed is tried again within the interval** ([`may_start`]): after 1, 5, 25 and 125 minutes, five runs
//!   in all. One whose process stopped counts as failed after [`ABANDONED_AFTER_MINUTES`]. Every job may be repeated: it
//!   does only what is not done yet.
//! * **Each run is recorded.** The row, an audit entry at the start and another at the end, and a count in
//!   `scheduled_job_runs_total{job,outcome}`.
//! * **Retention is a dry run** unless `PROJECT_PORTFOLIO_MANAGEMENT_SCHEDULED_RETENTION_APPLY` is on (`on`, `1`,
//!   `true` or `yes`): nothing is deleted by switching the scheduler on.

use crate::datetime::Timestamp;
use crate::prelude::*;
use serde_json::json;
use uuid::Uuid;

use crate::models::audit_logs::Model as AuditModel;

/// The environment variable naming the jobs to run.
pub const JOBS_ENV: &str = "PROJECT_PORTFOLIO_MANAGEMENT_SCHEDULED_JOBS";
/// The environment variable that lets the scheduled retention job delete.
pub const RETENTION_APPLY_ENV: &str = "PROJECT_PORTFOLIO_MANAGEMENT_SCHEDULED_RETENTION_APPLY";

/// The identity a scheduled run is audited as.
pub const ACTOR: &str = "system:scheduler";

/// A job the service can schedule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Job {
    /// Raise an escalation for each red tolerance that has none.
    ToleranceEscalations,
    /// Tell people about delivery exceptions past their window.
    ExceptionBreaches,
    /// Remove records past their retention period (a dry run unless told to apply).
    RetentionPurge,
    /// Open an exception for each threshold now crossed.
    ThresholdSweep,
    /// Send the weekly portfolio-exceptions digest.
    ExceptionsDigest,
}

/// Every job.
pub const ALL: &[Job] = &[
    Job::ToleranceEscalations,
    Job::ExceptionBreaches,
    Job::RetentionPurge,
    Job::ThresholdSweep,
    Job::ExceptionsDigest,
];

impl Job {
    /// The name used in configuration, metrics and the audit trail.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::ToleranceEscalations => "tolerance_escalations",
            Self::ExceptionBreaches => "exception_breaches",
            Self::RetentionPurge => "retention_purge",
            Self::ThresholdSweep => "threshold_sweep",
            Self::ExceptionsDigest => "exceptions_digest",
        }
    }

    /// How long after a run started the job may run again, in minutes.
    #[must_use]
    pub const fn interval_minutes(self) -> i32 {
        match self {
            Self::ExceptionBreaches => 5,
            Self::ThresholdSweep => 60,
            Self::ToleranceEscalations | Self::RetentionPurge => 24 * 60,
            Self::ExceptionsDigest => 7 * 24 * 60,
        }
    }
}

/// How long a run may stay `running` before another may start: longer than any job takes, and its process is taken to
/// have stopped.
pub const ABANDONED_AFTER_MINUTES: i32 = 6 * 60;

/// One recorded run of a job, as the claim reads it.
#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct Run {
    /// When it started.
    pub started_at: Timestamp,
    /// When the first of the runs it belongs to started; `None` for a first run and for one recorded before AU-138.
    pub first_started_at: Option<Timestamp>,
    /// How it ended, or `running`.
    pub outcome: String,
}

/// Whether a job may start at `now`, given its runs started within its interval, newest first. `None`: not now.
/// Otherwise when the first run it belongs to started: `now` for a first run, and the failed run's for one that tries it
/// again. A run that ended well is the interval's run; failed ones are tried again after a growing wait, up to
/// [`crate::sinks::MAX_ATTEMPTS`] in the interval. Pure.
#[must_use]
pub fn may_start(runs: &[Run], now: Timestamp, interval_minutes: i32) -> Option<Timestamp> {
    let Some(last) = runs.first() else {
        return Some(now);
    };
    if runs.iter().any(|run| run.outcome == "ok") {
        return None;
    }
    let over = |since: Timestamp, minutes: i32| {
        since
            .checked_add_signed(crate::datetime::Duration::minutes(minutes))
            .is_some_and(|until| until <= now)
    };
    if last.outcome == "running" && !over(last.started_at, ABANDONED_AFTER_MINUTES) {
        return None;
    }
    let first = last.first_started_at.unwrap_or(last.started_at);
    if over(first, interval_minutes) {
        return Some(now);
    }
    // The runs of an interval before it, whose last ones may still be here, do not count.
    let tried = runs
        .iter()
        .filter(|run| run.first_started_at.unwrap_or(run.started_at) == first)
        .count();
    let tried = i32::try_from(tried).unwrap_or(i32::MAX);
    crate::sinks::next_attempt(last.started_at, tried)
        .is_some_and(|next| next <= now)
        .then_some(first)
}

/// The jobs named in `raw`, and the names that are not jobs. Pure.
#[must_use]
pub fn parse_enabled(raw: &str) -> (Vec<Job>, Vec<String>) {
    let mut jobs = Vec::new();
    let mut unknown = Vec::new();
    for name in raw.split(',').map(str::trim).filter(|n| !n.is_empty()) {
        match ALL.iter().find(|j| j.name() == name) {
            Some(j) if !jobs.contains(j) => jobs.push(*j),
            Some(_) => {}
            None => unknown.push(name.to_string()),
        }
    }
    (jobs, unknown)
}

/// The jobs switched on in the environment.
#[must_use]
pub fn enabled() -> Vec<Job> {
    let raw = std::env::var(JOBS_ENV).unwrap_or_default();
    let (jobs, unknown) = parse_enabled(&raw);
    for name in unknown {
        tracing::warn!(job = %name, "{JOBS_ENV} names a job that does not exist; ignored");
    }
    jobs
}

/// What a run did, for the log and the audit trail.
#[derive(Debug, PartialEq, Eq)]
pub enum Ran {
    /// Another replica ran it, or it ran within its interval, or a failed run's next attempt is not due; this one did
    /// nothing.
    Skipped,
    /// It ran and finished; the text says what it did.
    Ok(String),
    /// It ran and failed; the text says why.
    Failed(String),
}

/// Claim `job` for this replica: take the advisory lock, and if its runs within its interval allow one ([`may_start`]),
/// record it. Returns the run's pid, and when the first run it belongs to started, when this replica should run it.
async fn claim(ctx: &AppContext, job: Job, now: Timestamp) -> Result<Option<(Uuid, Timestamp)>> {
    let mut txn = crate::db::begin(ctx).await?;
    // The same key as ever: `hashtext('scheduled_job:<name>')`, bound. Taken without waiting; a replica that does not
    // get it skips.
    let got: Option<Option<bool>> =
        sqlx::query_scalar("SELECT pg_try_advisory_xact_lock(hashtext($1)) AS got")
            .bind(format!("scheduled_job:{}", job.name()))
            .fetch_optional(txn.conn())
            .await?;
    if !got.flatten().unwrap_or(false) {
        return Ok(None);
    }
    let Some(since) =
        now.checked_sub_signed(crate::datetime::Duration::minutes(job.interval_minutes()))
    else {
        return Ok(None);
    };
    // A short job's lease can span many intervals. Check it independently of the retry history.
    if job.interval_minutes() < ABANDONED_AFTER_MINUTES {
        let Some(active_since) =
            now.checked_sub_signed(crate::datetime::Duration::minutes(ABANDONED_AFTER_MINUTES))
        else {
            return Ok(None);
        };
        let active: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM scheduled_job_runs
             WHERE job = $1 AND outcome = 'running' AND started_at > $2)",
        )
        .bind(job.name())
        .bind(active_since)
        .fetch_one(txn.conn())
        .await?;
        if active {
            return Ok(None);
        }
    }
    // At most `MAX_ATTEMPTS` runs start in one interval, and those of the one before may still be here: ten at most.
    let recent: Vec<Run> = sqlx::query_as(
        "SELECT started_at, first_started_at, outcome FROM scheduled_job_runs WHERE job = $1 AND started_at > $2
         ORDER BY started_at DESC, id DESC LIMIT 10",
    )
    .bind(job.name())
    .bind(since)
    .fetch_all(txn.conn())
    .await?;
    let Some(first) = may_start(&recent, now, job.interval_minutes()) else {
        return Ok(None);
    };
    let pid = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO scheduled_job_runs (pid, job, started_at, outcome, first_started_at) VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(pid)
    .bind(job.name())
    .bind(now)
    .bind("running")
    .bind((first != now).then_some(first))
    .execute(txn.conn())
    .await?;
    AuditModel::record_on(
        txn.conn(),
        pid,
        "scheduled_job_started",
        Some(ACTOR),
        Some(json!({ "job": job.name() })),
    )
    .await
    .map_err(crate::controllers::audit_failed)?;
    txn.commit().await?;
    Ok(Some((pid, first)))
}

/// Run one job and return a one-line outcome for the run record. Retention purge only deletes when the apply setting is on, otherwise it is a dry run; a bad retention setting fails the run rather than purging by default periods. `first` is when the first run of this interval started: a digest tried again is still the one of that day's week.
async fn execute(ctx: &AppContext, job: Job, now: Timestamp, first: Timestamp) -> Result<String> {
    match job {
        Job::ToleranceEscalations => {
            let n = crate::controllers::tolerances::raise_all_needed(
                ctx,
                crate::tasks::tolerance_escalations::QUIET_DAYS,
            )
            .await?;
            Ok(format!("{n} escalation(s) raised"))
        }
        Job::ExceptionBreaches => {
            let n = crate::tasks::exception_breaches::run_once(ctx, now).await?;
            Ok(format!("{n} breach(es) notified"))
        }
        Job::RetentionPurge => {
            let apply =
                std::env::var(RETENTION_APPLY_ENV).is_ok_and(|v| crate::settings::flag_is_on(&v));
            // WW-1.7: the deployment's periods; a bad setting fails the run rather than purge by the default.
            let overrides =
                crate::retention::env_overrides().map_err(|m| axa::Error::string(&m))?;
            let out = crate::retention::run(ctx, now, &overrides, apply).await?;
            let matched: u64 = out.iter().map(|o| o.matched).sum();
            let deleted: u64 = out.iter().map(|o| o.deleted).sum();
            Ok(format!(
                "{} ({matched} matched, {deleted} deleted)",
                if apply { "applied" } else { "dry run" }
            ))
        }
        Job::ThresholdSweep => {
            let v = crate::controllers::thresholds::run_sweep(ctx, Some(ACTOR), None).await?;
            let count = |outcome: &str| {
                v["results"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|r| r["outcome"] == outcome)
                    .count()
            };
            let opened = format!("{} exception(s) opened", count("opened"));
            Ok(match count("not_computed") {
                0 => opened,
                n => format!("{opened}, {n} threshold(s) not computed"),
            })
        }
        Job::ExceptionsDigest => {
            let recipients = crate::controllers::exceptions_digest::recipients();
            let week_of = crate::tz::deployment_today_at(first, crate::tz::today_zone());
            let s = crate::controllers::exceptions_digest::send_weekly(ctx, &recipients, week_of)
                .await?;
            if let Some(why) = s.shortfall() {
                return Err(Error::string(&why));
            }
            if recipients.is_empty() {
                let text = crate::controllers::exceptions_digest::nobody_named();
                tracing::warn!("{text}");
                return Ok(text);
            }
            Ok(format!("{} sent, {} already had it", s.sent, s.already))
        }
    }
}

/// Run `job` if this replica wins the claim: record the run, do the work, record how it ended.
///
/// # Errors
///
/// When the claim or the closing record cannot be written. A failure of the job itself is not an error: it is
/// [`Ran::Failed`], recorded and counted.
pub async fn run_job(ctx: &AppContext, job: Job, now: Timestamp) -> Result<Ran> {
    let Some((pid, first)) = claim(ctx, job, now).await? else {
        return Ok(Ran::Skipped);
    };
    let result = execute(ctx, job, now, first).await;
    let (outcome, detail) = match &result {
        Ok(text) => ("ok", text.clone()),
        Err(e) => ("failed", e.to_string()),
    };
    crate::metrics::Metrics::with(|m| {
        m.scheduled_job_runs_total
            .with_label_values(&[job.name(), outcome])
            .inc();
    });
    let mut txn = crate::db::begin(ctx).await?;
    let row: Option<i64> = sqlx::query_scalar("SELECT id FROM scheduled_job_runs WHERE pid = $1")
        .bind(pid)
        .fetch_optional(txn.conn())
        .await?;
    if let Some(id) = row {
        // The three columns the update set before SQ-1, by id; no row back is an error, as its was.
        sqlx::query_scalar::<_, i64>(
            "UPDATE scheduled_job_runs SET finished_at = $1, outcome = $2, detail = $3 WHERE id = $4
             RETURNING id",
        )
        .bind(Timestamp::now())
        .bind(outcome)
        .bind(&detail)
        .bind(id)
        .fetch_one(txn.conn())
        .await?;
    }
    AuditModel::record_on(
        txn.conn(),
        pid,
        "scheduled_job_finished",
        Some(ACTOR),
        Some(json!({ "job": job.name(), "outcome": outcome, "detail": detail })),
    )
    .await
    .map_err(crate::controllers::audit_failed)?;
    txn.commit().await?;
    Ok(match result {
        Ok(_) => Ran::Ok(detail),
        Err(_) => Ran::Failed(detail),
    })
}

/// Run every enabled job that is due. Called by the scheduler ticker; runs nothing when no job is enabled.
pub async fn run_enabled(ctx: &AppContext) {
    for job in enabled() {
        match run_job(ctx, job, Timestamp::now()).await {
            Ok(Ran::Ok(text)) => tracing::info!(job = job.name(), "{text}"),
            Ok(Ran::Failed(text)) => {
                tracing::warn!(job = job.name(), "scheduled job failed: {text}");
            }
            Ok(Ran::Skipped) => {}
            Err(e) => tracing::warn!(job = job.name(), "scheduled job could not be recorded: {e}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_enabled_by_default() {
        assert_eq!(parse_enabled(""), (vec![], vec![]));
        assert_eq!(parse_enabled(" , ,"), (vec![], vec![]));
    }

    #[test]
    fn named_jobs_are_enabled_once_and_unknown_names_are_reported() {
        let (jobs, unknown) =
            parse_enabled("retention_purge, threshold_sweep,retention_purge,backups");
        assert_eq!(jobs, vec![Job::RetentionPurge, Job::ThresholdSweep]);
        assert_eq!(unknown, vec!["backups".to_string()]);
    }

    #[test]
    fn a_failed_run_is_tried_again_after_a_growing_wait_and_a_good_one_is_not() {
        const WEEK: i32 = 10_080;
        let start = Timestamp::now();
        let at = |minutes: i32| {
            start
                .checked_add_signed(crate::datetime::Duration::minutes(minutes))
                .unwrap()
        };
        // Newest first, as the claim reads them: one first run and what tried it again.
        let runs = |of: &[(i32, &str)]| -> Vec<Run> {
            of.iter()
                .enumerate()
                .rev()
                .map(|(n, (m, o))| Run {
                    started_at: at(*m),
                    first_started_at: (n > 0).then(|| at(of[0].0)),
                    outcome: (*o).to_string(),
                })
                .collect()
        };
        assert_eq!(may_start(&[], start, WEEK), Some(start), "never run");
        assert_eq!(may_start(&runs(&[(0, "ok")]), at(10_000), WEEK), None);
        let then_well = runs(&[(0, "failed"), (1, "ok")]);
        assert_eq!(may_start(&then_well, at(10_000), WEEK), None);
        let mut failed = Vec::new();
        for (run, wait) in [(0, 1), (1, 5), (6, 25), (31, 125)] {
            failed.push((run, "failed"));
            assert_eq!(may_start(&runs(&failed), at(run), WEEK), None, "{failed:?}");
            let again = may_start(&runs(&failed), at(run + wait), WEEK);
            assert_eq!(again, Some(start), "{failed:?}: it belongs to the first");
        }
        failed.push((156, "failed"));
        assert_eq!(may_start(&runs(&failed), at(10_000), WEEK), None, "five");
        // The interval after the first run: a new first run, whatever is left of the old ones.
        let left = runs(&failed)[..4].to_vec();
        assert_eq!(may_start(&left, at(WEEK), WEEK), Some(at(WEEK)));
        // Those that are left do not use up what the new one has.
        let mut fresh = runs(&[(WEEK, "failed")]);
        fresh.extend(runs(&failed)[..4].to_vec());
        let again = may_start(&fresh, at(WEEK + 1), WEEK);
        assert_eq!(again, Some(at(WEEK)), "it has its own five");
        let running = runs(&[(0, "running")]);
        assert_eq!(
            may_start(&running, at(ABANDONED_AFTER_MINUTES - 1), WEEK),
            None
        );
        assert_eq!(
            may_start(&running, at(ABANDONED_AFTER_MINUTES), WEEK),
            Some(start)
        );
        // A short interval does not start one beside a run still at work.
        assert_eq!(may_start(&running, at(5), 5), None);
    }

    #[test]
    fn every_job_has_a_distinct_name_that_parses_back() {
        for j in ALL {
            assert_eq!(parse_enabled(j.name()).0, vec![*j]);
            assert!(j.interval_minutes() > 0);
        }
        let mut names: Vec<_> = ALL.iter().map(|j| j.name()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), ALL.len());
    }
}
