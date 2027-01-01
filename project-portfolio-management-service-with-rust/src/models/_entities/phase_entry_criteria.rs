//! Row — `phase_entry_criteria`. Individual frozen entry criterion on a phase entry assessment (OF-10).

use super::{Date, DateTimeWithTimeZone};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// One row of `phase_entry_criteria`.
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
    /// Parent `phase_entry_assessments.pid`.
    pub assessment_pid: Uuid,
    /// 1-based ordinal position within the assessment.
    pub position: i32,
    /// Entry criterion statement (frozen once published).
    pub criterion: String,
    /// Whether the criterion is met (`None` = unmarked).
    pub met: Option<bool>,
    /// Optional evidence supporting the mark.
    pub evidence: Option<String>,
    /// Subject who last marked the criterion.
    pub marked_by: Option<String>,
    /// Deployment date when the criterion was last marked.
    pub marked_on: Option<Date>,
}
