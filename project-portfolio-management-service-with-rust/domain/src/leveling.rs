//! Resource leveling (SC-6): the pure rules. DB-free, unit-tested.
//!
//! **Advisory.** From the critical-path network ([`crate::cpm`]) and who is
//! doing what, find the days a person is asked for more than their capacity and
//! *propose* a set of start delays that remove the over-allocation without
//! breaking the schedule. Nothing is changed here; the caller applies a proposal
//! through a separate, confirmed call.
//!
//! # The rule
//!
//! Demand on a day is the summed `percent` of the person's **unfinished** tasks
//! whose earliest dates cover it (on a day that task works) plus any fixed
//! background load. A milestone (zero days) asks for no time. Capacity is the person's availability range in force that
//! day ([`crate::availability`]). A day no range covers has no declared capacity
//! (CF-7): it is over only when its demand exceeds
//! [`crate::availability::MAX_PERCENT`], is leveled down to that bound, and is
//! otherwise reported in [`Proposal::capacity_undeclared`], never called within.
//!
//! The first over-allocated day (earliest date, then person) is resolved by
//! **keeping** tasks in priority order until the capacity is spent and
//! **delaying** the lowest-priority task that is left over. Priority is:
//! tasks that cannot move first (started, hard-constrained, critical unless
//! `allow_critical`), then tasks without a delay, then delayed tasks. Break ties by
//! original total float (least first), original start, then input order. A delay is a new planned start (a lower bound), the network is
//! re-run, and the delay is **accepted only if** it creates no negative float
//! and no hard-constraint conflict, leaves no task unscheduled that was
//! scheduled, and — unless `allow_critical` — leaves the project finish where it
//! was (that is "within total float") and reduces the number of overloaded
//! person-days across the plan, including successors. Intermediate trials may
//! move a clash before a later start clears it. A delay that fails is not forced: the task
//! is frozen and the conflict is reported.
//!
//! The procedure is a pure function of its input: ties are broken by input
//! order, never by hash order or time, so the same input gives the same proposal.

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::datetime::Date;
use serde::Serialize;
use uuid::Uuid;

use crate::availability::{Alloc, DayVerdict, MAX_PERCENT, Range, capacity_on, day_verdict};
use crate::cpm::{
    CpmError, CpmResult, Edge, Moved, Node, NodeResult, Options, WorkCalendar, analyze_with, diff,
};

/// Most re-analyses one proposal performs before it stops and says so.
pub const MAX_ITERATIONS: usize = 3_000;
/// Most calendar days one person's load is walked.
pub const MAX_SPAN_DAYS: i64 = 3_660;

/// What one task asks of one person.
#[derive(Debug, Clone)]
pub struct Demand {
    /// The task.
    pub pid: Uuid,
    /// Who is doing it.
    pub person: String,
    /// Percent of their capacity it takes on each business day (1–100).
    pub percent: i32,
    /// `false` for a task already started: it keeps its date.
    pub movable: bool,
}

/// What one person brings to the window.
#[derive(Debug, Clone, Default)]
pub struct Resource {
    /// Availability ranges (no capacity is declared on a day none covers).
    pub ranges: Vec<Range>,
    /// Fixed load from outside this network (other plans' bookings).
    pub background: Vec<Alloc>,
}

/// The whole input.
pub struct Input<'a> {
    /// The task network.
    pub nodes: &'a [Node],
    /// Dependencies.
    pub edges: &'a [Edge],
    /// The plan's calendar.
    pub calendar: &'a WorkCalendar,
    /// Per-assignee calendars (see [`analyze_with`]).
    pub own: &'a [WorkCalendar],
    /// Who is asked for what.
    pub demands: &'a [Demand],
    /// Each person's availability and background load.
    pub resources: &'a HashMap<String, Resource>,
}

/// Tuning.
#[derive(Debug, Clone, Copy, Default)]
pub struct Params {
    /// Allow a critical task (no float) to move, which delays the finish.
    pub allow_critical: bool,
}

/// A run of consecutive over-allocated days for one person.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OverRun {
    /// Who.
    pub person: String,
    /// First day.
    pub from: Date,
    /// Last day.
    pub to: Date,
    /// Summed percent asked for on each day (tasks and background).
    pub demand: i64,
    /// The capacity in force on each day; `None` where none is declared (the demand is then over
    /// [`MAX_PERCENT`]).
    pub capacity: Option<i32>,
    /// The tasks active on those days.
    pub tasks: Vec<Uuid>,
    /// Why it remains (set on `unresolved` runs): `fixed_tasks`, `critical_task`,
    /// `no_float`, `hard_constraint`, `did_not_move`, `task_exceeds_capacity` or `limit`.
    pub reason: Option<&'static str>,
}

/// One proposed delay.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Move {
    /// The task.
    pub pid: Uuid,
    /// Who it is for.
    pub person: String,
    /// Its earliest start today.
    pub from_start: Date,
    /// The planned start to set (a lower bound; logic may place it later).
    pub to_start: Date,
    /// Where the network then puts it.
    pub scheduled_start: Date,
    /// Its earliest finish today.
    pub from_finish: Date,
    /// Its earliest finish afterwards.
    pub to_finish: Date,
    /// Business days later it starts.
    pub delay_days: i64,
    /// It had no float: moving it moves the project finish.
    pub critical: bool,
    /// Total float before.
    pub float_before: i64,
    /// Total float after.
    pub float_after: i64,
    /// The first over-allocated day that caused it.
    pub because_of: Date,
}

/// The advice.
#[derive(Debug, Clone, Serialize)]
pub struct Proposal {
    /// The delays, in input order.
    pub moves: Vec<Move>,
    /// Other tasks whose dates change as a consequence (successors pushed).
    pub effects: Vec<Moved>,
    /// Over-allocation as the schedule stands.
    pub over_before: Vec<OverRun>,
    /// What the proposal could not remove, with why.
    pub unresolved: Vec<OverRun>,
    /// Project finish today.
    pub finish_before: Option<Date>,
    /// Project finish with the proposal applied.
    pub finish_after: Option<Date>,
    /// Business days the finish moves (0 unless a critical task was allowed to move).
    pub finish_delay_days: i64,
    /// A critical task is among the moves.
    pub critical_moved: bool,
    /// The search hit its iteration limit or a person's calendar exceeded the scan window.
    pub truncated: bool,
    /// People who, with the proposal applied, are asked for work on some day no availability range covers
    /// (and no more than [`MAX_PERCENT`]): neither over nor within capacity on those days, sorted.
    pub capacity_undeclared: Vec<String>,
}

/// One day on which a person's summed demand exceeds their capacity, with the tasks that contribute.
struct OverDay {
    /// The over-allocated person's reference.
    person: String,
    /// The over-allocated calendar day.
    day: Date,
    /// Summed percent asked for that day, from active tasks plus background assignments.
    demand: i64,
    /// Capacity in force that day, in percent; `None` when none is declared.
    capacity: Option<i32>,
    /// Indices into the analysis' `nodes`.
    active: Vec<usize>,
}

/// Run CPM on the input with the given planned-start overrides applied. Used to trial a delay before accepting it;
/// only dates, float, conflicts and the finish are read, never the near-critical flag.
fn run(input: &Input, overrides: &HashMap<Uuid, Date>) -> Result<CpmResult, CpmError> {
    let nodes: Vec<Node> = input
        .nodes
        .iter()
        .map(|n| {
            let mut n = *n;
            if let Some(d) = overrides.get(&n.pid) {
                n.planned_start = Some(*d);
            }
            n
        })
        .collect();
    analyze_with(
        &nodes,
        input.edges,
        input.calendar,
        input.own,
        Options::default(),
    )
}

/// The load of one schedule. A task may be too large on a later day than the first clash.
#[derive(Default)]
struct Scan {
    /// Over-allocated days, earliest first.
    days: Vec<OverDay>,
    /// People whose capacity was unknown on at least one working day.
    unknown: Vec<String>,
    /// Starts to preserve because the task alone exceeds positive capacity.
    oversized: HashMap<Uuid, Date>,
    /// Work beyond the scan window.
    limited: bool,
}

/// Walk each person's calendar, counting only the days on which the task works.
fn walk(input: &Input, res: &CpmResult) -> Scan {
    let mut scan = Scan::default();
    let demand_of: HashMap<Uuid, &Demand> = input.demands.iter().map(|d| (d.pid, d)).collect();
    let calendar_of: HashMap<Uuid, &WorkCalendar> = input
        .nodes
        .iter()
        .map(|n| {
            (
                n.pid,
                n.own_calendar
                    .and_then(|i| input.own.get(i))
                    .unwrap_or(input.calendar),
            )
        })
        .collect();
    // A milestone carries no work, so it asks for nobody's time (AU-166).
    let milestones: HashSet<Uuid> = input
        .nodes
        .iter()
        .filter(|n| n.duration == Some(0))
        .map(|n| n.pid)
        .collect();
    let mut by_person: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, n) in res.nodes.iter().enumerate() {
        if let Some(d) = demand_of.get(&n.pid)
            && !milestones.contains(&n.pid)
        {
            by_person.entry(d.person.as_str()).or_default().push(i);
        }
    }
    let empty = Resource::default();

    for (person, idxs) in by_person {
        let res_of = input.resources.get(person).unwrap_or(&empty);
        let first = idxs.iter().map(|i| res.nodes[*i].early_start).min();
        let last = idxs.iter().map(|i| res.nodes[*i].early_finish).max();
        let (Some(first), Some(last)) = (first, last) else {
            continue;
        };
        let until = first
            .plus_days(MAX_SPAN_DAYS)
            .map_or(last, |cap| last.min(cap));
        scan.limited |= until < last;
        let mut day = first;
        while day <= until {
            let active: Vec<usize> = idxs
                .iter()
                .copied()
                .filter(|i| {
                    let n = &res.nodes[*i];
                    n.early_start <= day
                        && day <= n.early_finish
                        && calendar_of.get(&n.pid).is_some_and(|c| c.is_working(day))
                })
                .collect();
            if !active.is_empty() {
                let tasks: i64 = active
                    .iter()
                    .map(|i| i64::from(demand_of[&res.nodes[*i].pid].percent))
                    .sum();
                let background: i64 = res_of
                    .background
                    .iter()
                    .filter(|a| a.start.is_none_or(|s| s <= day) && a.end.is_none_or(|e| e >= day))
                    .map(|a| i64::from(a.percent))
                    .sum();
                let capacity = capacity_on(&res_of.ranges, day);
                let verdict = day_verdict(tasks + background, capacity);
                if verdict == DayVerdict::Unknown
                    && scan.unknown.last().is_none_or(|last| last != person)
                {
                    scan.unknown.push(person.to_string());
                }
                if verdict == DayVerdict::Over {
                    // Zero is leave, and background bookings can be waited out.
                    if let Some(cap) = capacity.filter(|&c| c > 0) {
                        for &i in &active {
                            let n = &res.nodes[i];
                            if demand_of[&n.pid].percent > cap {
                                scan.oversized.insert(n.pid, n.early_start);
                            }
                        }
                    }
                    scan.days.push(OverDay {
                        person: person.to_string(),
                        day,
                        demand: tasks + background,
                        capacity,
                        active,
                    });
                }
            }
            day = match day.succ_opt() {
                Some(next) => next,
                None => break,
            };
        }
    }
    scan.days
        .sort_by(|a, b| a.day.cmp(&b.day).then_with(|| a.person.cmp(&b.person)));
    scan
}

/// Merge consecutive over-allocated days for the same person into runs. A run continues only while demand and capacity are unchanged and the day is the next calendar day. `reason` is set from the run's tasks when it is non-empty.
fn runs(
    days: &[OverDay],
    res: &CpmResult,
    reason: impl Fn(&[Uuid]) -> &'static str,
) -> Vec<OverRun> {
    let mut by_person: BTreeMap<&str, Vec<&OverDay>> = BTreeMap::new();
    for d in days {
        by_person.entry(d.person.as_str()).or_default().push(d);
    }
    let mut out: Vec<OverRun> = Vec::new();
    for (person, ds) in by_person {
        let mut current: Option<OverRun> = None;
        for d in ds {
            let tasks: Vec<Uuid> = d.active.iter().map(|i| res.nodes[*i].pid).collect();
            match current.as_mut() {
                Some(r)
                    if r.demand == d.demand
                        && r.capacity == d.capacity
                        && r.to.succ_opt() == Some(d.day) =>
                {
                    r.to = d.day;
                    for t in tasks {
                        if !r.tasks.contains(&t) {
                            r.tasks.push(t);
                        }
                    }
                }
                _ => {
                    if let Some(r) = current.take() {
                        out.push(r);
                    }
                    current = Some(OverRun {
                        person: person.to_string(),
                        from: d.day,
                        to: d.day,
                        demand: d.demand,
                        capacity: d.capacity,
                        tasks,
                        reason: None,
                    });
                }
            }
        }
        out.extend(current);
    }
    for r in &mut out {
        r.reason = Some(reason(&r.tasks)).filter(|s| !s.is_empty());
    }
    out.sort_by(|a, b| a.from.cmp(&b.from).then_with(|| a.person.cmp(&b.person)));
    out
}

/// The tasks with negative total float, which are already late against a constraint.
fn negative(r: &CpmResult) -> HashSet<Uuid> {
    r.nodes
        .iter()
        .filter(|n| n.total_float < 0)
        .map(|n| n.pid)
        .collect()
}

/// The tasks flagged with a hard constraint conflict.
fn conflicted(r: &CpmResult) -> HashSet<Uuid> {
    r.nodes
        .iter()
        .filter(|n| n.hard_conflict)
        .map(|n| n.pid)
        .collect()
}

/// Propose a leveling.
///
/// # Errors
///
/// [`CpmError::Cycle`] when the dependencies contain a cycle.
#[expect(clippy::too_many_lines)]
pub fn propose(input: &Input, params: Params) -> Result<Proposal, CpmError> {
    let base = run(input, &HashMap::new())?;
    let demand_of: HashMap<Uuid, &Demand> = input.demands.iter().map(|d| (d.pid, d)).collect();
    let node_of: HashMap<Uuid, &Node> = input.nodes.iter().map(|n| (n.pid, n)).collect();
    let order: HashMap<Uuid, usize> = input
        .nodes
        .iter()
        .enumerate()
        .map(|(i, n)| (n.pid, i))
        .collect();

    let was: HashMap<Uuid, &NodeResult> = base.nodes.iter().map(|n| (n.pid, n)).collect();
    let mut scan = walk(input, &base);
    let mut limited = scan.limited;
    let over_before = runs(&scan.days, &base, |_| "");

    let mut overrides: HashMap<Uuid, Date> = HashMap::new();
    let mut because: HashMap<Uuid, Date> = HashMap::new();
    let mut frozen: HashMap<Uuid, &'static str> = HashMap::new();
    let mut skipped: HashSet<(String, Date)> = HashSet::new();
    let mut current = base.clone();
    let mut truncated = false;

    // Why a task cannot be moved, if it cannot (before any attempt).
    let blocked = |pid: Uuid, r: &NodeResult| -> Option<&'static str> {
        if !demand_of.get(&pid).is_some_and(|d| d.movable) {
            return Some("fixed_tasks");
        }
        if node_of
            .get(&pid)
            .and_then(|n| n.constraint)
            .is_some_and(|c| c.kind.is_hard())
        {
            return Some("hard_constraint");
        }
        if !params.allow_critical && r.total_float <= 0 {
            return Some("critical_task");
        }
        None
    };

    let mut budget = 0..MAX_ITERATIONS;
    'search: while let Some(d) = scan.days.iter().find(|d| {
        d.active
            .iter()
            .any(|&i| !scan.oversized.contains_key(&current.nodes[i].pid))
            && !skipped.contains(&(d.person.clone(), d.day))
    }) {
        if budget.next().is_none() || (!params.allow_critical && scan.limited) {
            truncated = true;
            break;
        }
        let empty = Resource::default();
        let res_of = input.resources.get(&d.person).unwrap_or(&empty);
        let background: i64 = res_of
            .background
            .iter()
            .filter(|a| a.start.is_none_or(|s| s <= d.day) && a.end.is_none_or(|e| e >= d.day))
            .map(|a| i64::from(a.percent))
            .sum();

        let fixed = |n: &NodeResult| {
            scan.oversized.contains_key(&n.pid)
                || frozen.contains_key(&n.pid)
                || blocked(n.pid, n).is_some()
        };
        // Keep in priority order; what does not fit is displaced.
        let mut ranked: Vec<usize> = d.active.clone();
        ranked.sort_by_key(|&i| {
            let n = &current.nodes[i];
            // Fixed first, then tasks not yet delayed, then tasks already
            // delayed: a delayed task keeps sliding rather than displacing
            // another (its float shrinks as it moves, which must not promote it).
            let class = if fixed(n) {
                0
            } else if overrides.contains_key(&n.pid) {
                2
            } else {
                1
            };
            // Recomputed float can promote one delayed task over another on every pass.
            let original = was.get(&n.pid).copied().unwrap_or(n);
            (
                class,
                original.total_float,
                original.es_index,
                order.get(&n.pid).copied().unwrap_or(usize::MAX),
            )
        });
        let mut used = background;
        let mut displaced: Vec<usize> = Vec::new();
        for &i in &ranked {
            let n = &current.nodes[i];
            let pct = i64::from(demand_of[&n.pid].percent);
            if fixed(n) || used + pct <= i64::from(d.capacity.unwrap_or(MAX_PERCENT)) {
                used += pct;
            } else {
                displaced.push(i);
            }
        }
        // The lowest-priority displaced task: only a task that may move is ever displaced.
        let Some(c) = displaced.last().copied() else {
            skipped.insert((d.person.clone(), d.day));
            continue 'search;
        };
        let before = current.nodes[c].clone();
        let mut from = d.day;
        let mut trial = overrides.clone();
        loop {
            // A non-working date maps to the next working day on the plan calendar.
            let Some(idx) = from.succ_opt().and_then(|day| input.calendar.index_of(day)) else {
                frozen.insert(before.pid, "did_not_move");
                continue 'search;
            };
            let target = input.calendar.date_of(idx);
            trial.insert(before.pid, target);
            let Ok(after) = run(input, &trial) else {
                frozen.insert(before.pid, "no_float");
                continue 'search;
            };
            let Some(moved) = after
                .nodes
                .iter()
                .find(|n| n.pid == before.pid)
                .filter(|n| n.es_index != before.es_index)
            else {
                frozen.insert(before.pid, "did_not_move");
                continue 'search;
            };
            let valid = negative(&after).is_subset(&negative(&current))
                && conflicted(&after).is_subset(&conflicted(&current))
                && after.unscheduled.len() <= current.unscheduled.len()
                && (params.allow_critical || after.finish_index() == current.finish_index());
            if !valid {
                frozen.insert(before.pid, "no_float");
                continue 'search;
            }
            // A delay must neither create a shortage nor move work past one,
            // including when the task in question is a successor.
            let next = walk(input, &after);
            if !params.allow_critical && next.limited {
                truncated = true;
                break 'search;
            }
            if next.oversized != scan.oversized {
                frozen.insert(before.pid, "task_exceeds_capacity");
                continue 'search;
            }
            // One entry per person and date, before adjacent days are merged into runs.
            if !params.allow_critical && next.days.len() >= scan.days.len() {
                if budget.next().is_none() {
                    truncated = true;
                    break 'search;
                }
                // Probe the next working start without committing this trial or its effects.
                from = target.max(moved.early_start);
                continue;
            }
            overrides.insert(before.pid, target);
            because.entry(before.pid).or_insert(d.day);
            current = after;
            scan = next;
            limited |= scan.limited;
            break;
        }
    }

    // What is left, with the reason a person can act on.
    let unresolved = runs(&scan.days, &current, |tasks| {
        let reasons: Vec<&'static str> = tasks
            .iter()
            .filter_map(|t| {
                let n = current.nodes.iter().find(|n| n.pid == *t)?;
                frozen.get(t).copied().or_else(|| blocked(*t, n))
            })
            .collect();
        if tasks.iter().any(|t| scan.oversized.contains_key(t))
            || reasons.contains(&"task_exceeds_capacity")
        {
            "task_exceeds_capacity"
        } else if truncated {
            "limit"
        } else if reasons.contains(&"no_float") {
            "no_float"
        } else if reasons.contains(&"critical_task") {
            "critical_task"
        } else if reasons.contains(&"hard_constraint") {
            "hard_constraint"
        } else if reasons.contains(&"did_not_move") {
            "did_not_move"
        } else {
            "fixed_tasks"
        }
    });

    let now: HashMap<Uuid, &NodeResult> = current.nodes.iter().map(|n| (n.pid, n)).collect();
    let mut moves: Vec<Move> = overrides
        .iter()
        .filter_map(|(pid, to_start)| {
            let (b, a) = (was.get(pid)?, now.get(pid)?);
            Some(Move {
                pid: *pid,
                person: demand_of.get(pid)?.person.clone(),
                from_start: b.early_start,
                to_start: *to_start,
                scheduled_start: a.early_start,
                from_finish: b.early_finish,
                to_finish: a.early_finish,
                delay_days: a.es_index - b.es_index,
                critical: b.total_float <= 0,
                float_before: b.total_float,
                float_after: a.total_float,
                because_of: *because.get(pid)?,
            })
        })
        .collect();
    moves.sort_by_key(|m| order.get(&m.pid).copied().unwrap_or(usize::MAX));
    let effects: Vec<Moved> = diff(&base, &current)
        .into_iter()
        .filter(|m| !overrides.contains_key(&m.pid))
        .collect();
    let finish_delay_days = match (base.finish_index(), current.finish_index()) {
        (Some(b), Some(a)) => a - b,
        _ => 0,
    };
    Ok(Proposal {
        critical_moved: moves.iter().any(|m| m.critical),
        moves,
        effects,
        over_before,
        unresolved,
        finish_before: base.project_finish,
        finish_after: current.project_finish,
        finish_delay_days,
        truncated: truncated || limited,
        capacity_undeclared: scan.unknown,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cpm::{Constraint, ConstraintKind, Kind};
    use crate::datetime::Duration;

    fn id(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }
    fn d(y: i32, m: u32, day: u32) -> Date {
        Date::from_ymd_opt(y, m, day).unwrap()
    }
    /// Monday 2026-10-05.
    fn monday() -> Date {
        d(2026, 10, 5)
    }
    fn node(n: u128, dur: i64) -> Node {
        Node {
            pid: id(n),
            duration: Some(dur),
            planned_start: Some(monday()),
            ..Node::default()
        }
    }
    fn demand(n: u128, who: &str, movable: bool) -> Demand {
        Demand {
            pid: id(n),
            person: who.to_string(),
            percent: 100,
            movable,
        }
    }
    fn go(
        nodes: &[Node],
        edges: &[Edge],
        demands: &[Demand],
        resources: &HashMap<String, Resource>,
        params: Params,
    ) -> Proposal {
        let cal = WorkCalendar::mon_fri();
        propose(
            &Input {
                nodes,
                edges,
                calendar: &cal,
                own: &[],
                demands,
                resources,
            },
            params,
        )
        .unwrap()
    }

    #[test]
    fn delays_the_task_with_float_and_keeps_the_finish() {
        // A is the 5-business-day critical task; B and C (2 business days, float 3) share a person.
        let nodes = [node(1, 5), node(2, 2), node(3, 2)];
        let demands = [demand(2, "x", true), demand(3, "x", true)];
        let p = go(&nodes, &[], &demands, &HashMap::new(), Params::default());
        assert_eq!(p.over_before.len(), 1);
        assert_eq!(p.moves.len(), 1);
        let m = &p.moves[0];
        assert_eq!(m.pid, id(3), "input order breaks the tie: B keeps its date");
        assert_eq!(
            (m.from_start, m.scheduled_start),
            (monday(), d(2026, 10, 7))
        );
        assert_eq!(m.delay_days, 2);
        assert!(!m.critical);
        assert_eq!(p.finish_before, p.finish_after);
        assert_eq!(p.finish_delay_days, 0);
        assert!(p.unresolved.is_empty());
    }

    /// AU-7: a final milestone's date is the day after the work before it, so a task pushed one day past that work
    /// reaches the same date. It still moves the finish, and is refused.
    #[test]
    fn a_final_milestone_does_not_hide_a_day_of_delay() {
        // A (3 days) then a milestone; B and C (2 days, float 1) share a person and need two days apart.
        let nodes = [node(1, 3), node(4, 0), node(2, 2), node(3, 2)];
        let edges = [Edge {
            pid: id(100),
            pred: id(1),
            succ: id(4),
            kind: Kind::Fs,
            lag: 0,
        }];
        let demands = [demand(2, "x", true), demand(3, "x", true)];
        let p = go(&nodes, &edges, &demands, &HashMap::new(), Params::default());
        assert_eq!((p.finish_before, p.finish_delay_days), (p.finish_after, 0));
        // A's last day is Wednesday the 7th; nothing may be pushed past it.
        let latest = p.moves.iter().map(|m| m.to_finish).max();
        assert!(latest.is_none_or(|f| f <= d(2026, 10, 7)), "{:?}", p.moves);
    }

    /// AU-166: a milestone between two of a person's tasks is no work, so nothing is over-allocated and nothing moves.
    #[test]
    fn a_milestone_asks_for_nobodys_time() {
        let nodes = [node(1, 5), node(4, 0), node(2, 3)];
        let edge = |n, pred, succ| Edge {
            pid: id(n),
            pred: id(pred),
            succ: id(succ),
            kind: Kind::Fs,
            lag: 0,
        };
        let edges = [edge(100, 1, 4), edge(101, 4, 2)];
        let demands = [
            demand(1, "x", true),
            demand(4, "x", true),
            demand(2, "x", true),
        ];
        for allow_critical in [false, true] {
            let p = go(
                &nodes,
                &edges,
                &demands,
                &HashMap::new(),
                Params { allow_critical },
            );
            assert!(p.over_before.is_empty(), "{:?}", p.over_before);
            assert!(p.moves.is_empty() && p.unresolved.is_empty());
            assert_eq!(p.finish_after, Some(d(2026, 10, 14)));
        }
    }

    #[test]
    fn nothing_over_allocated_gives_an_empty_proposal() {
        let nodes = [node(1, 5), node(2, 2)];
        let demands = [demand(1, "x", true), demand(2, "y", true)];
        let p = go(&nodes, &[], &demands, &HashMap::new(), Params::default());
        assert!(p.moves.is_empty() && p.effects.is_empty());
        assert!(p.over_before.is_empty() && p.unresolved.is_empty());
        assert!(!p.truncated);
    }

    #[test]
    fn a_critical_task_is_not_moved_unless_allowed() {
        let nodes = [node(1, 5), node(2, 5)];
        let demands = [demand(1, "x", true), demand(2, "x", true)];
        let p = go(&nodes, &[], &demands, &HashMap::new(), Params::default());
        assert!(p.moves.is_empty(), "both are critical");
        assert_eq!(p.unresolved.len(), 1);
        assert_eq!(p.unresolved[0].reason, Some("critical_task"));

        let p = go(
            &nodes,
            &[],
            &demands,
            &HashMap::new(),
            Params {
                allow_critical: true,
            },
        );
        assert_eq!(p.moves.len(), 1);
        assert!(p.moves[0].critical && p.critical_moved);
        assert_eq!(p.finish_delay_days, 5, "the finish impact is stated");
        assert_eq!(p.finish_after, Some(d(2026, 10, 16)));
        assert!(p.unresolved.is_empty());
    }

    #[test]
    fn a_started_task_keeps_its_date() {
        let nodes = [node(1, 5), node(2, 2), node(3, 2)];
        // B is started (fixed): C must give way even though input order favours B.
        let demands = [demand(2, "x", false), demand(3, "x", true)];
        let p = go(&nodes, &[], &demands, &HashMap::new(), Params::default());
        assert_eq!(p.moves.len(), 1);
        assert_eq!(p.moves[0].pid, id(3));

        // Both started: nothing may move, and the reason says so.
        let demands = [demand(2, "x", false), demand(3, "x", false)];
        let p = go(&nodes, &[], &demands, &HashMap::new(), Params::default());
        assert!(p.moves.is_empty());
        assert_eq!(p.unresolved[0].reason, Some("fixed_tasks"));
    }

    #[test]
    fn part_time_work_does_not_slide_into_undeclared_days() {
        let start = d(2027, 1, 4);
        let task = Node {
            planned_start: Some(start),
            ..node(1, 5)
        };
        let resources = HashMap::from([(
            "x".to_string(),
            Resource {
                ranges: vec![Range {
                    from: start,
                    to: d(2027, 12, 31),
                    max_percent: 80,
                }],
                background: vec![],
            },
        )]);
        for allow_critical in [true, false] {
            for percent in [100, 81, 80, 40] {
                let p = go(
                    std::slice::from_ref(&task),
                    &[],
                    &[share(1, percent, true)],
                    &resources,
                    Params { allow_critical },
                );
                assert!(p.moves.is_empty() && p.capacity_undeclared.is_empty());
                assert_eq!(p.finish_after, Some(d(2027, 1, 8)));
                assert!(!p.truncated);
                if percent > 80 {
                    assert_eq!(p.unresolved.len(), 1);
                    assert_eq!(p.unresolved[0].reason, Some("task_exceeds_capacity"));
                } else {
                    assert!(p.unresolved.is_empty());
                }
            }
        }
    }

    #[test]
    fn a_later_part_time_day_protects_the_task_even_from_an_earlier_conflict() {
        // The two tasks clash Monday. Only the longer one works the part-time Tuesday.
        let resources = HashMap::from([(
            "x".to_string(),
            Resource {
                ranges: vec![Range {
                    from: d(2026, 10, 6),
                    to: d(2026, 10, 6),
                    max_percent: 80,
                }],
                background: vec![],
            },
        )]);
        let p = go(
            &[node(1, 1), node(2, 2)],
            &[],
            &[share(1, 50, true), share(2, 90, true)],
            &resources,
            Params {
                allow_critical: true,
            },
        );
        assert_eq!(p.moves.len(), 1);
        assert_eq!(p.moves[0].pid, id(1));
        assert_eq!(p.moves[0].scheduled_start, d(2026, 10, 7));
        assert_eq!(p.unresolved[0].reason, Some("task_exceeds_capacity"));
        // Delaying a predecessor would push the task past its only declared day.
        let edge = Edge {
            pid: id(100),
            pred: id(1),
            succ: id(2),
            kind: Kind::Fs,
            lag: 0,
        };
        let p = go(
            &[node(1, 1), node(2, 1), node(3, 1)],
            &[edge],
            &[
                demand(1, "y", true),
                demand(2, "x", true),
                demand(3, "y", false),
            ],
            &resources,
            Params {
                allow_critical: true,
            },
        );
        assert!(p.moves.is_empty() && p.effects.is_empty());
        assert_eq!(p.unresolved.len(), 2);
        assert!(
            p.unresolved
                .iter()
                .all(|r| r.reason == Some("task_exceeds_capacity"))
        );
    }

    #[test]
    fn a_delay_cannot_create_a_shortage_for_the_task_or_its_successor() {
        // One task stays on Monday. Delaying the other would put it on Tuesday,
        // or its successor on Wednesday, with only 80% of a day available.
        let edges = [Edge {
            pid: id(100),
            pred: id(2),
            succ: id(3),
            kind: Kind::Fs,
            lag: 0,
        }];
        for (person, day) in [("x", d(2026, 10, 6)), ("y", d(2026, 10, 7))] {
            let resources = HashMap::from([(
                person.to_string(),
                Resource {
                    ranges: vec![Range {
                        from: day,
                        to: day,
                        max_percent: 80,
                    }],
                    background: vec![],
                },
            )]);
            let p = go(
                &[node(1, 1), node(2, 1), node(3, 1)],
                &edges,
                &[
                    demand(1, "x", false),
                    demand(2, "x", true),
                    demand(3, "y", true),
                ],
                &resources,
                Params {
                    allow_critical: true,
                },
            );
            assert!(p.moves.is_empty() && p.effects.is_empty(), "{person}");
            assert_eq!(p.unresolved[0].reason, Some("task_exceeds_capacity"));
        }
    }

    #[test]
    fn leave_is_capacity_zero_and_the_task_moves_past_it() {
        // A is 5 business days, B is 1 business day (float 4); the person is on leave on Monday.
        let nodes = [node(1, 5), node(2, 1)];
        let demands = [demand(2, "x", true)];
        let mut r = HashMap::new();
        r.insert(
            "x".to_string(),
            Resource {
                ranges: vec![Range {
                    from: monday(),
                    to: monday(),
                    max_percent: 0,
                }],
                background: vec![],
            },
        );
        let p = go(&nodes, &[], &demands, &r, Params::default());
        assert_eq!(p.moves.len(), 1);
        assert_eq!(p.moves[0].scheduled_start, d(2026, 10, 6));
        assert!(p.unresolved.is_empty());
        // Tuesday has no range: the moved task is not over there, and not called within capacity either (CF-7).
        assert_eq!(p.capacity_undeclared, vec!["x".to_string()]);
        // Declared full time from Tuesday on, nothing is left unknown.
        r.get_mut("x").unwrap().ranges.push(Range {
            from: d(2026, 10, 6),
            to: d(2026, 12, 31),
            max_percent: 100,
        });
        let p = go(&nodes, &[], &demands, &r, Params::default());
        assert!(
            p.capacity_undeclared.is_empty(),
            "{:?}",
            p.capacity_undeclared
        );
    }

    #[test]
    fn background_load_counts() {
        // 60% booked elsewhere: a single 100% task is over on every day.
        let nodes = [node(1, 5), node(2, 1)];
        let demands = [demand(2, "x", true)];
        let mut r = HashMap::new();
        r.insert(
            "x".to_string(),
            Resource {
                ranges: vec![],
                background: vec![Alloc {
                    percent: 60,
                    start: Some(monday()),
                    end: Some(monday()),
                }],
            },
        );
        let p = go(&nodes, &[], &demands, &r, Params::default());
        assert_eq!(p.over_before.len(), 1);
        assert_eq!(p.over_before[0].demand, 160);
        assert_eq!(p.moves[0].scheduled_start, d(2026, 10, 6));
    }

    #[test]
    fn float_exhausted_is_reported_not_forced() {
        // B has one business day of float and must be delayed two to clear the conflict.
        let nodes = [node(1, 3), node(2, 2), node(3, 2)];
        let edges = [Edge {
            pid: id(100),
            pred: id(2),
            succ: id(1),
            kind: Kind::Fs,
            lag: 0,
        }];
        // Network: B(2d) -> A(3d) is the critical chain (5 business days); C is 2
        // business days, float 3.
        // Make C's person also do B, so B/C overlap; B is critical so C moves.
        let demands = [demand(2, "x", true), demand(3, "x", true)];
        let p = go(&nodes, &edges, &demands, &HashMap::new(), Params::default());
        assert_eq!(p.finish_before, p.finish_after);
        assert!(p.moves.iter().all(|m| !m.critical));
        // Now give C no float (a 5-business-day task): the conflict cannot be removed.
        let nodes = [node(1, 3), node(2, 2), node(3, 5)];
        let p = go(&nodes, &edges, &demands, &HashMap::new(), Params::default());
        assert!(p.moves.is_empty());
        assert!(!p.unresolved.is_empty());
        assert_eq!(p.finish_before, p.finish_after);
    }

    #[test]
    fn the_same_input_gives_the_same_proposal() {
        let nodes = [node(1, 6), node(2, 2), node(3, 2), node(4, 3)];
        let demands = [
            demand(2, "x", true),
            demand(3, "x", true),
            demand(4, "x", true),
        ];
        let a = go(&nodes, &[], &demands, &HashMap::new(), Params::default());
        let b = go(&nodes, &[], &demands, &HashMap::new(), Params::default());
        assert_eq!(
            serde_json::to_string(&a).unwrap(),
            serde_json::to_string(&b).unwrap()
        );
    }

    #[test]
    fn a_dependent_is_pushed_and_the_effect_is_listed() {
        // A is 8 business days (critical). B is 3 business days (float 5); C (2
        // business days) -> D (1 business day) also has float 5. B and C share a
        // person; the tie goes to input order, so C slides past B and D, which
        // follows C, is pushed with it.
        let mut nodes = vec![node(1, 8), node(2, 3), node(3, 2)];
        nodes.push(Node {
            planned_start: None,
            ..node(4, 1)
        });
        let edges = [Edge {
            pid: id(100),
            pred: id(3),
            succ: id(4),
            kind: Kind::Fs,
            lag: 0,
        }];
        let demands = [demand(2, "x", true), demand(3, "x", true)];
        let p = go(&nodes, &edges, &demands, &HashMap::new(), Params::default());
        assert_eq!(p.moves.len(), 1);
        assert_eq!(p.moves[0].pid, id(3));
        assert!(p.effects.iter().any(|e| e.pid == id(4)), "D is listed");
        assert_eq!(p.finish_before, p.finish_after);
    }

    #[test]
    fn less_float_keeps_its_date() {
        // C -> D has less float than B, so B is the one that gives way.
        let mut nodes = vec![node(1, 8), node(2, 2), node(3, 2)];
        nodes.push(Node {
            planned_start: None,
            ..node(4, 2)
        });
        let edges = [Edge {
            pid: id(100),
            pred: id(3),
            succ: id(4),
            kind: Kind::Fs,
            lag: 0,
        }];
        let demands = [demand(2, "x", true), demand(3, "x", true)];
        let p = go(&nodes, &edges, &demands, &HashMap::new(), Params::default());
        assert_eq!(p.moves.len(), 1);
        assert_eq!(p.moves[0].pid, id(2));
    }

    /// A small deterministic generator for the property test: the simulations' vetted generator, not wrapping code.
    struct Lcg(crate::schedule_risk::Rng);
    impl Lcg {
        fn next(&mut self, n: u64) -> u64 {
            self.0.next_u64() % n
        }
        fn int(&mut self, n: u32) -> i64 {
            i64::from(u32::try_from(self.next(u64::from(n))).unwrap())
        }
        fn idx(&mut self, n: usize) -> usize {
            usize::try_from(self.next(u64::try_from(n).unwrap())).unwrap()
        }
    }

    #[test]
    fn a_missing_duration_does_not_extend_the_assignees_scan() {
        let cal = WorkCalendar::mon_fri();
        let own = WorkCalendar::new([true, true, true, true, false, false, false], []).unwrap();
        let tasks = [
            Node {
                own_calendar: Some(0),
                ..node(1, 3)
            },
            Node {
                own_calendar: Some(0),
                ..node(2, 2)
            },
            Node {
                duration: None,
                planned_start: monday().plus_days(MAX_SPAN_DAYS + 1),
                ..node(3, 1)
            },
        ];
        let demands = [1, 2, 3].map(|n| demand(n, "x", true));
        let p = propose(
            &Input {
                nodes: &tasks,
                edges: &[],
                calendar: &cal,
                own: &[own],
                demands: &demands,
                resources: &HashMap::new(),
            },
            Params {
                allow_critical: true,
            },
        )
        .unwrap();
        assert_eq!(p.finish_after, Some(d(2026, 10, 12))); // Fifth working day is Monday.
        assert!(!p.truncated && p.unresolved.is_empty());
    }

    #[test]
    fn one_full_time_person_finishes_in_the_sum_of_the_working_days() {
        let cal = WorkCalendar::mon_fri();
        let start = d(2027, 1, 4);
        let mut rng = Lcg(crate::schedule_risk::Rng::new(213));
        for case in 0..200 {
            let durations = if case == 0 {
                vec![3, 5, 2]
            } else {
                (0..2 + rng.idx(5)).map(|_| 1 + rng.int(8)).collect()
            };
            let nodes: Vec<_> = durations
                .iter()
                .enumerate()
                .map(|(i, &days)| Node {
                    planned_start: Some(start),
                    ..node(i as u128 + 1, days)
                })
                .collect();
            let demands: Vec<_> = (1..=nodes.len())
                .map(|i| demand(i as u128, "x", true))
                .collect();
            let mut resources = HashMap::new();
            resources.insert(
                "x".to_string(),
                Resource {
                    ranges: vec![Range {
                        from: start,
                        to: d(2027, 12, 31),
                        max_percent: 100,
                    }],
                    background: vec![],
                },
            );
            let p = go(
                &nodes,
                &[],
                &demands,
                &resources,
                Params {
                    allow_critical: true,
                },
            );
            let finish =
                cal.date_of(cal.index_of(start).unwrap() + durations.iter().sum::<i64>() - 1);
            assert_eq!(p.finish_after, Some(finish), "{durations:?}");
            assert!(
                !p.truncated && p.unresolved.is_empty() && p.capacity_undeclared.is_empty(),
                "{durations:?}"
            );
        }
    }

    #[test]
    fn the_scan_reports_work_beyond_its_last_day() {
        let demands = [demand(1, "x", true), demand(2, "x", true)];
        for offset in [MAX_SPAN_DAYS, MAX_SPAN_DAYS + 1] {
            let nodes = [
                node(1, 1),
                Node {
                    planned_start: monday().plus_days(offset),
                    ..node(2, 1)
                },
            ];
            let cal = WorkCalendar::seven_day();
            let p = propose(
                &Input {
                    nodes: &nodes,
                    edges: &[],
                    calendar: &cal,
                    own: &[],
                    demands: &demands,
                    resources: &HashMap::new(),
                },
                Params::default(),
            )
            .unwrap();
            assert_eq!(p.truncated, offset > MAX_SPAN_DAYS);
            assert_eq!(p.capacity_undeclared, ["x"]);
        }

        // A single day of leave moves either endpoint across the inclusive limit.
        // The proposal must warn if either the original or the final scan omitted work.
        let cal = WorkCalendar::seven_day();
        for delay_first in [false, true] {
            let offset = MAX_SPAN_DAYS + i64::from(delay_first);
            let last = monday().plus_days(offset).unwrap();
            let leave = if delay_first { monday() } else { last };
            let nodes = [
                node(1, 1),
                Node {
                    planned_start: Some(last),
                    ..node(2, 1)
                },
            ];
            let resources = HashMap::from([(
                "x".to_string(),
                Resource {
                    ranges: vec![Range {
                        from: leave,
                        to: leave,
                        max_percent: 0,
                    }],
                    background: vec![],
                },
            )]);
            let p = propose(
                &Input {
                    nodes: &nodes,
                    edges: &[],
                    calendar: &cal,
                    own: &[],
                    demands: &demands,
                    resources: &resources,
                },
                Params {
                    allow_critical: true,
                },
            )
            .unwrap();
            assert_eq!(p.moves.len(), 1);
            assert_eq!(p.moves[0].scheduled_start, leave.succ_opt().unwrap());
            assert!(p.truncated, "delay first = {delay_first}");
            assert!(p.unresolved.is_empty());
        }
    }

    /// Count dates across people, including both ends of each calendar run.
    fn overloaded_days(runs: &[OverRun]) -> i64 {
        runs.iter().map(|r| (r.to - r.from).num_days() + 1).sum()
    }

    #[test]
    fn a_delay_within_float_must_reduce_overloaded_person_days() {
        // Tuesday–Thursday overlaps Wednesday–Monday twice. Sliding the first
        // task to Thursday would turn that into three overloaded working days.
        let tasks = [
            Node {
                planned_start: Some(d(2026, 10, 6)),
                ..node(1, 3)
            },
            Node {
                planned_start: Some(d(2026, 10, 7)),
                ..node(2, 4)
            },
        ];
        let demands = [demand(1, "x", true), demand(2, "x", true)];
        let p = go(&tasks, &[], &demands, &HashMap::new(), Params::default());
        assert_eq!(overloaded_days(&p.over_before), 2);
        assert!(p.moves.is_empty() && p.effects.is_empty());
        assert_eq!(overloaded_days(&p.unresolved), 2);
        assert_eq!(p.unresolved[0].reason, Some("no_float"));

        // With a later finish on an independent task, keep trying until the
        // overload falls. No intermediate delay is part of the advice.
        let [a, b] = tasks;
        let p = go(
            &[a, b, node(3, 9)],
            &[],
            &demands,
            &HashMap::new(),
            Params::default(),
        );
        assert_eq!(p.moves.len(), 1);
        assert_eq!(p.moves[0].scheduled_start, d(2026, 10, 13));
        assert!(p.unresolved.is_empty());
    }

    #[test]
    fn an_incomplete_scan_cannot_prove_an_improvement() {
        let cal = WorkCalendar::seven_day();
        for offset in [MAX_SPAN_DAYS, MAX_SPAN_DAYS + 1] {
            let last = monday().plus_days(offset).unwrap();
            let clash = if offset == MAX_SPAN_DAYS {
                last
            } else {
                monday()
            };
            // A third unassigned task gives the conflicting work enough float to move.
            let nodes = [
                node(1, 1),
                Node {
                    planned_start: Some(last),
                    ..node(2, 1)
                },
                Node {
                    planned_start: last.succ_opt(),
                    ..node(3, 1)
                },
            ];
            let demands = [demand(1, "x", true), demand(2, "x", true)];
            let resources = HashMap::from([(
                "x".to_string(),
                Resource {
                    ranges: vec![Range {
                        from: clash,
                        to: clash,
                        max_percent: 0,
                    }],
                    background: vec![],
                },
            )]);
            let p = propose(
                &Input {
                    nodes: &nodes,
                    edges: &[],
                    calendar: &cal,
                    own: &[],
                    demands: &demands,
                    resources: &resources,
                },
                Params::default(),
            )
            .unwrap();
            assert!(p.truncated);
            assert!(p.moves.is_empty() && p.effects.is_empty());
            assert_eq!(p.unresolved[0].reason, Some("limit"));
        }
    }

    #[test]
    fn moving_a_conflict_to_another_person_is_not_an_improvement() {
        let nodes = [
            node(1, 1),
            node(2, 1),
            node(3, 1),
            Node {
                planned_start: Some(d(2026, 10, 7)),
                ..node(4, 1)
            },
        ];
        let edges = [Edge {
            pid: id(10),
            pred: id(2),
            succ: id(3),
            kind: Kind::Fs,
            lag: 0,
        }];
        let demands = [
            demand(1, "x", false),
            demand(2, "x", true),
            demand(3, "y", true),
            demand(4, "y", true),
        ];
        let p = go(&nodes, &edges, &demands, &HashMap::new(), Params::default());
        assert!(p.moves.is_empty() && p.effects.is_empty());
        assert_eq!(p.unresolved[0].person, "x");
        assert_eq!(overloaded_days(&p.unresolved), 1);
    }

    #[test]
    fn a_proposal_never_breaks_a_dependency_or_the_finish() {
        let cal = WorkCalendar::mon_fri();
        let mut rng = Lcg(crate::schedule_risk::Rng::new(7));
        for _ in 0..150 {
            let n = 3 + rng.idx(8);
            let nodes: Vec<Node> = (0..n)
                .map(|i| Node {
                    pid: id(i as u128 + 1),
                    duration: Some(1 + rng.int(5)),
                    planned_start: Some(
                        monday()
                            .checked_add_signed(Duration::try_days(rng.int(10)).unwrap())
                            .unwrap(),
                    ),
                    ..Node::default()
                })
                .collect();
            let mut edges = Vec::new();
            for j in 1..n {
                if rng.next(3) == 0 {
                    let i = rng.idx(j);
                    edges.push(Edge {
                        pid: id(1000 + j as u128),
                        pred: nodes[i].pid,
                        succ: nodes[j].pid,
                        kind: Kind::Fs,
                        lag: rng.int(2),
                    });
                }
            }
            let demands: Vec<Demand> = nodes
                .iter()
                .map(|nd| Demand {
                    pid: nd.pid,
                    person: format!("p{}", rng.next(2)),
                    percent: 100,
                    movable: rng.next(5) != 0,
                })
                .collect();
            let resources = HashMap::new();
            let input = Input {
                nodes: &nodes,
                edges: &edges,
                calendar: &cal,
                own: &[],
                demands: &demands,
                resources: &resources,
            };
            let p = propose(&input, Params::default()).unwrap();
            let before = overloaded_days(&p.over_before);
            let left = overloaded_days(&p.unresolved);
            if p.moves.is_empty() {
                assert_eq!(left, before);
                assert!(p.effects.is_empty());
            } else {
                assert!(
                    left < before,
                    "{left} overloaded person-days after vs {before} before"
                );
            }
            assert!(!p.critical_moved);
            assert_eq!(p.finish_before, p.finish_after, "finish never moves");
            // Apply the moves and check the logic still holds.
            let mut applied = nodes.clone();
            for m in &p.moves {
                let nd = applied.iter_mut().find(|n| n.pid == m.pid).unwrap();
                nd.planned_start = Some(m.to_start);
                assert!(m.delay_days > 0);
                assert!(demands.iter().find(|x| x.pid == m.pid).unwrap().movable);
            }
            let res = analyze_with(&applied, &edges, &cal, &[], Options::default()).unwrap();
            // Independently recount full-time assignments on the reapplied schedule.
            let mut loads = HashMap::new();
            for scheduled in &res.nodes {
                let person = &demands
                    .iter()
                    .find(|d| d.pid == scheduled.pid)
                    .unwrap()
                    .person;
                for day in scheduled.es_index..scheduled.ef_index {
                    *loads.entry((person, day)).or_insert(0_u32) += 1;
                }
            }
            assert_eq!(
                usize::try_from(left).unwrap(),
                loads.values().filter(|&&count| count > 1).count()
            );
            let at: HashMap<Uuid, &NodeResult> = res.nodes.iter().map(|n| (n.pid, n)).collect();
            for e in &edges {
                let (a, b) = (at[&e.pred], at[&e.succ]);
                assert!(b.es_index >= a.ef_index + e.lag, "dependency respected");
            }
            assert!(res.nodes.iter().all(|n| n.total_float >= 0));
        }
    }

    fn fixed(who: &str, pids: &[u128]) -> Vec<Demand> {
        pids.iter().map(|n| demand(*n, who, false)).collect()
    }

    #[test]
    fn runs_split_on_a_gap_or_a_change_of_demand() {
        // B and C are six business days, D one: 300% on Monday, 200% Tuesday to Friday and the next Monday.
        let nodes = [node(2, 6), node(3, 6), node(4, 1)];
        let p = go(
            &nodes,
            &[],
            &fixed("x", &[2, 3, 4]),
            &HashMap::new(),
            Params::default(),
        );
        let seen: Vec<(Date, Date, i64, Vec<Uuid>)> = p
            .over_before
            .iter()
            .map(|r| (r.from, r.to, r.demand, r.tasks.clone()))
            .collect();
        let (both, all) = (vec![id(2), id(3)], vec![id(2), id(3), id(4)]);
        assert_eq!(
            seen,
            vec![
                (monday(), monday(), 300, all),
                (d(2026, 10, 6), d(2026, 10, 9), 200, both.clone()),
                (d(2026, 10, 12), d(2026, 10, 12), 200, both),
            ],
            "a new demand and the weekend each start a new run; a task is listed once"
        );
    }

    #[test]
    fn background_load_outside_its_dates_does_not_count() {
        let nodes = [node(1, 5), node(2, 1)];
        let mut r = HashMap::new();
        r.insert(
            "x".to_string(),
            Resource {
                ranges: vec![],
                background: vec![Alloc {
                    percent: 60,
                    start: Some(d(2026, 10, 7)),
                    end: Some(d(2026, 10, 7)),
                }],
            },
        );
        let p = go(&nodes, &[], &[demand(2, "x", true)], &r, Params::default());
        assert!(
            p.over_before.is_empty() && p.moves.is_empty(),
            "{:?}",
            p.over_before
        );
    }

    #[test]
    fn a_delay_may_spend_all_the_float() {
        // A is four business days; B and C (two, float 2) share a person: C slides to Wednesday, float 0.
        let nodes = [node(1, 4), node(2, 2), node(3, 2)];
        let demands = [demand(2, "x", true), demand(3, "x", true)];
        let p = go(&nodes, &[], &demands, &HashMap::new(), Params::default());
        assert!(p.unresolved.is_empty(), "{:?}", p.unresolved);
        let m = &p.moves[..];
        assert_eq!(
            (m.len(), m[0].pid, m[0].delay_days, m[0].float_after),
            (1, id(3), 2, 0)
        );
        assert_eq!(p.finish_delay_days, 0);
    }

    #[test]
    fn a_delay_into_negative_float_is_refused() {
        // B (Monday to Wednesday, deadline Friday: float 2) meets fixed C on Wednesday; Thursday would be late.
        let late = Node {
            deadline: Some(d(2026, 10, 9)),
            ..node(2, 3)
        };
        let wed = Node {
            planned_start: Some(d(2026, 10, 7)),
            ..node(3, 1)
        };
        let nodes = [node(1, 10), late, wed];
        let demands = [demand(2, "x", true), demand(3, "x", false)];
        let p = go(&nodes, &[], &demands, &HashMap::new(), Params::default());
        assert!(p.moves.is_empty(), "{:?}", p.moves);
        assert_eq!(p.unresolved[0].reason, Some("no_float"));
    }

    #[test]
    fn a_delay_into_a_hard_conflict_is_refused() {
        // B (two days, already late on its deadline) feeds E, pinned to start on Wednesday. Moving B a day
        // breaks the pin; B's float was already negative, so only the conflict refuses it.
        let late = Node {
            deadline: Some(monday()),
            ..node(2, 2)
        };
        let pinned = Node {
            constraint: Some(Constraint {
                kind: ConstraintKind::Mso,
                date: d(2026, 10, 7),
            }),
            ..node(5, 1)
        };
        let nodes = [late, node(3, 1), pinned];
        let edges = [Edge {
            pid: id(100),
            pred: id(2),
            succ: id(5),
            kind: Kind::Fs,
            lag: 0,
        }];
        let demands = [demand(2, "x", true), demand(3, "x", false)];
        let allow = Params {
            allow_critical: true,
        };
        let p = go(&nodes, &edges, &demands, &HashMap::new(), allow);
        assert!(p.moves.is_empty(), "{:?}", p.moves);
        assert_eq!(p.unresolved[0].reason, Some("no_float"));
    }

    /// B slides a day per iteration past background load that fills each of `days` business days from Monday.
    fn slide_past(days: i64) -> Proposal {
        let cal = WorkCalendar::mon_fri();
        let last = cal.date_of(cal.index_of(monday()).unwrap() + days - 1);
        let nodes = [node(1, 3_100), node(2, 1)];
        let mut r = HashMap::new();
        r.insert(
            "x".to_string(),
            Resource {
                ranges: vec![],
                background: vec![Alloc {
                    percent: 100,
                    start: Some(monday()),
                    end: Some(last),
                }],
            },
        );
        go(&nodes, &[], &[demand(2, "x", true)], &r, Params::default())
    }

    #[test]
    fn the_search_stops_at_its_iteration_limit() {
        let limit = i64::try_from(MAX_ITERATIONS).unwrap();
        let p = slide_past(limit);
        assert!(
            !p.truncated,
            "the last allowed iteration completes the search"
        );
        assert_eq!(p.moves[0].delay_days, limit);
        let p = slide_past(limit + 1);
        assert!(p.truncated);
        assert!(
            p.moves.is_empty(),
            "the last trial still left the task overloaded"
        );
        assert_eq!(p.unresolved[0].reason, Some("limit"));
    }

    fn share(n: u128, percent: i32, movable: bool) -> Demand {
        Demand {
            percent,
            ..demand(n, "x", movable)
        }
    }

    #[test]
    fn the_task_that_does_not_fit_moves_not_a_smaller_one_after_it() {
        // 80 + 30 + 20 on Monday: B and D fit, C does not. Background on Wednesday only does not count on Monday.
        let nodes = [node(1, 5), node(2, 1), node(3, 1), node(4, 1)];
        let demands = [share(2, 80, true), share(3, 30, true), share(4, 20, true)];
        let mut r = HashMap::new();
        r.insert(
            "x".to_string(),
            Resource {
                ranges: vec![],
                background: vec![Alloc {
                    percent: 10,
                    start: Some(d(2026, 10, 7)),
                    end: Some(d(2026, 10, 7)),
                }],
            },
        );
        let p = go(&nodes, &[], &demands, &r, Params::default());
        let moved: Vec<Uuid> = p.moves.iter().map(|m| m.pid).collect();
        assert_eq!(moved, vec![id(3)]);
    }

    #[test]
    fn fixed_tasks_always_keep_their_share() {
        // Two started tasks at 60% each leave no room: the movable 30% task gives way.
        let nodes = [node(1, 5), node(2, 1), node(3, 1), node(4, 1)];
        let demands = [share(2, 60, false), share(3, 60, false), share(4, 30, true)];
        let within = go(&nodes, &[], &demands, &HashMap::new(), Params::default());
        assert!(
            within.moves.is_empty(),
            "the two fixed tasks would still overload Monday"
        );
        assert_eq!(within.unresolved[0].demand, 150);
        // With critical moves allowed, the fixed tasks still take priority.
        let p = go(
            &nodes,
            &[],
            &demands,
            &HashMap::new(),
            Params {
                allow_critical: true,
            },
        );
        let moved: Vec<Uuid> = p.moves.iter().map(|m| m.pid).collect();
        assert_eq!(moved, vec![id(4)]);
        assert_eq!(p.unresolved[0].reason, Some("fixed_tasks"));
    }

    #[test]
    fn the_reason_is_read_from_the_task_itself() {
        // Z (no demand, float 4) comes first; A and B are critical and share a person.
        let nodes = [node(9, 1), node(1, 5), node(2, 5)];
        let demands = [demand(1, "x", true), demand(2, "x", true)];
        let p = go(&nodes, &[], &demands, &HashMap::new(), Params::default());
        assert_eq!(p.unresolved[0].reason, Some("critical_task"));
    }
}
