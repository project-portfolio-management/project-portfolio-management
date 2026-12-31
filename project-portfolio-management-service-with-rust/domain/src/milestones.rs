//! Milestones: the pure rules. DB-free, unit-tested.
//!
//! A milestone is a dated promise. Three things are derived from it, none stored:
//!
//! * **achievement** — a `manual` milestone is achieved when someone marks it
//!   done; a `linked` one is achieved when **every** task it waits for is done
//!   (and it waits for at least one), or when it was marked done by hand with a
//!   reason;
//! * **status** against the calendar — achieved, late (past due, not achieved),
//!   due soon, or upcoming;
//! * **schedule state** from the critical-path forecast — on track, at risk
//!   (forecast inside the risk window of the due date) or forecast late — and
//!   `no_forecast` with a reason when there is nothing to forecast from. A
//!   milestone with no forecast is never called "on track".
//!
//! Slip is read from the append-only reschedule history: the original due date
//! is the first move's *from*, and `net_days` is how far it has moved in all.

use crate::datetime::Date;
use serde::Serialize;

/// How a milestone is completed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    /// A person marks it done.
    Manual,
    /// Achieved when its linked tasks are all done.
    Linked,
}

impl Mode {
    /// Parse `manual` / `linked`.
    #[must_use]
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "manual" => Some(Self::Manual),
            "linked" => Some(Self::Linked),
            _ => None,
        }
    }
}

/// How a milestone came to be achieved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Achieved {
    /// Not achieved.
    No,
    /// Marked done by a person.
    Manual,
    /// Every linked task is done.
    Tasks,
}

/// Whether and how a milestone is achieved. `linked_complete` has one entry per
/// linked task (true = done).
#[must_use]
pub fn achieved(mode: Mode, marked_done: bool, linked_complete: &[bool]) -> Achieved {
    if mode == Mode::Linked && !linked_complete.is_empty() && linked_complete.iter().all(|c| *c) {
        return Achieved::Tasks;
    }
    if marked_done {
        Achieved::Manual
    } else {
        Achieved::No
    }
}

/// Status against the calendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// Achieved.
    Achieved,
    /// Past its due date and not achieved.
    Late,
    /// Due within the window and not achieved.
    DueSoon,
    /// Due later.
    Upcoming,
}

/// The status given today and a "due soon" window in calendar days.
#[must_use]
pub fn status(is_achieved: bool, due: Date, today: Date, due_soon_days: i64) -> Status {
    if is_achieved {
        Status::Achieved
    } else if due < today {
        Status::Late
    } else if (due - today).num_days() <= due_soon_days {
        Status::DueSoon
    } else {
        Status::Upcoming
    }
}

/// What the critical-path forecast says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ScheduleState {
    /// Forecast comfortably before the due date.
    OnTrack,
    /// Forecast before the due date but inside the risk window.
    AtRisk,
    /// Forecast after the due date.
    ForecastLate,
    /// Nothing to forecast from.
    NoForecast,
}

/// The state from the forecast finish and the **business days** of slack between
/// it and the due date (`slack_days`, negative when the forecast is after it).
#[must_use]
pub fn schedule_state(slack_days: i64, at_risk_days: i64) -> ScheduleState {
    if slack_days < 0 {
        ScheduleState::ForecastLate
    } else if slack_days <= at_risk_days {
        ScheduleState::AtRisk
    } else {
        ScheduleState::OnTrack
    }
}

/// One reschedule, as the summary needs it.
#[derive(Debug, Clone, Copy)]
pub struct Slip {
    /// The due date before.
    pub from: Date,
    /// The due date after.
    pub to: Date,
}

/// How far a milestone has moved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct SlipSummary {
    /// The due date it started with.
    pub original_due: Date,
    /// How many times it was rescheduled.
    pub reschedules: usize,
    /// How many of those moved it later.
    pub later_moves: usize,
    /// Calendar days from the original due date to now (negative if pulled in).
    pub net_days: i64,
}

/// The slip summary from the history (oldest first) and the current due date.
#[must_use]
pub fn slip_summary(history: &[Slip], current_due: Date) -> SlipSummary {
    let original = history.first().map_or(current_due, |s| s.from);
    SlipSummary {
        original_due: original,
        reschedules: history.len(),
        later_moves: history.iter().filter(|s| s.to > s.from).count(),
        net_days: (current_due - original).num_days(),
    }
}

/// How many later moves make a milestone's slipping repeated (OF-8).
pub const REPEATED_MOVES: usize = 2;

/// Calendar days after a "delay for safety" decision in which a later move on the same plan is taken as part of that
/// decision (OF-8, EX-6). A decision names no milestone, so the plan and the time are what there is to go by.
pub const SAFETY_DELAY_DAYS: i64 = 14;

/// Allowed owner post states on a milestone (OF-6).
pub const OWNER_STATUSES: &[&str] = &["confirmed", "interim", "vacant"];

/// Allowed authority declarations by a milestone's accountable owner (OF-6).
pub const AUTHORITY_DECLARATIONS: &[&str] = &["yes", "in_part", "no", "not_asked"];

/// Maximum length of a milestone's `owner_role` label, in Unicode scalar values.
pub const MAX_OWNER_ROLE_LEN: usize = 120;

/// Maximum length of `authority_missing`, in Unicode scalar values.
pub const MAX_AUTHORITY_MISSING_LEN: usize = 1_000;

/// Validated ownership fields ready for persistence (OF-6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedOwnership {
    /// Trimmed `owner_role`, if present.
    pub owner_role: Option<String>,
    /// Validated `owner_status` (`confirmed`, `interim`, or `vacant`).
    pub owner_status: &'static str,
    /// Validated `authority_held` (`yes`, `in_part`, `no`, or `not_asked`).
    pub authority_held: &'static str,
    /// Trimmed `authority_missing`, if present.
    pub authority_missing: Option<String>,
}

/// Validate a milestone's owner role, owner status and authority declaration (OF-6).
///
/// - `owner_status` must be one of [`OWNER_STATUSES`].
/// - `authority_held` must be one of [`AUTHORITY_DECLARATIONS`].
/// - `owner_role`, when given, must be non-blank and at most [`MAX_OWNER_ROLE_LEN`] characters.
/// - `authority_missing` is required (non-blank, at most [`MAX_AUTHORITY_MISSING_LEN`] characters) when
///   `authority_held` is `"no"`, optional when `"in_part"`, and refused when `"yes"` or `"not_asked"`.
///
/// # Errors
/// Returns a human-readable validation message when any rule is violated.
pub fn validate_ownership(
    owner_role: Option<&str>,
    owner_status: &str,
    authority_held: &str,
    authority_missing: Option<&str>,
) -> Result<ValidatedOwnership, String> {
    let Some(&status) = OWNER_STATUSES.iter().find(|&&s| s == owner_status) else {
        return Err(format!("owner_status must be one of {OWNER_STATUSES:?}"));
    };
    let Some(&authority) = AUTHORITY_DECLARATIONS
        .iter()
        .find(|&&a| a == authority_held)
    else {
        return Err(format!(
            "authority_held must be one of {AUTHORITY_DECLARATIONS:?}"
        ));
    };
    let clean_role = match owner_role {
        None => None,
        Some(raw) => {
            let t = raw.trim();
            if t.is_empty() || t.chars().count() > MAX_OWNER_ROLE_LEN {
                return Err(format!(
                    "owner_role must be non-blank and at most {MAX_OWNER_ROLE_LEN} characters"
                ));
            }
            Some(t.to_string())
        }
    };
    let clean_missing = match authority_missing {
        None => None,
        Some(raw) => {
            let t = raw.trim();
            if t.is_empty() || t.chars().count() > MAX_AUTHORITY_MISSING_LEN {
                return Err(format!(
                    "authority_missing must be non-blank and at most {MAX_AUTHORITY_MISSING_LEN} characters"
                ));
            }
            Some(t.to_string())
        }
    };
    match authority {
        "no" if clean_missing.is_none() => {
            return Err("authority_missing is required when authority_held is no".to_string());
        }
        "yes" | "not_asked" if clean_missing.is_some() => {
            return Err(
                "authority_missing may only be set when authority_held is no or in_part"
                    .to_string(),
            );
        }
        _ => {}
    }
    Ok(ValidatedOwnership {
        owner_role: clean_role,
        owner_status: status,
        authority_held: authority,
        authority_missing: clean_missing,
    })
}

/// Whether a milestone raises an authority finding (OF-6): an item still in delivery (not achieved) whose owner
/// declared `authority_held == "no"`. This is a finding for whoever set the work, never for the owner.
#[must_use]
pub fn is_authority_finding(is_achieved: bool, authority_held: &str) -> bool {
    !is_achieved && authority_held == "no"
}

/// What one recorded move counts as, when asking whether a milestone slips repeatedly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MoveCount {
    /// Moved later, in the period: counted.
    Later,
    /// Moved later after the plan's cutover was delayed for safety: shown, not counted.
    ForSafety,
    /// Moved earlier, or not at all.
    NotLater,
    /// Recorded outside the period asked for.
    OutsidePeriod,
}

/// What a move recorded on `recorded_on` counts as, for a period (either end may be open) and the days on which a
/// cutover of the plan was delayed for safety.
#[must_use]
pub fn move_count(
    slip: Slip,
    recorded_on: Date,
    period: (Option<Date>, Option<Date>),
    safety_delays: &[Date],
) -> MoveCount {
    if period.0.is_some_and(|from| recorded_on < from)
        || period.1.is_some_and(|to| recorded_on > to)
    {
        MoveCount::OutsidePeriod
    } else if slip.to <= slip.from {
        MoveCount::NotLater
    } else if safety_delays
        .iter()
        .any(|d| (0..=SAFETY_DELAY_DAYS).contains(&(recorded_on - *d).num_days()))
    {
        MoveCount::ForSafety
    } else {
        MoveCount::Later
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> Date {
        Date::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn a_manual_milestone_is_achieved_when_marked() {
        assert_eq!(achieved(Mode::Manual, false, &[]), Achieved::No);
        assert_eq!(achieved(Mode::Manual, true, &[]), Achieved::Manual);
        // Linked tasks mean nothing to a manual milestone.
        assert_eq!(achieved(Mode::Manual, false, &[true, true]), Achieved::No);
    }

    #[test]
    fn a_linked_milestone_is_achieved_when_every_task_is_done() {
        assert_eq!(
            achieved(Mode::Linked, false, &[true, true]),
            Achieved::Tasks
        );
        assert_eq!(achieved(Mode::Linked, false, &[true, false]), Achieved::No);
        assert_eq!(
            achieved(Mode::Linked, false, &[]),
            Achieved::No,
            "waiting for no tasks is not achievement"
        );
        // Marked done by hand with tasks still open: achieved, and says by whom.
        assert_eq!(
            achieved(Mode::Linked, true, &[true, false]),
            Achieved::Manual
        );
        // Tasks done wins the label over a stale manual flag.
        assert_eq!(achieved(Mode::Linked, true, &[true]), Achieved::Tasks);
    }

    #[test]
    fn status_follows_the_calendar() {
        let today = d(2026, 10, 5);
        assert_eq!(
            status(true, d(2026, 1, 1), today, 14),
            Status::Achieved,
            "achieved beats late"
        );
        assert_eq!(status(false, d(2026, 10, 4), today, 14), Status::Late);
        assert_eq!(
            status(false, d(2026, 10, 5), today, 14),
            Status::DueSoon,
            "due today is not late"
        );
        assert_eq!(status(false, d(2026, 10, 19), today, 14), Status::DueSoon);
        assert_eq!(status(false, d(2026, 10, 20), today, 14), Status::Upcoming);
    }

    #[test]
    fn schedule_state_is_forecast_late_inside_the_window_or_on_track() {
        assert_eq!(schedule_state(-1, 5), ScheduleState::ForecastLate);
        assert_eq!(
            schedule_state(0, 5),
            ScheduleState::AtRisk,
            "finishing on the due date is at risk"
        );
        assert_eq!(schedule_state(5, 5), ScheduleState::AtRisk);
        assert_eq!(schedule_state(6, 5), ScheduleState::OnTrack);
        assert_eq!(schedule_state(0, 0), ScheduleState::AtRisk);
        assert_eq!(schedule_state(1, 0), ScheduleState::OnTrack);
    }

    #[test]
    fn slip_reads_the_history_from_the_original_date() {
        let now = d(2026, 11, 20);
        let none = slip_summary(&[], now);
        assert_eq!(
            (
                none.original_due,
                none.reschedules,
                none.later_moves,
                none.net_days
            ),
            (now, 0, 0, 0)
        );
        let history = [
            Slip {
                from: d(2026, 11, 1),
                to: d(2026, 11, 10),
            },
            Slip {
                from: d(2026, 11, 10),
                to: d(2026, 11, 5),
            },
            Slip {
                from: d(2026, 11, 5),
                to: d(2026, 11, 20),
            },
        ];
        let s = slip_summary(&history, now);
        assert_eq!(s.original_due, d(2026, 11, 1));
        assert_eq!((s.reschedules, s.later_moves), (3, 2));
        assert_eq!(s.net_days, 19);
        // Pulled in overall.
        let pulled = slip_summary(
            &[Slip {
                from: d(2026, 11, 20),
                to: d(2026, 11, 10),
            }],
            d(2026, 11, 10),
        );
        assert_eq!(pulled.net_days, -10);
        assert_eq!(pulled.later_moves, 0);
    }

    #[test]
    fn modes_parse() {
        assert_eq!(Mode::parse("manual"), Some(Mode::Manual));
        assert_eq!(Mode::parse("linked"), Some(Mode::Linked));
        assert_eq!(Mode::parse("auto"), None);
    }

    #[test]
    fn a_reschedule_to_the_same_day_is_not_a_later_move() {
        let same = Slip {
            from: d(2026, 5, 1),
            to: d(2026, 5, 1),
        };
        assert_eq!(slip_summary(&[same], d(2026, 5, 1)).later_moves, 0);
    }

    #[test]
    fn a_move_counts_when_it_is_later_in_the_period_and_not_for_safety() {
        let later = Slip {
            from: d(2026, 5, 1),
            to: d(2026, 6, 1),
        };
        let earlier = Slip {
            from: later.to,
            to: later.from,
        };
        let on = d(2026, 4, 20);
        let open = (None, None);
        assert_eq!(move_count(later, on, open, &[]), MoveCount::Later);
        assert_eq!(move_count(earlier, on, open, &[]), MoveCount::NotLater);
        assert_eq!(
            move_count(earlier, on, open, &[on]),
            MoveCount::NotLater,
            "only a delay can be for safety"
        );
        // The period includes both its ends.
        assert_eq!(
            move_count(later, on, (Some(on), Some(on)), &[]),
            MoveCount::Later
        );
        for period in [(Some(d(2026, 4, 21)), None), (None, Some(d(2026, 4, 19)))] {
            assert_eq!(move_count(later, on, period, &[]), MoveCount::OutsidePeriod);
        }
        // From the day of the decision to fourteen days after it.
        for (decided, counts) in [
            (d(2026, 4, 21), MoveCount::Later),
            (on, MoveCount::ForSafety),
            (d(2026, 4, 6), MoveCount::ForSafety),
            (d(2026, 4, 5), MoveCount::Later),
        ] {
            assert_eq!(move_count(later, on, open, &[decided]), counts, "{decided}");
        }
    }

    #[test]
    fn ownership_validation_checks_enums_lengths_and_missing_authority() {
        let ok = validate_ownership(
            Some("  Delivery Lead  "),
            "interim",
            "in_part",
            Some("  budget sign-off "),
        )
        .expect("valid");
        assert_eq!(ok.owner_role.as_deref(), Some("Delivery Lead"));
        assert_eq!(ok.owner_status, "interim");
        assert_eq!(ok.authority_held, "in_part");
        assert_eq!(ok.authority_missing.as_deref(), Some("budget sign-off"));

        assert!(validate_ownership(None, "confirmed", "not_asked", None).is_ok());
        assert!(validate_ownership(None, "vacant", "yes", None).is_ok());
        assert!(validate_ownership(None, "confirmed", "in_part", None).is_ok());
        assert!(validate_ownership(None, "confirmed", "no", Some("supplier change")).is_ok());

        // Bad enum values.
        assert!(validate_ownership(None, "acting", "not_asked", None).is_err());
        assert!(validate_ownership(None, "confirmed", "maybe", None).is_err());
        // Blank or over-long role / missing text.
        assert!(validate_ownership(Some("   "), "confirmed", "not_asked", None).is_err());
        assert!(
            validate_ownership(
                Some(&"a".repeat(MAX_OWNER_ROLE_LEN + 1)),
                "confirmed",
                "not_asked",
                None
            )
            .is_err()
        );
        assert!(validate_ownership(None, "confirmed", "no", Some("   ")).is_err());
        assert!(
            validate_ownership(
                None,
                "confirmed",
                "no",
                Some(&"x".repeat(MAX_AUTHORITY_MISSING_LEN + 1))
            )
            .is_err()
        );
        // Cross-field authority rules.
        assert!(validate_ownership(None, "confirmed", "no", None).is_err());
        assert!(validate_ownership(None, "confirmed", "yes", Some("not allowed")).is_err());
        assert!(validate_ownership(None, "confirmed", "not_asked", Some("not allowed")).is_err());
    }

    #[test]
    fn authority_finding_only_fires_for_open_milestones_with_no_authority() {
        assert!(is_authority_finding(false, "no"));
        assert!(!is_authority_finding(true, "no"));
        assert!(!is_authority_finding(false, "in_part"));
        assert!(!is_authority_finding(false, "yes"));
        assert!(!is_authority_finding(false, "not_asked"));
    }
}
