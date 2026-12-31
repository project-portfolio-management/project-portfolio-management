//! Line of sight: enabling-plan alignment and end-to-end gap checks (OF-7b).
//!
//! Pure, DB-free rules for:
//! - evaluating a plan-to-plan `enables` link against its parent's approval status and current
//!   content version (`aligned`, `parent_not_approved`, `parent_changed_since`), and
//! - classifying every missing link along the chain objective -> plan -> milestone -> benefit ->
//!   effect check so gaps are always shown honestly as gaps (OF-P2).

use serde::Serialize;

/// Maximum length of an enabling link's optional `note`, in Unicode scalar values.
pub const MAX_NOTE_LEN: usize = 500;

/// Primary status of an `enables` link from an enabling plan to its parent plan (OF-7b).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ParentLinkStatus {
    /// Parent is approved and its version matches the one recorded when the link was written.
    Aligned,
    /// Parent has never passed an approved gate review (no `stage` and no approved gate review).
    ParentNotApproved,
    /// Parent is approved, but its content version has changed since this link was recorded.
    ParentChangedSince,
}

/// Evaluation of an `enables` link: its primary status plus every condition that applies so a
/// parent that is both unapproved and changed hides neither fact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ParentLinkCheck {
    /// Primary status (`aligned`, `parent_not_approved`, or `parent_changed_since`).
    pub status: ParentLinkStatus,
    /// All active warnings (`parent_not_approved` and/or `parent_changed_since`).
    pub flags: Vec<&'static str>,
}

/// Compute the stable version token of a plan for `plan_enabling_links.parent_version`.
/// Uses the plan's cryptographic `content_hash` when present, falling back to `updated_at`
/// microseconds for rows written before integrity hashing existed.
#[must_use]
pub fn plan_version_token(content_hash: Option<&str>, updated_at_micros: i64) -> String {
    match content_hash.map(str::trim).filter(|s| !s.is_empty()) {
        Some(h) => h.to_string(),
        None => format!("updated_at:{updated_at_micros}"),
    }
}

/// Evaluate whether an enabling link's parent is unapproved or has changed since the link was
/// written (or last refreshed).
#[must_use]
pub fn evaluate_parent_link(
    parent_approved: bool,
    recorded_version: &str,
    current_version: &str,
) -> ParentLinkCheck {
    let changed = recorded_version != current_version;
    let mut flags = Vec::new();
    if !parent_approved {
        flags.push("parent_not_approved");
    }
    if changed {
        flags.push("parent_changed_since");
    }
    let status = if !parent_approved {
        ParentLinkStatus::ParentNotApproved
    } else if changed {
        ParentLinkStatus::ParentChangedSince
    } else {
        ParentLinkStatus::Aligned
    };
    ParentLinkCheck { status, flags }
}

/// Validate an optional note on a plan enabling link (trimmed non-blank, capped at [`MAX_NOTE_LEN`]).
///
/// # Errors
/// Returns a validation message when the note is blank or exceeds [`MAX_NOTE_LEN`] characters.
pub fn validate_note(raw: Option<&str>) -> Result<Option<String>, String> {
    let Some(text) = raw else {
        return Ok(None);
    };
    let trimmed = text.trim();
    if trimmed.is_empty() || trimmed.chars().count() > MAX_NOTE_LEN {
        return Err(format!(
            "note must be non-blank and at most {MAX_NOTE_LEN} characters"
        ));
    }
    Ok(Some(trimmed.to_string()))
}

/// Gaps detected on one plan within an objective's line of sight (OF-7b).
#[must_use]
pub fn plan_chain_gaps(
    milestone_count: usize,
    benefit_count: usize,
    validated_benefit_count: usize,
    has_unapproved_parent: bool,
    has_changed_parent: bool,
    effect_checks_built: bool,
) -> Vec<&'static str> {
    let mut gaps = Vec::new();
    if milestone_count == 0 {
        gaps.push("no_milestones");
    }
    if benefit_count == 0 {
        gaps.push("no_benefits");
    } else if !effect_checks_built || validated_benefit_count == 0 {
        gaps.push("no_effect_check");
    }
    if has_unapproved_parent {
        gaps.push("parent_not_approved");
    }
    if has_changed_parent {
        gaps.push("parent_changed_since");
    }
    gaps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parent_link_distinguishes_aligned_unapproved_and_changed() {
        let aligned = evaluate_parent_link(true, "v1", "v1");
        assert_eq!(aligned.status, ParentLinkStatus::Aligned);
        assert!(aligned.flags.is_empty());

        let changed = evaluate_parent_link(true, "v1", "v2");
        assert_eq!(changed.status, ParentLinkStatus::ParentChangedSince);
        assert_eq!(changed.flags, vec!["parent_changed_since"]);

        let unapproved = evaluate_parent_link(false, "v1", "v1");
        assert_eq!(unapproved.status, ParentLinkStatus::ParentNotApproved);
        assert_eq!(unapproved.flags, vec!["parent_not_approved"]);

        let both = evaluate_parent_link(false, "v1", "v2");
        assert_eq!(both.status, ParentLinkStatus::ParentNotApproved);
        assert_eq!(
            both.flags,
            vec!["parent_not_approved", "parent_changed_since"]
        );
    }

    #[test]
    fn version_token_prefers_content_hash_with_timestamp_fallback() {
        assert_eq!(plan_version_token(Some("abc123"), 42), "abc123");
        assert_eq!(plan_version_token(Some("  "), 42), "updated_at:42");
        assert_eq!(plan_version_token(None, 99), "updated_at:99");
    }

    #[test]
    fn note_validation_trims_and_rejects_blank_or_overlong() {
        assert_eq!(validate_note(None), Ok(None));
        assert_eq!(
            validate_note(Some("  Shared auth platform  ")),
            Ok(Some("Shared auth platform".to_string()))
        );
        assert!(validate_note(Some("   ")).is_err());
        assert!(validate_note(Some(&"a".repeat(MAX_NOTE_LEN))).is_ok());
        assert!(validate_note(Some(&"a".repeat(MAX_NOTE_LEN + 1))).is_err());
    }

    #[test]
    fn plan_chain_gaps_reports_every_missing_piece() {
        assert_eq!(
            plan_chain_gaps(0, 0, 0, true, true, false),
            vec![
                "no_milestones",
                "no_benefits",
                "parent_not_approved",
                "parent_changed_since",
            ]
        );
        assert_eq!(
            plan_chain_gaps(2, 1, 1, false, false, false),
            vec!["no_effect_check"],
            "OF-2 effect checks not built yet stays an explicit gap"
        );
        assert!(plan_chain_gaps(2, 1, 1, false, false, true).is_empty());
        assert_eq!(
            plan_chain_gaps(1, 2, 0, false, true, true),
            vec!["no_effect_check", "parent_changed_since"]
        );
    }
}
