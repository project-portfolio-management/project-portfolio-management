//! Row — `stop_checklists`. Stop checklist attached to a DP-5 stop decision (OF-9).

#![expect(missing_docs)]

use super::{DateTimeWithTimeZone, Json};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, sqlx::FromRow)]
pub struct Model {
    pub id: i64,
    pub pid: Uuid,
    pub plan_pid: Uuid,
    pub decision_pid: Uuid,
    pub status: String,
    pub notify_list: Json,
    pub thanks_note: Option<String>,
    pub thanks_recorded_at: Option<DateTimeWithTimeZone>,
    pub lessons_reviewed: bool,
    pub workforce_hold_ref: Option<String>,
    pub opened_by: Option<String>,
    pub completed_by: Option<String>,
    pub completed_at: Option<DateTimeWithTimeZone>,
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
}
