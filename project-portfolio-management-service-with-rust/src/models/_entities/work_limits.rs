//! Row — `work_limits`. Optional limits on open objectives per period and open milestones per
//! plan (OF-5). Absence of a row means no limit.

#![expect(missing_docs)]

use super::DateTimeWithTimeZone;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, sqlx::FromRow)]
pub struct Model {
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
    pub id: i64,
    pub scope_kind: String,
    pub scope_key: String,
    pub max_open: i32,
    pub updated_by: Option<String>,
}
