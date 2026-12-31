//! Row — `stop_checklist_dependants`. A waiting plan, gate or dependency recorded on a stop
//! checklist, answered `released`, `re_pointed`, or `closed` (OF-9).

#![expect(missing_docs)]

use super::DateTimeWithTimeZone;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, sqlx::FromRow)]
pub struct Model {
    pub id: i64,
    pub pid: Uuid,
    pub checklist_pid: Uuid,
    pub plan_pid: Uuid,
    pub dependant_kind: String,
    pub dependant_pid: Uuid,
    pub target_plan_pid: Uuid,
    pub label: String,
    pub answer: Option<String>,
    pub answer_note: Option<String>,
    pub answered_by: Option<String>,
    pub answered_at: Option<DateTimeWithTimeZone>,
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
}
