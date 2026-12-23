//! Pure PPM Phase-B visibility rules (spec/15-roadmap PPM-6/7/8/9):
//! flexible-date parsing, dependency cycle detection, finish-start
//! violation checks, the critical path, RAG health, capacity
//! arithmetic, and CSV escaping — DB-free and unit-tested.

use std::collections::{HashMap, HashSet};

use crate::datetime::Date;
use uuid::Uuid;

/// Parse the matcher's flexible date shape (`YYYY`, `YYYY-MM`, or
/// `YYYY-MM-DD`). `end_of_period` selects the last day of a partial
/// period (for `target_date`) vs the first (for `start_date`).
#[must_use]
pub fn parse_flex_date(value: &str, end_of_period: bool) -> Option<Date> {
    let value = value.trim();
    if let Ok(date) = Date::parse_from_str(value, "%Y-%m-%d") {
        return Some(date);
    }
    if value.len() == 7 {
        let year: i32 = value.get(0..4)?.parse().ok()?;
        let month: u32 = value.get(5..7)?.parse().ok()?;
        let first = Date::from_ymd_opt(year, month, 1)?;
        return if end_of_period {
            Some(last_day_of_month(first))
        } else {
            Some(first)
        };
    }
    if value.len() == 4 {
        let year: i32 = value.parse().ok()?;
        return if end_of_period {
            Date::from_ymd_opt(year, 12, 31)
        } else {
            Date::from_ymd_opt(year, 1, 1)
        };
    }
    None
}

/// The last day of the month containing `date`.
fn last_day_of_month(date: Date) -> Date {
    let (year, month) = (date.year(), date.month());
    let next = if month == 12 {
        Date::from_ymd_opt(year + 1, 1, 1)
    } else {
        Date::from_ymd_opt(year, month + 1, 1)
    };
    next.and_then(|d| d.pred_opt()).unwrap_or(date)
}

/// Whether adding the edge `predecessor → successor` to `edges` would
/// create a cycle (i.e. `predecessor` is already reachable **from**
/// `successor`). DFS over the existing edge list; also true for a
/// self-edge.
#[must_use]
pub fn would_create_cycle(edges: &[(Uuid, Uuid)], predecessor: Uuid, successor: Uuid) -> bool {
    if predecessor == successor {
        return true;
    }
    let mut adjacency: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    for (from, to) in edges {
        adjacency.entry(*from).or_default().push(*to);
    }
    let mut stack = vec![successor];
    let mut seen = HashSet::new();
    while let Some(node) = stack.pop() {
        if node == predecessor {
            return true;
        }
        if seen.insert(node)
            && let Some(nexts) = adjacency.get(&node)
        {
            stack.extend(nexts.iter().copied());
        }
    }
    false
}

/// Links between plans and tasks as a graph: built once, it takes each new link as it is made.
#[derive(Debug, Default)]
pub struct LinkGraph {
    next: HashMap<Uuid, HashSet<Uuid>>,
}

impl LinkGraph {
    /// Add the link `predecessor → successor`.
    pub fn insert(&mut self, predecessor: Uuid, successor: Uuid) {
        self.next.entry(predecessor).or_default().insert(successor);
    }

    /// Whether that very link is there.
    #[must_use]
    pub fn contains(&self, predecessor: Uuid, successor: Uuid) -> bool {
        self.next
            .get(&predecessor)
            .is_some_and(|n| n.contains(&successor))
    }

    /// Everything that comes after `start`, itself included, by ways that touch nothing in `gone`. The link
    /// `predecessor → successor` closes a loop when `predecessor` comes after `successor`.
    #[must_use]
    pub fn after(&self, start: Uuid, gone: &[Uuid]) -> HashSet<Uuid> {
        let mut seen: HashSet<Uuid> = gone.iter().copied().collect();
        let mut found = HashSet::new();
        let mut stack = vec![start];
        while let Some(node) = stack.pop() {
            if seen.insert(node) {
                found.insert(node);
                stack.extend(self.next.get(&node).into_iter().flatten());
            }
        }
        found
    }
}

impl FromIterator<(Uuid, Uuid)> for LinkGraph {
    fn from_iter<I: IntoIterator<Item = (Uuid, Uuid)>>(links: I) -> Self {
        let mut graph = Self::default();
        for (predecessor, successor) in links {
            graph.insert(predecessor, successor);
        }
        graph
    }
}

/// One plan's schedule facts.
#[derive(Debug, Clone, Copy)]
pub struct ScheduleItem {
    /// The item's pid.
    pub pid: Uuid,
    /// Parsed start (first day of the flexible period).
    pub start: Option<Date>,
    /// Parsed target (last day of the flexible period).
    pub end: Option<Date>,
}

/// A finish-start edge with lag.
#[derive(Debug, Clone, Copy)]
pub struct ScheduleEdge {
    /// The edge's pid.
    pub pid: Uuid,
    /// Must finish first.
    pub predecessor: Uuid,
    /// May start `lag_days` after the predecessor finishes.
    pub successor: Uuid,
    /// Lag in calendar days (may be 0, or negative for a lead).
    pub lag_days: i32,
    /// Relationship type. [`violations`] judges finish-to-start edges only.
    pub kind: crate::cpm::Kind,
}

/// A violated finish-start constraint: the successor starts before
/// `earliest_start` (predecessor end + lag).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct Violation {
    /// The offending edge.
    pub edge_pid: Uuid,
    /// The predecessor item.
    pub predecessor: Uuid,
    /// The successor item.
    pub successor: Uuid,
    /// Predecessor end + lag.
    pub earliest_start: Date,
    /// The successor's actual planned start.
    pub actual_start: Date,
}

/// Check every edge whose endpoints both carry the needed dates; an
/// edge with a missing date on either side cannot be judged and is
/// skipped (the schedule view lists undated items separately).
#[must_use]
pub fn violations(items: &[ScheduleItem], edges: &[ScheduleEdge]) -> Vec<Violation> {
    let by_pid: HashMap<Uuid, &ScheduleItem> = items.iter().map(|i| (i.pid, i)).collect();
    let mut out = Vec::new();
    for edge in edges.iter().filter(|e| e.kind == crate::cpm::Kind::Fs) {
        let (Some(pred), Some(succ)) = (by_pid.get(&edge.predecessor), by_pid.get(&edge.successor))
        else {
            continue;
        };
        let (Some(pred_end), Some(succ_start)) = (pred.end, succ.start) else {
            continue;
        };
        // An earliest start outside the range of a `Date` cannot be reported as a date, so the edge is not checked.
        let earliest = if edge.lag_days >= 0 {
            pred_end.checked_add_days(crate::datetime::Days::new(
                u64::try_from(edge.lag_days).unwrap_or(0),
            ))
        } else {
            pred_end.checked_sub_days(crate::datetime::Days::new(u64::from(
                edge.lag_days.unsigned_abs(),
            )))
        };
        let Some(earliest) = earliest else {
            continue;
        };
        if succ_start < earliest {
            out.push(Violation {
                edge_pid: edge.pid,
                predecessor: edge.predecessor,
                successor: edge.successor,
                earliest_start: earliest,
                actual_start: succ_start,
            });
        }
    }
    out
}

/// The **critical path**: the chain of dependent items with the
/// largest total duration (calendar days, inclusive; undated items count 0).
/// Edges are cycle-free by construction (insert-time check), so a
/// memoized longest-path walk terminates.
#[must_use]
pub fn critical_path(items: &[ScheduleItem], edges: &[ScheduleEdge]) -> Vec<Uuid> {
    // Memoized best (total, path) starting at each node.
    fn best(
        node: Uuid,
        duration: &HashMap<Uuid, i64>,
        successors: &HashMap<Uuid, Vec<(Uuid, i64)>>,
        memo: &mut HashMap<Uuid, (i64, Vec<Uuid>)>,
    ) -> (i64, Vec<Uuid>) {
        if let Some(hit) = memo.get(&node) {
            return hit.clone();
        }
        let own = *duration.get(&node).unwrap_or(&0);
        let mut result = (own, vec![node]);
        if let Some(nexts) = successors.get(&node) {
            for (next, lag) in nexts {
                let (tail_total, tail_path) = best(*next, duration, successors, memo);
                // The chain's length includes the lag on each edge (F-6: it
                // used to be ignored, so a lagged chain looked shorter).
                if own + lag + tail_total > result.0 {
                    let mut path = vec![node];
                    path.extend(tail_path.iter().copied());
                    result = (own + lag + tail_total, path);
                }
            }
        }
        memo.insert(node, result.clone());
        result
    }
    let duration: HashMap<Uuid, i64> = items
        .iter()
        .map(|i| {
            let days = match (i.start, i.end) {
                (Some(start), Some(end)) if end >= start => (end - start).num_days() + 1,
                _ => 0,
            };
            (i.pid, days)
        })
        .collect();
    let mut successors: HashMap<Uuid, Vec<(Uuid, i64)>> = HashMap::new();
    for edge in edges {
        successors
            .entry(edge.predecessor)
            .or_default()
            .push((edge.successor, i64::from(edge.lag_days)));
    }
    let mut memo = HashMap::new();
    let mut top: (i64, Vec<Uuid>) = (0, Vec::new());
    for item in items {
        let candidate = best(item.pid, &duration, &successors, &mut memo);
        if candidate.0 > top.0 {
            top = candidate;
        }
    }
    top.1
}

/// RAG health for one plan — a documented heuristic, not a
/// score: **red** when a risk has materialized, the target date has
/// passed on an unfinished item, or the budget is overrun; **amber**
/// when any open risk has exposure ≥ 15 or a schedule dependency is
/// violated; else **green**.
#[must_use]
pub fn rag(
    finished: bool,
    target: Option<Date>,
    today: Date,
    materialized_risks: usize,
    max_open_exposure: i32,
    budget_overrun: bool,
    has_violation: bool,
) -> &'static str {
    if materialized_risks > 0 || budget_overrun || (!finished && target.is_some_and(|t| t < today))
    {
        "red"
    } else if max_open_exposure >= 15 || has_violation {
        "amber"
    } else {
        "green"
    }
}

/// A person's summed allocation percentage over a window: every
/// active allocation whose `[start, end]` overlaps `[from, to]`
/// counts in full (the conservative reading — concurrent commitments
/// add). Over 100 ⇒ over-allocated.
#[must_use]
pub fn summed_percent(
    allocations: &[(i32, Option<Date>, Option<Date>)],
    from: Date,
    to: Date,
) -> i64 {
    allocations
        .iter()
        .filter(|(_, start, end)| start.is_none_or(|s| s <= to) && end.is_none_or(|e| e >= from))
        .map(|(percent, _, _)| i64::from(*percent))
        .sum()
}

/// One required-tag's status against a resolved skill set (T-28c).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SkillStatus {
    /// The resolved skill set names this tag.
    Covered,
    /// The resolved skill set was read and does not name this tag.
    Missing,
    /// No skill set could be resolved for the assigned person (an
    /// unreachable worker record, a non-worker reference, or no
    /// resolver configured) — never reported as `Missing`, since
    /// that would claim a fact nothing actually checked.
    Unknown,
}

/// One allocation's skill-gap finding, naming the tag, the status, and
/// (for [`SkillStatus::Unknown`]) why nothing could be resolved.
#[derive(Debug, Clone, serde::Serialize)]
pub struct SkillGapFinding {
    /// The allocation this finding is about.
    pub allocation_pid: Uuid,
    /// The person assigned to that allocation.
    pub person_ref: String,
    /// The required tag this finding is about.
    pub tag: String,
    /// Covered, missing, or unknown.
    pub status: SkillStatus,
    /// Why the status is [`SkillStatus::Unknown`] — absent otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// Compare one allocation's required tags against its resolved skill
/// set (`None` when resolution failed for any reason — see
/// [`SkillStatus::Unknown`]). Pure: the caller does the resolving.
#[must_use]
pub fn skill_gap(
    allocation_pid: Uuid,
    person_ref: &str,
    skills_required: &[String],
    resolved: Option<&[String]>,
    unresolved_reason: Option<&str>,
) -> Vec<SkillGapFinding> {
    skills_required
        .iter()
        .map(|tag| {
            let (status, reason) = match resolved {
                Some(held) if held.iter().any(|h| h == tag) => (SkillStatus::Covered, None),
                Some(_) => (SkillStatus::Missing, None),
                None => (
                    SkillStatus::Unknown,
                    Some(
                        unresolved_reason
                            .unwrap_or("skill set could not be resolved")
                            .to_string(),
                    ),
                ),
            };
            SkillGapFinding {
                allocation_pid,
                person_ref: person_ref.to_string(),
                tag: tag.clone(),
                status,
                reason,
            }
        })
        .collect()
}

/// One CSV field, formulas defused: the one rule for every CSV the service writes (CQ-1).
pub use crate::csv_cell::field as csv_field;

#[cfg(test)]
mod tests {
    use super::*;

    fn date(y: i32, m: u32, d: u32) -> Date {
        Date::from_ymd_opt(y, m, d).unwrap()
    }

    fn pid(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }

    /// Flexible dates: full, month (first/last), year (first/last),
    /// junk.
    #[test]
    fn flex_dates() {
        assert_eq!(
            parse_flex_date("2026-07-18", false),
            Some(date(2026, 7, 18))
        );
        assert_eq!(parse_flex_date("2026-02", false), Some(date(2026, 2, 1)));
        assert_eq!(parse_flex_date("2026-02", true), Some(date(2026, 2, 28)));
        assert_eq!(parse_flex_date("2024-02", true), Some(date(2024, 2, 29)));
        assert_eq!(parse_flex_date("2026", false), Some(date(2026, 1, 1)));
        assert_eq!(parse_flex_date("2026", true), Some(date(2026, 12, 31)));
        assert_eq!(parse_flex_date("2026-12", true), Some(date(2026, 12, 31)));
        assert_eq!(parse_flex_date("someday", true), None);
        assert_eq!(parse_flex_date("2026-13", true), None);
    }

    /// Cycle detection: self-edge, direct back-edge, transitive
    /// back-edge; a legal forward edge is fine.
    #[test]
    fn cycles_are_detected() {
        let (a, b, c) = (pid(1), pid(2), pid(3));
        let mut graph: LinkGraph = [(a, b), (b, c)].into_iter().collect();
        assert!(graph.contains(a, b) && !graph.contains(b, a));
        assert_eq!(graph.after(a, &[]), HashSet::from([a, b, c]));
        assert_eq!(graph.after(a, &[b]), HashSet::from([a]), "not through b");
        graph.insert(c, a);
        assert_eq!(graph.after(c, &[]), HashSet::from([a, b, c]), "a loop ends");
        assert!(would_create_cycle(&[], a, a), "self-edge");
        let edges = vec![(a, b), (b, c)];
        assert!(would_create_cycle(&edges, c, a), "c→a closes a→b→c");
        assert!(!would_create_cycle(&edges, a, c), "a→c is a legal shortcut");
        assert!(would_create_cycle(&edges, b, a), "direct back-edge");
    }

    /// Violations: succ starting before pred end + lag flags; lag
    /// honoured; undated endpoints skip.
    #[test]
    fn finish_start_violations() {
        let items = vec![
            ScheduleItem {
                pid: pid(1),
                start: Some(date(2026, 1, 1)),
                end: Some(date(2026, 3, 31)),
            },
            ScheduleItem {
                pid: pid(2),
                start: Some(date(2026, 3, 1)),
                end: Some(date(2026, 6, 30)),
            },
            ScheduleItem {
                pid: pid(3),
                start: None,
                end: None,
            },
        ];
        let edge = |p, s, lag| ScheduleEdge {
            pid: pid(9),
            predecessor: p,
            successor: s,
            lag_days: lag,
            kind: crate::cpm::Kind::Fs,
        };
        // 2 starts 2026-03-01, before 1 ends 2026-03-31 ⇒ violation.
        let found = violations(&items, &[edge(pid(1), pid(2), 0)]);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].earliest_start, date(2026, 3, 31));
        assert_eq!(found[0].actual_start, date(2026, 3, 1));
        // With the successor starting after end + lag ⇒ clean.
        let items_ok = vec![
            ScheduleItem {
                pid: pid(1),
                start: Some(date(2026, 1, 1)),
                end: Some(date(2026, 2, 28)),
            },
            ScheduleItem {
                pid: pid(2),
                start: Some(date(2026, 3, 10)),
                end: Some(date(2026, 6, 30)),
            },
        ];
        assert!(violations(&items_ok, &[edge(pid(1), pid(2), 5)]).is_empty());
        // Lag pushes earliest start past the actual start ⇒ violation.
        assert_eq!(violations(&items_ok, &[edge(pid(1), pid(2), 15)]).len(), 1);
        // Starting on the earliest start itself is no violation.
        assert!(violations(&items_ok, &[edge(pid(1), pid(2), 10)]).is_empty());
        // Undated endpoint ⇒ skipped.
        assert!(violations(&items, &[edge(pid(1), pid(3), 0)]).is_empty());
    }

    /// The critical path picks the longest dependent chain.
    #[test]
    fn critical_path_is_longest_chain() {
        // a(31d) → b(30d) → d(10d)  vs  a(31d) → c(90d)
        let items = vec![
            ScheduleItem {
                pid: pid(1),
                start: Some(date(2026, 1, 1)),
                end: Some(date(2026, 1, 31)),
            },
            ScheduleItem {
                pid: pid(2),
                start: Some(date(2026, 2, 1)),
                end: Some(date(2026, 3, 2)),
            },
            ScheduleItem {
                pid: pid(3),
                start: Some(date(2026, 2, 1)),
                end: Some(date(2026, 5, 1)),
            },
            ScheduleItem {
                pid: pid(4),
                start: Some(date(2026, 3, 10)),
                end: Some(date(2026, 3, 19)),
            },
        ];
        let edge = |n, p, s| ScheduleEdge {
            pid: pid(n),
            predecessor: p,
            successor: s,
            lag_days: 0,
            kind: crate::cpm::Kind::Fs,
        };
        let path = critical_path(
            &items,
            &[
                edge(9, pid(1), pid(2)),
                edge(10, pid(2), pid(4)),
                edge(11, pid(1), pid(3)),
            ],
        );
        assert_eq!(path, vec![pid(1), pid(3)], "a→c (121d) beats a→b→d (71d)");
    }

    /// F-6: the critical path used to ignore lag, so a lagged chain looked
    /// shorter than it is and the wrong chain was called critical.
    #[test]
    fn critical_path_counts_lag() {
        let item = |n, s: (i32, u32, u32), e: (i32, u32, u32)| ScheduleItem {
            pid: pid(n),
            start: Some(date(s.0, s.1, s.2)),
            end: Some(date(e.0, e.1, e.2)),
        };
        // a(10d) → b(10d) with no lag = 20; a → c(10d) with 30d lag = 50.
        let items = vec![
            item(1, (2026, 1, 1), (2026, 1, 10)),
            item(2, (2026, 1, 11), (2026, 1, 20)),
            item(3, (2026, 2, 10), (2026, 2, 19)),
        ];
        let edge = |n, p, s, lag| ScheduleEdge {
            pid: pid(n),
            predecessor: p,
            successor: s,
            lag_days: lag,
            kind: crate::cpm::Kind::Fs,
        };
        let path = critical_path(
            &items,
            &[edge(9, pid(1), pid(2), 0), edge(10, pid(1), pid(3), 30)],
        );
        assert_eq!(
            path,
            vec![pid(1), pid(3)],
            "the lagged chain is the longer one"
        );
    }

    /// Durations are inclusive and reversed dates count 0; a successor or tie
    /// adds to a chain only when it makes it strictly longer; an own duration
    /// and a lag add.
    #[test]
    fn critical_path_edges_and_ties() {
        let item = |n, s: Option<(i32, u32, u32)>, e: Option<(i32, u32, u32)>| ScheduleItem {
            pid: pid(n),
            start: s.map(|s| date(s.0, s.1, s.2)),
            end: e.map(|e| date(e.0, e.1, e.2)),
        };
        let edge = |p, s, lag| ScheduleEdge {
            pid: pid(99),
            predecessor: pid(p),
            successor: pid(s),
            lag_days: lag,
            kind: crate::cpm::Kind::Fs,
        };
        let day = Some((2026, 1, 1));
        // One one-day item is a path of one; one undated item is no path.
        assert_eq!(critical_path(&[item(1, day, day)], &[]), vec![pid(1)]);
        assert!(critical_path(&[item(1, None, None)], &[]).is_empty());
        // An undated successor adds nothing, so it is not on the path.
        let pair = [item(1, day, day), item(2, None, None)];
        assert_eq!(critical_path(&pair, &[edge(1, 2, 0)]), vec![pid(1)]);
        // a(10d) → b(5d) is 15 days, longer than a alone.
        let ab = [
            item(1, Some((2026, 1, 1)), Some((2026, 1, 10))),
            item(2, Some((2026, 1, 11)), Some((2026, 1, 15))),
        ];
        assert_eq!(critical_path(&ab, &[edge(1, 2, 0)]), vec![pid(1), pid(2)]);
        // a(10d) + 2d lag + b(10d) is 22 days, shorter than c(25d).
        let abc = [
            item(1, Some((2026, 1, 1)), Some((2026, 1, 10))),
            item(2, Some((2026, 1, 13)), Some((2026, 1, 22))),
            item(3, Some((2026, 3, 1)), Some((2026, 3, 25))),
        ];
        assert_eq!(critical_path(&abc, &[edge(1, 2, 2)]), vec![pid(3)]);
        // x(1d) → r(reversed, 0d) → y(5d) is 6 days.
        let rev = [
            item(1, day, day),
            item(2, Some((2026, 1, 20)), Some((2026, 1, 10))),
            item(3, Some((2026, 2, 1)), Some((2026, 2, 5))),
        ];
        assert_eq!(
            critical_path(&rev, &[edge(1, 2, 0), edge(2, 3, 0)]),
            vec![pid(1), pid(2), pid(3)]
        );
    }

    /// RAG: red beats amber beats green; finished items don't go red
    /// on a past target.
    #[test]
    fn rag_heuristic() {
        let today = date(2026, 7, 18);
        assert_eq!(
            rag(false, Some(date(2026, 8, 1)), today, 0, 4, false, false),
            "green"
        );
        assert_eq!(
            rag(false, Some(date(2026, 8, 1)), today, 0, 16, false, false),
            "amber"
        );
        assert_eq!(rag(false, None, today, 0, 0, false, true), "amber");
        assert_eq!(
            rag(false, Some(date(2026, 7, 1)), today, 0, 0, false, false),
            "red"
        );
        assert_eq!(
            rag(true, Some(date(2026, 7, 1)), today, 0, 0, false, false),
            "green"
        );
        assert_eq!(rag(false, Some(today), today, 0, 0, false, false), "green");
        assert_eq!(rag(false, None, today, 1, 0, false, false), "red");
        assert_eq!(rag(false, None, today, 0, 0, true, false), "red");
    }

    /// Capacity: overlapping allocations sum; disjoint ones drop out;
    /// open-ended ones always count.
    #[test]
    fn capacity_sums_overlaps() {
        let window = (date(2026, 7, 1), date(2026, 7, 31));
        let allocations = vec![
            (60, Some(date(2026, 6, 1)), Some(date(2026, 8, 31))), // overlaps
            (50, None, None),                                      // open-ended
            (40, Some(date(2026, 9, 1)), None),                    // starts after
            (30, None, Some(date(2026, 6, 30))),                   // ended before
        ];
        assert_eq!(summed_percent(&allocations, window.0, window.1), 110);
    }

    /// Skill gap: a resolved set names covered and missing tags; an
    /// unresolved set (`None`) names every tag `unknown` with a
    /// reason — never `missing`, since nothing was actually checked.
    #[test]
    fn skill_gap_covers_missing_and_unknown() {
        let allocation_pid = Uuid::from_u128(1);
        let held = vec!["rust".to_string(), "postgres".to_string()];
        let required = vec!["rust".to_string(), "welding".to_string()];

        let resolved = skill_gap(allocation_pid, "worker:0c4f", &required, Some(&held), None);
        assert_eq!(resolved.len(), 2);
        assert_eq!(resolved[0].tag, "rust");
        assert_eq!(resolved[0].status, SkillStatus::Covered);
        assert!(resolved[0].reason.is_none());
        assert_eq!(resolved[1].tag, "welding");
        assert_eq!(resolved[1].status, SkillStatus::Missing);
        assert!(resolved[1].reason.is_none());

        let unresolved = skill_gap(
            allocation_pid,
            "worker:0c4f",
            &required,
            None,
            Some("worker service returned 404"),
        );
        assert!(unresolved.iter().all(|f| f.status == SkillStatus::Unknown));
        assert_eq!(
            unresolved[0].reason.as_deref(),
            Some("worker service returned 404")
        );

        // No required tags ⇒ no findings, resolved or not.
        assert!(skill_gap(allocation_pid, "worker:0c4f", &[], Some(&held), None).is_empty());
    }
}
