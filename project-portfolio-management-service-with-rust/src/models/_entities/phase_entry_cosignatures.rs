//! Row — `phase_entry_cosignatures`. Append-only role co-signature bound to an evidence digest (OF-10).

use super::{Date, DateTimeWithTimeZone};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// One row of `phase_entry_cosignatures`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, sqlx::FromRow)]
pub struct Model {
    /// When the row was created.
    pub created_at: DateTimeWithTimeZone,
    /// When the row was last updated.
    pub updated_at: DateTimeWithTimeZone,
    /// Surrogate primary key.
    pub id: i64,
    /// Public UUID.
    pub pid: Uuid,
    /// Parent `phase_entry_assessments.pid`.
    pub assessment_pid: Uuid,
    /// Co-signing role token.
    pub role: String,
    /// SHA-256 hex digest of the criteria marks and evidence attested to.
    pub evidence_digest: String,
    /// Subject who co-signed.
    pub signed_by: Option<String>,
    /// Deployment date when co-signed.
    pub signed_on: Date,
}
