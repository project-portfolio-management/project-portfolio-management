//! CLI tasks (extension point).

/// `deployment_export` — the whole deployment in documented formats, for a customer who leaves (SA-10).
pub mod deployment_export;

/// `deployment_rename` — rename this database's stored deployment identity (SA-21, SA-R13 rule 5).
pub mod deployment_rename;

/// `dhcw_roadmaps_apply` — write the DHCW roadmap spreadsheet onto existing Product plans, unpublished (RE-5).
pub mod dhcw_roadmaps_apply;

/// `dhcw_roadmaps_dry_run` — what the DHCW roadmap spreadsheet would become, writing nothing (RE-5).
pub mod dhcw_roadmaps_dry_run;

/// `director_pack_schedule` — draft the monthly director packs that are due.
pub mod director_pack_schedule;

/// `exceptions_digest` — send the weekly portfolio-exceptions digest.
pub mod exceptions_digest;

/// `exception_breaches` — notify breached delivery exceptions.
pub mod exception_breaches;

/// `outbox_erase` — blank the payload of a record's outbox events that hold some text (OA-10).
pub mod outbox_erase;

/// `outbox_retry_failed` — send the event outbox's failed rows again.
pub mod outbox_retry_failed;

/// `reconcile_approvals` — apply approval decisions that never reached what they decide (AU-22).
pub mod reconcile_approvals;

/// `retention_purge` — delete records past their retention period.
pub mod retention_purge;

/// `search_reindex` — rebuild the full-text index from the database.
pub mod search;

/// `tolerance_escalations` — escalate red tolerances nobody has escalated.
pub mod tolerance_escalations;
