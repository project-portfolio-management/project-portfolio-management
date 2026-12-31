//! Stop checklists on DP-5 stop decisions and long-pause findings (OF-9).
//!
//! Pure, DB-free rules:
//! - a stop is never automatic (OF-P6) and deletes nothing;
//! - every waiting dependant (plan, gate, dependency) must be answered (`released`, `re_pointed`,
//!   or `closed`) before the checklist may complete;
//! - thanks to the people who worked on it and lessons review are explicit checklist items;
//! - a long-pause finding counts calendar days paused against an explicit threshold (OF-P1).

use crate::datetime::Date;
use serde::{Deserialize, Serialize};

/// Allowed dependant kinds captured on a stop checklist (OF-9).
pub const DEPENDANT_KINDS: &[&str] = &["plan", "gate", "dependency"];

/// Allowed answers for a waiting dependant on a stop checklist (OF-9).
pub const DEPENDANT_ANSWERS: &[&str] = &["released", "re_pointed", "closed"];

/// Default calendar-day threshold for a long-pause finding (OF-9).
pub const DEFAULT_LONG_PAUSE_DAYS: i64 = 90;

/// Maximum calendar-day threshold accepted for a long-pause finding.
pub const MAX_LONG_PAUSE_DAYS: i64 = 3_650;

/// Maximum number of "who is told and by when" entries on one stop checklist.
pub const MAX_NOTIFY_ENTRIES: usize = 100;

/// Maximum length of a notify audience label, in Unicode scalar values.
pub const MAX_AUDIENCE_LEN: usize = 200;

/// Maximum length of `thanks_note` or `answer_note`, in Unicode scalar values.
pub const MAX_NOTE_LEN: usize = 1_000;

/// Maximum length of `workforce_hold_ref`, in Unicode scalar values.
pub const MAX_HOLD_REF_LEN: usize = 200;

/// One entry in the stop checklist's "who is told and by when" list (shown, never auto-sent).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct NotifyEntry {
    /// Who needs to be told (a team, forum, stakeholder group or role).
    pub audience: String,
    /// Calendar date by which they should be told.
    pub by: Date,
    /// Whether someone has recorded that they were told.
    #[serde(default)]
    pub done: bool,
}

/// Validate and normalize the "who is told and by when" list.
///
/// # Errors
/// Returns a human-readable validation message if the list exceeds [`MAX_NOTIFY_ENTRIES`] or any
/// entry has a blank or over-long `audience`.
pub fn validate_notify_list(entries: &[NotifyEntry]) -> Result<Vec<NotifyEntry>, String> {
    if entries.len() > MAX_NOTIFY_ENTRIES {
        return Err(format!(
            "notify_list may hold at most {MAX_NOTIFY_ENTRIES} entries"
        ));
    }
    let mut out = Vec::with_capacity(entries.len());
    for entry in entries {
        let audience = entry.audience.trim();
        if audience.is_empty() || audience.chars().count() > MAX_AUDIENCE_LEN {
            return Err(format!(
                "notify_list audience must be non-blank and at most {MAX_AUDIENCE_LEN} characters"
            ));
        }
        out.push(NotifyEntry {
            audience: audience.to_string(),
            by: entry.by,
            done: entry.done,
        });
    }
    Ok(out)
}

/// Validate a dependant answer (`released`, `re_pointed`, or `closed`) and optional note.
///
/// # Errors
/// Returns a validation message for an unknown answer or a blank/over-long note.
pub fn validate_dependant_answer(
    answer: &str,
    note: Option<&str>,
) -> Result<(&'static str, Option<String>), String> {
    let Some(&clean_answer) = DEPENDANT_ANSWERS.iter().find(|&&a| a == answer) else {
        return Err(format!("answer must be one of {DEPENDANT_ANSWERS:?}"));
    };
    let clean_note = match note {
        None => None,
        Some(raw) => {
            let t = raw.trim();
            if t.is_empty() || t.chars().count() > MAX_NOTE_LEN {
                return Err(format!(
                    "note must be non-blank and at most {MAX_NOTE_LEN} characters"
                ));
            }
            Some(t.to_string())
        }
    };
    Ok((clean_answer, clean_note))
}

/// Validate an optional trimmed text field capped at `max_len` Unicode scalar values.
///
/// # Errors
/// Returns a validation message when the string is blank or longer than `max_len`.
pub fn validate_optional_text(
    field: &str,
    raw: Option<&str>,
    max_len: usize,
) -> Result<Option<String>, String> {
    let Some(text) = raw else {
        return Ok(None);
    };
    let trimmed = text.trim();
    if trimmed.is_empty() || trimmed.chars().count() > max_len {
        return Err(format!(
            "{field} must be non-blank and at most {max_len} characters"
        ));
    }
    Ok(Some(trimmed.to_string()))
}

/// Check whether a stop checklist may be completed (OF-9).
///
/// An unanswered dependant always keeps the checklist open. Thanks and lessons review must also be
/// recorded before completion.
#[must_use]
pub fn completion_blockers(
    unanswered_dependants: usize,
    thanks_recorded: bool,
    lessons_reviewed: bool,
) -> Vec<&'static str> {
    let mut blockers = Vec::new();
    if unanswered_dependants > 0 {
        blockers.push("unanswered_dependants");
    }
    if !thanks_recorded {
        blockers.push("thanks_not_recorded");
    }
    if !lessons_reviewed {
        blockers.push("lessons_not_reviewed");
    }
    blockers
}

/// Calendar days a programme has been paused as of `as_of` (floored at 0 if `as_of < paused_on`).
#[must_use]
pub fn paused_calendar_days(paused_on: Date, as_of: Date) -> i64 {
    (as_of - paused_on).num_days().max(0)
}

/// Whether a programme paused on `paused_on` has reached or exceeded `threshold_days` calendar days
/// as of `as_of` (OF-9 long-pause finding).
#[must_use]
pub fn is_long_pause(paused_on: Date, as_of: Date, threshold_days: i64) -> bool {
    paused_calendar_days(paused_on, as_of) >= threshold_days
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> Date {
        Date::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn notify_list_validation_trims_and_rejects_blank_or_oversize() {
        let ok = validate_notify_list(&[NotifyEntry {
            audience: "  Delivery team  ".to_string(),
            by: d(2027, 2, 1),
            done: false,
        }])
        .expect("valid");
        assert_eq!(ok[0].audience, "Delivery team");

        assert!(
            validate_notify_list(&[NotifyEntry {
                audience: "   ".to_string(),
                by: d(2027, 2, 1),
                done: false,
            }])
            .is_err()
        );
        assert!(
            validate_notify_list(&[NotifyEntry {
                audience: "a".repeat(MAX_AUDIENCE_LEN + 1),
                by: d(2027, 2, 1),
                done: false,
            }])
            .is_err()
        );
        let exact_max: Vec<NotifyEntry> = (0..MAX_NOTIFY_ENTRIES)
            .map(|i| NotifyEntry {
                audience: format!("Group {i}"),
                by: d(2027, 2, 1),
                done: false,
            })
            .collect();
        assert_eq!(
            validate_notify_list(&exact_max).expect("exact cap").len(),
            MAX_NOTIFY_ENTRIES
        );
        assert!(
            validate_notify_list(&[NotifyEntry {
                audience: "a".repeat(MAX_AUDIENCE_LEN),
                by: d(2027, 2, 1),
                done: false,
            }])
            .is_ok()
        );
        let too_many: Vec<NotifyEntry> = (0..=MAX_NOTIFY_ENTRIES)
            .map(|i| NotifyEntry {
                audience: format!("Group {i}"),
                by: d(2027, 2, 1),
                done: false,
            })
            .collect();
        assert!(validate_notify_list(&too_many).is_err());
    }

    #[test]
    fn optional_text_trims_and_rejects_blank_or_overlong() {
        assert_eq!(
            validate_optional_text("thanks_note", None, MAX_NOTE_LEN),
            Ok(None)
        );
        assert_eq!(
            validate_optional_text("thanks_note", Some("  Thanks team  "), MAX_NOTE_LEN),
            Ok(Some("Thanks team".to_string()))
        );
        assert!(validate_optional_text("thanks_note", Some("   "), MAX_NOTE_LEN).is_err());
        assert!(
            validate_optional_text(
                "workforce_hold_ref",
                Some(&"h".repeat(MAX_HOLD_REF_LEN)),
                MAX_HOLD_REF_LEN
            )
            .is_ok()
        );
        assert!(
            validate_optional_text(
                "workforce_hold_ref",
                Some(&"h".repeat(MAX_HOLD_REF_LEN + 1)),
                MAX_HOLD_REF_LEN
            )
            .is_err()
        );
        assert_eq!(DEPENDANT_KINDS, &["plan", "gate", "dependency"]);
    }

    #[test]
    fn dependant_answer_validation_checks_enum_and_note() {
        assert_eq!(
            validate_dependant_answer("released", Some("  free to proceed  ")),
            Ok(("released", Some("free to proceed".to_string())))
        );
        assert_eq!(
            validate_dependant_answer("re_pointed", None),
            Ok(("re_pointed", None))
        );
        assert_eq!(
            validate_dependant_answer("closed", None),
            Ok(("closed", None))
        );
        assert!(validate_dependant_answer("deleted", None).is_err());
        assert!(validate_dependant_answer("closed", Some("   ")).is_err());
        assert!(validate_dependant_answer("closed", Some(&"a".repeat(MAX_NOTE_LEN))).is_ok());
        assert!(validate_dependant_answer("closed", Some(&"a".repeat(MAX_NOTE_LEN + 1))).is_err());
    }

    #[test]
    fn completion_blockers_require_all_dependants_thanks_and_lessons() {
        assert_eq!(
            completion_blockers(2, false, false),
            vec![
                "unanswered_dependants",
                "thanks_not_recorded",
                "lessons_not_reviewed"
            ]
        );
        assert_eq!(
            completion_blockers(1, true, true),
            vec!["unanswered_dependants"]
        );
        assert!(completion_blockers(0, true, true).is_empty());
    }

    #[test]
    fn long_pause_uses_calendar_days_and_threshold() {
        let paused_on = d(2026, 7, 1);
        assert_eq!(paused_calendar_days(paused_on, d(2026, 6, 30)), 0);
        assert_eq!(paused_calendar_days(paused_on, d(2026, 9, 28)), 89);
        assert!(!is_long_pause(paused_on, d(2026, 9, 28), 90));
        assert!(is_long_pause(paused_on, d(2026, 9, 29), 90));
    }
}
