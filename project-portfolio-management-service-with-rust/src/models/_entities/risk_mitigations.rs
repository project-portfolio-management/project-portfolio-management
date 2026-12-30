//! Row — `risk_mitigations`. One mitigation action row on a risk (OF-3c):
//! owner, due date, state (`open`, `in_progress`, `done`, `cancelled`), and
//! optional target exposure score (1–25).

#![expect(missing_docs)]

use super::DateTimeWithTimeZone;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, sqlx::FromRow)]
pub struct Model {
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
    pub id: i64,
    pub pid: Uuid,
    pub plan_pid: Uuid,
    pub risk_pid: Uuid,
    pub title: String,
    pub owner_ref: Option<String>,
    pub due_date: Option<crate::datetime::Date>,
    pub state: String,
    pub target_score: Option<i32>,
    pub completed_at: Option<DateTimeWithTimeZone>,
    pub deleted_at: Option<DateTimeWithTimeZone>,
}
