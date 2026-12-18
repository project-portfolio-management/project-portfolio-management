//! Approval requests (PL-1): the pure rules. DB-free, unit-tested.
//!
//! A request names **one approver** (an `EntityRef`) and a subject. Its life
//! is `pending → approved | rejected | withdrawn`, and every end state is
//! **final**: a decided request cannot be decided again, and a decided or
//! withdrawn one cannot be withdrawn. A rejection must say why.

use crate::datetime::{Date, Days, Months};
use crate::notification_prefs::recipient_sub;

/// The statuses.
pub const STATUSES: &[&str] = &["pending", "approved", "rejected", "withdrawn"];

/// Cap on a request message or decision comment.
pub const MAX_TEXT: usize = 2_000;

/// A decision a approver may make.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    /// Approve.
    Approved,
    /// Reject (needs a comment).
    Rejected,
}

impl Decision {
    /// Parse the wire token.
    #[must_use]
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "approved" => Some(Self::Approved),
            "rejected" => Some(Self::Rejected),
            _ => None,
        }
    }

    /// The status it produces.
    #[must_use]
    pub const fn status(self) -> &'static str {
        match self {
            Self::Approved => "approved",
            Self::Rejected => "rejected",
        }
    }
}

/// Why an operation on a request is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// The request is no longer pending (carries its status).
    NotPending(String),
    /// A rejection without a comment.
    CommentRequired,
    /// The comment is too long.
    CommentTooLong,
}

impl Refusal {
    /// A human message.
    #[must_use]
    pub fn message(&self) -> String {
        match self {
            Self::NotPending(s) => format!("the request is already {s}; a decision is final"),
            Self::CommentRequired => "a rejection must say why (comment is required)".to_string(),
            Self::CommentTooLong => format!("comment: exceeds {MAX_TEXT} characters"),
        }
    }
}

/// Apply a decision to a request currently in `status`.
///
/// # Errors
///
/// [`Refusal`] when it is not pending, a rejection lacks a comment, or the
/// comment is too long.
pub fn decide(
    status: &str,
    decision: Decision,
    comment: Option<&str>,
) -> Result<&'static str, Refusal> {
    if status != "pending" {
        return Err(Refusal::NotPending(status.to_string()));
    }
    let comment = comment.map(str::trim).filter(|c| !c.is_empty());
    if comment.is_some_and(|c| c.chars().count() > MAX_TEXT) {
        return Err(Refusal::CommentTooLong);
    }
    if decision == Decision::Rejected && comment.is_none() {
        return Err(Refusal::CommentRequired);
    }
    Ok(decision.status())
}

/// Whether a request in `status` can still be withdrawn.
///
/// # Errors
///
/// [`Refusal::NotPending`] for anything but a pending request.
pub fn withdraw(status: &str) -> Result<&'static str, Refusal> {
    if status == "pending" {
        Ok("withdrawn")
    } else {
        Err(Refusal::NotPending(status.to_string()))
    }
}

/// Whether the caller (token `sub`) is the named approver. The approver is a
/// `person:` / `worker:` reference whose id is the caller's `sub`; an
/// `organization:` approver, or a non-UUID `sub`, never matches — so a
/// decision always comes from a person, never from an anonymous caller.
#[must_use]
pub fn is_approver(approver_ref: &str, sub: Option<&str>) -> bool {
    let Some(sub) = sub else { return false };
    recipient_sub(approver_ref).is_some_and(|id| id.eq_ignore_ascii_case(sub))
}

/// Twice the median of some days (so that it stays whole); `None` for none.
fn twice_median(mut days: Vec<i64>) -> Option<i64> {
    days.sort_unstable();
    Some(days.get(days.len().checked_sub(1)? / 2)? + days.get(days.len() / 2)?)
}

/// The wait that is usual in a group of decided requests (OF-4), each given as the days it waited and who decided it,
/// in whole days; `None` when fewer than `min_people` different people decided them, as it would be about a person
/// (OF-P4).
///
/// Each person counts once, by their own median, so that one who decided most of them is not the figure. There is no
/// count beside it, and neither a mean nor a longest wait: those can be taken apart again.
#[must_use]
pub fn usual_wait(decided: &[(i32, &str)], min_people: usize) -> Option<i64> {
    let mut people: std::collections::BTreeMap<String, Vec<i64>> =
        std::collections::BTreeMap::new();
    for (days, by) in decided {
        people
            .entry(by.to_lowercase())
            .or_default()
            .push(i64::from(*days));
    }
    if people.len() < min_people {
        return None;
    }
    let each: Vec<i64> = people.into_values().filter_map(twice_median).collect();
    // Four times the median, rounded to whole days, a half up.
    twice_median(each).map(|m| (m + 2).div_euclid(4))
}

/// The period the waits are measured over: the twelve whole months before this one, first and last day. It cannot be
/// chosen, as a period narrowed to a day would show one decision.
#[must_use]
pub fn wait_period(today: Date) -> Option<(Date, Date)> {
    let this_month = today.with_day(1)?;
    Some((
        this_month.checked_sub_months(Months::new(12))?,
        this_month.checked_sub_days(Days::new(1))?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_refusal_has_a_sentence() {
        assert_eq!(
            Refusal::NotPending("approved".to_string()).message(),
            "the request is already approved; a decision is final"
        );
        assert_eq!(
            Refusal::CommentRequired.message(),
            "a rejection must say why (comment is required)"
        );
        assert_eq!(
            Refusal::CommentTooLong.message(),
            format!("comment: exceeds {MAX_TEXT} characters")
        );
    }

    const U1: &str = "3f2c6b7e-0000-4000-8000-000000000001";
    const U2: &str = "3f2c6b7e-0000-4000-8000-000000000002";

    #[test]
    fn approving_needs_no_comment_but_rejecting_does() {
        assert_eq!(decide("pending", Decision::Approved, None), Ok("approved"));
        assert_eq!(
            decide("pending", Decision::Rejected, None),
            Err(Refusal::CommentRequired)
        );
        assert_eq!(
            decide("pending", Decision::Rejected, Some("   ")),
            Err(Refusal::CommentRequired)
        );
        assert_eq!(
            decide("pending", Decision::Rejected, Some("over budget")),
            Ok("rejected")
        );
    }

    #[test]
    fn a_decision_is_final() {
        for s in ["approved", "rejected", "withdrawn"] {
            assert_eq!(
                decide(s, Decision::Approved, None),
                Err(Refusal::NotPending(s.to_string()))
            );
            assert_eq!(withdraw(s), Err(Refusal::NotPending(s.to_string())));
        }
        assert_eq!(withdraw("pending"), Ok("withdrawn"));
    }

    #[test]
    fn an_over_long_comment_is_refused() {
        let long = "x".repeat(MAX_TEXT + 1);
        assert_eq!(
            decide("pending", Decision::Approved, Some(&long)),
            Err(Refusal::CommentTooLong)
        );
    }

    #[test]
    fn only_the_named_person_is_the_approver() {
        assert!(is_approver(&format!("person:{U1}"), Some(U1)));
        assert!(is_approver(&format!("worker:{U1}"), Some(U1)));
        assert!(
            !is_approver(&format!("person:{U1}"), Some(U2)),
            "someone else"
        );
        assert!(!is_approver(&format!("person:{U1}"), None), "no identity");
        assert!(
            !is_approver(&format!("organization:{U1}"), Some(U1)),
            "an organization never decides"
        );
        assert!(!is_approver("person:not-a-uuid", Some("not-a-uuid")));
    }

    #[test]
    fn decisions_parse_only_the_two_tokens() {
        assert_eq!(Decision::parse("approved"), Some(Decision::Approved));
        assert_eq!(Decision::parse("rejected"), Some(Decision::Rejected));
        assert_eq!(Decision::parse("maybe"), None);
    }

    #[test]
    fn a_comment_of_exactly_the_limit_is_accepted() {
        let at_limit = "c".repeat(MAX_TEXT);
        assert_eq!(
            decide("pending", Decision::Approved, Some(&at_limit)),
            Ok("approved")
        );
        let over = "c".repeat(MAX_TEXT + 1);
        assert_eq!(
            decide("pending", Decision::Approved, Some(&over)),
            Err(Refusal::CommentTooLong)
        );
    }

    #[test]
    fn a_wait_is_given_only_for_enough_people() {
        let few = [(1, "a"), (9, "b"), (4, "A"), (2, "b")];
        assert_eq!(usual_wait(&few, 3), None, "a and A are one person");
        // a: 2.5, b: 5.5, so 4.
        assert_eq!(usual_wait(&few, 2), Some(4));
        assert_eq!(usual_wait(&[(7, "a"), (1, "b"), (30, "c")], 3), Some(7));
        // A half day is rounded up.
        assert_eq!(usual_wait(&[(1, "a"), (2, "b")], 2), Some(2));
        assert_eq!(
            usual_wait(&[], 0),
            None,
            "nothing decided is not a wait of zero"
        );
        // One who decided most of them is one of five, not the figure.
        let mut most: Vec<(i32, &str)> = vec![(90, "a"); 96];
        most.extend([(1, "b"), (2, "c"), (3, "d"), (4, "e")]);
        assert_eq!(usual_wait(&most, 5), Some(3));
    }

    #[test]
    fn the_period_is_whole_months() {
        let d = |y, m, day| Date::from_ymd_opt(y, m, day).expect("date");
        for today in [d(2026, 12, 1), d(2026, 12, 18), d(2026, 12, 31)] {
            assert_eq!(
                wait_period(today),
                Some((d(2025, 12, 1), d(2026, 11, 30))),
                "the same for a whole month"
            );
        }
    }
}
