//! Row — `consultations`. Consultation record on a plan (OF-11).

#![expect(missing_docs)]

use super::{DateTimeWithTimeZone, Json};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, sqlx::FromRow)]
pub struct Model {
    pub id: i64,
    pub pid: Uuid,
    pub plan_pid: Uuid,
    pub question: String,
    pub groups: Json,
    pub status: String,
    pub opened_by: Option<String>,
    pub closed_by: Option<String>,
    pub closed_at: Option<DateTimeWithTimeZone>,
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
}
