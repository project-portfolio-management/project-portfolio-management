//! Phase entry criteria and post-transition follow-up reviews (OF-10).
//!
//! Extends EX-6's frozen, co-signed criteria from cutovers to entry into a project phase
//! (`initiating`, `planning`, `executing`, `controlling`, `closing`), and schedules a follow-up
//! review when the plan transitions into that phase.
//!
//! **Finding only (OF-10 / FR-30).** Phase never gates an operational write and never refuses a
//! phase transition: unmet criteria, missing or stale co-signatures, and overdue follow-up
//! reviews are reported as readiness findings.

use crate::cutover;
use crate::validation::too_long;

/// Default calendar days after a phase transition until its follow-up review is due.
pub const DEFAULT_FOLLOW_UP_DAYS: i32 = 30;
/// Maximum allowed follow-up review window in calendar days.
pub const MAX_FOLLOW_UP_DAYS: i32 = 365;
/// Maximum criteria per phase entry assessment.
pub const MAX_CRITERIA: usize = 50;
/// Maximum length of a single criterion text.
pub const MAX_CRITERION_LEN: usize = 500;
/// Maximum length of evidence or review findings text.
pub const MAX_TEXT_LEN: usize = 2_000;

/// Valid target phases in lifecycle order.
pub const PHASES: [&str; 5] = [
    "initiating",
    "planning",
    "executing",
    "controlling",
    "closing",
];

/// Environment variable overriding the default co-signing roles for phase entry criteria.
/// Falls back to `PROJECT_PORTFOLIO_MANAGEMENT_CUTOVER_COSIGNERS`, then the EX-6 default roles.
pub const COSIGNERS_ENV: &str = "PROJECT_PORTFOLIO_MANAGEMENT_PHASE_ENTRY_COSIGNERS";

/// Co-signing roles configured for phase entry criteria.
#[must_use]
pub fn required_roles() -> Vec<String> {
    roles_from(
        std::env::var(COSIGNERS_ENV).ok().as_deref(),
        std::env::var("PROJECT_PORTFOLIO_MANAGEMENT_CUTOVER_COSIGNERS")
            .ok()
            .as_deref(),
    )
}

/// Pure helper for [`required_roles`].
#[must_use]
pub fn roles_from(phase_env: Option<&str>, cutover_env: Option<&str>) -> Vec<String> {
    match phase_env.map(str::trim).filter(|s| !s.is_empty()) {
        Some(v) => cutover::parse_roles(v),
        None => cutover::roles_from(cutover_env),
    }
}

/// Validate a `follow_up_days` value (defaults to [`DEFAULT_FOLLOW_UP_DAYS`] when absent).
///
/// # Errors
///
/// When `follow_up_days` is outside `1..=365`.
pub fn validate_follow_up_days(days: Option<i32>) -> Result<i32, String> {
    let d = days.unwrap_or(DEFAULT_FOLLOW_UP_DAYS);
    if !(1..=MAX_FOLLOW_UP_DAYS).contains(&d) {
        return Err(format!(
            "follow_up_days must be between 1 and {MAX_FOLLOW_UP_DAYS} calendar days"
        ));
    }
    Ok(d)
}

/// Validate and trim a non-empty criteria list for a phase entry assessment.
///
/// # Errors
///
/// When the list is empty, exceeds [`MAX_CRITERIA`], or contains a blank or overlong item.
pub fn validate_criteria(raw: &[String]) -> Result<Vec<String>, String> {
    if raw.is_empty() {
        return Err("at least one entry criterion is required".to_string());
    }
    if raw.len() > MAX_CRITERIA {
        return Err(format!(
            "at most {MAX_CRITERIA} entry criteria per assessment"
        ));
    }
    let mut out = Vec::with_capacity(raw.len());
    for (i, item) in raw.iter().enumerate() {
        let trimmed = item.trim();
        if trimmed.is_empty() {
            return Err(format!("criterion {} cannot be blank", i + 1));
        }
        if too_long(trimmed, MAX_CRITERION_LEN) {
            return Err(format!(
                "criterion {} exceeds {MAX_CRITERION_LEN} characters",
                i + 1
            ));
        }
        out.push(trimmed.to_string());
    }
    Ok(out)
}

/// Validate optional evidence text on a criterion mark.
///
/// # Errors
///
/// When the trimmed text exceeds [`MAX_TEXT_LEN`].
pub fn validate_evidence(raw: Option<&str>) -> Result<Option<String>, String> {
    let Some(s) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    if too_long(s, MAX_TEXT_LEN) {
        return Err(format!("evidence exceeds {MAX_TEXT_LEN} characters"));
    }
    Ok(Some(s.to_string()))
}

/// Validate required findings text when completing a post-transition follow-up review.
///
/// # Errors
///
/// When blank or exceeding [`MAX_TEXT_LEN`].
pub fn validate_findings(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("findings are required to complete a follow-up review".to_string());
    }
    if too_long(trimmed, MAX_TEXT_LEN) {
        return Err(format!("findings exceed {MAX_TEXT_LEN} characters"));
    }
    Ok(trimmed.to_string())
}

/// Ordinal index of a phase token (`0..5`), or `None` if unrecognized.
#[must_use]
pub fn phase_index(phase: &str) -> Option<usize> {
    PHASES.iter().position(|p| *p == phase)
}

/// Whether a plan currently in `current_phase` has already entered or passed `target_phase`.
#[must_use]
pub fn has_entered_phase(current_phase: Option<&str>, target_phase: &str) -> bool {
    let (Some(cur), Some(tgt)) = (
        current_phase.and_then(phase_index),
        phase_index(target_phase),
    ) else {
        return false;
    };
    cur >= tgt
}

/// Compute readiness findings for a phase entry assessment using EX-6's evidence digest and
/// co-signature freshness rules.
///
/// Returns `(problems, current_signers, stale_signers)`. An empty `problems` list means the
/// assessment is ready for entry.
#[must_use]
pub fn readiness_findings(
    status: &str,
    criteria: &[(i32, Option<bool>, Option<&str>)],
    required_roles_stored: Option<&str>,
    signatures: &[(String, Option<String>)],
) -> (Vec<String>, Vec<String>, Vec<String>) {
    let digest = cutover::evidence_digest(criteria);
    let required = match required_roles_stored {
        Some(s) => cutover::frozen_roles(Some(s)),
        None => required_roles(),
    };
    let (ok, stale) = cutover::current_and_stale(signatures, &digest);
    let marks: Vec<Option<bool>> = criteria.iter().map(|(_, met, _)| *met).collect();
    let mut problems = Vec::new();
    if status == "draft" {
        problems.push("criteria are still a draft (not published)".to_string());
    }
    problems.extend(cutover::go_problems(&marks, &required, &ok));
    let stale_required: Vec<&str> = stale
        .iter()
        .filter(|r| required.contains(r))
        .map(String::as_str)
        .collect();
    if !stale_required.is_empty() {
        problems.push(format!(
            "co-signatures out of date, the evidence changed since: {}",
            stale_required.join(", ")
        ));
    }
    (problems, ok, stale)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roles_precedence_prefers_phase_entry_then_cutover_then_default() {
        assert_eq!(
            roles_from(Some("sponsor, qa_lead"), Some("other")),
            vec!["sponsor", "qa_lead"]
        );
        assert_eq!(roles_from(Some("  "), Some("ops_lead")), vec!["ops_lead"]);
        assert_eq!(
            roles_from(None, None),
            vec!["accountable_professional_lead", "delivery_organization"]
        );
    }

    #[test]
    fn follow_up_days_defaults_and_bounds() {
        assert_eq!(validate_follow_up_days(None), Ok(30));
        assert_eq!(validate_follow_up_days(Some(1)), Ok(1));
        assert_eq!(validate_follow_up_days(Some(365)), Ok(365));
        assert!(validate_follow_up_days(Some(0)).is_err());
        assert!(validate_follow_up_days(Some(366)).is_err());
    }

    #[test]
    fn criteria_and_text_validation() {
        assert!(validate_criteria(&[]).is_err());
        assert!(validate_criteria(&["   ".to_string()]).is_err());
        assert!(validate_criteria(&["x".repeat(MAX_CRITERION_LEN)]).is_ok());
        assert!(validate_criteria(&["x".repeat(MAX_CRITERION_LEN + 1)]).is_err());
        assert_eq!(
            validate_criteria(&vec!["ok".to_string(); MAX_CRITERIA])
                .expect("exact cap")
                .len(),
            MAX_CRITERIA
        );
        assert!(validate_criteria(&vec!["ok".to_string(); MAX_CRITERIA + 1]).is_err());
        assert_eq!(
            validate_criteria(&["  Funding signed off  ".to_string()]),
            Ok(vec!["Funding signed off".to_string()])
        );
        assert_eq!(validate_evidence(None), Ok(None));
        assert_eq!(validate_evidence(Some("  ")), Ok(None));
        assert_eq!(validate_evidence(Some(" ok ")), Ok(Some("ok".to_string())));
        assert!(validate_evidence(Some(&"a".repeat(MAX_TEXT_LEN))).is_ok());
        assert!(validate_evidence(Some(&"a".repeat(MAX_TEXT_LEN + 1))).is_err());
        assert!(validate_findings("  ").is_err());
        assert!(validate_findings(&"a".repeat(MAX_TEXT_LEN)).is_ok());
        assert!(validate_findings(&"a".repeat(MAX_TEXT_LEN + 1)).is_err());
        assert_eq!(
            validate_findings("  All on track "),
            Ok("All on track".to_string())
        );
    }

    #[test]
    fn phase_entry_order_and_readiness_findings() {
        assert!(!has_entered_phase(None, "executing"));
        assert!(!has_entered_phase(Some("planning"), "executing"));
        assert!(has_entered_phase(Some("executing"), "executing"));
        assert!(has_entered_phase(Some("closing"), "executing"));
        assert!(!has_entered_phase(Some("unknown"), "executing"));

        let criteria = vec![(1, Some(true), Some("Signed paper"))];
        let digest = cutover::evidence_digest(&criteria);
        let (draft_problems, _, _) = readiness_findings("draft", &criteria, Some("lead"), &[]);
        assert!(draft_problems.iter().any(|p| p.contains("draft")));

        let (ready_problems, ok, stale) = readiness_findings(
            "published",
            &criteria,
            Some("lead"),
            &[("lead".to_string(), Some(digest))],
        );
        assert!(ready_problems.is_empty(), "{ready_problems:?}");
        assert_eq!(ok, vec!["lead"]);
        assert!(stale.is_empty());

        let (stale_problems, ok2, stale2) = readiness_findings(
            "published",
            &criteria,
            Some("lead"),
            &[("lead".to_string(), Some("old-digest".to_string()))],
        );
        assert!(ok2.is_empty());
        assert_eq!(stale2, vec!["lead"]);
        assert!(stale_problems.iter().any(|p| p.contains("out of date")));

        // None falls back to configured/default required roles.
        let (default_problems, _, _) = readiness_findings("published", &criteria, None, &[]);
        assert!(
            default_problems
                .iter()
                .any(|p| p.contains("accountable_professional_lead")),
            "{default_problems:?}"
        );
    }
}
