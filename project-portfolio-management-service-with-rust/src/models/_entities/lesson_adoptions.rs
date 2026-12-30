//! Row — `lesson_adoptions` (OF-15). A plan's recorded response (`adopted`, `adapted`, or
//! `not_suitable_because`) to another plan's lesson.

#![expect(missing_docs)]

use super::DateTimeWithTimeZone;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, sqlx::FromRow)]
pub struct Model {
    pub id: i64,
    pub pid: Uuid,
    pub plan_pid: Uuid,
    pub lesson_pid: Uuid,
    pub outcome: String,
    pub note: Option<String>,
    pub recorded_by: Option<String>,
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
}
