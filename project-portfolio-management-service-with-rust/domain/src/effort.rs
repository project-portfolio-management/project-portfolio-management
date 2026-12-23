//! Pure rules for **recorded effort** and **utilization** (entity spec
//! §5.9.3 / §5.9.6, FR-28 / FR-35). DB-free and exhaustively
//! unit-tested.
//!
//! # Effort is an assertion, not an observation
//!
//! A time entry is typed by a person. The task transition log is a
//! by-product of the work. These are different kinds of evidence and
//! the difference is reported wherever a figure rests on the former —
//! because anti-gaming rests on incidental collection, and a timesheet
//! never had that protection.
//!
//! # Utilization, and the five obligations
//!
//! Per-person utilization is computed here by owner decision of
//! 2026-08-25, which **narrowed** the family refusal in
//! `agents/share/time-based-analysis.md` §7.1 rather than repealing it.
//! Per-person cycle time, throughput and flow efficiency stay refused,
//! and nothing in this module computes them.
//!
//! The obligations are enforced, not documented:
//!
//! 1. The denominator is **declared and returned**, never assumed 100%.
//! 2. Non-working time **leaves the denominator** — leave is absence of
//!    capacity, not failure to use it. This is why somebody on leave
//!    all window reports `null` and not `0%`.
//! 3. Small denominators are **suppressed**, which in a clinical
//!    setting is a re-identification control and not merely a
//!    statistical one.
//! 4. It is never the sole ranking key, and ships with its numerator
//!    and denominator.
//! 5. Effort stays labelled **asserted**.

use crate::datetime::Date;
use serde::{Deserialize, Serialize};

/// Basis-point scale.
pub const BASIS_POINTS: i64 = 10_000;

/// Minutes of declared capacity below which a utilization figure is suppressed, when the deployment sets none
/// (`PROJECT_PORTFOLIO_MANAGEMENT_SUPPRESSION_FLOOR_MINUTES`, WW-1.6). One nominal working week (5 × 480): below
/// it a ratio rests on too little capacity to mean anything. A working rule of this service, not a legal threshold.
pub const DEFAULT_SUPPRESSION_FLOOR_MINUTES: i64 = 2_400;

/// The fewest people a team or plan utilization figure may cover, when the deployment sets none
/// (`PROJECT_PORTFOLIO_MANAGEMENT_MIN_GROUP_PEOPLE`, WW-1.6). Below it the figure is withheld (small-cell
/// suppression): with one person it is that person's figure, with two or three the others can be recovered by
/// anyone who knows one. Five is a common statistical-disclosure convention, not a number any law sets; a
/// deployment whose data-protection officer or works council asks for more (or for a different rule) sets it.
pub const MIN_GROUP_PEOPLE: usize = 5;

/// The suppression floor from a setting's text: 0 to 100 000 minutes, else the default.
#[must_use]
pub fn parse_floor_minutes(raw: Option<&str>) -> i64 {
    raw.and_then(|v| v.trim().parse::<i64>().ok())
        .filter(|m| (0..=100_000).contains(m))
        .unwrap_or(DEFAULT_SUPPRESSION_FLOOR_MINUTES)
}

/// The small-cell minimum from a setting's text: 2 to 1000 people, else the default. One is refused: it would
/// publish a single person's figure as a group's.
#[must_use]
pub fn parse_min_group_people(raw: Option<&str>) -> usize {
    raw.and_then(|v| v.trim().parse::<usize>().ok())
        .filter(|n| (2..=1000).contains(n))
        .unwrap_or(MIN_GROUP_PEOPLE)
}

/// The deployment's suppression floor.
#[must_use]
pub fn floor_minutes() -> i64 {
    parse_floor_minutes(
        std::env::var("PROJECT_PORTFOLIO_MANAGEMENT_SUPPRESSION_FLOOR_MINUTES")
            .ok()
            .as_deref(),
    )
}

/// The deployment's small-cell minimum.
#[must_use]
pub fn min_group_people() -> usize {
    parse_min_group_people(
        std::env::var("PROJECT_PORTFOLIO_MANAGEMENT_MIN_GROUP_PEOPLE")
            .ok()
            .as_deref(),
    )
}

/// How effort is categorized for the capex / opex split the budget
/// lines already use.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EffortCategory {
    /// Capitalizable.
    Capex,
    /// Operating.
    Opex,
    /// Not categorized.
    Unclassified,
}

impl EffortCategory {
    /// The wire token.
    #[must_use]
    pub const fn token(self) -> &'static str {
        match self {
            Self::Capex => "capex",
            Self::Opex => "opex",
            Self::Unclassified => "unclassified",
        }
    }

    /// Parse a declared category; anything unrecognized is
    /// `Unclassified` rather than silently one of the other two.
    #[must_use]
    pub fn parse(raw: Option<&str>) -> Self {
        match raw.map(str::trim).map(str::to_ascii_lowercase).as_deref() {
            Some("capex") => Self::Capex,
            Some("opex") => Self::Opex,
            _ => Self::Unclassified,
        }
    }
}

/// One recorded time entry, reduced to what roll-ups need.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EffortFact {
    /// Who recorded it against themselves.
    pub actor_ref: String,
    /// Minutes.
    pub minutes: i64,
    /// Capex / opex split.
    pub category: EffortCategory,
    /// Whether it is billable.
    pub billable: bool,
}

/// Effort rolled up for one subject.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EffortTotals {
    /// Total minutes.
    pub minutes: i64,
    /// Of which capitalizable.
    pub capex_minutes: i64,
    /// Of which operating.
    pub opex_minutes: i64,
    /// Of which categorized as neither — reported rather than folded
    /// into `opex`, which would flatter the capitalizable share.
    pub unclassified_minutes: i64,
    /// Of which billable.
    pub billable_minutes: i64,
    /// Always true: these are typed by people, not observed.
    pub asserted: bool,
}

/// Roll up effort. `None` when a total does not fit an `i64`: the stored minutes are then corrupt, and there is no total
/// (RCA-IN-6, RCA-P-3), not a bound.
#[must_use]
pub fn totals(entries: &[EffortFact]) -> Option<EffortTotals> {
    let mut out = EffortTotals {
        minutes: 0,
        capex_minutes: 0,
        opex_minutes: 0,
        unclassified_minutes: 0,
        billable_minutes: 0,
        asserted: true,
    };
    for entry in entries {
        out.minutes = out.minutes.checked_add(entry.minutes)?;
        let by_category = match entry.category {
            EffortCategory::Capex => &mut out.capex_minutes,
            EffortCategory::Opex => &mut out.opex_minutes,
            EffortCategory::Unclassified => &mut out.unclassified_minutes,
        };
        *by_category = by_category.checked_add(entry.minutes)?;
        if entry.billable {
            out.billable_minutes = out.billable_minutes.checked_add(entry.minutes)?;
        }
    }
    Some(out)
}

/// Why a utilization figure is absent. Reported beside the `None`, so
/// nobody has to guess whether it is zero, missing, or withheld.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Unavailable {
    /// No declared capacity at all in the window.
    NoDeclaredCapacity,
    /// Every minute of the window was non-working time. **Not zero
    /// percent**: leave is absence of capacity, not failure to use it.
    AllNonWorking,
    /// Below the suppression floor. In a clinical setting this is a
    /// re-identification control, not only a statistical one.
    BelowFloor,
    /// A team or plan figure over fewer than [`MIN_GROUP_PEOPLE`] people. The numerator and the
    /// denominator are withheld with it.
    SmallGroup,
}

/// A person's declared capacity and recorded effort for one window.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapacityFact {
    /// The person.
    pub actor_ref: String,
    /// Minutes the roster declares available, before deductions.
    pub declared_minutes: i64,
    /// Minutes of leave, study leave, holiday, or non-project duty.
    /// **Subtracted from the denominator.**
    pub non_working_minutes: i64,
    /// Minutes of effort recorded.
    pub effort_minutes: i64,
}

/// One person's utilization, with everything needed to check it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Utilization {
    /// The person.
    pub actor_ref: String,
    /// Effort ÷ available capacity, in basis points. `None` when the
    /// figure is not reportable.
    pub basis_points: Option<i64>,
    /// Why it is absent, when it is.
    pub unavailable: Option<Unavailable>,
    /// The numerator, always returned.
    pub effort_minutes: i64,
    /// The denominator, always returned — never assumed.
    pub available_minutes: i64,
    /// Declared before deductions, so the deduction is visible.
    pub declared_minutes: i64,
    /// What was deducted.
    pub non_working_minutes: i64,
    /// Effort is typed by a person.
    pub asserted: bool,
    /// Whether the reading is at or above capacity — a **warning**, not
    /// an achievement: it is what a queueing system looks like just
    /// before it stops coping.
    pub at_or_over_capacity: bool,
}

/// How much of a window a person was away for (AU-169), in working days.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DaysAway {
    /// The window's working days they were away on.
    pub away: i64,
    /// The window's working days.
    pub of: i64,
}

impl DaysAway {
    /// Of the window `from` to `to`, under `absences` (first and last day, both included).
    ///
    /// Only a day inside the window that `working` says is worked counts, and only once however many absences cover it,
    /// so leave next month, a weekend within leave and leave recorded twice add nothing. A window with no working day at
    /// all is counted over all its days.
    #[must_use]
    pub fn in_window(
        absences: &[(Date, Date)],
        from: Date,
        to: Date,
        working: impl Fn(Date) -> bool,
    ) -> Self {
        let all: Vec<Date> = std::iter::successors(Some(from), Date::succ_opt)
            .take_while(|day| *day <= to)
            .collect();
        let mut days: Vec<Date> = all.iter().copied().filter(|day| working(*day)).collect();
        if days.is_empty() {
            days = all;
        }
        let away = |day: &Date| {
            absences
                .iter()
                .any(|(first, last)| first <= day && day <= last)
        };
        Self {
            away: days.iter().map(|day| i64::from(away(day))).sum(),
            of: days.iter().map(|_| 1_i64).sum(),
        }
    }

    /// The minutes this takes off `declared` minutes for the window: `declared` × days away ÷ days in it.
    ///
    /// The share, rather than days × the length of a day, keeps someone away for the whole window at no capacity
    /// whatever the window's length. `None` when the product does not fit an `i64` (see [`utilization`]).
    #[must_use]
    pub fn minutes(self, declared: i64) -> Option<i64> {
        if self.of == 0 {
            return Some(0);
        }
        declared.checked_mul(self.away)?.checked_div(self.of)
    }
}

/// Compute one person's utilization under the five obligations. `None` when `declared − non-working` does not fit an
/// `i64`: the stored minutes are corrupt (RCA-IN-6).
#[must_use]
pub fn utilization(fact: &CapacityFact, floor_minutes: i64) -> Option<Utilization> {
    let available = fact
        .declared_minutes
        .checked_sub(fact.non_working_minutes)?
        .max(0);

    let unavailable = if fact.declared_minutes <= 0 {
        Some(Unavailable::NoDeclaredCapacity)
    } else if available == 0 {
        Some(Unavailable::AllNonWorking)
    } else if available < floor_minutes {
        Some(Unavailable::BelowFloor)
    } else {
        None
    };

    let basis_points = if unavailable.is_none() {
        fact.effort_minutes
            .checked_mul(BASIS_POINTS)
            .map(|scaled| scaled / available)
    } else {
        None
    };

    Some(Utilization {
        actor_ref: fact.actor_ref.clone(),
        basis_points,
        unavailable,
        effort_minutes: fact.effort_minutes,
        available_minutes: available,
        declared_minutes: fact.declared_minutes,
        non_working_minutes: fact.non_working_minutes,
        asserted: true,
        at_or_over_capacity: basis_points.is_some_and(|bp| bp >= BASIS_POINTS),
    })
}

/// Team-level utilization: effort over capacity across a group.
///
/// Computed from the **summed** numerator and denominator, never as a
/// mean of individual ratios — averaging ratios over unequal
/// denominators is a different (and wrong) number.
///
/// `None` when a sum does not fit an `i64` (see [`utilization`]).
#[must_use]
pub fn team_utilization(facts: &[CapacityFact], floor_minutes: i64) -> Option<Utilization> {
    let combined = CapacityFact {
        actor_ref: "team".to_string(),
        declared_minutes: facts
            .iter()
            .try_fold(0_i64, |a, f| a.checked_add(f.declared_minutes))?,
        non_working_minutes: facts
            .iter()
            .try_fold(0_i64, |a, f| a.checked_add(f.non_working_minutes))?,
        effort_minutes: facts
            .iter()
            .try_fold(0_i64, |a, f| a.checked_add(f.effort_minutes))?,
    };
    utilization(&combined, floor_minutes)
}

/// [`team_utilization`], or a figure with nothing in it when the group is under
/// `min_people` people (small-cell suppression; [`min_group_people`]).
#[must_use]
pub fn group_utilization(
    facts: &[CapacityFact],
    floor_minutes: i64,
    min_people: usize,
) -> Option<Utilization> {
    if facts.len() < min_people {
        return Some(Utilization {
            actor_ref: "team".to_string(),
            basis_points: None,
            unavailable: Some(Unavailable::SmallGroup),
            effort_minutes: 0,
            available_minutes: 0,
            declared_minutes: 0,
            non_working_minutes: 0,
            asserted: true,
            at_or_over_capacity: false,
        });
    }
    team_utilization(facts, floor_minutes)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One person's utilization of small minutes, which always fits.
    fn utilization_of(fact: &CapacityFact, floor_minutes: i64) -> Utilization {
        utilization(fact, floor_minutes).expect("small minutes fit")
    }

    /// A group's utilization of small minutes, which always fits.
    fn group_of(facts: &[CapacityFact], floor_minutes: i64, min_people: usize) -> Utilization {
        group_utilization(facts, floor_minutes, min_people).expect("small minutes fit")
    }

    /// A team's utilization of small minutes, which always fits.
    fn team_of(facts: &[CapacityFact], floor_minutes: i64) -> Utilization {
        team_utilization(facts, floor_minutes).expect("small minutes fit")
    }

    #[test]
    fn an_absence_counts_its_working_days_in_the_window_once() {
        use crate::datetime::Weekday;
        let d = |m: u32, day: u32| Date::from_ymd_opt(2026, m, day).unwrap();
        let non_working_minutes = |declared: i64,
                                   spans: &[(Date, Date)],
                                   from: Date,
                                   to: Date,
                                   week: fn(Date) -> bool| {
            DaysAway::in_window(spans, from, to, week).minutes(declared)
        };
        let week = |day: Date| !matches!(day.weekday(), Weekday::Sat | Weekday::Sun);
        // Monday 5 October to Sunday 1 November: 28 days, 20 of them worked.
        let (from, to) = (d(10, 5), d(11, 1));
        let off = |spans: &[(Date, Date)]| non_working_minutes(9_600, spans, from, to, week);
        assert_eq!(off(&[]), Some(0));
        assert_eq!(off(&[(d(10, 5), d(10, 5))]), Some(480), "the first day");
        assert_eq!(
            off(&[(d(10, 30), d(10, 30))]),
            Some(480),
            "the last working day"
        );
        assert_eq!(
            off(&[(d(10, 9), d(10, 12))]),
            Some(960),
            "a weekend within leave"
        );
        assert_eq!(off(&[(d(10, 10), d(10, 11))]), Some(0), "a weekend alone");
        assert_eq!(off(&[(d(11, 2), d(12, 31))]), Some(0), "after the window");
        assert_eq!(off(&[(d(9, 1), d(10, 4))]), Some(0), "before the window");
        assert_eq!(off(&[(d(9, 1), d(10, 6))]), Some(960), "running into it");
        assert_eq!(
            off(&[(d(10, 5), d(10, 7)), (d(10, 6), d(10, 8))]),
            Some(4 * 480),
            "once"
        );
        assert_eq!(off(&[(d(1, 1), d(12, 31))]), Some(9_600), "all of it");
        // Thirty days hold 20 working ones too, and declare more: away for all of them is still no capacity.
        let all = [(d(1, 1), d(12, 31))];
        assert_eq!(
            non_working_minutes(10_285, &all, d(10, 3), to, week),
            Some(10_285)
        );
        // A Saturday alone is shared over its days; the days are worked by nobody but the declaration.
        let saturday = d(10, 10);
        assert_eq!(
            non_working_minutes(342, &all, saturday, saturday, week),
            Some(342)
        );
        assert_eq!(
            non_working_minutes(342, &[], saturday, saturday, week),
            Some(0)
        );
        assert_eq!(
            non_working_minutes(342, &all, to, from, week),
            Some(0),
            "no window"
        );
        assert_eq!(non_working_minutes(i64::MAX, &all, from, to, week), None);
        // The days are counted whatever is declared.
        assert_eq!(
            DaysAway::in_window(&all, from, to, week),
            DaysAway { away: 20, of: 20 }
        );
        assert_eq!(non_working_minutes(0, &all, from, to, week), Some(0));
    }

    #[test]
    fn a_category_has_a_token_and_an_unknown_one_is_unclassified() {
        assert_eq!(EffortCategory::Capex.token(), "capex");
        assert_eq!(EffortCategory::Opex.token(), "opex");
        assert_eq!(EffortCategory::Unclassified.token(), "unclassified");
        assert_eq!(
            EffortCategory::parse(Some(" CapEx ")),
            EffortCategory::Capex
        );
        assert_eq!(EffortCategory::parse(Some("opex")), EffortCategory::Opex);
        assert_eq!(
            EffortCategory::parse(Some("capital")),
            EffortCategory::Unclassified
        );
        assert_eq!(EffortCategory::parse(None), EffortCategory::Unclassified);
    }

    #[test]
    fn the_small_cell_minimum_and_the_floor_are_settings_with_stated_defaults() {
        assert_eq!(parse_min_group_people(None), 5);
        assert_eq!(parse_min_group_people(Some("10")), 10);
        for bad in ["1", "0", "-3", "many", "1001"] {
            assert_eq!(parse_min_group_people(Some(bad)), 5, "{bad}");
        }
        assert_eq!(parse_floor_minutes(None), 2_400);
        assert_eq!(parse_floor_minutes(Some("2250")), 2_250);
        assert_eq!(parse_floor_minutes(Some("0")), 0);
        for bad in ["-1", "100001", "a week"] {
            assert_eq!(parse_floor_minutes(Some(bad)), 2_400, "{bad}");
        }
    }

    #[test]
    fn a_larger_minimum_withholds_a_group_the_default_would_show() {
        let people = |n: usize| -> Vec<CapacityFact> {
            (0..n)
                .map(|i| CapacityFact {
                    actor_ref: format!("person:{i}"),
                    declared_minutes: 4_800,
                    non_working_minutes: 0,
                    effort_minutes: 2_400,
                })
                .collect()
        };
        assert!(group_of(&people(6), 0, 5).basis_points.is_some());
        let u = group_of(&people(6), 0, 10);
        assert_eq!(u.basis_points, None);
        assert_eq!(u.unavailable, Some(Unavailable::SmallGroup));
    }

    fn entry(actor: &str, minutes: i64, category: EffortCategory, billable: bool) -> EffortFact {
        EffortFact {
            actor_ref: actor.to_string(),
            minutes,
            category,
            billable,
        }
    }

    /// Effort rolls up, and uncategorized effort is reported separately
    /// rather than folded into `opex` — which would flatter the
    /// capitalizable share.
    #[test]
    fn effort_totals_keep_uncategorized_visible() {
        let t = totals(&[
            entry("person:a", 120, EffortCategory::Capex, true),
            entry("person:a", 60, EffortCategory::Opex, false),
            entry("person:b", 30, EffortCategory::Unclassified, false),
        ])
        .expect("a small total fits");
        assert_eq!(t.minutes, 210);
        assert_eq!(t.capex_minutes, 120);
        assert_eq!(t.opex_minutes, 60);
        assert_eq!(t.unclassified_minutes, 30);
        assert_eq!(t.billable_minutes, 120);
        assert!(t.asserted, "effort is always labelled asserted");
    }

    /// An unrecognized category is `Unclassified`, never silently one of
    /// the real two.
    #[test]
    fn an_unknown_category_is_unclassified() {
        assert_eq!(EffortCategory::parse(Some("capex")), EffortCategory::Capex);
        assert_eq!(
            EffortCategory::parse(Some("invented")),
            EffortCategory::Unclassified
        );
        assert_eq!(EffortCategory::parse(None), EffortCategory::Unclassified);
    }

    fn capacity(declared: i64, non_working: i64, effort: i64) -> CapacityFact {
        CapacityFact {
            actor_ref: "person:a".to_string(),
            declared_minutes: declared,
            non_working_minutes: non_working,
            effort_minutes: effort,
        }
    }

    /// Utilization is effort over **available** capacity, and always
    /// ships its numerator and denominator.
    #[test]
    fn utilization_returns_its_own_denominator() {
        let u = utilization_of(&capacity(2_400, 0, 1_200), 0);
        assert_eq!(u.basis_points, Some(5_000));
        assert_eq!(u.available_minutes, 2_400);
        assert_eq!(u.declared_minutes, 2_400);
        assert_eq!(u.effort_minutes, 1_200);
        assert!(u.asserted);
        assert!(!u.at_or_over_capacity);
    }

    /// **The obligation-2 test.** Non-working time leaves the
    /// denominator rather than sitting in it: somebody on leave for the
    /// whole window reports `null` **with a reason**, never `0%`, which
    /// would read as measured idleness.
    #[test]
    fn leave_leaves_the_denominator_and_never_reads_as_zero() {
        let all_leave = utilization_of(&capacity(2_400, 2_400, 0), 0);
        assert_eq!(all_leave.basis_points, None);
        assert_eq!(all_leave.unavailable, Some(Unavailable::AllNonWorking));
        assert_eq!(all_leave.available_minutes, 0);

        // Half the window on leave doubles the utilization of the same
        // effort, because only half the capacity was ever available.
        let half = utilization_of(&capacity(2_400, 1_200, 600), 0);
        assert_eq!(half.basis_points, Some(5_000));
        assert_eq!(half.non_working_minutes, 1_200);
    }

    /// No roster at all is `NoDeclaredCapacity`, distinct from being on
    /// leave — the denominator is unknown, not zero.
    #[test]
    fn no_declared_capacity_is_its_own_reason() {
        let u = utilization_of(&capacity(0, 0, 500), 0);
        assert_eq!(u.basis_points, None);
        assert_eq!(u.unavailable, Some(Unavailable::NoDeclaredCapacity));
    }

    /// Below the floor the figure is withheld with a reason. In a
    /// clinical setting this is a re-identification control.
    #[test]
    fn a_small_denominator_is_suppressed() {
        let u = utilization_of(&capacity(60, 0, 30), DEFAULT_SUPPRESSION_FLOOR_MINUTES);
        assert_eq!(u.basis_points, None);
        assert_eq!(u.unavailable, Some(Unavailable::BelowFloor));
        // The inputs are still returned, so the suppression is visible
        // rather than looking like missing data.
        assert_eq!(u.effort_minutes, 30);
        assert_eq!(u.available_minutes, 60);
    }

    /// At or over capacity is flagged — a warning about the queue, not
    /// an achievement.
    #[test]
    fn at_capacity_is_flagged_as_a_warning() {
        let at = utilization_of(&capacity(2_400, 0, 2_400), 0);
        assert_eq!(at.basis_points, Some(10_000));
        assert!(at.at_or_over_capacity);

        let over = utilization_of(&capacity(2_400, 0, 3_600), 0);
        assert_eq!(over.basis_points, Some(15_000), "over 100% is not clamped");
        assert!(over.at_or_over_capacity);
    }

    /// Team utilization sums the numerator and denominator; it is **not**
    /// a mean of individual ratios, which over unequal denominators is a
    /// different and wrong number.
    #[test]
    fn team_utilization_sums_rather_than_averaging_ratios() {
        let facts = vec![
            CapacityFact {
                actor_ref: "person:a".to_string(),
                declared_minutes: 2_400,
                non_working_minutes: 0,
                effort_minutes: 2_400, // 100%
            },
            CapacityFact {
                actor_ref: "person:b".to_string(),
                declared_minutes: 240,
                non_working_minutes: 0,
                effort_minutes: 0, // 0%
            },
        ];
        let team = team_of(&facts, 0);
        // Summed: 2400 / 2640 ≈ 90.9%. A mean of the two ratios would
        // have said 50%.
        assert_eq!(team.basis_points, Some(9_090));
        assert_ne!(team.basis_points, Some(5_000));
    }

    fn people(n: usize) -> Vec<CapacityFact> {
        (0..n)
            .map(|i| CapacityFact {
                actor_ref: format!("person:{i}"),
                declared_minutes: 2_400,
                non_working_minutes: 0,
                effort_minutes: 1_200,
            })
            .collect()
    }

    /// A group under five people is withheld whole: no figure, and no numerator or denominator
    /// from which one could be made.
    #[test]
    fn a_small_group_is_withheld_whole() {
        for n in 0..MIN_GROUP_PEOPLE {
            let u = group_of(&people(n), 0, MIN_GROUP_PEOPLE);
            assert_eq!(u.basis_points, None, "{n} people");
            assert_eq!(u.unavailable, Some(Unavailable::SmallGroup), "{n} people");
            assert_eq!(
                (
                    u.effort_minutes,
                    u.available_minutes,
                    u.declared_minutes,
                    u.non_working_minutes
                ),
                (0, 0, 0, 0),
                "{n} people"
            );
        }
    }

    #[test]
    fn a_group_of_five_is_reported() {
        let u = group_of(&people(MIN_GROUP_PEOPLE), 0, MIN_GROUP_PEOPLE);
        assert_eq!(u.basis_points, Some(5_000));
        assert_eq!(u.unavailable, None);
        assert_eq!(u.effort_minutes, 6_000);
    }

    /// Untrusted stored values must not panic.
    #[test]
    fn extreme_values_are_total() {
        assert!(
            utilization(&capacity(i64::MAX, i64::MIN, i64::MAX), 0).is_none(),
            "declared - non-working does not fit: no figure, not a bound"
        );
        let u = utilization(&capacity(1, 0, i64::MAX), 0).expect("fits");
        assert!(u.available_minutes >= 0);
        let huge: Vec<EffortFact> = (0..3)
            .map(|_| entry("person:a", i64::MAX, EffortCategory::Capex, true))
            .collect();
        assert!(totals(&huge).is_none(), "no total, not a bound");
        assert!(team_utilization(&[], 0).is_some());
        assert!(
            team_utilization(&[capacity(i64::MAX, 0, 0), capacity(1, 0, 0)], 0).is_none(),
            "a team sum that does not fit gives no figure"
        );
    }

    #[test]
    fn the_settings_default_when_unset_and_a_person_at_the_floor_is_counted() {
        if std::env::var_os("PROJECT_PORTFOLIO_MANAGEMENT_SUPPRESSION_FLOOR_MINUTES").is_none() {
            assert_eq!(floor_minutes(), DEFAULT_SUPPRESSION_FLOOR_MINUTES);
        }
        if std::env::var_os("PROJECT_PORTFOLIO_MANAGEMENT_MIN_GROUP_PEOPLE").is_none() {
            assert_eq!(min_group_people(), MIN_GROUP_PEOPLE);
        }
        let fact = |declared| CapacityFact {
            actor_ref: "person:1".into(),
            declared_minutes: declared,
            non_working_minutes: 0,
            effort_minutes: 1_200,
        };
        let at = utilization(&fact(2_400), 2_400).unwrap();
        assert_eq!((at.unavailable, at.basis_points), (None, Some(5_000)));
        assert_eq!(
            utilization(&fact(2_399), 2_400).unwrap().unavailable,
            Some(Unavailable::BelowFloor)
        );
    }
}
