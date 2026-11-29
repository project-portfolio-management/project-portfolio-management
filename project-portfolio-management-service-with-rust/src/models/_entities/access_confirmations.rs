//! Row — `access_confirmations`. A named reviewer looked at a standing grant and kept it. Append-only.

#![expect(missing_docs)]

use super::{Date, DateTimeWithTimeZone};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, sqlx::FromRow)]
pub struct Model {
    pub id: i64,
    pub pid: Uuid,
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
    pub plan_pid: Uuid,
    pub person_ref: String,
    pub access: String,
    pub confirmed_on: Date,
    pub confirmed_by: String,
    pub note: Option<String>,
}
