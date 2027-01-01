//! The drum and the pipeline (CC-5). Pure rules; the database work is in `project_portfolio_management::controllers::drum`.
//!
//! Across a portfolio the **drum** is the constrained resource: here a skill pool (DP-10). Each project
//! asks the drum for some capacity on some days; when the projects together ask for more than the drum
//! has, the projects are **staggered**: a later project's start is proposed to move until the drum can
//! carry it, with a **capacity buffer** (calendar days) clear of every use of the drum, before it and
//! after it, of the projects already placed that the drum could not carry at the same time (AU-264). A
//! project placed later that keeps its own dates is not asked for the buffer.
//! Projects are taken in order of when they first need the drum, then by name. The proposal is a pure
//! function of its input; nothing is ever moved.
//!
//! Capacity is counted in milli-FTE and days are calendar days, as in the capacity heatmap.

#![expect(missing_docs)]

use crate::datetime::Date;
use serde::Serialize;
use uuid::Uuid;

/// Capacity asked of the drum over a range of days (inclusive).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Segment {
    pub start: Date,
    pub end: Date,
    pub milli_fte: i64,
}

#[derive(Debug, Clone)]
pub struct Project {
    pub plan: Uuid,
    pub name: String,
    pub segments: Vec<Segment>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    /// The drum can carry it where it is.
    AsPlanned,
    /// Proposed to start later.
    Staggered,
    /// It asks more than the drum has even alone; staggering cannot help.
    ExceedsDrum,
    /// No start within the search was found.
    NoSlot,
}

#[derive(Debug, Clone, Serialize)]
pub struct Placement {
    pub plan: Uuid,
    pub name: String,
    pub outcome: Outcome,
    pub first_use: Date,
    pub last_use: Date,
    pub peak_milli_fte: i64,
    pub delay_days: i64,
    pub proposed_first_use: Date,
    /// In words: what it needs, what it overlaps and what moved.
    pub explanation: String,
}

/// Most candidate start offsets tried per project, to bound the search.
const MAX_CANDIDATES: usize = 400;
/// Furthest a project may be moved, in calendar days; beyond it the outcome is `NoSlot`.
const MAX_DELAY_DAYS: i64 = 1_500;

/// A copy of a segment moved by whole calendar days, with the same load.
fn shift(s: &Segment, days: i64) -> Option<Segment> {
    Some(Segment {
        start: s.start.plus_days(days)?,
        end: s.end.plus_days(days)?,
        milli_fte: s.milli_fte,
    })
}

/// Total milli-FTE asked on one day by all segments covering it (ends inclusive).
fn load_at(day: Date, segs: &[Segment]) -> i64 {
    segs.iter()
        .filter(|s| s.start <= day && day <= s.end)
        .map(|s| s.milli_fte)
        .sum()
}

/// Each segment's start with the whole load on that day. The load rises only where a segment starts. Quadratic in
/// `placed`, so it is built once for a project and not for each start tried.
fn rises(placed: &[Segment]) -> Vec<(Date, i64)> {
    placed
        .iter()
        .map(|s| (s.start, load_at(s.start, placed)))
        .collect()
}

/// Whether a day on which `moved` uses the drum is within `buffer` days of one on which, with everything in `placed`
/// counted, the drum could not carry both. With no buffer: whether the drum is over its capacity on a day of `moved`.
/// Load elsewhere is not its doing: a project that asks more than the drum has in March says nothing about June (AU-125).
/// `rises` is [`rises`] of `placed`; with no buffer it is not needed and may be empty.
fn crowds(
    moved: &[Segment],
    placed: &[Segment],
    rises: &[(Date, i64)],
    buffer: i64,
    capacity: i64,
) -> bool {
    // So the days of `moved` to look at are its own starts, and the first days whose buffer reaches another start.
    moved
        .iter()
        .map(|s| s.start)
        .chain(placed.iter().filter_map(|s| s.start.plus_days(-buffer)))
        .filter(|day| moved.iter().any(|m| m.start <= *day && *day <= m.end))
        .any(|day| {
            let from = day.plus_days(-buffer).unwrap_or(day);
            let near = rises
                .iter()
                .filter(|(start, _)| (*start - day).num_days().abs() <= buffer)
                .map(|(_, load)| *load)
                .fold(load_at(from, placed), i64::max);
            load_at(day, moved) + near > capacity
        })
}

/// The highest load, taken at every day a segment starts.
fn peak(segs: &[Segment]) -> i64 {
    segs.iter()
        .map(|s| load_at(s.start, segs))
        .max()
        .unwrap_or(0)
}

/// Format milli-FTE as FTE with two decimals (truncated, not rounded) for the explanation text.
fn fte(m: i64) -> String {
    let sign = if m < 0 { "-" } else { "" };
    let m = m.unsigned_abs();
    format!("{sign}{}.{:02}", m / 1000, (m % 1000) / 10)
}

/// Stagger `projects` against a drum of `capacity_milli` with `buffer_days` between successive projects.
#[must_use]
#[expect(clippy::too_many_lines)]
pub fn stagger(projects: &[Project], capacity_milli: i64, buffer_days: i64) -> Vec<Placement> {
    let mut order: Vec<&Project> = projects.iter().filter(|p| !p.segments.is_empty()).collect();
    order.sort_by_key(|p| {
        (
            p.segments.iter().map(|s| s.start).min(),
            p.name.to_lowercase(),
            p.plan,
        )
    });
    // The flag says that the project was moved: its dates in `placed` are then proposals.
    let mut placed: Vec<(Uuid, String, Vec<Segment>, bool)> = Vec::new();
    let mut out = Vec::new();
    for p in order {
        // `order` holds only projects with segments, so both are `Some`; a project without any is left out.
        let (Some(first), Some(last)) = (
            p.segments.iter().map(|s| s.start).min(),
            p.segments.iter().map(|s| s.end).max(),
        ) else {
            continue;
        };
        let own_peak = peak(&p.segments);
        let all_placed: Vec<Segment> = placed
            .iter()
            .flat_map(|(_, _, s, _)| s.iter().copied())
            .collect();
        let fits = |delay: i64, buffer: i64, rises: &[(Date, i64)]| {
            // A move past the range of a `Date` is not a fit.
            let Some(moved) = p
                .segments
                .iter()
                .map(|s| shift(s, delay))
                .collect::<Option<Vec<_>>>()
            else {
                return false;
            };
            !crowds(&moved, &all_placed, rises, buffer, capacity_milli)
        };
        let placement = |outcome: Outcome, delay: i64, explanation: String| Placement {
            plan: p.plan,
            name: p.name.clone(),
            outcome,
            first_use: first,
            last_use: last,
            peak_milli_fte: own_peak,
            delay_days: delay,
            // A project that cannot be moved keeps its first use.
            proposed_first_use: first.plus_days(delay).unwrap_or(first),
            explanation,
        };
        let needs = format!(
            "{} needs up to {} FTE of the drum from {first} to {last}",
            p.name,
            fte(own_peak)
        );
        if own_peak > capacity_milli {
            placed.push((p.plan, p.name.clone(), p.segments.clone(), false));
            out.push(placement(
                Outcome::ExceedsDrum,
                0,
                format!(
                    "{needs}, and the drum has {} FTE: staggering cannot fix it, because the project alone asks for more than the drum has.",
                    fte(capacity_milli)
                ),
            ));
            continue;
        }
        // A project that the drum carries where it is keeps its dates; only one that moves is given a buffer.
        if fits(0, 0, &[]) {
            placed.push((p.plan, p.name.clone(), p.segments.clone(), false));
            out.push(placement(
                Outcome::AsPlanned,
                0,
                format!("{needs}; the drum ({} FTE) carries it with the projects already placed, so it keeps its dates.", fte(capacity_milli)),
            ));
            continue;
        }
        // Who it collides with where it is.
        let blockers: Vec<String> = placed
            .iter()
            .filter(|(_, _, segs, _)| {
                segs.iter().any(|a| {
                    p.segments
                        .iter()
                        .any(|b| a.start <= b.end && b.start <= a.end)
                })
            })
            .map(|(_, n, ..)| n.clone())
            .collect();
        let mut candidates: Vec<(i64, String, Date, bool)> = placed
            .iter()
            .flat_map(|(_, name, segs, proposed)| {
                segs.iter().filter_map(move |s| {
                    let free_from = s.end.plus_days(1 + buffer_days)?;
                    Some((
                        (free_from - first).num_days(),
                        name.clone(),
                        s.end,
                        *proposed,
                    ))
                })
            })
            // A later start only: a delay of 0 is where `fits` with no delay already failed.
            .filter(|(d, ..)| (1..=MAX_DELAY_DAYS).contains(d))
            .collect();
        candidates.sort();
        candidates.dedup_by_key(|c| c.0);
        let more_starts = candidates.len() > MAX_CANDIDATES;
        candidates.truncate(MAX_CANDIDATES);
        // `fits` moved every segment, so the move below succeeds too; a miss reads as no slot.
        let rising = rises(&all_placed);
        let slot = candidates
            .into_iter()
            .find(|(d, ..)| fits(*d, buffer_days, &rising))
            .and_then(|(d, after, ends, proposed)| {
                let moved = p
                    .segments
                    .iter()
                    .map(|s| shift(s, d))
                    .collect::<Option<Vec<Segment>>>()?;
                Some((d, after, ends, proposed, moved))
            });
        if let Some((d, after, ends, proposed, moved)) = slot {
            // A use that was itself moved has a date that no booking has.
            let proposed = if proposed { "proposed " } else { "" };
            {
                placed.push((p.plan, p.name.clone(), moved, true));
                out.push(placement(
                    Outcome::Staggered,
                    d,
                    format!(
                        "{needs}, while {} already use{} the drum in those days and it has {} FTE. Proposed: start {d} day{} later, after {after}'s {proposed}drum use that ends on {ends}, plus a {buffer_days}-day capacity buffer. This is a proposal; no date has been changed.",
                        blockers.join(" and "),
                        if blockers.len() == 1 { "s" } else { "" },
                        fte(capacity_milli),
                        if d == 1 { "" } else { "s" },
                    ),
                ));
            }
        } else {
            {
                placed.push((p.plan, p.name.clone(), p.segments.clone(), false));
                let found = if more_starts {
                    format!("none of the first {MAX_CANDIDATES} possible starts fits")
                } else {
                    format!("no start within {MAX_DELAY_DAYS} days fits")
                };
                out.push(placement(
                    Outcome::NoSlot,
                    0,
                    format!(
                        "{needs}, while {} use the drum in those days; {found}, so it is left where it is.",
                        blockers.join(" and ")
                    ),
                ));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(m: u32, day: u32) -> Date {
        Date::from_ymd_opt(2026, m, day).unwrap()
    }

    fn project(n: u128, name: &str, from: Date, to: Date, milli: i64) -> Project {
        Project {
            plan: Uuid::from_u128(n),
            name: name.into(),
            segments: vec![Segment {
                start: from,
                end: to,
                milli_fte: milli,
            }],
        }
    }

    #[test]
    fn two_projects_needing_the_drum_at_once_are_staggered_and_it_is_explained() {
        // The drum has 1.0 FTE. Both ask for 1.0 FTE in March; the later one waits, with a 7-day buffer.
        let ps = [
            project(1, "Apollo", d(3, 2), d(3, 31), 1000),
            project(2, "Gemini", d(3, 9), d(4, 3), 1000),
        ];
        let out = stagger(&ps, 1000, 7);
        assert_eq!(out[0].outcome, Outcome::AsPlanned);
        assert_eq!(out[1].outcome, Outcome::Staggered);
        // Apollo's last use is 31 March; one day after plus 7 is 8 April; Gemini's first use is 9 March.
        assert_eq!(out[1].proposed_first_use, d(4, 8));
        assert_eq!(out[1].delay_days, 30);
        assert!(
            out[1].explanation.contains("Apollo")
                && out[1].explanation.contains("7-day capacity buffer"),
            "{}",
            out[1].explanation
        );
        assert!(out[1].explanation.contains("no date has been changed"));
    }

    #[test]
    fn projects_that_fit_together_keep_their_dates() {
        let ps = [
            project(1, "A", d(3, 2), d(3, 31), 400),
            project(2, "B", d(3, 9), d(4, 3), 500),
        ];
        let out = stagger(&ps, 1000, 7);
        assert!(
            out.iter()
                .all(|p| p.outcome == Outcome::AsPlanned && p.delay_days == 0)
        );
    }

    #[test]
    fn a_project_that_alone_exceeds_the_drum_is_not_staggered() {
        let out = stagger(&[project(1, "Big", d(3, 2), d(3, 31), 2500)], 1000, 7);
        assert_eq!(out[0].outcome, Outcome::ExceedsDrum);
        assert_eq!(out[0].delay_days, 0);
        assert!(out[0].explanation.contains("alone"));
    }

    /// AU-125: load the drum cannot carry counts only on its own days.
    #[test]
    fn a_project_that_exceeds_the_drum_does_not_hold_up_one_on_other_days() {
        let ps = [
            project(1, "Big", d(3, 2), d(3, 31), 2500),
            project(2, "Small", d(6, 1), d(6, 30), 200),
            project(3, "Beside", d(3, 30), d(4, 10), 200),
        ];
        let out = stagger(&ps, 1000, 7);
        let of = |n: &str| out.iter().find(|p| p.name == n).unwrap();
        assert_eq!(of("Big").outcome, Outcome::ExceedsDrum);
        assert_eq!(of("Small").outcome, Outcome::AsPlanned);
        assert_eq!(of("Small").delay_days, 0);
        // One on the same days still waits: Big's last use is 31 March, so a day and the 7-day buffer later.
        assert_eq!(of("Beside").outcome, Outcome::Staggered);
        assert_eq!(of("Beside").proposed_first_use, d(4, 8));
    }

    /// The load is measured inside the moved work too, not only where it starts.
    #[test]
    fn a_collision_in_the_middle_of_the_work_is_seen() {
        let ps = [
            project(1, "Early", d(3, 1), d(3, 2), 1000),
            Project {
                plan: Uuid::from_u128(2),
                name: "Two parts".into(),
                segments: vec![
                    Segment {
                        start: d(3, 3),
                        end: d(3, 4),
                        milli_fte: 100,
                    },
                    Segment {
                        start: d(3, 20),
                        end: d(3, 25),
                        milli_fte: 900,
                    },
                ],
            },
            project(3, "Long", d(3, 10), d(3, 31), 500),
        ];
        let out = stagger(&ps, 1000, 0);
        let long = out.iter().find(|p| p.name == "Long").unwrap();
        assert_eq!(long.outcome, Outcome::Staggered);
        assert_eq!(long.proposed_first_use, d(3, 26));
    }

    #[test]
    fn the_order_is_by_first_need_then_name_and_does_not_depend_on_input_order() {
        let a = project(1, "Zed", d(3, 2), d(3, 31), 1000);
        let b = project(2, "Alpha", d(3, 2), d(3, 31), 1000);
        let one = stagger(&[a.clone(), b.clone()], 1000, 0);
        let two = stagger(&[b, a], 1000, 0);
        let names = |v: &[Placement]| {
            v.iter()
                .map(|p| (p.name.clone(), p.delay_days))
                .collect::<Vec<_>>()
        };
        assert_eq!(names(&one), names(&two));
        assert_eq!(one[0].name, "Alpha", "ties go to the name");
        assert_eq!(
            one[1].delay_days, 30,
            "with no buffer it starts the day after"
        );
    }

    /// Only so many starts are tried, and the sentence says which it was: no start fits, or none of those tried does.
    #[test]
    fn a_search_that_stopped_says_that_it_did() {
        let first = d(1, 1);
        let on = |n: i64| first.plus_days(n).unwrap();
        // The drum is taken for `days` days, each by itself, so that each gives one start to try; then in one piece.
        let waits = |days: i64, then: i64| {
            let mut segments: Vec<Segment> = (0..days)
                .map(|n| Segment {
                    start: on(n),
                    end: on(n),
                    milli_fte: 1000,
                })
                .collect();
            if then > 0 {
                segments.push(Segment {
                    start: on(days),
                    end: on(then),
                    milli_fte: 1000,
                });
            }
            let holds = Project {
                plan: Uuid::from_u128(1),
                name: "A".into(),
                segments,
            };
            stagger(&[holds, project(2, "B", first, first, 1000)], 1000, 0).remove(1)
        };
        let last_tried = waits(400, 0);
        assert_eq!(
            (last_tried.outcome, last_tried.delay_days),
            (Outcome::Staggered, 400)
        );
        let stopped = waits(401, 0);
        assert_eq!(stopped.outcome, Outcome::NoSlot);
        assert!(
            stopped
                .explanation
                .contains("none of the first 400 possible starts fits"),
            "{}",
            stopped.explanation
        );
        // 400 starts, all tried; the next is past the furthest move.
        let all_tried = waits(400, 1_600);
        assert_eq!(all_tried.outcome, Outcome::NoSlot);
        assert!(
            all_tried
                .explanation
                .contains("no start within 1500 days fits"),
            "{}",
            all_tried.explanation
        );
    }

    #[test]
    fn a_third_project_waits_for_both() {
        let ps = [
            project(1, "A", d(3, 2), d(3, 10), 1000),
            project(2, "B", d(3, 2), d(3, 20), 1000),
            project(3, "C", d(3, 2), d(3, 5), 1000),
        ];
        let out = stagger(&ps, 1000, 0);
        let c = out.iter().find(|p| p.name == "C").unwrap();
        // A is placed first (earliest start, then name), B waits for A, C waits for both.
        assert!(c.proposed_first_use > d(3, 20), "{c:?}");
    }

    /// A project of several uses of the drum.
    fn blocks(n: u128, name: &str, uses: &[(Date, Date, i64)]) -> Project {
        Project {
            plan: Uuid::from_u128(n),
            name: name.into(),
            segments: uses
                .iter()
                .map(|&(start, end, milli_fte)| Segment {
                    start,
                    end,
                    milli_fte,
                })
                .collect(),
        }
    }

    /// AU-264: Beta was put on 18 and 19 March, the day before Alpha takes the drum again, and was told it came after
    /// "Alpha's last drum use plus a 7-day capacity buffer".
    #[test]
    fn the_buffer_is_kept_before_a_later_use_of_the_drum_too() {
        let alpha = blocks(
            1,
            "Alpha",
            &[(d(3, 1), d(3, 10), 1000), (d(3, 20), d(4, 10), 1000)],
        );
        let beta = project(2, "Beta", d(3, 1), d(3, 2), 1000);
        let out = stagger(&[alpha, beta], 1000, 7);
        assert_eq!(
            out[1].proposed_first_use,
            d(4, 18),
            "{}",
            out[1].explanation
        );
        assert!(
            out[1].explanation.contains(
                "after Alpha's drum use that ends on 2026-04-10, plus a 7-day capacity buffer"
            ),
            "{}",
            out[1].explanation
        );
    }

    /// A gap that holds the project with a buffer on each side is used, and the sentence names the use it follows.
    #[test]
    fn a_gap_wide_enough_for_both_buffers_is_used_and_the_use_before_it_is_named() {
        let beta = || project(2, "Beta", d(3, 1), d(3, 2), 1000);
        // Beta would be on 18 and 19 March: 27 March leaves 7 free days, 26 March only 6.
        for (next, placed) in [(27, d(3, 18)), (26, d(4, 18))] {
            let alpha = blocks(
                1,
                "Alpha",
                &[(d(3, 1), d(3, 10), 1000), (d(3, next), d(4, 10), 1000)],
            );
            let out = stagger(&[alpha, beta()], 1000, 7);
            assert_eq!(
                out[1].proposed_first_use, placed,
                "next use on {next} March"
            );
            if next == 27 {
                assert!(
                    out[1]
                        .explanation
                        .contains("after Alpha's drum use that ends on 2026-03-10,"),
                    "{}",
                    out[1].explanation
                );
            }
        }
    }

    /// The buffer is measured from every day of the moved work, not only from where it starts.
    #[test]
    fn a_later_use_near_the_end_of_the_moved_work_is_seen() {
        // Ten days from 18 March end on the 27th: 4 April leaves 7 free days, 3 April only 6.
        for (next, placed) in [(4, d(3, 18)), (3, d(4, 12))] {
            let alpha = blocks(
                1,
                "Alpha",
                &[(d(3, 1), d(3, 10), 1000), (d(4, next), d(4, 4), 1000)],
            );
            let beta = project(2, "Beta", d(3, 1), d(3, 10), 1000);
            let out = stagger(&[alpha, beta], 1000, 7);
            assert_eq!(
                out[1].proposed_first_use, placed,
                "next use on {next} April"
            );
        }
    }

    /// A start offered by a short use is not taken while a longer one has only just ended.
    #[test]
    fn the_buffer_is_kept_after_a_longer_use_too() {
        let ps = [
            project(1, "Ant", d(3, 1), d(3, 3), 400),
            project(2, "Bee", d(3, 1), d(3, 10), 600),
            project(3, "Cat", d(3, 2), d(3, 3), 600),
        ];
        let out = stagger(&ps, 1000, 7);
        assert_eq!(
            out[2].proposed_first_use,
            d(3, 18),
            "{}",
            out[2].explanation
        );
        assert!(
            out[2]
                .explanation
                .contains("after Bee's drum use that ends on 2026-03-10,"),
            "{}",
            out[2].explanation
        );
    }

    /// AU-264: the use a start follows may itself be a proposal, whose date no booking has.
    #[test]
    fn a_use_that_was_itself_moved_is_said_to_be_proposed() {
        let ps = [
            project(1, "Alpha", d(3, 1), d(3, 10), 1000),
            project(2, "Beta", d(3, 1), d(3, 2), 1000),
            project(3, "Gamma", d(3, 1), d(3, 2), 1000),
        ];
        let out = stagger(&ps, 1000, 7);
        // Beta is booked to 2 March and proposed to 19 March.
        assert!(
            out[2]
                .explanation
                .contains("after Beta's proposed drum use that ends on 2026-03-19,"),
            "{}",
            out[2].explanation
        );
        assert!(
            out[1]
                .explanation
                .contains("after Alpha's drum use that ends on 2026-03-10,"),
            "{}",
            out[1].explanation
        );
    }

    /// No buffer is asked between two uses that the drum can carry at once.
    #[test]
    fn a_use_that_the_drum_can_share_needs_no_buffer() {
        let alpha = blocks(
            1,
            "Alpha",
            &[(d(3, 1), d(3, 10), 1000), (d(3, 20), d(4, 10), 400)],
        );
        let beta = project(2, "Beta", d(3, 1), d(3, 2), 600);
        let out = stagger(&[alpha, beta], 1000, 7);
        assert_eq!(out[1].proposed_first_use, d(3, 18));
    }

    #[test]
    fn fte_is_written_with_two_decimals_truncated() {
        assert_eq!(
            [fte(1250), fte(999), fte(5), fte(0), fte(-1250)],
            ["1.25", "0.99", "0.00", "0.00", "-1.25"]
        );
    }

    #[test]
    fn only_the_projects_in_the_same_days_are_named_and_a_move_is_never_earlier() {
        // Z early in February, B 1-3 March, A 4-10 March, each at the whole drum. C (8-12 March) collides with A only.
        // Moving C to just after Z would fit, but a proposal only ever delays: C starts the day after A.
        let ps = [
            project(1, "Z", d(2, 1), d(2, 2), 1000),
            project(2, "B", d(3, 1), d(3, 3), 1000),
            project(3, "A", d(3, 4), d(3, 10), 1000),
            project(4, "C", d(3, 8), d(3, 12), 1000),
        ];
        let out = stagger(&ps, 1000, 0);
        let c = out.iter().find(|p| p.name == "C").unwrap();
        assert_eq!(c.outcome, Outcome::Staggered);
        assert_eq!(c.delay_days, 3);
        assert!(
            c.explanation.contains("while A already uses the drum"),
            "{}",
            c.explanation
        );
    }

    #[test]
    fn a_negative_fte_below_one_keeps_its_sign() {
        assert_eq!(
            [fte(-500), fte(-5), fte(i64::MIN)],
            ["-0.50", "-0.00", "-9223372036854775.80"]
        );
    }
}
