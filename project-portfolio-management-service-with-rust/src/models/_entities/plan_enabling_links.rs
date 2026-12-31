//! Row — `plan_enabling_links`. An `enables` link from an enabling plan to a
//! parent plan, recording the parent's content version when written (OF-7b).

#![expect(missing_docs)]

use super::DateTimeWithTimeZone;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, sqlx::FromRow)]
pub struct Model {
    pub id: i64,
    pub pid: Uuid,
    pub enabling_plan_pid: Uuid,
    pub parent_plan_pid: Uuid,
    pub parent_version: String,
    pub note: Option<String>,
    pub created_by: Option<String>,
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
}
