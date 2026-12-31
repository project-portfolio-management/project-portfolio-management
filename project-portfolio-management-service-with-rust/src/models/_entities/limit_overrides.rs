//! Row — `limit_overrides`. Recorded overrides of optional priority/deliverable limits (OF-5,
//! EX-8 shape). Append-only.

#![expect(missing_docs)]

use super::{Date, DateTimeWithTimeZone};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, sqlx::FromRow)]
pub struct Model {
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
    pub id: i64,
    pub pid: Uuid,
    pub limit_kind: String,
    pub scope_key: String,
    pub subject_pid: Uuid,
    pub plan_pid: Option<Uuid>,
    pub open_count: i32,
    pub max_open: i32,
    pub reason: String,
    pub decided_by: Option<String>,
    pub decided_on: Date,
}
