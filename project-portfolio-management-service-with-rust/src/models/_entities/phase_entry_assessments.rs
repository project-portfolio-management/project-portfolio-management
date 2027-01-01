//! Row — `phase_entry_assessments`. Frozen, co-signed phase entry criteria set (OF-10).

use super::{Date, DateTimeWithTimeZone};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// One row of `phase_entry_assessments`.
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
    /// Target phase (`initiating`, `planning`, `executing`, `controlling`, `closing`).
    pub target_phase: String,
    /// Monotonically increasing version per `(plan_pid, target_phase)`.
    pub version: i32,
    /// Previous version UUID if this assessment superseded an earlier published version.
    pub supersedes_pid: Option<Uuid>,
    /// Lifecycle state: `draft`, `published`, or `superseded`.
    pub status: String,
    /// Comma-separated co-signing roles frozen at publish time.
    pub required_roles: Option<String>,
    /// Calendar days after entering `target_phase` until the follow-up review is due.
    pub follow_up_days: i32,
    /// Deployment date when criteria were published and frozen.
    pub published_on: Option<Date>,
    /// Subject who created the draft.
    pub created_by: Option<String>,
    /// Subject who published the assessment.
    pub published_by: Option<String>,
}
