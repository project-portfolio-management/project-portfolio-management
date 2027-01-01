//! Row — `phase_entry_reviews`. Follow-up review scheduled automatically at phase transition (OF-10).

use super::{Date, DateTimeWithTimeZone};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// One row of `phase_entry_reviews`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, sqlx::FromRow)]
pub struct Model {
    /// When the row was created.
    pub created_at: DateTimeWithTimeZone,
    /// When the row was last updated.
    pub updated_at: DateTimeWithTimeZone,
    /// Surrogate primary key.
    pub id: i64,
    /// Public UUID.
    pub pid: Uuid,
    /// Owning plan UUID.
    pub plan_pid: Uuid,
    /// Assessment UUID active at the time of the transition.
    pub assessment_pid: Uuid,
    /// Phase entered.
    pub target_phase: String,
    /// Deployment date when the plan entered `target_phase`.
    pub transitioned_on: Date,
    /// Calendar date when the follow-up review is due.
    pub due_on: Date,
    /// Whether the phase entry assessment had zero readiness findings at transition time.
    pub entered_ready: bool,
    /// Deployment date when the follow-up review was completed (`None` = pending).
    pub reviewed_on: Option<Date>,
    /// Subject who recorded the follow-up review findings.
    pub reviewed_by: Option<String>,
    /// Recorded follow-up review findings (final once written).
    pub findings: Option<String>,
}
