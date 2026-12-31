//! Consultation records on a plan: "what we heard, what we decided" (OF-11).
//!
//! Pure, DB-free rules:
//! - a consultation records the question, who was asked (by group), the themes raised, and for
//!   each theme an explicit answer (`changed`, `not_changed_because`, or `still_open`);
//! - closing a consultation while any theme is unanswered is refused;
//! - counts by group follow the small-group rules (FR-36 / `MIN_GROUP_PEOPLE`): any group with
//!   fewer than `min_group_people` people has its count withheld, and the overall total is
//!   withheld whenever any group is suppressed so subtraction cannot recover the small cell.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

/// Allowed answers for a theme raised in a consultation (OF-11).
pub const THEME_ANSWERS: &[&str] = &["changed", "not_changed_because", "still_open"];

/// Maximum length of a consultation question, in Unicode scalar values.
pub const MAX_QUESTION_LEN: usize = 1_000;

/// Maximum length of a group label, in Unicode scalar values.
pub const MAX_GROUP_NAME_LEN: usize = 200;

/// Maximum number of consulted groups per consultation.
pub const MAX_GROUPS: usize = 100;

/// Maximum length of a theme summary, in Unicode scalar values.
pub const MAX_THEME_LEN: usize = 500;

/// Maximum number of themes per consultation.
pub const MAX_THEMES: usize = 200;

/// Maximum length of an answer explanation (`detail`), in Unicode scalar values.
pub const MAX_DETAIL_LEN: usize = 2_000;

/// Stored count of how many people were asked in one group.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct GroupCountInput {
    /// Group label (for example a role, unit or stakeholder group — never a person's name).
    pub group: String,
    /// Number of people asked in this group (non-negative).
    pub asked_count: i32,
}

/// One group's count after applying FR-36 small-group suppression.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MaskedGroupCount {
    /// Group label.
    pub group: String,
    /// Count when `>= min_group_people`, or `None` when suppressed under FR-36.
    pub asked_count: Option<i32>,
    /// Whether the count was withheld because fewer than `min_group_people` people were asked.
    pub suppressed: bool,
}

/// FR-36 masked summary of all consulted groups.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MaskedGroupsSummary {
    /// Minimum group size enforced (from `PROJECT_PORTFOLIO_MANAGEMENT_MIN_GROUP_PEOPLE`).
    pub min_group_people: usize,
    /// Per-group counts with small groups withheld.
    pub groups: Vec<MaskedGroupCount>,
    /// Sum across all groups when **no** group was suppressed; `None` whenever any group was
    /// suppressed so subtraction cannot reconstruct a small cell.
    pub total_asked: Option<i64>,
    /// How many groups had their count withheld under FR-36.
    pub suppressed_groups: usize,
}

/// Validate a non-blank text field capped at `max_len` Unicode scalar values.
///
/// # Errors
/// Returns a validation message when the string is blank or longer than `max_len`.
pub fn validate_required_text(field: &str, raw: &str, max_len: usize) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.chars().count() > max_len {
        return Err(format!(
            "{field} is required (non-blank, at most {max_len} characters)"
        ));
    }
    Ok(trimmed.to_string())
}

/// Validate and normalize the list of consulted groups and their counts.
///
/// # Errors
/// Returns a validation message if there are more than [`MAX_GROUPS`] entries, a group label is
/// blank/over-long/repeated (ignoring case), or `asked_count` is negative.
pub fn validate_groups(groups: &[GroupCountInput]) -> Result<Vec<GroupCountInput>, String> {
    if groups.len() > MAX_GROUPS {
        return Err(format!("at most {MAX_GROUPS} groups per consultation"));
    }
    let mut seen: HashSet<String> = HashSet::with_capacity(groups.len());
    let mut out = Vec::with_capacity(groups.len());
    for g in groups {
        let name = validate_required_text("group", &g.group, MAX_GROUP_NAME_LEN)?;
        if g.asked_count < 0 {
            return Err("asked_count must be zero or greater".to_string());
        }
        if !seen.insert(name.to_lowercase()) {
            return Err(format!("duplicate group '{name}'"));
        }
        out.push(GroupCountInput {
            group: name,
            asked_count: g.asked_count,
        });
    }
    Ok(out)
}

/// Validate a theme answer (`changed`, `not_changed_because`, `still_open`) and optional detail.
/// `not_changed_because` requires a non-blank explanation in `detail`.
///
/// # Errors
/// Returns a validation message for an unknown answer, missing reason for `not_changed_because`,
/// or a blank/over-long `detail`.
pub fn validate_theme_answer(
    answer: &str,
    detail: Option<&str>,
) -> Result<(&'static str, Option<String>), String> {
    let Some(&clean_answer) = THEME_ANSWERS.iter().find(|&&a| a == answer) else {
        return Err(format!("answer must be one of {THEME_ANSWERS:?}"));
    };
    let clean_detail = match detail {
        None => None,
        Some(raw) => Some(validate_required_text("detail", raw, MAX_DETAIL_LEN)?),
    };
    if clean_answer == "not_changed_because" && clean_detail.is_none() {
        return Err("detail is required when answer is not_changed_because".to_string());
    }
    Ok((clean_answer, clean_detail))
}

/// Apply FR-36 small-group suppression to group counts.
///
/// The floor is clamped to at least 2 (never publishing a single-person group count, matching
/// `effort::min_group_people`). When `groups` is empty or any group is suppressed, `total_asked`
/// is `None` (OF-P2: unknown is never zero; subtraction cannot recover a suppressed cell).
#[must_use]
pub fn mask_groups(groups: &[GroupCountInput], min_group_people: usize) -> MaskedGroupsSummary {
    let floor = min_group_people.max(2);
    let mut masked = Vec::with_capacity(groups.len());
    let mut suppressed_groups = 0usize;
    let mut total: i64 = 0;
    for g in groups {
        let count_usize = usize::try_from(g.asked_count).unwrap_or(0);
        if count_usize < floor {
            suppressed_groups += 1;
            masked.push(MaskedGroupCount {
                group: g.group.clone(),
                asked_count: None,
                suppressed: true,
            });
        } else {
            total += i64::from(g.asked_count);
            masked.push(MaskedGroupCount {
                group: g.group.clone(),
                asked_count: Some(g.asked_count),
                suppressed: false,
            });
        }
    }
    MaskedGroupsSummary {
        min_group_people: floor,
        groups: masked,
        total_asked: (!groups.is_empty() && suppressed_groups == 0).then_some(total),
        suppressed_groups,
    }
}

/// Whether a consultation may close (OF-11): refused while any theme has no answer.
///
/// # Errors
/// Returns an explanation when `unanswered_themes > 0`.
pub fn check_can_close(unanswered_themes: usize) -> Result<(), String> {
    if unanswered_themes > 0 {
        return Err(format!(
            "cannot close consultation while {unanswered_themes} theme(s) remain unanswered"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_validation_checks_bounds_negatives_and_duplicates() {
        let ok = validate_groups(&[
            GroupCountInput {
                group: "  Clinicians  ".to_string(),
                asked_count: 12,
            },
            GroupCountInput {
                group: "Support".to_string(),
                asked_count: 0,
            },
        ])
        .expect("valid");
        assert_eq!(ok[0].group, "Clinicians");
        assert_eq!(ok[1].asked_count, 0);

        assert!(
            validate_groups(&[GroupCountInput {
                group: "   ".to_string(),
                asked_count: 5,
            }])
            .is_err()
        );
        assert!(
            validate_groups(&[GroupCountInput {
                group: "Team".to_string(),
                asked_count: -1,
            }])
            .is_err()
        );
        assert!(
            validate_groups(&[
                GroupCountInput {
                    group: "Ops".to_string(),
                    asked_count: 5,
                },
                GroupCountInput {
                    group: "ops".to_string(),
                    asked_count: 6,
                },
            ])
            .is_err()
        );
        let exact_max: Vec<GroupCountInput> = (0..MAX_GROUPS)
            .map(|i| GroupCountInput {
                group: format!("Group {i}"),
                asked_count: 5,
            })
            .collect();
        assert_eq!(
            validate_groups(&exact_max).expect("exact cap").len(),
            MAX_GROUPS
        );
        let too_many: Vec<GroupCountInput> = (0..=MAX_GROUPS)
            .map(|i| GroupCountInput {
                group: format!("Group {i}"),
                asked_count: 5,
            })
            .collect();
        assert!(validate_groups(&too_many).is_err());
    }

    #[test]
    fn theme_answer_requires_detail_for_not_changed_because() {
        assert_eq!(
            validate_theme_answer("changed", Some("  Added training  ")),
            Ok(("changed", Some("Added training".to_string())))
        );
        assert_eq!(
            validate_theme_answer("still_open", None),
            Ok(("still_open", None))
        );
        assert_eq!(
            validate_theme_answer("not_changed_because", Some("Statutory constraint")),
            Ok((
                "not_changed_because",
                Some("Statutory constraint".to_string())
            ))
        );
        assert!(validate_theme_answer("not_changed_because", None).is_err());
        assert!(validate_theme_answer("not_changed_because", Some("   ")).is_err());
        assert!(validate_theme_answer("ignored", None).is_err());
        assert!(validate_theme_answer("changed", Some(&"x".repeat(MAX_DETAIL_LEN))).is_ok());
        assert!(validate_theme_answer("changed", Some(&"x".repeat(MAX_DETAIL_LEN + 1))).is_err());
    }

    #[test]
    fn small_group_masking_withholds_small_cells_and_total() {
        let all_large = mask_groups(
            &[
                GroupCountInput {
                    group: "Nurses".to_string(),
                    asked_count: 10,
                },
                GroupCountInput {
                    group: "Admin".to_string(),
                    asked_count: 5,
                },
            ],
            5,
        );
        assert_eq!(all_large.suppressed_groups, 0);
        assert_eq!(all_large.total_asked, Some(15));
        assert_eq!(all_large.groups[0].asked_count, Some(10));
        assert!(!all_large.groups[1].suppressed);

        let mixed = mask_groups(
            &[
                GroupCountInput {
                    group: "Nurses".to_string(),
                    asked_count: 10,
                },
                GroupCountInput {
                    group: "Tiny team".to_string(),
                    asked_count: 4,
                },
            ],
            5,
        );
        assert_eq!(mixed.suppressed_groups, 1);
        assert_eq!(
            mixed.total_asked, None,
            "total withheld to prevent subtraction"
        );
        assert_eq!(mixed.groups[0].asked_count, Some(10));
        assert_eq!(mixed.groups[1].asked_count, None);
        assert!(mixed.groups[1].suppressed);

        let empty = mask_groups(&[], 5);
        assert_eq!(
            empty.total_asked, None,
            "OF-P2: empty groups is unknown, not zero"
        );
        assert_eq!(empty.suppressed_groups, 0);

        let clamped = mask_groups(
            &[GroupCountInput {
                group: "Solo".to_string(),
                asked_count: 1,
            }],
            1,
        );
        assert_eq!(clamped.min_group_people, 2);
        assert!(clamped.groups[0].suppressed);
    }

    #[test]
    fn closing_is_refused_while_any_theme_is_unanswered() {
        assert!(check_can_close(0).is_ok());
        assert!(check_can_close(1).is_err());
    }
}
