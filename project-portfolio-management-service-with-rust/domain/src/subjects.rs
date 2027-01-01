//! Data-subject requests (RG-6): everything held about one person reference, and its replacement by
//! a pseudonym. The pure parts, unit-tested; the SQL runner is in `project_portfolio_management::controllers::subjects`.
//!
//! **Policy: the deployment chooses (WW-1.8), pseudonymise by default.** [`ErasurePolicy::Pseudonymise`]
//! replaces the reference with a stable pseudonym: the audit trail keeps showing that one (unnamed)
//! person did these things, and the link to the person is gone (plan §62 question 2 recommended it).
//! [`ErasurePolicy::Delete`] deletes the rows that exist only for the person ([`OWN_ROWS`]: their
//! preferences, tokens, saved views, notifications and the like) and replaces every other reference,
//! the audit trail's included, with a random reference that nothing can recompute, so even records of
//! the same person are no longer known to be one person's. Shared records (a task, a risk, an audit
//! row) are never deleted under either policy: they are other people's evidence too. The policy is
//! `PROJECT_PORTFOLIO_MANAGEMENT_ERASURE_POLICY`; which one a law requires is for the deployment's
//! data-protection officer, and this code takes no position on it.
//!
//! **What this does not find:** a name or an e-mail address typed into free text (a title, a comment,
//! a document), the content of uploaded files, a reference in JSON that is not in [`DOCUMENTS`] (the `snapshot` of an audit row), the `actor` inside an
//! outbox event's `payload` (`axa_outbox_payloads`, kept with no end date as the record of what was disclosed; owner
//! decision, 9 November 2026), the operator in an outbox attempt's `by`, and backups.
//! Those need a human search and the retention schedule.

use sha2::{Digest, Sha256};
use uuid::Uuid;

/// Whether `name` is a plain SQL identifier (lower-case letters, digits, `_`), as every table and
/// column in [`COLUMNS`] is. The only names written into the subjects SQL are these (CQ-12).
#[must_use]
pub fn is_plain_identifier(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with(|c: char| c.is_ascii_digit())
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// Every `(table, column)` that holds a **person reference** (a token subject, or a
/// `person:`/`worker:` reference). A test keeps this in step with
/// `governance/personal-data-inventory.csv`.
pub const COLUMNS: &[(&str, &str)] = &[
    ("access_records", "person_ref"),
    ("access_records", "recorded_by"),
    ("access_confirmations", "person_ref"),
    ("access_confirmations", "confirmed_by"),
    ("allocations", "person_ref"),
    ("announcements", "author_ref"),
    ("approval_requests", "approver_ref"),
    ("approval_requests", "decided_by"),
    ("approval_requests", "requested_by"),
    ("artifacts", "created_by"),
    ("attachments", "uploaded_by"),
    ("audit_logs", "actor"),
    ("bulk_jobs", "cancelled_by"),
    ("bulk_jobs", "requested_by"),
    ("business_case_targets", "approved_by_ref"),
    ("canvas_items", "owner_ref"),
    ("ceremonies", "facilitator_ref"),
    ("comment_edits", "edited_by"),
    ("comments", "author_sub"),
    ("components", "lead_ref"),
    ("control_actions", "owner_ref"),
    ("controlled_documents", "created_by"),
    ("controls", "owner_ref"),
    ("cost_rate_tables", "person_ref"),
    ("cost_rates", "created_by"),
    ("document_versions", "created_by"),
    ("feed_tokens", "sub"),
    ("gate_reviews", "approver_ref"),
    ("guest_grants", "granted_by"),
    ("guest_grants", "guest_sub"),
    ("key_result_check_ins", "actor"),
    ("key_results", "owner_ref"),
    ("kpi_readings", "actor"),
    ("kpis", "owner_ref"),
    ("merge_records", "actor"),
    ("milestone_slips", "actor"),
    ("non_working_periods", "person_ref"),
    ("notification_prefs", "sub"),
    ("notification_sinks", "sub"),
    ("notifications", "recipient_ref"),
    ("onboarding_cases", "created_by"),
    ("onboarding_cases", "subject_ref"),
    ("onboarding_items", "owner_ref"),
    ("onboarding_items", "resolved_by"),
    ("person_availabilities", "person_ref"),
    ("phase_transitions", "actor"),
    ("plan_links", "created_by"),
    ("frameworks", "created_by"),
    ("plan_frameworks", "set_by"),
    ("plan_tolerances", "set_by"),
    ("scoring_inputs", "set_by"),
    ("axa_idempotency", "caller"),
    ("lessons", "recorded_by"),
    ("meetings", "created_by"),
    ("meetings", "held_by"),
    ("plan_status_cadences", "set_by"),
    ("status_updates", "posted_by"),
    ("escalations", "raised_by"),
    ("escalations", "owner_ref"),
    ("escalation_events", "actor"),
    ("plan_templates", "created_by"),
    ("planned_slots", "sub"),
    ("process_execution_logs", "actor"),
    ("process_executions", "started_by"),
    ("process_versions", "created_by"),
    ("processes", "created_by"),
    ("proposals", "sponsor_ref"),
    ("raci_assignments", "person_ref"),
    ("reactions", "sub"),
    ("report_schedules", "owner"),
    ("resource_roles", "person_ref"),
    ("review_queue_items", "resolved_by"),
    ("reviews", "invited_by"),
    ("reviews", "reviewer_ref"),
    ("risks", "owner_ref"),
    ("saved_views", "sub"),
    ("schedule_baselines", "created_by"),
    ("scheduled_actions", "created_by"),
    ("task_transitions", "actor_ref"),
    ("task_transitions", "assignee_ref"),
    ("tasks", "assignee_ref"),
    ("time_entries", "actor_ref"),
    ("time_entry_costs", "person_ref"),
    ("timesheet_weeks", "decided_by"),
    ("timesheet_weeks", "person_ref"),
    ("value_points", "actor"),
    ("watchers", "sub"),
    ("plan_handling_marks", "set_by"),
    ("delivery_confidence_assessments", "assessor"),
    ("delivery_exceptions", "opened_by"),
    ("delivery_exceptions", "decided_by"),
    ("delivery_exceptions", "owner_ref"),
    ("strategic_aims", "marked_by"),
    ("planned_gates", "set_by"),
    ("funding_sources", "created_by"),
    ("programme_buffers", "declared_by"),
    ("funding_allocations", "created_by"),
    ("cost_code_maps", "created_by"),
    ("escalation_levels", "set_by"),
    ("criterion_evidence", "recorded_by"),
    ("cutover_decisions", "decided_by"),
    ("cutover_criteria", "marked_by"),
    ("cutover_cosignatures", "signed_by"),
    ("phase_entry_assessments", "created_by"),
    ("phase_entry_assessments", "published_by"),
    ("phase_entry_criteria", "marked_by"),
    ("phase_entry_cosignatures", "signed_by"),
    ("phase_entry_reviews", "reviewed_by"),
    ("risk_scores", "actor"),
    ("deployment_moves", "requested_by"),
    ("deployment_moves", "decided_by"),
    ("deployment_moves", "approver_ref"),
    ("start_overrides", "decided_by"),
    ("email_deliveries", "recipient"),
    ("programme_triages", "decided_by"),
    ("threshold_decisions", "decided_by"),
    ("key_person_entries", "subject"),
    ("key_person_entries", "successor_ref"),
    ("contingent_workers", "person_ref"),
    ("milestone_signoffs", "signed_by"),
    ("buffer_recovery_actions", "owner_ref"),
    ("benefit_validations", "validator"),
    ("capacity_commitments", "updated_by"),
    ("director_packs", "reviewed_by"),
    ("director_pack_schedules", "created_by"),
    ("director_pack_subscriptions", "person_ref"),
    ("programme_status_decisions", "decided_by"),
    ("director_packs", "drafted_by"),
    ("director_packs", "issued_by"),
    ("change_requests", "requested_by"),
    ("change_requests", "approver_ref"),
    ("change_requests", "decided_by"),
    ("break_glass_grants", "sub"),
    ("break_glass_grants", "notify_ref"),
    ("break_glass_grants", "revoked_by"),
    ("issues", "owner_ref"),
    ("issues", "raised_by"),
    ("plan_role_members", "person_ref"),
    ("plan_role_members", "added_by"),
    ("framework_versions", "created_by"),
];

/// The `(table, column)` pairs whose rows exist only for the person they name: under
/// [`ErasurePolicy::Delete`] those rows are deleted rather than re-pointed. Each is also in [`COLUMNS`]
/// (a test checks), and no table refers to these rows by a foreign key.
pub const OWN_ROWS: &[(&str, &str)] = &[
    ("director_pack_subscriptions", "person_ref"),
    ("feed_tokens", "sub"),
    ("notification_prefs", "sub"),
    ("notification_sinks", "sub"),
    ("notifications", "recipient_ref"),
    ("plan_role_members", "person_ref"),
    ("planned_slots", "sub"),
    ("reactions", "sub"),
    ("saved_views", "sub"),
    ("watchers", "sub"),
];

/// The deployment setting that chooses the erasure policy (WW-1.8).
pub const POLICY_ENV: &str = "PROJECT_PORTFOLIO_MANAGEMENT_ERASURE_POLICY";

/// What an erasure does to a person's references (WW-1.8). See the module documentation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErasurePolicy {
    /// Replace every reference with a stable pseudonym (the default).
    Pseudonymise,
    /// Delete the person's own rows and replace every other reference with a random one.
    Delete,
}

impl ErasurePolicy {
    /// The policy's name, as the setting and the answer spell it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Pseudonymise => "pseudonymise",
            Self::Delete => "delete",
        }
    }
}

/// The policy from the setting's text: unset or blank is [`ErasurePolicy::Pseudonymise`].
///
/// # Errors
///
/// Any other value than `pseudonymise` or `delete` (in any case): an erasure must not run under a
/// policy nobody chose.
pub fn parse_policy(raw: Option<&str>) -> Result<ErasurePolicy, String> {
    match raw.map(|v| v.trim().to_ascii_lowercase()).as_deref() {
        None | Some("" | "pseudonymise" | "pseudonymize") => Ok(ErasurePolicy::Pseudonymise),
        Some("delete") => Ok(ErasurePolicy::Delete),
        Some(other) => Err(format!(
            "{POLICY_ENV} must be pseudonymise or delete (got {other:?})"
        )),
    }
}

/// The deployment's erasure policy ([`parse_policy`] of [`POLICY_ENV`]).
///
/// # Errors
///
/// As [`parse_policy`].
pub fn deployment_policy() -> Result<ErasurePolicy, String> {
    parse_policy(std::env::var(POLICY_ENV).ok().as_deref())
}

/// A random reference for [`ErasurePolicy::Delete`]: a version-8 UUID like a pseudonym (so it is
/// refused as a subject again), but from random bytes, so neither the salt nor the identifier can
/// recompute it.
#[must_use]
pub fn erasure_marker() -> Uuid {
    uuid::Builder::from_custom_bytes(*Uuid::new_v4().as_bytes()).into_uuid()
}

/// Identifier columns in the inventory that are **not** person references, with the reason.
pub const EXCLUDED: &[(&str, &str, &str)] = &[
    (
        "axa_outbox_attempts",
        "by",
        "the operator who released or erased an outgoing event, kept in a record whose tables refuse every change, so it can be neither pseudonymized nor erased; not searched either (a known gap)",
    ),
    (
        "email_deliveries",
        "subject_ref",
        "the pid of the record the email is about (a sink delivery), not a person",
    ),
    (
        "delivery_confidence_assessments",
        "value",
        "a point on a five-point scale",
    ),
    ("delivery_exceptions", "decide_by", "a date"),
    ("adoption_snapshots", "active_users", "a count"),
    ("adoption_snapshots", "target_users", "a count"),
    ("business_case_targets", "promised_by", "a date"),
    (
        "document_versions",
        "superseded_by",
        "a version id, not a person",
    ),
    ("hammock_links", "member_pid", "a plan id, not a person"),
    (
        "report_definitions",
        "group_by",
        "a grouping name, not a person",
    ),
    ("reviews", "reviewer_scope", "a scope label, not a person"),
    (
        "notification_sinks",
        "destination",
        "a contact address; listed in the export, removed by the person in their preferences",
    ),
];

/// Every `(table, column)` whose JSON can name a person somewhere inside (AU-120): searched by an export, and the
/// reference replaced by an erasure ([`mentions`], [`replace_mentions`]). A test compares this and
/// [`DOCUMENTS_EXCLUDED`] with the database, so a new JSON column is a decision.
pub const DOCUMENTS: &[(&str, &str)] = &[
    ("automation_runs", "detail"),
    ("automations", "actions"),
    ("bulk_jobs", "params"),
    ("change_requests", "edits"),
    ("custom_field_values", "value"),
    ("insight_snapshots", "body"),
    ("merge_records", "transferred"),
    ("onboarding_templates", "items"),
    ("plan_template_links", "baseline"),
    ("plan_templates", "snapshot"),
    ("process_versions", "steps"),
    ("report_definitions", "filters"),
    ("review_queue_items", "candidate"),
    ("review_queue_items", "matches"),
    ("saved_views", "filter"),
    ("scheduled_actions", "payload"),
    ("status_updates", "claims"),
];

/// The JSON columns not in [`DOCUMENTS`], and why.
pub const DOCUMENTS_EXCLUDED: &[(&str, &str, &str)] = &[
    (
        "plans",
        "data",
        "covered apart: the lead, with new integrity digests",
    ),
    (
        "plan_access_settings",
        "members",
        "covered apart: a list of people",
    ),
    (
        "audit_logs",
        "snapshot",
        "the record as it was; not searched (a known gap)",
    ),
    (
        "axa_idempotency",
        "headers",
        "headers of an answer, kept for a day",
    ),
    (
        "axa_outbox",
        "payload",
        "outgoing events, sent or waiting; not searched (a known gap)",
    ),
    (
        "axa_outbox_payloads",
        "payload",
        "outgoing events, sent or waiting; not searched (a known gap)",
    ),
    (
        "event_outbox",
        "payload",
        "outgoing events, sent or waiting; not searched (a known gap)",
    ),
    (
        "bulk_job_rows",
        "row_errors",
        "messages about a row; one can quote a wrong identifier, parent or language",
    ),
    (
        "escalation_events",
        "risk",
        "a risk's title, texts and scores",
    ),
    (
        "framework_versions",
        "body",
        "names roles and forums, not people",
    ),
    ("frameworks", "body", "names roles and forums, not people"),
    (
        "notification_sinks",
        "settings",
        "how to send; the rows are listed in the export",
    ),
    ("allocations", "skills_required", "skills"),
    ("custom_field_defs", "kinds", "kinds of plan"),
    ("custom_field_defs", "options", "the choices of a field"),
    ("ideas", "tags", "tags"),
    ("issue_types", "labels", "words in each language"),
    ("organization_roles", "labels", "words in each language"),
    ("organization_roles", "permissions", "permissions of a role"),
    ("organizations", "translations", "words in each language"),
    ("plan_modules", "modules", "names of modules"),
    ("plan_template_links", "task_map", "ids of tasks"),
    ("public_roadmap_items", "details", "published text"),
    ("public_roadmap_items", "tags", "tags"),
    (
        "public_roadmap_items",
        "translations",
        "words in each language",
    ),
    ("public_roadmaps", "translations", "words in each language"),
    ("report_definitions", "fields", "names of fields"),
    (
        "roadmap_categories",
        "translations",
        "words in each language",
    ),
    ("roadmap_families", "translations", "words in each language"),
    ("saved_views", "columns", "names of columns"),
    ("saved_views", "sort", "names of columns"),
    ("scenarios", "members", "ids of plans"),
    ("scenarios", "must_include", "ids of plans"),
    ("tasks", "contour_custom", "numbers"),
    ("work_calendars", "holidays", "dates and their names"),
    ("workflow_states", "field_rules", "names of fields"),
    ("workflow_states", "labels", "words in each language"),
    ("workflow_transitions", "roles", "names of roles"),
];

/// Whether `text`, under `key`, is one of `forms` (from [`forms`], in lower case). The bare id is one only under a key
/// that holds a reference: elsewhere it could be a word that happens to be the same.
fn is_mention(key: &str, text: &str, forms: &[String]) -> bool {
    let text = text.trim().to_lowercase();
    let reference = ["_ref", "_by", "_sub"].iter().any(|end| key.ends_with(end))
        || ["actor", "sub"].contains(&key);
    forms
        .iter()
        .position(|f| *f == text)
        .is_some_and(|at| at > 0 || reference)
}

/// Where a document names the person: the path of each place, and the object or list around it.
#[must_use]
pub fn mentions(
    document: &serde_json::Value,
    forms: &[String],
) -> Vec<(String, serde_json::Value)> {
    fn walk(
        (path, key): (&str, &str),
        (value, around): (&serde_json::Value, &serde_json::Value),
        forms: &[String],
        out: &mut Vec<(String, serde_json::Value)>,
    ) {
        let under = |name: &str| {
            if path.is_empty() {
                name.to_string()
            } else {
                format!("{path}.{name}")
            }
        };
        match value {
            serde_json::Value::String(text) if is_mention(key, text, forms) => {
                out.push((path.to_string(), around.clone()));
            }
            serde_json::Value::Array(items) => {
                for (i, item) in items.iter().enumerate() {
                    walk((&under(&i.to_string()), key), (item, value), forms, out);
                }
            }
            serde_json::Value::Object(fields) => {
                for (name, field) in fields {
                    walk((&under(name), name), (field, value), forms, out);
                }
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    walk(("", ""), (document, document), forms, &mut out);
    out
}

/// Replace every place [`mentions`] finds with what `with` makes of the form found there; whether there was one.
pub fn replace_mentions(
    document: &mut serde_json::Value,
    forms: &[String],
    with: &dyn Fn(&str) -> String,
) -> bool {
    fn walk(
        key: &str,
        value: &mut serde_json::Value,
        forms: &[String],
        with: &dyn Fn(&str) -> String,
    ) -> bool {
        match value {
            serde_json::Value::String(text) if is_mention(key, text, forms) => {
                *text = with(&text.trim().to_lowercase());
                true
            }
            serde_json::Value::Array(items) => items
                .iter_mut()
                .fold(false, |any, item| walk(key, item, forms, with) | any),
            serde_json::Value::Object(fields) => {
                fields.iter_mut().fold(false, |any, (name, field)| {
                    walk(name, field, forms, with) | any
                })
            }
            _ => false,
        }
    }
    walk("", document, forms, with)
}

/// The values a stored reference to this person can take: the bare identifier (a token subject, as
/// the audit trail and many `*_by` columns store it), and `person:<id>` / `worker:<id>`. Input may be
/// any of those forms. Empty for a blank input.
#[must_use]
pub fn forms(subject: &str) -> Vec<String> {
    let s = subject.trim();
    let id = s
        .strip_prefix("person:")
        .or_else(|| s.strip_prefix("worker:"))
        .unwrap_or(s)
        .trim();
    if id.is_empty() {
        return Vec::new();
    }
    vec![
        id.to_string(),
        format!("person:{id}"),
        format!("worker:{id}"),
    ]
}

/// The identifier inside any form of a reference.
#[must_use]
pub fn bare(subject: &str) -> String {
    forms(subject).into_iter().next().unwrap_or_default()
}

/// A stable pseudonym for a person: a UUID derived from SHA-256 of the salt and the bare identifier.
/// The same person always gets the same pseudonym, so records stay linked to each other. With an empty
/// salt, anyone who already knows the identifier can recompute it; set a secret salt to prevent that.
#[must_use]
pub fn pseudonym(subject: &str, salt: &str) -> Uuid {
    let mut hasher = Sha256::new();
    hasher.update(b"ppm-subject-pseudonym-v1\0");
    hasher.update(salt.as_bytes());
    hasher.update(b"\0");
    hasher.update(bare(subject).as_bytes());
    let digest = hasher.finalize();
    let mut bytes = [0_u8; 16];
    bytes.copy_from_slice(&digest[..16]);
    // A version-8 (custom) UUID, so it is recognisable and valid: the builder sets the version and variant bits.
    uuid::Builder::from_custom_bytes(bytes).into_uuid()
}

/// Whether a value is already a pseudonym this module produced (version 8, variant 1) in any form.
#[must_use]
pub fn is_pseudonym(value: &str) -> bool {
    Uuid::parse_str(&bare(value)).is_ok_and(|u| u.get_version_num() == 8)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// CQ-12: every name the subjects SQL is built from is a plain identifier, and the check
    /// refuses anything that could close a quote or start a second statement.
    #[test]
    fn every_listed_name_is_a_plain_identifier() {
        for (table, column) in COLUMNS {
            assert!(is_plain_identifier(table), "{table}");
            assert!(is_plain_identifier(column), "{column}");
        }
        for bad in ["", "a\"b", "a;drop", "A", "1a", "a b", "a-b"] {
            assert!(!is_plain_identifier(bad), "{bad}");
        }
    }

    #[test]
    fn every_form_of_a_reference_names_the_same_person() {
        let id = "3f2c6b7e-0000-4000-8000-00000000000a";
        let expected = vec![
            id.to_string(),
            format!("person:{id}"),
            format!("worker:{id}"),
        ];
        assert_eq!(forms(id), expected);
        assert_eq!(forms(&format!("person:{id}")), expected);
        assert_eq!(forms(&format!(" worker:{id} ")), expected);
        assert!(forms("  ").is_empty());
        assert!(forms("person:").is_empty());
    }

    #[test]
    fn the_pseudonym_is_stable_distinct_and_salted() {
        let a = pseudonym("person:ada", "");
        assert_eq!(a, pseudonym("ada", ""));
        assert_eq!(a, pseudonym("worker:ada", ""));
        assert_ne!(a, pseudonym("bob", ""));
        assert_ne!(a, pseudonym("ada", "secret"));
        assert_eq!(a.get_version_num(), 8);
        assert!(is_pseudonym(&a.to_string()));
        assert!(is_pseudonym(&format!("person:{a}")));
        assert!(!is_pseudonym("3f2c6b7e-0000-4000-8000-00000000000a"));
    }

    /// WW-1.8: the deployment chooses the policy; unset is pseudonymise; a typo is refused.
    #[test]
    fn the_erasure_policy_is_a_setting() {
        assert_eq!(parse_policy(None), Ok(ErasurePolicy::Pseudonymise));
        assert_eq!(parse_policy(Some(" ")), Ok(ErasurePolicy::Pseudonymise));
        assert_eq!(
            parse_policy(Some("Pseudonymize")),
            Ok(ErasurePolicy::Pseudonymise)
        );
        assert_eq!(parse_policy(Some(" DELETE ")), Ok(ErasurePolicy::Delete));
        let e = parse_policy(Some("purge")).unwrap_err();
        assert!(e.contains(POLICY_ENV), "{e}");
        assert_eq!(ErasurePolicy::Delete.name(), "delete");
    }

    #[test]
    fn the_erasure_marker_is_random_and_refused_as_a_subject() {
        let (a, b) = (erasure_marker(), erasure_marker());
        assert_ne!(a, b);
        assert!(is_pseudonym(&a.to_string()));
        assert!(is_pseudonym(&format!("person:{b}")));
    }

    #[test]
    fn a_persons_own_rows_are_listed_columns() {
        for pair in OWN_ROWS {
            assert!(COLUMNS.contains(pair), "{pair:?} is not in COLUMNS");
        }
        // The audit trail and shared work records are never among the rows deleted.
        for shared in ["audit_logs", "tasks", "risks", "time_entries", "comments"] {
            assert!(!OWN_ROWS.iter().any(|(t, _)| *t == shared), "{shared}");
        }
    }

    #[test]
    fn the_column_list_has_no_duplicates_and_no_overlap_with_the_exclusions() {
        for (i, a) in COLUMNS.iter().enumerate() {
            assert!(!COLUMNS[i + 1..].contains(a), "{a:?} twice");
            assert!(
                !EXCLUDED.iter().any(|(t, c, _)| (*t, *c) == *a),
                "{a:?} is both included and excluded"
            );
        }
    }

    #[test]
    fn a_document_names_a_person_where_it_holds_a_reference() {
        use serde_json::json;
        let person: Vec<String> = forms("person:Ada")
            .iter()
            .map(|f| f.to_lowercase())
            .collect();
        let mut document = json!([
            { "action_kind": "assign", "action_value": { "assignee_ref": "person:ADA" } },
            { "title": "ada", "requested_by": "ada", "with": ["worker:ada", "person:adam"], "n": 1 },
        ]);
        let found = mentions(&document, &person);
        let places: Vec<&str> = found.iter().map(|(at, _)| at.as_str()).collect();
        assert_eq!(places.len(), 3, "{places:?}");
        for place in ["0.action_value.assignee_ref", "1.requested_by", "1.with.0"] {
            assert!(places.contains(&place), "{place}: {places:?}");
        }
        assert_eq!(found[0].1, json!({ "assignee_ref": "person:ADA" }));

        let with = |form: &str| form.replace("ada", "x");
        assert!(replace_mentions(&mut document, &person, &with));
        assert_eq!(
            document,
            json!([
                { "action_kind": "assign", "action_value": { "assignee_ref": "person:x" } },
                { "title": "ada", "requested_by": "x", "with": ["worker:x", "person:adam"], "n": 1 },
            ])
        );
        assert!(!replace_mentions(&mut document, &person, &with));
        // Named an even number of times, in a list and in fields: still a change.
        for mut twice in [
            serde_json::json!([person[1], person[1]]),
            serde_json::json!({ "owner_ref": person[1], "lead_ref": person[1] }),
        ] {
            assert!(replace_mentions(&mut twice, &person, &with), "{twice}");
            assert!(mentions(&twice, &person).is_empty(), "{twice}");
        }
        // A value that is a reference by itself, as a custom field holds one.
        assert_eq!(mentions(&json!("person:ada"), &person).len(), 1);
        assert!(mentions(&json!("ada"), &person).is_empty());
    }

    /// A pseudonym is stored in place of the person's id, so its value for a given subject and salt must never
    /// change; this one was taken from the code before its version and variant bits were set by `uuid::Builder`.
    #[test]
    fn a_pseudonym_is_stable_and_an_erasure_marker_is_a_random_version_8() {
        assert_eq!(
            pseudonym("person:ada", "salt-1").to_string(),
            "d78bec9d-6f7a-85f3-ba08-01536314006f"
        );
        let markers: Vec<Uuid> = (0..64).map(|_| erasure_marker()).collect();
        for m in &markers {
            assert_eq!(m.get_version_num(), 8, "{m}");
            assert_eq!(m.get_variant(), uuid::Variant::RFC4122, "{m}");
        }
        let distinct: std::collections::HashSet<&Uuid> = markers.iter().collect();
        assert_eq!(distinct.len(), markers.len(), "random, not derived");
    }
}
