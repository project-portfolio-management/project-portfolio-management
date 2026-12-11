//! Row — `bulk_job_rows`. What an import job did with one source row (AU-88, spec `bulk-import-export.md` §5.2),
//! written in the transaction that did it. `UNIQUE (job_pid, row_number)`: a row is recorded once, so a job that
//! starts again skips it. `row_errors` holds the row's error records, which never carry a source value.

#![expect(missing_docs)]

use super::{DateTimeWithTimeZone, Json};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, sqlx::FromRow)]
pub struct Model {
    pub id: i64,
    pub created_at: DateTimeWithTimeZone,
    pub job_pid: Uuid,
    pub row_number: i32,
    pub outcome: String,
    pub plan_pid: Option<Uuid>,
    pub row_errors: Json,
}
