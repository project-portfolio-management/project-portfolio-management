//! Row — `meeting_papers`. Five-part decision paper attached to a meeting (OF-12).

use super::DateTimeWithTimeZone;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// One row of `meeting_papers`.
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
    /// Owning plan UUID.
    pub plan_pid: Uuid,
    /// Owning meeting UUID.
    pub meeting_pid: Uuid,
    /// Short paper title.
    pub title: String,
    /// Part 1: the decision wanted from the forum.
    pub decision_wanted: String,
    /// Part 2: the options considered.
    pub options: String,
    /// Part 3: the exposure (risks, costs, or operational impact).
    pub exposure: String,
    /// Part 4: confidence in the evidence (`low`, `medium`, `high`, or `not_stated`).
    pub evidence_confidence: String,
    /// Part 5: what happens if nothing is decided.
    pub if_nothing_decided: String,
    /// Optional linked plan record kind (`task`, `risk`, `issue`, `milestone`, `change_request`, `cutover_decision`).
    pub link_kind: Option<String>,
    /// Optional linked plan record UUID.
    pub link_pid: Option<Uuid>,
    /// Subject who submitted the paper.
    pub submitted_by: Option<String>,
}
