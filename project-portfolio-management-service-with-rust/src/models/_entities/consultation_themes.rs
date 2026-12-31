//! Row — `consultation_themes`. One theme raised in a consultation and how it was answered (OF-11).

#![expect(missing_docs)]

use super::DateTimeWithTimeZone;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, sqlx::FromRow)]
pub struct Model {
    pub id: i64,
    pub pid: Uuid,
    pub consultation_pid: Uuid,
    pub plan_pid: Uuid,
    pub theme: String,
    pub answer: Option<String>,
    pub answer_detail: Option<String>,
    pub answered_by: Option<String>,
    pub answered_at: Option<DateTimeWithTimeZone>,
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
}
