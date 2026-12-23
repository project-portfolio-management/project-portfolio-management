//! Trying scheduled work again when it fails (AU-138): status reminders, scheduled director packs and scheduled
//! actions. The scheduled jobs count their attempts in `scheduled_job_runs` instead ([`crate::scheduled_jobs`]).
//!
//! * [`claim`] counts an attempt **before** the work, in one statement, and holds the work for [`CLAIM_SECONDS`]; so a
//!   process that stops half way has used an attempt too, and another replica leaves the work alone meanwhile. The times are the database's, as hosts' clocks differ.
//! * The work marks itself done, writes what it makes and calls [`done`] in **one transaction**, so it is done entirely
//!   or not at all.
//! * After a failure, [`failed`] sets the next attempt (after 1, 5, 25 and 125 minutes, as a notification's delivery) or
//!   says that the attempts are used up; the caller then closes the work and records why. A process whose claim ran out
//!   changes nothing: the number of the attempt marks the claim.

use crate::datetime::Date;
use crate::prelude::*;
use uuid::Uuid;

pub use crate::sinks::{CLAIM_SECONDS, MAX_ATTEMPTS};

/// A kind of work that is tried again (the `work` column).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Work {
    /// A reminder that a status update is due.
    StatusReminder,
    /// The monthly draft of a director pack.
    DirectorPack,
    /// An action set for a time.
    ScheduledAction,
}

impl Work {
    /// The name stored.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::StatusReminder => "status_reminder",
            Self::DirectorPack => "director_pack",
            Self::ScheduledAction => "scheduled_action",
        }
    }
}

/// One piece of work: its kind, the record it is about and the day it was due.
#[derive(Debug, Clone, Copy)]
pub struct Item {
    /// The kind.
    pub work: Work,
    /// The record: a plan, a schedule or an action.
    pub subject: Uuid,
    /// The day it was due, so the next month's or the next due date's work starts at attempt one.
    pub due: Date,
}

/// Take `item` for this process and count the attempt. `None` when another process has it or its next attempt is not
/// due; otherwise which attempt this is, which is past [`MAX_ATTEMPTS`] when the last one stopped without a word.
///
/// # Errors
///
/// When the statement fails.
pub async fn claim(ctx: &AppContext, item: Item) -> Result<Option<i32>> {
    Ok(sqlx::query_scalar(
        "INSERT INTO work_attempts (work, subject_pid, due, attempts, next_attempt_at)
         VALUES ($1, $2, $3, 1, now() + make_interval(secs => $4))
         ON CONFLICT (work, subject_pid, due) DO UPDATE
         SET attempts = work_attempts.attempts + 1, next_attempt_at = EXCLUDED.next_attempt_at
         WHERE work_attempts.next_attempt_at <= now()
         RETURNING attempts",
    )
    .bind(item.work.name())
    .bind(item.subject)
    .bind(item.due)
    .bind(CLAIM_SECONDS)
    .fetch_optional(crate::db::pool(ctx))
    .await?)
}

/// Forget `item`, in the transaction that finishes it.
///
/// # Errors
///
/// When the statement fails.
pub async fn done(tx: &mut crate::db::Tx, item: Item) -> Result<()> {
    sqlx::query("DELETE FROM work_attempts WHERE work = $1 AND subject_pid = $2 AND due = $3")
        .bind(item.work.name())
        .bind(item.subject)
        .bind(item.due)
        .execute(tx.conn())
        .await?;
    Ok(())
}

/// What comes after an attempt that failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum After {
    /// It will be tried again.
    Again,
    /// There is no attempt left: the caller closes the work and records why.
    GiveUp,
    /// The claim ran out and another process has the work, or has finished it: the caller records nothing.
    Taken,
}

/// Attempt `attempt` of `item` failed: set when to try again, if there is an attempt left and the claim is still this
/// process's, which it is while nobody has counted another attempt. Rows of work that nobody came back for (a schedule
/// removed meanwhile) go after 30 days.
///
/// # Errors
///
/// When a statement fails.
pub async fn failed(ctx: &AppContext, item: Item, attempt: i32) -> Result<After> {
    let Some(wait) = crate::sinks::wait_seconds(attempt) else {
        return Ok(After::GiveUp);
    };
    let set = sqlx::query(
        "UPDATE work_attempts SET next_attempt_at = now() + make_interval(secs => $1)
         WHERE work = $2 AND subject_pid = $3 AND due = $4 AND attempts = $5",
    )
    .bind(wait)
    .bind(item.work.name())
    .bind(item.subject)
    .bind(item.due)
    .bind(attempt)
    .execute(crate::db::pool(ctx))
    .await?;
    sqlx::query("DELETE FROM work_attempts WHERE next_attempt_at < now() - interval '30 days'")
        .execute(crate::db::pool(ctx))
        .await?;
    Ok(if set.rows_affected() == 1 {
        After::Again
    } else {
        After::Taken
    })
}

/// The error for an attempt past the last: the one before it was claimed and never ended.
#[must_use]
pub fn stopped() -> Error {
    Error::string("the last attempt stopped before it was done")
}
