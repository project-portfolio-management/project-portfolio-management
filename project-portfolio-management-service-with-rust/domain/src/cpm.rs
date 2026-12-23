//! The critical-path-method engine (SC-1, PJ-8): pure, DB-free, deterministic.
//!
//! A **forward pass** gives each node its earliest start and finish, a
//! **backward pass** its latest, and from the two come **total float** (how long
//! the node can slip before the project finish moves) and **free float** (how
//! long before it delays any successor). All four relationship types (FS, SS,
//! FF, SF) are supported, each with a **lag or a lead** (negative lag).
//!
//! Time is counted in **business days of a [`WorkCalendar`]**: a node of duration
//! 3 starting on a Friday finishes on the following Tuesday under a Monday–Friday
//! calendar. A calendar with every weekday working is the pre-calendar
//! behaviour. Dates are zone-free calendar dates (see [`crate::tz`]); nothing
//! here reads a clock.
//!
//! **A node's planned start is a lower bound, not a command.** The earliest start
//! is the latest of the planned start and what its predecessors force; when logic
//! forces it *later* than planned, `pushed_days` says by how much (the schedule
//! as entered is impossible), instead of the engine silently agreeing with the
//! dates a person typed.
//!
//! **Honest about what it cannot place.** A node with no duration, or with no
//! planned start and no scheduled predecessor, is `unscheduled` with a reason —
//! never given a float of zero. An edge touching one is *ignored* and listed.
//! A cycle is an error, not a hang.
//!
//! **Whose days.** Work on an assignee's own calendar takes that many of *their*
//! days, so a limit on its start and one on its finish are kept apart and each is
//! placed from its own end; a count of the plan's days never stands for the days
//! between the two (AU-127, service spec "Schedule dates"). Lag and float are in
//! the plan's business days.
//!
//! Constraints (`mso`, `fnlt` …, SC-2) and a deadline can make float negative:
//! that says how far short the work falls, never a rounding between calendars.

use std::collections::{BTreeSet, HashMap};

use crate::datetime::Date;
use serde::Serialize;
use uuid::Uuid;

/// Monday 1970-01-05: the first Monday on or after the Unix epoch, the origin of
/// the business-day index.
const EPOCH: Date = match Date::from_ymd_opt(1970, 1, 5) {
    Some(d) => d,
    // Not reached: 1970-01-05 is a real date (the `epoch_is_the_first_monday_of_1970` test pins it).
    None => Date::MIN,
};

/// A working calendar: which weekdays work, and the dates that do not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkCalendar {
    /// Monday = index 0 … Sunday = 6.
    working: [bool; 7],
    /// Dates that are not working days even when their weekday is; kept sorted for deterministic output.
    holidays: BTreeSet<Date>,
    /// Those of `holidays` that take a business day away (from the epoch on, on a weekday that works), in order, each
    /// with the index of the business day after it. Read from the other two, so that a date is found without a search
    /// over the days between.
    taken: Vec<(Date, i64)>,
}

/// An unusable calendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum CalendarError {
    /// No weekday works, so no schedule exists.
    NoWorkingDays,
}

impl WorkCalendar {
    /// Every day works (the behaviour before calendars existed).
    #[must_use]
    pub fn seven_day() -> Self {
        Self {
            working: [true; 7],
            holidays: BTreeSet::new(),
            taken: Vec::new(),
        }
    }

    /// Monday to Friday.
    #[must_use]
    pub fn mon_fri() -> Self {
        Self {
            working: [true, true, true, true, true, false, false],
            holidays: BTreeSet::new(),
            taken: Vec::new(),
        }
    }

    /// A calendar from its working weekdays (Monday first) and holidays.
    ///
    /// # Errors
    ///
    /// [`CalendarError::NoWorkingDays`] when no weekday works.
    pub fn new(
        working: [bool; 7],
        holidays: impl IntoIterator<Item = Date>,
    ) -> Result<Self, CalendarError> {
        if !working.iter().any(|w| *w) {
            return Err(CalendarError::NoWorkingDays);
        }
        let mut calendar = Self {
            working,
            holidays: holidays.into_iter().collect(),
            taken: Vec::new(),
        };
        for day in calendar.holidays.range(EPOCH..).copied() {
            if working[day.weekday().num_days_from_monday() as usize]
                && let Some(index) = calendar.index_of(day)
            {
                calendar.taken.push((day, index));
            }
        }
        Ok(calendar)
    }

    /// The calendar on which **both** work: a day works only if it works in each
    /// (a part-time person on a five-day plan), and a holiday of either stands.
    ///
    /// # Errors
    ///
    /// [`CalendarError::NoWorkingDays`] when no weekday works in both.
    pub fn intersect(&self, other: &Self) -> Result<Self, CalendarError> {
        let mut working = [false; 7];
        for (i, w) in working.iter_mut().enumerate() {
            *w = self.working[i] && other.working[i];
        }
        Self::new(
            working,
            self.holidays.iter().chain(other.holidays.iter()).copied(),
        )
    }

    /// Number of working weekdays in a week (0 to 7); falls back to 7 only if the count cannot convert.
    fn per_week(&self) -> i64 {
        i64::try_from(self.working.iter().filter(|w| **w).count()).unwrap_or(7)
    }

    /// Whether `date` is a business day.
    #[must_use]
    pub fn is_working(&self, date: Date) -> bool {
        self.working[date.weekday().num_days_from_monday() as usize]
            && !self.holidays.contains(&date)
    }

    /// The business-day index of `date`: how many business days lie strictly
    /// before it. For a working date this is its own index; a non-working date
    /// maps to the index of the **next** business day. `None` before 1970-01-05.
    #[must_use]
    pub fn index_of(&self, date: Date) -> Option<i64> {
        if date < EPOCH {
            return None;
        }
        let days = (date - EPOCH).num_days();
        let (full, rem) = (days / 7, days % 7);
        let partial = self
            .working
            .iter()
            .take(usize::try_from(rem).unwrap_or(0))
            .filter(|w| **w)
            .count();
        let base = full * self.per_week() + i64::try_from(partial).unwrap_or(0);
        let off = self.taken.partition_point(|(day, _)| *day < date);
        Some(base - i64::try_from(off).unwrap_or(0))
    }

    /// The date of the business day with `index` (the inverse of
    /// [`index_of`](Self::index_of) on working dates).
    #[must_use]
    pub fn date_of(&self, index: i64) -> Date {
        let index = index.max(0);
        // The weekdays that work up to and with that day: the business days, and the holidays that took one away.
        let off = self.taken.partition_point(|(_, i)| *i <= index);
        let weekday = |nth: i64| {
            let mut left = nth;
            self.working.iter().zip(0_i64..).find_map(|(works, day)| {
                if *works {
                    left -= 1;
                }
                (*works && left < 0).then_some(day)
            })
        };
        // A day past the last date a `Date` holds reads as the last date.
        i64::try_from(off)
            .ok()
            .and_then(|off| index.checked_add(off))
            .and_then(|nth| {
                let week = (nth / self.per_week()).checked_mul(7)?;
                week.checked_add(weekday(nth % self.per_week())?)
            })
            .and_then(|days| EPOCH.plus_days(days))
            .unwrap_or(Date::MAX)
    }
}

/// A relationship type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Successor starts after the predecessor finishes (the default).
    Fs,
    /// Successor starts after the predecessor starts.
    Ss,
    /// Successor finishes after the predecessor finishes.
    Ff,
    /// Successor finishes after the predecessor starts.
    Sf,
}

impl Kind {
    /// Parse `fs` / `ss` / `ff` / `sf`, case-insensitively.
    #[must_use]
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "fs" => Some(Self::Fs),
            "ss" => Some(Self::Ss),
            "ff" => Some(Self::Ff),
            "sf" => Some(Self::Sf),
            _ => None,
        }
    }
}

/// A date constraint on a node (SC-2).
///
/// `Snet` / `Fnet` push the **early** dates later; `Snlt` / `Fnlt` bound the
/// **late** dates, so a node already past them gets **negative float** instead of
/// being silently moved; `Mso` / `Mfo` pin the node to a date **overriding
/// logic** — those two are *hard*, and a node whose pin cannot hold (its predecessors or earliest start force it
/// later, or for `Mfo` its assignee cannot finish on that day) is flagged `hard_conflict`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ConstraintKind {
    /// Start no earlier than.
    Snet,
    /// Start no later than.
    Snlt,
    /// Finish no earlier than.
    Fnet,
    /// Finish no later than.
    Fnlt,
    /// Must start on (hard).
    Mso,
    /// Must finish on (hard).
    Mfo,
}

impl ConstraintKind {
    /// Parse `snet` … `mfo`, case-insensitively. (`asap` is "no constraint";
    /// `alap` is not supported yet and is not parsed.)
    #[must_use]
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "snet" => Some(Self::Snet),
            "snlt" => Some(Self::Snlt),
            "fnet" => Some(Self::Fnet),
            "fnlt" => Some(Self::Fnlt),
            "mso" => Some(Self::Mso),
            "mfo" => Some(Self::Mfo),
            _ => None,
        }
    }

    /// Whether it overrides logic (needs the hard-constraint permission).
    #[must_use]
    pub fn is_hard(self) -> bool {
        matches!(self, Self::Mso | Self::Mfo)
    }
}

/// A constraint and its date.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Constraint {
    /// Which.
    pub kind: ConstraintKind,
    /// The date it applies to.
    pub date: Date,
}

/// One schedulable node (a plan with a timeframe, or a task).
#[derive(Debug, Clone, Copy, Default)]
pub struct Node {
    /// Identity.
    pub pid: Uuid,
    /// Business days; `0` is a milestone; `None` cannot be scheduled.
    pub duration: Option<i64>,
    /// Planned start: a lower bound on the earliest start.
    pub planned_start: Option<Date>,
    /// A date constraint, if any.
    pub constraint: Option<Constraint>,
    /// A soft deadline: bounds the **late** dates only (negative float when
    /// threatened), never moves an early date.
    pub deadline: Option<Date>,
    /// Index into the `own_calendars` slice of [`analyze_with`]: the calendar
    /// this node's *work* runs on (the plan's intersected with the assignee's).
    pub own_calendar: Option<usize>,
}

/// A dependency.
#[derive(Debug, Clone, Copy)]
pub struct Edge {
    /// Identity.
    pub pid: Uuid,
    /// Predecessor.
    pub pred: Uuid,
    /// Successor.
    pub succ: Uuid,
    /// Relationship type.
    pub kind: Kind,
    /// Business days; negative is a lead.
    pub lag: i64,
}

/// Tuning.
#[derive(Debug, Clone, Copy)]
pub struct Options {
    /// A node with `0 < total_float <= this` is near-critical.
    pub near_critical_days: i64,
    /// Most critical chains returned.
    pub max_chains: usize,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            near_critical_days: 5,
            max_chains: 50,
        }
    }
}

/// A scheduled node.
#[derive(Debug, Clone, Serialize)]
pub struct NodeResult {
    /// Identity.
    pub pid: Uuid,
    /// Earliest start date.
    pub early_start: Date,
    /// Earliest finish date (the last business day; equals the start for a milestone).
    pub early_finish: Date,
    /// Latest start date.
    pub late_start: Date,
    /// Latest finish date.
    pub late_finish: Date,
    /// Business days it can slip before the project finish moves.
    pub total_float: i64,
    /// Business days it can slip before any successor is delayed.
    pub free_float: i64,
    /// `total_float <= 0`.
    pub critical: bool,
    /// `0 < total_float <= near_critical_days`.
    pub near_critical: bool,
    /// The planned start as entered, if any.
    pub planned_start: Option<Date>,
    /// Business days logic pushes the start **later than planned** (0 if not).
    pub pushed_days: i64,
    /// Business-day index of the earliest start (for [`diff`]).
    pub es_index: i64,
    /// Business-day index one past the last business day of the earliest finish.
    pub ef_index: i64,
    /// The constraint applied, if any.
    pub constraint: Option<ConstraintKind>,
    /// A hard constraint's pin cannot hold: predecessors or the earliest start force the work later, or a
    /// must-finish-on day is not one the work can end on.
    pub hard_conflict: bool,
}

/// A node the engine could not place.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Unscheduled {
    /// Identity.
    pub pid: Uuid,
    /// `no_duration`, `no_anchor` or `date_out_of_range`.
    pub reason: &'static str,
}

/// The analysis.
#[derive(Debug, Clone, Serialize)]
pub struct CpmResult {
    /// Scheduled nodes, in input order.
    pub nodes: Vec<NodeResult>,
    /// Nodes left out, with why.
    pub unscheduled: Vec<Unscheduled>,
    /// Edges that touched an unscheduled or unknown node and were not used.
    pub ignored_edges: Vec<Uuid>,
    /// The latest published early finish among scheduled nodes.
    pub project_finish: Option<Date>,
    /// Every critical chain, along driving edges.
    pub chains: Vec<Vec<Uuid>>,
    /// More chains existed than `max_chains`.
    pub chains_truncated: bool,
}

impl CpmResult {
    /// Where the work ends, as a business-day position (exclusive). Compare this, not
    /// [`project_finish`](Self::project_finish), to tell whether the end moved: a final milestone is dated the day
    /// after the work before it, so one date can stand for two positions.
    #[must_use]
    pub fn finish_index(&self) -> Option<i64> {
        self.nodes.iter().map(|n| n.ef_index).max()
    }
}

/// Why the analysis could not run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum CpmError {
    /// The dependencies contain a cycle; these nodes are on it (or behind it).
    Cycle(Vec<Uuid>),
}

/// Topological order of node indices by Kahn's algorithm over edges whose both ends are known; edges to unknown nodes are ignored. Returns `CpmError::Cycle` naming the nodes left unordered when a cycle exists.
fn topo(
    order: &[Uuid],
    edges: &[Edge],
    known: &HashMap<Uuid, usize>,
) -> Result<Vec<usize>, CpmError> {
    let n = order.len();
    let mut indeg = vec![0usize; n];
    let mut out: Vec<Vec<usize>> = vec![Vec::new(); n];
    for e in edges {
        if let (Some(&p), Some(&s)) = (known.get(&e.pred), known.get(&e.succ)) {
            out[p].push(s);
            indeg[s] += 1;
        }
    }
    let mut ready: Vec<usize> = (0..n).filter(|i| indeg[*i] == 0).collect();
    let mut sorted = Vec::with_capacity(n);
    while let Some(i) = ready.pop() {
        sorted.push(i);
        for &s in &out[i] {
            indeg[s] -= 1;
            if indeg[s] == 0 {
                ready.push(s);
            }
        }
        // Keep the order deterministic: smallest input index first.
        ready.sort_unstable_by(|a, b| b.cmp(a));
    }
    if sorted.len() == n {
        Ok(sorted)
    } else {
        let done: std::collections::HashSet<usize> = sorted.iter().copied().collect();
        Err(CpmError::Cycle(
            (0..n)
                .filter(|i| !done.contains(i))
                .map(|i| order[i])
                .collect(),
        ))
    }
}

/// A limit on one end of a piece of work, as a plan position (a finish is one past the last day).
#[derive(Clone, Copy)]
enum Limit {
    /// On the first day.
    Start(i64),
    /// On the last day.
    Finish(i64),
}

impl Limit {
    /// The earliest `e` allows its successor, from the predecessor's (start, finish).
    fn on_successor(e: &Edge, (start, finish): (i64, i64)) -> Self {
        match e.kind {
            Kind::Fs => Self::Start(finish + e.lag),
            Kind::Ss => Self::Start(start + e.lag),
            Kind::Ff => Self::Finish(finish + e.lag),
            Kind::Sf => Self::Finish(start + e.lag),
        }
    }

    /// The latest `e` allows its predecessor, from the successor's (start, finish).
    fn on_predecessor(e: &Edge, (start, finish): (i64, i64)) -> Self {
        match e.kind {
            Kind::Fs => Self::Finish(start - e.lag),
            Kind::Ss => Self::Start(start - e.lag),
            Kind::Ff => Self::Finish(finish - e.lag),
            Kind::Sf => Self::Start(finish - e.lag),
        }
    }
}

/// The tightest limit on each end. The two are kept apart because the days between them depend on whose calendar the
/// work runs on (AU-127).
#[derive(Clone, Copy)]
struct Bounds {
    start: Option<i64>,
    finish: Option<i64>,
}

impl Bounds {
    /// Take in a lower limit.
    fn raise(&mut self, limit: Limit) {
        match limit {
            Limit::Start(b) => self.start = Some(self.start.map_or(b, |a| a.max(b))),
            Limit::Finish(b) => self.finish = Some(self.finish.map_or(b, |a| a.max(b))),
        }
    }

    /// Take in an upper limit.
    fn cut(&mut self, limit: Limit) {
        match limit {
            Limit::Start(b) => self.start = Some(self.start.map_or(b, |a| a.min(b))),
            Limit::Finish(b) => self.finish = Some(self.finish.map_or(b, |a| a.min(b))),
        }
    }
}

/// Where a piece of work can go: `days` business days in a row of the calendar it runs on. Every answer is a
/// (start, finish) in plan positions, the finish exclusive. A milestone, which takes no day, goes by the plan's calendar.
#[derive(Clone, Copy)]
struct Placement<'a> {
    plan: &'a WorkCalendar,
    own: Option<&'a WorkCalendar>,
    days: i64,
}

impl Placement<'_> {
    /// The plan positions of days `first` to `last` of `own`. `date_of` never answers before the epoch, so
    /// `index_of` always does.
    fn span(&self, own: &WorkCalendar, first: i64, last: i64) -> (i64, i64) {
        let at = |i: i64| self.plan.index_of(own.date_of(i)).unwrap_or_default();
        (at(first), at(last) + 1)
    }

    /// The earliest that starts at `start` or later.
    fn starting(&self, start: i64) -> (i64, i64) {
        match self.own {
            Some(own) if self.days > 0 && start >= 0 => {
                let first = own.index_of(self.plan.date_of(start)).unwrap_or_default();
                self.span(own, first, first + self.days - 1)
            }
            _ => (start, start + self.days),
        }
    }

    /// The earliest that finishes at `finish` or later.
    fn finishing(&self, finish: i64) -> (i64, i64) {
        match self.own {
            Some(own) if self.days > 0 && finish > 0 => {
                let last = own
                    .index_of(self.plan.date_of(finish - 1))
                    .unwrap_or_default();
                let first = (last - (self.days - 1)).max(0);
                self.span(own, first, first + self.days - 1)
            }
            _ => (finish - self.days, finish),
        }
    }

    /// The last day of `own` on or before the plan's day `position`, if there is one.
    fn last_by(&self, own: &WorkCalendar, position: i64) -> Option<i64> {
        let next = self.plan.date_of(position).succ_opt()?;
        own.index_of(next).map(|i| i - 1).filter(|i| *i >= 0)
    }

    /// The latest that starts at `start` or earlier; on the plan's calendar where none of the work's own days is.
    fn starting_by(&self, start: i64) -> (i64, i64) {
        match self.own {
            Some(own) if self.days > 0 && start >= 0 => self
                .last_by(own, start)
                .map_or((start, start + self.days), |first| {
                    self.span(own, first, first + self.days - 1)
                }),
            _ => (start, start + self.days),
        }
    }

    /// The latest that finishes at `finish` or earlier; on the plan's calendar where none of the work's own days is.
    fn finishing_by(&self, finish: i64) -> (i64, i64) {
        match self.own {
            Some(own) if self.days > 0 && finish > 0 => self
                .last_by(own, finish - 1)
                .map_or((finish - self.days, finish), |last| {
                    self.span(own, (last - (self.days - 1)).max(0), last)
                }),
            _ => (finish - self.days, finish),
        }
    }

    /// The earliest that keeps both lower limits, and starts no earlier than the calendar does; `None` without one.
    fn earliest(&self, lower: Bounds) -> Option<(i64, i64)> {
        let from_start = lower.start.map(|b| self.starting(b));
        let from_finish = lower.finish.map(|b| self.finishing(b));
        let at = from_start.max(from_finish)?;
        Some(if at.0 < 0 { self.starting(0) } else { at })
    }

    /// The latest that keeps both upper limits; `None` without one.
    fn latest(&self, upper: Bounds) -> Option<(i64, i64)> {
        let from_start = upper.start.map(|b| self.starting_by(b));
        let from_finish = upper.finish.map(|b| self.finishing_by(b));
        from_start.into_iter().chain(from_finish).min()
    }
}

/// The plan position `node`'s work starts at when it may start at `position` or later: the first day from there that
/// the calendar it runs on works (see [`analyze_with`]).
#[must_use]
pub fn earliest_start(
    node: &Node,
    calendar: &WorkCalendar,
    own_calendars: &[WorkCalendar],
    position: i64,
) -> i64 {
    let place = Placement {
        plan: calendar,
        own: node.own_calendar.and_then(|k| own_calendars.get(k)),
        days: node.duration.unwrap_or(0),
    };
    place.starting(position).0
}

/// How many business days the start of `node`, scheduled as `pred`, can slip before `link` pushes `succ`: its free float,
/// were this link the only one. The slip ends on a day the calendar it runs on works, so days nobody could use are no
/// room (AU-167). Negative when the link is broken already.
#[must_use]
pub fn link_slack(
    link: &Edge,
    node: &Node,
    calendar: &WorkCalendar,
    own_calendars: &[WorkCalendar],
    pred: &NodeResult,
    succ: &NodeResult,
) -> i64 {
    let place = Placement {
        plan: calendar,
        own: node.own_calendar.and_then(|k| own_calendars.get(k)),
        days: node.duration.unwrap_or(0),
    };
    let mut upper = Bounds {
        start: None,
        finish: None,
    };
    upper.cut(Limit::on_predecessor(link, (succ.es_index, succ.ef_index)));
    place
        .latest(upper)
        .map_or(0, |(start, _)| start - pred.es_index)
}

/// Run the analysis with no per-node calendars.
///
/// # Errors
///
/// [`CpmError::Cycle`] when the edges contain a cycle.
pub fn analyze(
    nodes: &[Node],
    edges: &[Edge],
    calendar: &WorkCalendar,
    options: Options,
) -> Result<CpmResult, CpmError> {
    analyze_with(nodes, edges, calendar, &[], options)
}

/// Run the analysis. `calendar` is the network's (the plan's); a node whose
/// `own_calendar` indexes into `own_calendars` has its *work* placed on that
/// calendar (which must work only on days `calendar` works — build it with
/// [`WorkCalendar::intersect`]), while lag and float stay in `calendar`'s
/// business days.
///
/// # Errors
///
/// [`CpmError::Cycle`] when the edges contain a cycle.
#[expect(clippy::too_many_lines)]
pub fn analyze_with(
    nodes: &[Node],
    edges: &[Edge],
    calendar: &WorkCalendar,
    own_calendars: &[WorkCalendar],
    options: Options,
) -> Result<CpmResult, CpmError> {
    let order: Vec<Uuid> = nodes.iter().map(|n| n.pid).collect();
    let known: HashMap<Uuid, usize> = order.iter().enumerate().map(|(i, p)| (*p, i)).collect();
    let sorted = topo(&order, edges, &known)?;

    // Incoming and outgoing edges per node (only between known nodes).
    let mut incoming: Vec<Vec<&Edge>> = vec![Vec::new(); nodes.len()];
    let mut outgoing: Vec<Vec<&Edge>> = vec![Vec::new(); nodes.len()];
    let mut ignored: Vec<Uuid> = Vec::new();
    for e in edges {
        match (known.get(&e.pred), known.get(&e.succ)) {
            (Some(&p), Some(&s)) => {
                outgoing[p].push(e);
                incoming[s].push(e);
            }
            _ => ignored.push(e.pid),
        }
    }

    let dur: Vec<Option<i64>> = nodes
        .iter()
        .map(|n| n.duration.filter(|d| *d >= 0))
        .collect();
    let planned_idx: Vec<Option<i64>> = nodes
        .iter()
        .map(|n| n.planned_start.and_then(|d| calendar.index_of(d)))
        .collect();

    // The business-day index of a constraint date, or `None` out of range.
    let w = |d: Date| calendar.index_of(d);
    // How node `i`'s work is placed: on its own calendar, when it has one.
    let place = |i: usize| Placement {
        plan: calendar,
        own: nodes[i].own_calendar.and_then(|k| own_calendars.get(k)),
        days: dur[i].unwrap_or(0),
    };
    // Target finish index for a date (exclusive end), for a node of duration d.
    let finish_at =
        |date: Date, d: i64| -> Option<i64> { w(date).map(|i| if d > 0 { i + 1 } else { i }) };
    // An upper bound rounds **back** (AU-9): the last business day on or before `date`, where the index of a day
    // nobody works is the next one's. As a latest start; `finish_by` is the latest finish.
    let start_by = |date: Date| -> Option<i64> {
        w(date).map(|i| if calendar.is_working(date) { i } else { i - 1 })
    };
    let finish_by = |date: Date, d: i64| -> Option<i64> {
        start_by(date).map(|i| if d > 0 { i + 1 } else { i })
    };

    // Forward pass.
    let mut es: Vec<Option<i64>> = vec![None; nodes.len()];
    let mut ef: Vec<Option<i64>> = vec![None; nodes.len()];
    let mut conflict: Vec<bool> = vec![false; nodes.len()];
    let mut unscheduled: HashMap<usize, &'static str> = HashMap::new();
    for &i in &sorted {
        let Some(d) = dur[i] else {
            unscheduled.insert(i, "no_duration");
            continue;
        };
        if (nodes[i].planned_start.is_some() && planned_idx[i].is_none())
            || nodes[i].constraint.is_some_and(|c| w(c.date).is_none())
            || nodes[i].deadline.is_some_and(|x| w(x).is_none())
        {
            unscheduled.insert(i, "date_out_of_range");
            continue;
        }
        let mut lower = Bounds {
            start: planned_idx[i],
            finish: None,
        };
        for e in &incoming[i] {
            let p = known[&e.pred];
            if let (Some(pes), Some(pef)) = (es[p], ef[p]) {
                lower.raise(Limit::on_successor(e, (pes, pef)));
            }
        }
        // Where a pin puts the work.
        let mut pinned: Option<(i64, i64)> = None;
        if let Some(c) = nodes[i].constraint {
            match c.kind {
                ConstraintKind::Snet => lower.raise(Limit::Start(w(c.date).unwrap_or(0))),
                ConstraintKind::Fnet => {
                    lower.raise(Limit::Finish(finish_at(c.date, d).unwrap_or(0)));
                }
                ConstraintKind::Mso => {
                    pinned = w(c.date).map(|start| place(i).starting(start));
                }
                // Scheduled backwards on the calendar the work runs on (AU-8); finishing anywhere but on the
                // pinned day means the pin cannot hold.
                ConstraintKind::Mfo => {
                    pinned = finish_by(c.date, d).map(|pin| {
                        let (start, _) = place(i).finishing_by(pin);
                        let at = place(i).starting(start.max(0));
                        conflict[i] = at.1 != pin;
                        at
                    });
                }
                ConstraintKind::Snlt | ConstraintKind::Fnlt => {}
            }
        }
        let (s, f) = if let Some(at) = pinned {
            // Judged by where the work starts and ends, on the days it runs, not by the day the pin names.
            conflict[i] |=
                lower.start.is_some_and(|l| at.0 < l) || lower.finish.is_some_and(|l| at.1 < l);
            at
        } else {
            let Some(at) = place(i).earliest(lower) else {
                unscheduled.insert(i, "no_anchor");
                continue;
            };
            at
        };
        es[i] = Some(s);
        ef[i] = Some(f);
    }
    let scheduled = |i: usize| es[i].is_some();
    for e in edges {
        if let (Some(&p), Some(&s)) = (known.get(&e.pred), known.get(&e.succ))
            && (!scheduled(p) || !scheduled(s))
        {
            ignored.push(e.pid);
        }
    }
    ignored.sort_unstable();
    ignored.dedup();

    let Some(project_finish) = (0..nodes.len()).filter_map(|i| ef[i]).max() else {
        return Ok(CpmResult {
            nodes: Vec::new(),
            unscheduled: nodes
                .iter()
                .enumerate()
                .filter_map(|(i, n)| {
                    unscheduled.get(&i).map(|r| Unscheduled {
                        pid: n.pid,
                        reason: r,
                    })
                })
                .collect(),
            ignored_edges: ignored,
            project_finish: None,
            chains: Vec::new(),
            chains_truncated: false,
        });
    };

    // Backward pass.
    let mut ls: Vec<Option<i64>> = vec![None; nodes.len()];
    let mut lf: Vec<Option<i64>> = vec![None; nodes.len()];
    for &i in sorted.iter().rev() {
        let (Some(d), true) = (dur[i], scheduled(i)) else {
            continue;
        };
        let mut upper = Bounds {
            start: None,
            finish: Some(project_finish),
        };
        for e in &outgoing[i] {
            let s = known[&e.succ];
            if let (Some(sls), Some(slf)) = (ls[s], lf[s]) {
                upper.cut(Limit::on_predecessor(e, (sls, slf)));
            }
        }
        // Constraints and the deadline bound the LATE dates only.
        if let Some(c) = nodes[i].constraint {
            let b = match c.kind {
                ConstraintKind::Snlt => start_by(c.date).map(Limit::Start),
                // Where the pin put it: a start pinned on a day nobody works is placed on the next one.
                ConstraintKind::Mso => es[i].map(Limit::Start),
                ConstraintKind::Fnlt | ConstraintKind::Mfo => {
                    finish_by(c.date, d).map(Limit::Finish)
                }
                ConstraintKind::Snet | ConstraintKind::Fnet => None,
            };
            if let Some(b) = b {
                upper.cut(b);
            }
        }
        if let Some(x) = nodes[i].deadline.and_then(|x| finish_by(x, d)) {
            upper.cut(Limit::Finish(x));
        }
        if let Some((start, finish)) = place(i).latest(upper) {
            lf[i] = Some(finish);
            ls[i] = Some(start);
        }
    }

    let mut results: Vec<NodeResult> = Vec::new();
    let mut result_of: HashMap<usize, usize> = HashMap::new();
    for (i, node) in nodes.iter().enumerate() {
        let (Some(s0), Some(f0), Some(s1), Some(f1), Some(d)) =
            (es[i], ef[i], ls[i], lf[i], dur[i])
        else {
            continue;
        };
        let total_float = s1 - s0;
        // Free float: how far the start can slip before any successor is delayed — and never more than
        // the slip before the project finish moves (a lead on a start-to-start
        // edge can otherwise make a successor look further away than the end).
        let mut undelayed = Bounds {
            start: None,
            finish: Some(project_finish),
        };
        for e in &outgoing[i] {
            let s = known[&e.succ];
            if let (Some(ses), Some(sef)) = (es[s], ef[s]) {
                undelayed.cut(Limit::on_predecessor(e, (ses, sef)));
            }
        }
        let free = place(i).latest(undelayed).map_or(0, |at| at.0 - s0);
        let last = |idx: i64| {
            if d > 0 {
                calendar.date_of(idx - 1)
            } else {
                calendar.date_of(idx)
            }
        };
        let pushed = planned_idx[i].map_or(0, |p| (s0 - p).max(0));
        result_of.insert(i, results.len());
        results.push(NodeResult {
            pid: node.pid,
            early_start: calendar.date_of(s0),
            early_finish: last(f0),
            late_start: calendar.date_of(s1),
            late_finish: last(f1),
            total_float,
            free_float: free,
            critical: total_float <= 0,
            near_critical: total_float > 0 && total_float <= options.near_critical_days,
            planned_start: node.planned_start,
            pushed_days: pushed,
            es_index: s0,
            ef_index: f0,
            constraint: node.constraint.map(|c| c.kind),
            hard_conflict: conflict[i],
        });
    }

    // Critical chains along driving edges between critical nodes: the link alone puts the successor where it is,
    // on the days its work runs, so an assignee's days off between the two do not break the chain.
    let critical = |i: usize| result_of.get(&i).is_some_and(|r| results[*r].critical);
    let driving = |e: &Edge| -> bool {
        let (p, s) = (known[&e.pred], known[&e.succ]);
        if !critical(p) || !critical(s) {
            return false;
        }
        let forced = es[p].zip(ef[p]).map(|at| match Limit::on_successor(e, at) {
            Limit::Start(start) => place(s).starting(start).0,
            Limit::Finish(finish) => place(s).finishing(finish).0,
        });
        forced.is_some() && forced == es[s]
    };
    let mut chains: Vec<Vec<Uuid>> = Vec::new();
    let mut truncated = false;
    let starts: Vec<usize> = (0..nodes.len())
        .filter(|i| critical(*i) && !incoming[*i].iter().any(|e| driving(e)))
        .collect();
    'outer: for start in starts {
        let mut stack: Vec<Vec<usize>> = vec![vec![start]];
        while let Some(path) = stack.pop() {
            let tip = *path.last().unwrap_or(&start);
            let nexts: Vec<usize> = outgoing[tip]
                .iter()
                .filter(|e| driving(e))
                .map(|e| known[&e.succ])
                .collect();
            if nexts.is_empty() {
                if chains.len() >= options.max_chains {
                    truncated = true;
                    break 'outer;
                }
                chains.push(path.iter().map(|i| order[*i]).collect());
            } else {
                for n in nexts.into_iter().rev() {
                    let mut p = path.clone();
                    p.push(n);
                    stack.push(p);
                }
            }
        }
    }

    // The latest date any task is published to finish on, so a final milestone, dated the day after the work before
    // it, is not later than its own project (AU-7).
    let published_finish = results.iter().map(|r| r.early_finish).max();

    Ok(CpmResult {
        nodes: results,
        unscheduled: nodes
            .iter()
            .enumerate()
            .filter_map(|(i, n)| {
                unscheduled.get(&i).map(|r| Unscheduled {
                    pid: n.pid,
                    reason: r,
                })
            })
            .collect(),
        ignored_edges: ignored,
        project_finish: published_finish,
        chains,
        chains_truncated: truncated,
    })
}

/// Most business days a duration or lag may be (about fourteen years).
pub const MAX_DAYS: i64 = 3650;

/// Everything wrong with a task's schedule fields (all of it, not the first).
#[must_use]
pub fn schedule_problems(start: Option<Date>, duration: Option<i32>) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(d) = duration
        && !(0..=i32::try_from(MAX_DAYS).unwrap_or(i32::MAX)).contains(&d)
    {
        out.push(format!(
            "duration_days must be 0 to {MAX_DAYS} (0 is a milestone)"
        ));
    }
    if let Some(s) = start
        && (s < EPOCH || s.year() > 2100)
    {
        out.push("start_date must be between 1970-01-05 and 2100-12-31".to_string());
    }
    out
}

/// Everything wrong with a constraint, as a pair `(kind, date)` and a deadline:
/// both or neither of kind and date, a known kind (`alap` is not supported
/// yet), and dates in range.
#[must_use]
pub fn constraint_problems(
    kind: Option<&str>,
    date: Option<Date>,
    deadline: Option<Date>,
) -> Vec<String> {
    let mut out = Vec::new();
    match (kind, date) {
        (None, None) => {}
        (Some(k), Some(d)) => {
            if ConstraintKind::parse(k).is_none() {
                out.push(format!(
                    "constraint_kind must be one of snet, snlt, fnet, fnlt, mso, mfo (got {k:?}; alap is not supported yet)"
                ));
            }
            if d < EPOCH || d.year() > 2100 {
                out.push("constraint_date must be between 1970-01-05 and 2100-12-31".to_string());
            }
        }
        _ => out.push("constraint_kind and constraint_date go together".to_string()),
    }
    if deadline.is_some_and(|d| d < EPOCH || d.year() > 2100) {
        out.push("deadline must be between 1970-01-05 and 2100-12-31".to_string());
    }
    out
}

/// How a node's dates moved between two analyses (PJ-8).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Moved {
    /// Identity.
    pub pid: Uuid,
    /// `start`, `finish` or `both`.
    pub moved: &'static str,
    /// Business days the start moved (positive = later).
    pub start_days: i64,
    /// Business days the finish moved (positive = later).
    pub finish_days: i64,
}

/// What moved between `before` and `after`: only nodes scheduled in both whose
/// start or finish changed. Empty when nothing did.
#[must_use]
pub fn diff(before: &CpmResult, after: &CpmResult) -> Vec<Moved> {
    let was: HashMap<Uuid, &NodeResult> = before.nodes.iter().map(|n| (n.pid, n)).collect();
    after
        .nodes
        .iter()
        .filter_map(|n| {
            let b = was.get(&n.pid)?;
            let (s, f) = (n.es_index - b.es_index, n.ef_index - b.ef_index);
            let moved = match (s != 0, f != 0) {
                (false, false) => return None,
                (true, false) => "start",
                (false, true) => "finish",
                (true, true) => "both",
            };
            Some(Moved {
                pid: n.pid,
                moved,
                start_days: s,
                finish_days: f,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::datetime::Duration;

    #[test]
    fn epoch_is_the_first_monday_of_1970() {
        assert_eq!(EPOCH, Date::from_ymd_opt(1970, 1, 5).unwrap());
        assert_eq!(EPOCH.weekday(), crate::datetime::Weekday::Mon);
    }

    fn id(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }
    fn d(y: i32, m: u32, day: u32) -> Date {
        Date::from_ymd_opt(y, m, day).unwrap()
    }
    fn node(n: u128, dur: i64) -> Node {
        Node {
            pid: id(n),
            duration: Some(dur),
            ..Node::default()
        }
    }
    fn anchored(n: u128, dur: i64, start: Date) -> Node {
        Node {
            pid: id(n),
            duration: Some(dur),
            planned_start: Some(start),
            ..Node::default()
        }
    }
    fn edge(n: u128, p: u128, s: u128, kind: Kind, lag: i64) -> Edge {
        Edge {
            pid: id(1000 + n),
            pred: id(p),
            succ: id(s),
            kind,
            lag,
        }
    }
    fn run(nodes: &[Node], edges: &[Edge]) -> CpmResult {
        analyze(nodes, edges, &WorkCalendar::seven_day(), Options::default()).unwrap()
    }
    fn get(r: &CpmResult, n: u128) -> &NodeResult {
        r.nodes.iter().find(|x| x.pid == id(n)).unwrap()
    }
    const MON: fn() -> Date = || d(2026, 10, 5); // a Monday

    /// The textbook network: A3; B4 and C2 after A; D5 after B and C.
    fn textbook() -> (Vec<Node>, Vec<Edge>) {
        (
            vec![anchored(1, 3, MON()), node(2, 4), node(3, 2), node(4, 5)],
            vec![
                edge(1, 1, 2, Kind::Fs, 0),
                edge(2, 1, 3, Kind::Fs, 0),
                edge(3, 2, 4, Kind::Fs, 0),
                edge(4, 3, 4, Kind::Fs, 0),
            ],
        )
    }

    #[test]
    fn the_textbook_network_gives_the_published_floats() {
        let (n, e) = textbook();
        let r = run(&n, &e);
        let idx = |k: u128| (get(&r, k).es_index, get(&r, k).ef_index);
        let base = idx(1).0;
        assert_eq!((idx(1).0 - base, idx(1).1 - base), (0, 3));
        assert_eq!((idx(2).0 - base, idx(2).1 - base), (3, 7));
        assert_eq!((idx(3).0 - base, idx(3).1 - base), (3, 5));
        assert_eq!((idx(4).0 - base, idx(4).1 - base), (7, 12));
        let tf = |k: u128| get(&r, k).total_float;
        assert_eq!((tf(1), tf(2), tf(3), tf(4)), (0, 0, 2, 0));
        assert_eq!(
            get(&r, 3).free_float,
            2,
            "C can slip 2 business days before delaying D"
        );
        assert_eq!(get(&r, 2).free_float, 0);
        assert_eq!(r.chains, vec![vec![id(1), id(2), id(4)]]);
        assert!(r.unscheduled.is_empty() && r.ignored_edges.is_empty());
    }

    #[test]
    fn a_lag_lengthens_the_chain_and_can_change_which_one_is_critical() {
        let (n, mut e) = textbook();
        // 3 business days of lag on C→D: C finishes at 5, D can start at 8 > B's 7.
        e[3] = edge(4, 3, 4, Kind::Fs, 3);
        let r = run(&n, &e);
        assert_eq!(
            r.chains,
            vec![vec![id(1), id(3), id(4)]],
            "C is now critical, B is not"
        );
        assert_eq!(get(&r, 2).total_float, 1);
        assert!(get(&r, 3).critical && !get(&r, 2).critical);
    }

    #[test]
    fn a_lead_pulls_the_successor_in() {
        let n = vec![anchored(1, 4, MON()), node(2, 3)];
        let r = run(&n, &[edge(1, 1, 2, Kind::Fs, -1)]);
        assert_eq!(get(&r, 2).es_index, get(&r, 1).ef_index - 1);
    }

    #[test]
    fn each_relationship_type_behaves_per_definition() {
        let base = |k: Kind, lag: i64| {
            let n = vec![anchored(1, 4, MON()), node(2, 3)];
            let r = run(&n, &[edge(1, 1, 2, k, lag)]);
            (
                get(&r, 2).es_index - get(&r, 1).es_index,
                get(&r, 2).ef_index - get(&r, 1).es_index,
            )
        };
        assert_eq!(
            base(Kind::Fs, 0),
            (4, 7),
            "starts when the predecessor finishes"
        );
        assert_eq!(
            base(Kind::Ss, 2),
            (2, 5),
            "starts 2 after the predecessor starts"
        );
        assert_eq!(
            base(Kind::Ff, 0),
            (1, 4),
            "finishes when the predecessor finishes"
        );
        assert_eq!(
            base(Kind::Sf, 6),
            (3, 6),
            "finishes 6 after the predecessor starts"
        );
    }

    #[test]
    fn two_equal_chains_are_both_critical() {
        let n = vec![anchored(1, 2, MON()), node(2, 3), node(3, 3), node(4, 1)];
        let e = [
            edge(1, 1, 2, Kind::Fs, 0),
            edge(2, 1, 3, Kind::Fs, 0),
            edge(3, 2, 4, Kind::Fs, 0),
            edge(4, 3, 4, Kind::Fs, 0),
        ];
        let r = run(&n, &e);
        assert!(get(&r, 2).critical && get(&r, 3).critical);
        assert_eq!(r.chains.len(), 2);
        assert!(
            r.chains.contains(&vec![id(1), id(2), id(4)])
                && r.chains.contains(&vec![id(1), id(3), id(4)])
        );
    }

    #[test]
    fn near_critical_is_flagged_within_the_threshold() {
        let (mut n, e) = textbook();
        n[2] = node(3, 2);
        let r = analyze(
            &n,
            &e,
            &WorkCalendar::seven_day(),
            Options {
                near_critical_days: 2,
                max_chains: 10,
            },
        )
        .unwrap();
        assert!(get(&r, 3).near_critical, "float 2 <= 2");
        let r = analyze(
            &n,
            &e,
            &WorkCalendar::seven_day(),
            Options {
                near_critical_days: 1,
                max_chains: 10,
            },
        )
        .unwrap();
        assert!(!get(&r, 3).near_critical);
    }

    #[test]
    fn a_cycle_is_an_error_not_a_hang() {
        let n = vec![anchored(1, 1, MON()), node(2, 1), node(3, 1)];
        let e = [
            edge(1, 1, 2, Kind::Fs, 0),
            edge(2, 2, 3, Kind::Fs, 0),
            edge(3, 3, 2, Kind::Fs, 0),
        ];
        let Err(CpmError::Cycle(on)) =
            analyze(&n, &e, &WorkCalendar::seven_day(), Options::default())
        else {
            panic!("a cycle must be an error")
        };
        assert!(on.contains(&id(2)) && on.contains(&id(3)));
    }

    #[test]
    fn what_cannot_be_placed_is_listed_never_given_a_zero_float() {
        let n = vec![
            anchored(1, 2, MON()),
            Node {
                pid: id(2),
                duration: None,
                planned_start: Some(MON()),
                ..Node::default()
            },
            node(3, 2), // no start and no predecessor
            node(4, 2), // reachable only from the unplaceable node 3
        ];
        let e = [edge(1, 3, 4, Kind::Fs, 0), edge(2, 1, 4, Kind::Fs, 0)];
        let r = run(&n, &e);
        let why = |p: u128| {
            r.unscheduled
                .iter()
                .find(|u| u.pid == id(p))
                .map(|u| u.reason)
        };
        assert_eq!(why(2), Some("no_duration"));
        assert_eq!(why(3), Some("no_anchor"));
        assert_eq!(why(4), None, "node 4 is anchored through node 1");
        assert!(
            r.ignored_edges.contains(&id(1001)),
            "the edge from the unplaced node is ignored and listed"
        );
        assert!(r.nodes.iter().all(|x| x.pid != id(3)));
    }

    #[test]
    fn logic_that_pushes_a_start_later_than_planned_is_reported() {
        // B is planned to start at 1 but its predecessor finishes at 4.
        let n = vec![
            anchored(1, 4, MON()),
            anchored(2, 2, MON().checked_add_signed(Duration::days(1)).unwrap()),
        ];
        let r = run(&n, &[edge(1, 1, 2, Kind::Fs, 0)]);
        assert_eq!(get(&r, 2).pushed_days, 3);
        assert_eq!(get(&r, 1).pushed_days, 0);
    }

    #[test]
    fn working_days_skip_weekends_and_holidays() {
        // Friday 2026-10-02, 2 business days: Fri and Mon.
        let fri = d(2026, 10, 2);
        let cal = WorkCalendar::mon_fri();
        let r = analyze(&[anchored(1, 2, fri)], &[], &cal, Options::default()).unwrap();
        assert_eq!(get(&r, 1).early_start, fri);
        assert_eq!(
            get(&r, 1).early_finish,
            d(2026, 10, 5),
            "the following Monday"
        );
        // A holiday on Monday pushes the finish to Tuesday.
        let cal = WorkCalendar::new(
            [true, true, true, true, true, false, false],
            [d(2026, 10, 5)],
        )
        .unwrap();
        let r = analyze(&[anchored(1, 2, fri)], &[], &cal, Options::default()).unwrap();
        assert_eq!(get(&r, 1).early_finish, d(2026, 10, 6));
        // A start planned on a Saturday begins on the Monday.
        let r = analyze(
            &[anchored(1, 1, d(2026, 10, 3))],
            &[],
            &WorkCalendar::mon_fri(),
            Options::default(),
        )
        .unwrap();
        assert_eq!(get(&r, 1).early_start, d(2026, 10, 5));
        assert!(WorkCalendar::new([false; 7], []).is_err());
    }

    #[test]
    fn calendar_index_and_date_are_inverse_on_working_days() {
        let cal = WorkCalendar::new(
            [true, true, true, true, false, false, true],
            [d(2026, 12, 25), d(2026, 1, 1)],
        )
        .unwrap();
        let mut day = d(2026, 1, 1);
        while day < d(2027, 3, 1) {
            if cal.is_working(day) {
                assert_eq!(cal.date_of(cal.index_of(day).unwrap()), day, "{day}");
            }
            day = day.succ_opt().unwrap();
        }
        assert_eq!(cal.index_of(d(1969, 12, 31)), None);
    }

    #[test]
    fn schedule_fields_are_validated_all_at_once() {
        assert!(schedule_problems(Some(d(2026, 10, 5)), Some(3)).is_empty());
        assert!(
            schedule_problems(None, Some(0)).is_empty(),
            "a milestone, floating"
        );
        assert!(schedule_problems(None, None).is_empty());
        assert_eq!(schedule_problems(Some(d(1960, 1, 1)), Some(-1)).len(), 2);
        assert_eq!(schedule_problems(None, Some(3651)).len(), 1);
        assert_eq!(schedule_problems(Some(d(2101, 1, 1)), None).len(), 1);
    }

    /// AU-7: the published finish is the latest published node finish, a milestone's included.
    #[test]
    fn a_project_finishes_no_earlier_than_its_latest_node() {
        // A sole milestone on Monday 7 December 2026.
        let week = |n: &[Node], e: &[Edge]| {
            analyze(n, e, &WorkCalendar::mon_fri(), Options::default()).unwrap()
        };
        let r = week(&[anchored(1, 0, d(2026, 12, 7))], &[]);
        assert_eq!(r.project_finish, Some(d(2026, 12, 7)));
        // A final milestone after a task is dated the next business day, and so is the project.
        let n = vec![anchored(1, 5, d(2026, 11, 30)), node(2, 0)];
        let r = week(&n, &[edge(1, 1, 2, Kind::Fs, 0)]);
        assert_eq!(get(&r, 2).early_finish, d(2026, 12, 7));
        assert_eq!(r.project_finish, Some(d(2026, 12, 7)));
    }

    /// AU-9: an upper bound on a day nobody works means the last working day before it, never the one after.
    #[test]
    fn an_upper_bound_on_a_non_working_day_rounds_back() {
        let (fri, sun, mon) = (d(2026, 12, 4), d(2026, 12, 6), d(2026, 12, 7));
        let one = |n: Node, cal: &WorkCalendar| {
            let r = analyze(&[n], &[], cal, Options::default()).unwrap();
            get(&r, 1).clone()
        };
        let week = WorkCalendar::mon_fri();
        let due = |dur: i64, on: Date| Node {
            deadline: Some(on),
            ..anchored(1, dur, mon)
        };
        // A task, and a milestone, on Monday against a Sunday deadline are a day late.
        let n = one(due(1, sun), &week);
        assert_eq!((n.total_float, n.late_finish), (-1, fri));
        let n = one(due(0, sun), &week);
        assert_eq!((n.total_float, n.late_finish), (-1, fri));
        // A deadline on a working day is that day.
        let n = one(due(1, mon), &week);
        assert_eq!((n.total_float, n.late_finish), (0, mon));
        // A holiday rounds back too.
        let off = WorkCalendar::new([true, true, true, true, true, false, false], [fri]).unwrap();
        assert_eq!(one(due(1, sun), &off).late_finish, d(2026, 12, 3));
        // Finish-no-later-than and start-no-later-than say the same.
        for kind in [ConstraintKind::Fnlt, ConstraintKind::Snlt] {
            let n = one(constrained(anchored(1, 1, mon), kind, sun), &week);
            assert_eq!((n.total_float, n.late_finish), (-1, fri), "{kind:?}");
        }
        // Must-finish-on a Sunday pins the work to end on the Friday.
        let pinned = constrained(anchored(1, 2, d(2026, 11, 30)), ConstraintKind::Mfo, sun);
        let n = one(pinned, &week);
        assert_eq!((n.early_start, n.early_finish), (d(2026, 12, 3), fri));
        assert!(!n.hard_conflict);
    }

    /// AU-8: a must-finish-on pin is placed backwards on the calendar the work runs on, and says when it cannot hold.
    #[test]
    fn a_must_finish_on_pin_is_placed_on_the_assignees_calendar() {
        let mondays =
            [WorkCalendar::new([true, false, false, false, false, false, false], []).unwrap()];
        let two_days = |pin: Date| Node {
            own_calendar: Some(0),
            ..constrained(anchored(1, 2, d(2026, 11, 2)), ConstraintKind::Mfo, pin)
        };
        let one = |n: Node| {
            let week = WorkCalendar::mon_fri();
            let r = analyze_with(&[n], &[], &week, &mondays, Options::default()).unwrap();
            get(&r, 1).clone()
        };
        // Monday-only, two days, to finish on Monday the 7th: the 30th and the 7th.
        let n = one(two_days(d(2026, 12, 7)));
        assert_eq!(
            (
                n.early_start,
                n.early_finish,
                n.hard_conflict,
                n.total_float
            ),
            (d(2026, 11, 30), d(2026, 12, 7), false, 0)
        );
        // To finish on a Wednesday they never work: the Monday before, and a conflict.
        let n = one(two_days(d(2026, 12, 9)));
        assert_eq!((n.early_finish, n.hard_conflict), (d(2026, 12, 7), true));
        // Work that may not start before the 1st cannot hold the pin either.
        let late = Node {
            planned_start: Some(d(2026, 12, 1)),
            ..two_days(d(2026, 12, 7))
        };
        assert!(one(late).hard_conflict);
        // A finish-to-finish link that the finish satisfies is no conflict, though the work starts long before it.
        let linked = |first: Date| {
            let r = analyze_with(
                &[anchored(2, 1, first), two_days(d(2026, 12, 7))],
                &[edge(1, 2, 1, Kind::Ff, 0)],
                &WorkCalendar::mon_fri(),
                &mondays,
                Options::default(),
            )
            .unwrap();
            get(&r, 1).hard_conflict
        };
        assert!(!linked(d(2026, 12, 4)), "finishes before the pin");
        assert!(linked(d(2026, 12, 8)), "finishes after it");
        // A deadline on a day they do not work counts from their Monday before it (AU-9).
        let due = Node {
            own_calendar: Some(0),
            deadline: Some(d(2026, 12, 9)),
            ..anchored(1, 1, d(2026, 12, 14))
        };
        let n = one(due);
        assert_eq!(n.late_finish, d(2026, 12, 7));
        assert!(n.total_float < 0);
    }

    #[test]
    fn a_milestone_has_zero_duration_and_one_date() {
        let n = vec![anchored(1, 3, MON()), node(2, 0)];
        let r = run(&n, &[edge(1, 1, 2, Kind::Fs, 0)]);
        assert_eq!(get(&r, 2).early_start, get(&r, 2).early_finish);
        assert!(get(&r, 2).critical);
    }

    #[test]
    fn what_moved_between_two_runs_is_named_and_empty_when_nothing_did() {
        let (n, e) = textbook();
        let before = run(&n, &e);
        assert!(diff(&before, &before).is_empty());
        let mut n2 = n.clone();
        n2[1] = node(2, 6); // B grows by 2
        let after = run(&n2, &e);
        let moved = diff(&before, &after);
        let m = |p: u128| moved.iter().find(|x| x.pid == id(p));
        assert_eq!(
            m(2).map(|x| (x.moved, x.start_days, x.finish_days)),
            Some(("finish", 0, 2))
        );
        assert_eq!(
            m(4).map(|x| (x.moved, x.start_days, x.finish_days)),
            Some(("both", 2, 2))
        );
        assert!(m(1).is_none(), "A did not move");
    }

    fn constrained(mut n: Node, kind: ConstraintKind, date: Date) -> Node {
        n.constraint = Some(Constraint { kind, date });
        n
    }

    #[test]
    fn snet_pushes_the_early_start_later() {
        let n = vec![constrained(
            anchored(1, 3, MON()),
            ConstraintKind::Snet,
            MON().checked_add_signed(Duration::days(4)).unwrap(),
        )];
        let r = run(&n, &[]);
        assert_eq!(
            get(&r, 1).early_start,
            MON().checked_add_signed(Duration::days(4)).unwrap()
        );
        assert_eq!(get(&r, 1).total_float, 0);
    }

    #[test]
    fn fnlt_earlier_than_the_early_finish_gives_negative_float_and_does_not_move_it() {
        // A(3) -> B(4); B must finish no later than day 5 but cannot before day 7.
        let n = vec![
            anchored(1, 3, MON()),
            constrained(
                node(2, 4),
                ConstraintKind::Fnlt,
                MON().checked_add_signed(Duration::days(4)).unwrap(),
            ),
        ];
        let r = run(&n, &[edge(1, 1, 2, Kind::Fs, 0)]);
        let b = get(&r, 2);
        assert_eq!(
            b.early_finish,
            MON().checked_add_signed(Duration::days(6)).unwrap(),
            "early dates are untouched by FNLT"
        );
        assert!(b.total_float < 0, "negative float: {b:?}");
        assert!(b.critical);
        assert!(get(&r, 1).total_float < 0, "and it propagates back to A");
    }

    #[test]
    fn snlt_gives_negative_float_when_logic_starts_it_too_late() {
        let n = vec![
            anchored(1, 5, MON()),
            constrained(
                node(2, 2),
                ConstraintKind::Snlt,
                MON().checked_add_signed(Duration::days(2)).unwrap(),
            ),
        ];
        let r = run(&n, &[edge(1, 1, 2, Kind::Fs, 0)]);
        assert_eq!(get(&r, 2).total_float, -3, "starts at 5, must start by 2");
    }

    #[test]
    fn fnet_pushes_the_finish_out() {
        let n = vec![constrained(
            anchored(1, 2, MON()),
            ConstraintKind::Fnet,
            MON().checked_add_signed(Duration::days(9)).unwrap(),
        )];
        let r = run(&n, &[]);
        assert_eq!(
            get(&r, 1).early_finish,
            MON().checked_add_signed(Duration::days(9)).unwrap()
        );
    }

    #[test]
    fn a_hard_start_overrides_logic_and_says_so() {
        // B must start on day 1, but A (4 business days) forces day 4.
        let n = vec![
            anchored(1, 4, MON()),
            constrained(
                node(2, 2),
                ConstraintKind::Mso,
                MON().checked_add_signed(Duration::days(1)).unwrap(),
            ),
        ];
        let r = run(&n, &[edge(1, 1, 2, Kind::Fs, 0)]);
        let b = get(&r, 2);
        assert_eq!(
            b.early_start,
            MON().checked_add_signed(Duration::days(1)).unwrap(),
            "the pin wins over logic"
        );
        assert!(b.hard_conflict, "and the conflict is reported");
        assert_eq!(b.constraint, Some(ConstraintKind::Mso));
        // Without a conflict the flag stays off.
        let n = vec![
            anchored(1, 1, MON()),
            constrained(
                node(2, 2),
                ConstraintKind::Mso,
                MON().checked_add_signed(Duration::days(5)).unwrap(),
            ),
        ];
        assert!(!get(&run(&n, &[edge(1, 1, 2, Kind::Fs, 0)]), 2).hard_conflict);
    }

    #[test]
    fn a_hard_finish_pins_the_end() {
        let n = vec![constrained(
            node(1, 3),
            ConstraintKind::Mfo,
            MON().checked_add_signed(Duration::days(7)).unwrap(),
        )];
        let r = run(&n, &[]);
        assert_eq!(
            get(&r, 1).early_finish,
            MON().checked_add_signed(Duration::days(7)).unwrap()
        );
        assert_eq!(
            get(&r, 1).early_start,
            MON().checked_add_signed(Duration::days(5)).unwrap()
        );
    }

    #[test]
    fn a_deadline_makes_negative_float_but_never_moves_an_early_date() {
        let mut b = node(2, 4);
        b.deadline = Some(MON().checked_add_signed(Duration::days(5)).unwrap());
        let n = vec![anchored(1, 3, MON()), b];
        let r = run(&n, &[edge(1, 1, 2, Kind::Fs, 0)]);
        assert_eq!(
            get(&r, 2).early_start,
            MON().checked_add_signed(Duration::days(3)).unwrap(),
            "early dates ignore the deadline"
        );
        assert_eq!(
            get(&r, 2).early_finish,
            MON().checked_add_signed(Duration::days(6)).unwrap()
        );
        assert_eq!(
            get(&r, 2).total_float,
            -1,
            "finishes on day 6, deadline day 5"
        );
        // A comfortable deadline leaves float untouched.
        let mut b = node(2, 4);
        b.deadline = Some(MON().checked_add_signed(Duration::days(30)).unwrap());
        let n = vec![anchored(1, 3, MON()), b];
        assert_eq!(
            get(&run(&n, &[edge(1, 1, 2, Kind::Fs, 0)]), 2).total_float,
            0,
            "the project finish still bounds it"
        );
    }

    #[test]
    fn a_part_time_assignee_stretches_a_task_across_their_off_days() {
        // Plan works Mon-Fri; the person works Mon-Wed. 4 business days of work from Monday:
        // Mon, Tue, Wed, then NEXT Monday.
        let plan = WorkCalendar::mon_fri();
        let mon_wed =
            WorkCalendar::new([true, true, true, false, false, false, false], []).unwrap();
        let person = plan.intersect(&mon_wed).unwrap();
        let mut t = anchored(1, 4, MON());
        t.own_calendar = Some(0);
        let r = analyze_with(
            &[t, node(2, 1)],
            &[edge(1, 1, 2, Kind::Fs, 0)],
            &plan,
            std::slice::from_ref(&person),
            Options::default(),
        )
        .unwrap();
        assert_eq!(get(&r, 1).early_finish, d(2026, 10, 12), "next Monday");
        assert_eq!(
            get(&r, 2).early_start,
            d(2026, 10, 13),
            "the successor follows on the plan's calendar"
        );
        assert_eq!(
            get(&r, 1).total_float,
            0,
            "backward pass is consistent with the forward one"
        );
        // A task starting on the person's day off waits for their next business day.
        let mut t = anchored(1, 1, d(2026, 10, 8)); // Thursday
        t.own_calendar = Some(0);
        let r = analyze_with(
            &[t],
            &[],
            &plan,
            std::slice::from_ref(&person),
            Options::default(),
        )
        .unwrap();
        assert_eq!(
            get(&r, 1).early_start,
            d(2026, 10, 12),
            "Thursday is the person's day off"
        );
    }

    #[test]
    fn an_absence_is_a_holiday_of_the_person_and_intersection_keeps_both() {
        let plan = WorkCalendar::new([true; 7], [d(2026, 10, 7)]).unwrap();
        let person = WorkCalendar::new([true; 7], [d(2026, 10, 6)]).unwrap();
        let both = plan.intersect(&person).unwrap();
        assert!(!both.is_working(d(2026, 10, 7)) && !both.is_working(d(2026, 10, 6)));
        assert!(both.is_working(d(2026, 10, 5)));
        let weekend =
            WorkCalendar::new([false, false, false, false, false, true, true], []).unwrap();
        assert!(
            WorkCalendar::mon_fri().intersect(&weekend).is_err(),
            "no common business day"
        );
    }

    #[test]
    fn a_constraint_date_out_of_range_leaves_the_node_unscheduled() {
        let n = vec![constrained(
            anchored(1, 1, MON()),
            ConstraintKind::Snet,
            d(1960, 1, 1),
        )];
        let r = run(&n, &[]);
        assert_eq!(r.unscheduled[0].reason, "date_out_of_range");
    }

    #[test]
    fn constraints_are_validated_all_at_once() {
        assert!(constraint_problems(None, None, None).is_empty());
        assert!(
            constraint_problems(Some("fnlt"), Some(d(2026, 10, 5)), Some(d(2026, 12, 1)))
                .is_empty()
        );
        assert_eq!(
            constraint_problems(Some("fnlt"), None, None).len(),
            1,
            "a kind needs a date"
        );
        assert_eq!(
            constraint_problems(None, Some(d(2026, 10, 5)), None).len(),
            1,
            "a date needs a kind"
        );
        assert_eq!(
            constraint_problems(Some("alap"), Some(d(2026, 10, 5)), None).len(),
            1
        );
        assert_eq!(
            constraint_problems(Some("zzz"), Some(d(1960, 1, 1)), Some(d(2200, 1, 1))).len(),
            3
        );
    }

    #[test]
    fn constraint_names_parse() {
        assert_eq!(ConstraintKind::parse("FNLT"), Some(ConstraintKind::Fnlt));
        assert!(ConstraintKind::parse("alap").is_none(), "not supported yet");
        assert!(
            ConstraintKind::Mso.is_hard()
                && ConstraintKind::Mfo.is_hard()
                && !ConstraintKind::Snet.is_hard()
        );
    }

    #[test]
    #[expect(
        clippy::cast_possible_wrap,
        clippy::cast_possible_truncation,
        clippy::cast_lossless
    )]
    fn per_node_calendars_and_constraints_keep_the_network_consistent() {
        let mut seed = 0xD1B5_4A32_D192_ED03_u64;
        let mut next = move |m: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed % m
        };
        let plan = WorkCalendar::mon_fri();
        let mwf = WorkCalendar::new(
            [true, false, true, false, true, false, false],
            [d(2026, 10, 14)],
        )
        .unwrap();
        let part = plan.intersect(&mwf).unwrap();
        let kinds = [
            ConstraintKind::Snet,
            ConstraintKind::Fnet,
            ConstraintKind::Snlt,
            ConstraintKind::Fnlt,
        ];
        for _ in 0..200 {
            let count = 2 + next(8) as u128;
            let nodes: Vec<Node> = (1..=count)
                .map(|i| {
                    let mut n = if i == 1 {
                        anchored(i, 1 + next(5) as i64, MON())
                    } else {
                        node(i, next(5) as i64)
                    };
                    if next(3) == 0 {
                        n.own_calendar = Some(0);
                    }
                    if next(5) == 0 {
                        n.constraint = Some(Constraint {
                            kind: kinds[next(4) as usize],
                            date: MON()
                                .checked_add_signed(Duration::try_days(next(40) as i64).unwrap())
                                .unwrap(),
                        });
                    }
                    if next(6) == 0 {
                        n.deadline = Some(
                            MON()
                                .checked_add_signed(Duration::try_days(next(60) as i64).unwrap())
                                .unwrap(),
                        );
                    }
                    n
                })
                .collect();
            let mut edges = Vec::new();
            for s in 2..=count {
                for p in 1..s {
                    if next(3) == 0 {
                        let kind = [Kind::Fs, Kind::Ss, Kind::Ff, Kind::Sf][next(4) as usize];
                        edges.push(edge(edges.len() as u128, p, s, kind, next(5) as i64 - 1));
                    }
                }
            }
            let r = analyze_with(
                &nodes,
                &edges,
                &plan,
                std::slice::from_ref(&part),
                Options::default(),
            )
            .unwrap();
            for n in &r.nodes {
                let (ls, es) = (
                    plan.index_of(n.late_start).unwrap(),
                    plan.index_of(n.early_start).unwrap(),
                );
                assert_eq!(
                    n.total_float,
                    ls - es,
                    "float is LS - ES in plan business days: {n:?}"
                );
                assert!(n.free_float >= 0, "{n:?}");
                assert!(plan.is_working(n.early_start) && plan.is_working(n.early_finish));
            }
            for e in &edges {
                let (Some(p), Some(s)) = (
                    r.nodes.iter().find(|n| n.pid == e.pred),
                    r.nodes.iter().find(|n| n.pid == e.succ),
                ) else {
                    continue;
                };
                let ok = match e.kind {
                    Kind::Fs => s.es_index >= p.ef_index + e.lag,
                    Kind::Ss => s.es_index >= p.es_index + e.lag,
                    Kind::Ff => s.ef_index >= p.ef_index + e.lag,
                    Kind::Sf => s.ef_index >= p.es_index + e.lag,
                };
                assert!(ok, "edge {e:?}: {p:?} -> {s:?}");
            }
        }
    }

    #[test]
    #[expect(
        clippy::cast_possible_wrap,
        clippy::cast_possible_truncation,
        clippy::cast_lossless
    )]
    fn invariants_hold_on_many_random_networks() {
        // A tiny deterministic generator so the test needs no dependency.
        let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
        let mut next = move |m: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed % m
        };
        for _ in 0..200 {
            let count = 2 + next(9) as u128;
            let nodes: Vec<Node> = (1..=count)
                .map(|i| {
                    if i == 1 || next(4) == 0 {
                        anchored(
                            i,
                            next(6) as i64,
                            MON()
                                .checked_add_signed(Duration::try_days(next(10) as i64).unwrap())
                                .unwrap(),
                        )
                    } else {
                        node(i, next(6) as i64)
                    }
                })
                .collect();
            let mut edges = Vec::new();
            for s in 2..=count {
                for p in 1..s {
                    if next(3) == 0 {
                        let kind = [Kind::Fs, Kind::Ss, Kind::Ff, Kind::Sf][next(4) as usize];
                        edges.push(edge(edges.len() as u128, p, s, kind, next(7) as i64 - 2));
                    }
                }
            }
            let r = analyze(
                &nodes,
                &edges,
                &WorkCalendar::seven_day(),
                Options::default(),
            )
            .unwrap();
            for n in &r.nodes {
                assert!(
                    n.total_float >= 0,
                    "no constraints, so no negative float: {n:?}"
                );
                assert!(
                    n.free_float >= 0 && n.free_float <= n.total_float,
                    "0 <= free <= total: {n:?}"
                );
            }
            if !r.nodes.is_empty() {
                assert!(
                    r.nodes.iter().any(|n| n.critical),
                    "some node is always critical"
                );
            }
            // Every used edge is satisfied by the early dates.
            for e in &edges {
                let (Some(p), Some(s)) = (
                    r.nodes.iter().find(|n| n.pid == e.pred),
                    r.nodes.iter().find(|n| n.pid == e.succ),
                ) else {
                    continue;
                };
                let ok = match e.kind {
                    Kind::Fs => s.es_index >= p.ef_index + e.lag,
                    Kind::Ss => s.es_index >= p.es_index + e.lag,
                    Kind::Ff => s.ef_index >= p.ef_index + e.lag,
                    Kind::Sf => s.ef_index >= p.es_index + e.lag,
                };
                assert!(ok, "edge {e:?} violated by {p:?} -> {s:?}");
            }
            // Deterministic.
            let again = analyze(
                &nodes,
                &edges,
                &WorkCalendar::seven_day(),
                Options::default(),
            )
            .unwrap();
            assert_eq!(
                serde_json::to_string(&r).unwrap(),
                serde_json::to_string(&again).unwrap()
            );
        }
    }

    /// Not a unit test: a timing probe for very large plans (RG-16). Run with
    /// `cargo test -p project-portfolio-management-domain --release large_plan_timing -- --ignored --nocapture`.
    #[test]
    #[ignore = "a timing probe; run on demand"]
    fn large_plan_timing() {
        for n in [1_000_u128, 4_000, 12_667, 30_000] {
            let nodes: Vec<Node> = (0..n)
                .map(|i| {
                    let dur = 1 + (i % 9) as i64;
                    if i == 0 {
                        anchored(1, dur, MON())
                    } else {
                        node(i + 1, dur)
                    }
                })
                .collect();
            // A chain with a skip dependency every fifth task, like the load test's seed.
            let mut edges = Vec::new();
            for i in 1..n {
                edges.push(edge(i, i, i + 1, Kind::Fs, 0));
                if i % 5 == 0 && i >= 3 {
                    edges.push(edge(n + i, i - 2, i + 1, Kind::Fs, 0));
                }
            }
            let started = std::time::Instant::now();
            let r = run(&nodes, &edges);
            eprintln!(
                "analyze {n} tasks, {} edges: {:?} ({} results)",
                edges.len(),
                started.elapsed(),
                r.nodes.len()
            );
        }
    }

    #[test]
    fn every_link_and_constraint_kind_parses_by_name() {
        for (name, kind) in [
            ("fs", Kind::Fs),
            (" SS ", Kind::Ss),
            ("Ff", Kind::Ff),
            ("sf", Kind::Sf),
        ] {
            assert_eq!(Kind::parse(name), Some(kind), "{name}");
        }
        assert_eq!(Kind::parse("fx"), None);
        for (name, kind) in [
            ("snet", ConstraintKind::Snet),
            ("SNLT", ConstraintKind::Snlt),
            (" fnet", ConstraintKind::Fnet),
            ("fnlt", ConstraintKind::Fnlt),
            ("mso", ConstraintKind::Mso),
            ("Mfo", ConstraintKind::Mfo),
        ] {
            assert_eq!(ConstraintKind::parse(name), Some(kind), "{name}");
        }
    }

    #[test]
    fn the_epoch_is_index_zero_and_the_day_before_has_none() {
        let cal = WorkCalendar::mon_fri();
        assert_eq!(cal.index_of(EPOCH), Some(0));
        assert_eq!(cal.index_of(d(1970, 1, 4)), None);
        assert_eq!(cal.date_of(0), EPOCH);
    }

    #[test]
    fn index_and_date_stay_inverse_under_many_holidays_and_far_dates() {
        // Mondays only, the first 300 of them holidays: business day 0 is the 301st Monday.
        let mondays: Vec<Date> = (0..300).map(|w| EPOCH.plus_days(7 * w).unwrap()).collect();
        let sparse =
            WorkCalendar::new([true, false, false, false, false, false, false], mondays).unwrap();
        assert_eq!(sparse.date_of(0), EPOCH.plus_days(7 * 300).unwrap());
        for i in [0, 1, 2, 50, 299, 300, 1000] {
            let day = sparse.date_of(i);
            assert!(sparse.is_working(day), "{i} {day}");
            assert_eq!(sparse.index_of(day), Some(i), "{i} {day}");
        }
        // Weekends only, no holidays: business day 0 is the first Saturday, five days past the epoch.
        let weekends =
            WorkCalendar::new([false, false, false, false, false, true, true], []).unwrap();
        assert_eq!(weekends.date_of(0), d(1970, 1, 10));
        assert_eq!(weekends.date_of(3), d(1970, 1, 18));
        // A five-day week with no holidays, far on.
        let plain = WorkCalendar::mon_fri();
        assert_eq!(plain.index_of(plain.date_of(30_000)), Some(30_000));
        // A five-day week, a century on, with a holiday each year.
        let yearly: Vec<Date> = (1971..2100).map(|y| d(y, 7, 1)).collect();
        let cal = WorkCalendar::new([true, true, true, true, true, false, false], yearly).unwrap();
        for i in [0, 4, 5, 6, 26_000, 33_000] {
            let day = cal.date_of(i);
            assert!(cal.is_working(day), "{i} {day}");
            assert_eq!(cal.index_of(day), Some(i), "{i} {day}");
        }
    }

    /// Both ways between a date and its business day, against a walk over every day.
    #[test]
    fn index_and_date_agree_with_a_walk_over_every_day() {
        let mut seed = 7_u64;
        let mut next = |n: u64| {
            seed = (seed * 48_271) % 2_147_483_647;
            seed % n
        };
        for case in 0..60 {
            let mut week = [false; 7];
            week[usize::try_from(next(7)).unwrap()] = true;
            for day in &mut week {
                *day |= next(3) == 0;
            }
            // Some before the epoch, some on days off anyway, some in a run.
            let off: Vec<Date> = (0..next(60))
                .map(|k| {
                    let far = i64::try_from(if k % 3 == 0 { k } else { next(900) }).unwrap();
                    EPOCH.plus_days(far - 20).unwrap()
                })
                .collect();
            let cal = WorkCalendar::new(week, off).unwrap();
            let mut index = 0;
            for offset in 0..1_200 {
                let day = EPOCH.plus_days(offset).unwrap();
                assert_eq!(cal.index_of(day), Some(index), "{case} {day}");
                if cal.is_working(day) {
                    assert_eq!(cal.date_of(index), day, "{case} {index}");
                    index += 1;
                }
            }
        }
        // Past the last date there is.
        let plain = WorkCalendar::mon_fri();
        assert_eq!(plain.date_of(i64::from(i32::MAX) * 1_000), Date::MAX);
        assert_eq!(plain.date_of(-1), EPOCH);
    }

    fn own(n: Node, cal: &[WorkCalendar], edges: &[Edge], more: &[Node]) -> CpmResult {
        let mut nodes = vec![Node {
            own_calendar: Some(0),
            ..n
        }];
        nodes.extend_from_slice(more);
        analyze_with(
            &nodes,
            edges,
            &WorkCalendar::mon_fri(),
            cal,
            Options::default(),
        )
        .unwrap()
    }

    /// AU-127: a pin conflicts with a limit on its start when the work lands before the limit, not when the day it names does.
    #[test]
    fn a_pin_that_lands_after_a_later_start_limit_is_no_conflict() {
        // Mondays only, 19 October off: pinned to Thursday the 15th, the work lands on Monday the 26th.
        let cal = mondays(&[d(2026, 10, 19)]);
        let pinned = |kind: ConstraintKind, date: Date, start: Date| {
            let n = Node {
                constraint: Some(Constraint { kind, date }),
                ..anchored(1, 1, start)
            };
            let r = own(n, &cal, &[], &[]);
            (r.nodes[0].early_start, r.nodes[0].hard_conflict)
        };
        let lands = d(2026, 10, 26);
        let thursday = d(2026, 10, 15);
        assert_eq!(
            pinned(ConstraintKind::Mso, thursday, d(2026, 10, 16)),
            (lands, false)
        );
        assert_eq!(pinned(ConstraintKind::Mso, thursday, lands), (lands, false));
        assert_eq!(
            pinned(ConstraintKind::Mso, thursday, d(2026, 10, 27)),
            (lands, true)
        );
        // A must-finish-on pin on a day they work: the same limits, judged the same way.
        assert_eq!(
            pinned(ConstraintKind::Mfo, lands, d(2026, 10, 20)),
            (lands, false)
        );
        assert_eq!(
            pinned(ConstraintKind::Mfo, lands, d(2026, 10, 27)),
            (lands, true)
        );
    }

    fn mondays(holidays: &[Date]) -> [WorkCalendar; 1] {
        [WorkCalendar::new(
            [true, false, false, false, false, false, false],
            holidays.iter().copied(),
        )
        .unwrap()]
    }

    #[test]
    fn work_on_an_own_calendar_is_placed_both_ways_on_its_own_days() {
        // Two days of a Monday-only person from Monday 2 November: the 2nd and the 9th, early and late alike.
        let r = own(anchored(1, 2, d(2026, 11, 2)), &mondays(&[]), &[], &[]);
        let n = get(&r, 1);
        assert_eq!(
            (
                n.early_start,
                n.early_finish,
                n.late_start,
                n.late_finish,
                n.total_float
            ),
            (
                d(2026, 11, 2),
                d(2026, 11, 9),
                d(2026, 11, 2),
                d(2026, 11, 9),
                0
            )
        );
        // A milestone on that calendar: one date, no float.
        let r = own(anchored(1, 0, d(2026, 11, 2)), &mondays(&[]), &[], &[]);
        let n = get(&r, 1);
        assert_eq!(
            (n.late_start, n.late_finish, n.total_float),
            (n.early_start, n.early_finish, 0)
        );
    }

    #[test]
    fn a_deadline_before_the_own_calendars_first_day_falls_back_to_the_plan_calendar() {
        let due = |cal: [WorkCalendar; 1]| {
            let n = Node {
                deadline: Some(d(1970, 1, 9)),
                ..anchored(1, 1, EPOCH)
            };
            let r = own(n, &cal, &[], &[]);
            let n = get(&r, 1);
            (n.late_start, n.late_finish)
        };
        // The person's first Monday is a holiday, so no day of theirs ends by Friday the 9th: the plan's Friday.
        assert_eq!(due(mondays(&[EPOCH])), (d(1970, 1, 9), d(1970, 1, 9)));
        // Their first Monday is a working day, and the plan runs to Friday: the work may end as late as that Monday.
        let r = own(
            anchored(1, 1, EPOCH),
            &mondays(&[]),
            &[],
            &[anchored(2, 5, EPOCH)],
        );
        let n = get(&r, 1);
        assert_eq!(
            (n.late_start, n.late_finish, n.total_float),
            (EPOCH, EPOCH, 0)
        );
    }

    /// The same for a start: with no day of theirs by Friday the 9th, it may start, and end, on that Friday.
    #[test]
    fn a_start_limit_before_the_own_calendars_first_day_falls_back_to_the_plan_calendar() {
        let by = d(1970, 1, 9);
        let n = constrained(anchored(1, 1, EPOCH), ConstraintKind::Snlt, by);
        let r = own(n, &mondays(&[EPOCH]), &[], &[]);
        assert_eq!((get(&r, 1).late_start, get(&r, 1).late_finish), (by, by));
    }

    /// A finish link that leaves too few days after the calendar's first one: the work starts on the first day, whole.
    #[test]
    fn work_that_a_finish_link_would_start_before_the_calendar_starts_on_its_first_day() {
        let day = |n: u32| d(1970, 1, n);
        let early = |plan_off: &[Date], own: bool, days: i64, until: Node| {
            let plan = WorkCalendar::new(
                [true, true, true, true, true, false, false],
                plan_off.iter().copied(),
            )
            .unwrap();
            let nodes = [
                until,
                Node {
                    own_calendar: own.then_some(0),
                    ..node(2, days)
                },
            ];
            let r = analyze_with(
                &nodes,
                &[edge(1, 1, 2, Kind::Ff, 0)],
                &plan,
                &[WorkCalendar::mon_fri()],
                Options::default(),
            )
            .unwrap();
            (get(&r, 2).early_start, get(&r, 2).early_finish)
        };
        // Three days that may end with a milestone on the first day.
        assert_eq!(early(&[], false, 3, anchored(1, 0, EPOCH)), (EPOCH, day(7)));
        // The plan's first Monday is off, the assignee's is not. Their two days may end on Tuesday with the task that does:
        // they work that Monday, which the plan's calendar shows as its next day.
        assert_eq!(
            early(&[EPOCH], true, 2, anchored(1, 1, day(6))),
            (day(6), day(6))
        );
        // Nothing bounds them but the start of the plan's calendar: two of its days.
        assert_eq!(
            early(&[EPOCH], true, 2, anchored(1, 0, day(6))),
            (day(6), day(7))
        );
    }

    /// A link between two critical tasks that does not put the second where it is is no part of a critical chain.
    #[test]
    fn a_slack_link_between_critical_tasks_is_not_a_chain() {
        let nodes = [anchored(1, 2, MON()), node(2, 3), node(3, 1)];
        let edges = [
            edge(1, 1, 2, Kind::Fs, 0),
            edge(2, 2, 3, Kind::Fs, 0),
            edge(3, 1, 3, Kind::Fs, 0),
        ];
        let r = analyze(&nodes, &edges, &WorkCalendar::mon_fri(), Options::default()).unwrap();
        assert!(r.nodes.iter().all(|n| n.critical));
        assert_eq!(r.chains, vec![vec![id(1), id(2), id(3)]]);
    }

    #[test]
    fn a_finish_no_earlier_than_on_a_milestone_is_that_day() {
        let n = constrained(anchored(1, 0, MON()), ConstraintKind::Fnet, d(2026, 10, 8));
        let r = analyze(&[n], &[], &WorkCalendar::mon_fri(), Options::default()).unwrap();
        assert_eq!(get(&r, 1).early_finish, d(2026, 10, 8));
    }

    #[test]
    fn a_must_start_on_pin_conflicts_only_when_logic_needs_it_later() {
        // Task 2 (three days from Monday 5 October) must precede task 1, so task 1 can start on Thursday the 8th.
        let at = |pin: Date| {
            let r = analyze(
                &[
                    constrained(node(1, 1), ConstraintKind::Mso, pin),
                    anchored(2, 3, MON()),
                ],
                &[edge(1, 2, 1, Kind::Fs, 0)],
                &WorkCalendar::mon_fri(),
                Options::default(),
            )
            .unwrap();
            get(&r, 1).hard_conflict
        };
        assert!(!at(d(2026, 10, 8)));
        assert!(at(d(2026, 10, 7)));
    }

    #[test]
    fn a_backward_pin_conflicts_only_when_a_start_link_is_broken() {
        // Two Monday-only days pinned to finish on Monday 7 December: they start on 30 November.
        let pinned = || {
            constrained(
                anchored(1, 2, d(2026, 11, 2)),
                ConstraintKind::Mfo,
                d(2026, 12, 7),
            )
        };
        let conflict = |pred: Node, kind: Kind, lag: i64| {
            get(
                &own(
                    pinned(),
                    &mondays(&[]),
                    &[edge(1, 2, 1, kind, lag)],
                    &[pred],
                ),
                1,
            )
            .hard_conflict
        };
        // Finish-to-start: a predecessor ending on Friday the 27th is fine; one ending on the 30th is not.
        assert!(!conflict(anchored(2, 1, d(2026, 11, 27)), Kind::Fs, 0));
        assert!(conflict(anchored(2, 1, d(2026, 11, 30)), Kind::Fs, 0));
        // With a day of lag, ending on the 26th is fine and the 27th is not.
        assert!(!conflict(anchored(2, 1, d(2026, 11, 26)), Kind::Fs, 1));
        assert!(conflict(anchored(2, 1, d(2026, 11, 27)), Kind::Fs, 1));
        // Start-to-start: a predecessor starting on the 30th is fine; one starting on 1 December is not.
        assert!(!conflict(anchored(2, 1, d(2026, 11, 30)), Kind::Ss, 0));
        assert!(conflict(anchored(2, 1, d(2026, 12, 1)), Kind::Ss, 0));
        assert!(!conflict(anchored(2, 1, d(2026, 11, 27)), Kind::Ss, 1));
        assert!(conflict(anchored(2, 1, d(2026, 11, 30)), Kind::Ss, 1));
    }

    #[test]
    fn a_successor_due_on_the_epoch_leaves_its_own_calendar_predecessor_a_day_short() {
        let due = Node {
            deadline: Some(EPOCH),
            ..anchored(2, 1, EPOCH)
        };
        let r = own(
            anchored(1, 1, EPOCH),
            &mondays(&[]),
            &[edge(1, 1, 2, Kind::Fs, 0)],
            &[due],
        );
        assert_eq!(get(&r, 1).total_float, -1);
    }

    #[test]
    fn a_backward_pin_conflicts_only_when_a_finish_link_is_broken_or_it_starts_before_its_plan() {
        let pinned = || {
            constrained(
                anchored(1, 2, d(2026, 11, 2)),
                ConstraintKind::Mfo,
                d(2026, 12, 7),
            )
        };
        let conflict = |pred: Node, kind: Kind, lag: i64| {
            get(
                &own(
                    pinned(),
                    &mondays(&[]),
                    &[edge(1, 2, 1, kind, lag)],
                    &[pred],
                ),
                1,
            )
            .hard_conflict
        };
        // Finish-to-finish against the pinned finish, Monday 7 December.
        assert!(!conflict(anchored(2, 1, d(2026, 12, 7)), Kind::Ff, 0));
        assert!(!conflict(anchored(2, 1, d(2026, 12, 4)), Kind::Ff, 1));
        assert!(conflict(anchored(2, 1, d(2026, 12, 7)), Kind::Ff, 1));
        // Start-to-finish: a predecessor starting by the 8th is fine (its start bounds the finish's day after).
        assert!(!conflict(anchored(2, 1, d(2026, 12, 8)), Kind::Sf, 0));
        assert!(conflict(anchored(2, 1, d(2026, 12, 9)), Kind::Sf, 0));
        assert!(!conflict(anchored(2, 1, d(2026, 12, 7)), Kind::Sf, 1));
        assert!(conflict(anchored(2, 1, d(2026, 12, 8)), Kind::Sf, 1));
        // Planned to start on the 30th, where it lands: no conflict.
        let on_plan = constrained(
            anchored(1, 2, d(2026, 11, 30)),
            ConstraintKind::Mfo,
            d(2026, 12, 7),
        );
        assert!(!get(&own(on_plan, &mondays(&[]), &[], &[]), 1).hard_conflict);
    }

    #[test]
    fn a_must_start_on_pin_holds_its_late_dates_too() {
        // Two days pinned to start on Monday 5 October, beside a ten-day task: no float.
        let r = analyze(
            &[
                constrained(node(1, 2), ConstraintKind::Mso, MON()),
                anchored(2, 10, MON()),
            ],
            &[],
            &WorkCalendar::mon_fri(),
            Options::default(),
        )
        .unwrap();
        let n = get(&r, 1);
        assert_eq!(
            (n.late_start, n.late_finish, n.total_float),
            (MON(), d(2026, 10, 6), 0)
        );
    }

    #[test]
    fn a_critical_node_is_not_also_near_critical() {
        let (nodes, edges) = textbook();
        let r = analyze(
            &nodes,
            &edges,
            &WorkCalendar::seven_day(),
            Options {
                near_critical_days: 5,
                ..Options::default()
            },
        )
        .unwrap();
        for n in &r.nodes {
            assert!(!(n.critical && n.near_critical), "{:?}", n.pid);
        }
        assert!(r.nodes.iter().any(|n| n.critical));
    }

    #[test]
    fn schedule_and_constraint_dates_run_from_the_epoch_to_the_end_of_2100() {
        let (first, last) = (EPOCH, d(2100, 12, 31));
        let (before, after) = (d(1970, 1, 4), d(2101, 1, 1));
        for ok in [first, last] {
            assert!(schedule_problems(Some(ok), Some(1)).is_empty(), "{ok}");
            assert!(
                constraint_problems(Some("snet"), Some(ok), Some(ok)).is_empty(),
                "{ok}"
            );
        }
        for bad in [before, after] {
            assert_eq!(schedule_problems(Some(bad), Some(1)).len(), 1, "{bad}");
            assert_eq!(
                constraint_problems(Some("snet"), Some(bad), None).len(),
                1,
                "{bad}"
            );
            assert_eq!(constraint_problems(None, None, Some(bad)).len(), 1, "{bad}");
        }
    }

    /// Monday to Wednesday, on a Monday to Friday plan.
    fn mon_to_wed() -> [WorkCalendar; 1] {
        [WorkCalendar::new([true, true, true, false, false, false, false], []).unwrap()]
    }

    /// The dates and float of node 1: early start and finish, late start and finish, total float.
    fn dates(r: &CpmResult) -> (Date, Date, Date, Date, i64) {
        let n = get(r, 1);
        (
            n.early_start,
            n.early_finish,
            n.late_start,
            n.late_finish,
            n.total_float,
        )
    }

    /// AU-127: a start pin holds the late dates on the days the assignee works, so it has no float, not a false -3.
    #[test]
    fn a_must_start_on_pin_on_an_own_calendar_has_no_float() {
        let pinned = |on: Date, days: i64| {
            let n = constrained(node(1, days), ConstraintKind::Mso, on);
            dates(&own(n, &mon_to_wed(), &[], &[]))
        };
        let (mon, next) = (MON(), d(2026, 10, 12));
        assert_eq!(pinned(mon, 4), (mon, next, mon, next, 0));
        // Pinned to a Thursday they never work: their next day, early and late alike, as a plan's day off rounds.
        assert_eq!(pinned(d(2026, 10, 8), 1), (next, next, next, next, 0));
    }

    /// AU-127: finish no earlier than Friday the 30th means the first day they work on or after it, not a week later.
    #[test]
    fn a_finish_no_earlier_than_on_an_own_calendar_is_their_first_day_on_or_after_it() {
        let n = |on: Date| constrained(anchored(1, 10, MON()), ConstraintKind::Fnet, on);
        let r = own(n(d(2026, 10, 30)), &mon_to_wed(), &[], &[]);
        assert_eq!(
            (get(&r, 1).early_start, get(&r, 1).early_finish),
            (d(2026, 10, 12), d(2026, 11, 2))
        );
        // A date the work passes anyway moves nothing.
        let r = own(n(d(2026, 10, 9)), &mon_to_wed(), &[], &[]);
        assert_eq!(get(&r, 1).early_start, MON());
    }

    /// AU-127: start no later than Friday the 16th means by Wednesday the 14th, the last day before it they work.
    #[test]
    fn a_start_no_later_than_on_an_own_calendar_is_their_last_day_on_or_before_it() {
        let n = constrained(anchored(1, 8, MON()), ConstraintKind::Snlt, d(2026, 10, 16));
        let r = own(n, &mon_to_wed(), &[], &[anchored(2, 30, MON())]);
        let (wed, end) = (d(2026, 10, 14), d(2026, 11, 2));
        assert_eq!(dates(&r), (MON(), d(2026, 10, 20), wed, end, 7));
    }

    /// AU-127: the links that bound a predecessor's start leave its work on the days the assignee works.
    #[test]
    fn links_from_an_own_calendar_predecessors_start_give_no_false_negative_float() {
        // Eight of their days from Monday the 5th end on Tuesday the 20th; the 20-day task may not start later.
        let late = |kind: Kind, lag: i64| {
            let r = own(
                anchored(1, 8, MON()),
                &mon_to_wed(),
                &[edge(1, 1, 2, kind, lag)],
                &[anchored(2, 20, MON())],
            );
            dates(&r)
        };
        let tue = d(2026, 10, 20);
        assert_eq!(late(Kind::Ss, 0), (MON(), tue, MON(), tue, 0));
        // Start-to-finish: the successor ends 20 days on, so with 18 of lag the start may be two days later.
        let wed = d(2026, 10, 7);
        assert_eq!(late(Kind::Sf, 18), (MON(), tue, wed, d(2026, 10, 26), 2));
    }

    /// AU-127: a link that bounds a successor's finish places its last day, on the days the assignee works.
    #[test]
    fn links_into_an_own_calendar_successors_finish_place_its_last_day() {
        let early = |kind: Kind, lag: i64| {
            let r = own(
                node(1, 5),
                &mon_to_wed(),
                &[edge(1, 2, 1, kind, lag)],
                &[anchored(2, 9, MON())],
            );
            (get(&r, 1).early_start, get(&r, 1).early_finish)
        };
        // The predecessor ends on Thursday the 15th: they end on Monday the 19th, five of their days from the 7th.
        let (wed, end) = (d(2026, 10, 7), d(2026, 10, 19));
        assert_eq!(early(Kind::Ff, 0), (wed, end));
        // It starts on Monday the 5th, and nine days on is the end of the same Thursday.
        assert_eq!(early(Kind::Sf, 9), (wed, end));
    }

    /// A pin is judged by where the work ends, on the assignee's days, not by a count of the plan's.
    #[test]
    fn a_must_start_on_pin_conflicts_with_a_finish_link_only_when_the_finish_breaks_it() {
        // Four of their days from Monday the 5th end on Monday the 12th.
        let conflict = |ends: Date| {
            let n = constrained(node(1, 4), ConstraintKind::Mso, MON());
            let r = own(
                n,
                &mon_to_wed(),
                &[edge(1, 2, 1, Kind::Ff, 0)],
                &[anchored(2, 1, ends)],
            );
            get(&r, 1).hard_conflict
        };
        assert!(!conflict(d(2026, 10, 12)));
        assert!(conflict(d(2026, 10, 13)));
    }

    /// Free float is a slip of the start, as total float is, so it is never the larger.
    #[test]
    fn free_float_counts_only_days_the_assignee_could_move_to() {
        // They end on Wednesday; the plan ends on Friday. They cannot use the Thursday or the Friday.
        let r = own(
            anchored(1, 3, MON()),
            &mon_to_wed(),
            &[],
            &[anchored(2, 5, MON())],
        );
        let n = get(&r, 1);
        assert_eq!((n.total_float, n.free_float), (0, 0));
    }

    /// Two tasks of one part-time person, one after the other: the days off between them do not break the chain.
    #[test]
    fn a_critical_chain_runs_across_the_assignees_days_off() {
        let second = Node {
            own_calendar: Some(0),
            ..node(2, 3)
        };
        let r = own(
            anchored(1, 3, MON()),
            &mon_to_wed(),
            &[edge(1, 1, 2, Kind::Fs, 0)],
            &[second],
        );
        assert_eq!(r.chains, vec![vec![id(1), id(2)]]);
    }

    /// Every early and late date against a day-by-day search, which counts no days: it lists the days worked.
    #[test]
    #[expect(
        clippy::cast_possible_wrap,
        clippy::cast_possible_truncation,
        clippy::too_many_lines
    )]
    fn every_placement_agrees_with_a_day_by_day_search() {
        let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
        let mut next = move |m: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed % m
        };
        let plan = WorkCalendar::mon_fri();
        let cal = [
            mon_to_wed()[0].clone(),
            WorkCalendar::new(
                [false, true, false, true, true, false, false],
                [d(2026, 10, 20)],
            )
            .unwrap(),
        ];
        // Whether each calendar works on each plan day from the first Monday, whose position is `base`.
        let base = plan.index_of(MON()).unwrap();
        let table = cal.clone().map(|c| {
            (0..600)
                .map(|i| c.is_working(plan.date_of(base + i)))
                .collect::<Vec<bool>>()
        });
        // The end (exclusive) of `days` worked from plan day `start`, or None if no work can start that day.
        let end = |own: Option<usize>, start: i64, days: i64| -> Option<i64> {
            let works = |i: i64| own.is_none_or(|k| table[k][usize::try_from(i - base).unwrap()]);
            if days == 0 {
                return Some(start);
            }
            works(start).then(|| {
                let worked = (start..).filter(|i| works(*i));
                worked.take(usize::try_from(days).unwrap()).last().unwrap() + 1
            })
        };
        for _ in 0..300 {
            let count = 2 + u128::from(next(6));
            let nodes: Vec<Node> = (1..=count)
                .map(|i| Node {
                    own_calendar: [None, Some(0), Some(1)][next(3) as usize],
                    ..anchored(i, next(7) as i64, MON().plus_days(next(12) as i64).unwrap())
                })
                .collect();
            let mut edges = Vec::new();
            for s in 2..=count {
                for p in 1..s {
                    if next(3) == 0 {
                        let kind = [Kind::Fs, Kind::Ss, Kind::Ff, Kind::Sf][next(4) as usize];
                        edges.push(edge(edges.len() as u128, p, s, kind, next(8) as i64 - 2));
                    }
                }
            }
            let r = analyze_with(&nodes, &edges, &plan, &cal, Options::default()).unwrap();
            let finish = r.finish_index().unwrap();
            // Late positions, from the float and the search.
            let days = |n: &NodeResult| {
                let node = nodes.iter().find(|x| x.pid == n.pid).unwrap();
                (node.own_calendar, node.duration.unwrap())
            };
            let late = |n: &NodeResult| {
                let (cal, days) = days(n);
                let start = n.es_index + n.total_float;
                (start, end(cal, start, days).unwrap())
            };
            for n in &r.nodes {
                let (cal, days) = days(n);
                let node = nodes.iter().find(|x| x.pid == n.pid).unwrap();
                let of = |p: Uuid| r.nodes.iter().find(|x| x.pid == p).unwrap();
                let early_ok = |s: i64, f: i64| {
                    s >= plan.index_of(node.planned_start.unwrap()).unwrap()
                        && edges.iter().filter(|e| e.succ == n.pid).all(|e| {
                            let p = of(e.pred);
                            match e.kind {
                                Kind::Fs => s >= p.ef_index + e.lag,
                                Kind::Ss => s >= p.es_index + e.lag,
                                Kind::Ff => f >= p.ef_index + e.lag,
                                Kind::Sf => f >= p.es_index + e.lag,
                            }
                        })
                };
                let first = (base..)
                    .find_map(|s| {
                        end(cal, s, days)
                            .filter(|f| early_ok(s, *f))
                            .map(|f| (s, f))
                    })
                    .unwrap();
                assert_eq!(
                    (n.es_index, n.ef_index),
                    first,
                    "early {n:?}\n{nodes:?}\n{edges:?}"
                );
                let last = |ok: &dyn Fn(i64, i64) -> bool| {
                    (base..=finish)
                        .rev()
                        .find(|s| end(cal, *s, days).is_some_and(|f| f <= finish && ok(*s, f)))
                        .unwrap()
                };
                let bound = |to: &dyn Fn(&NodeResult) -> (i64, i64), s: i64, f: i64| {
                    edges.iter().filter(|e| e.pred == n.pid).all(|e| {
                        let (ss, sf) = to(of(e.succ));
                        match e.kind {
                            Kind::Fs => f + e.lag <= ss,
                            Kind::Ss => s + e.lag <= ss,
                            Kind::Ff => f + e.lag <= sf,
                            Kind::Sf => s + e.lag <= sf,
                        }
                    })
                };
                let latest = last(&|s, f| bound(&late, s, f));
                assert_eq!(late(n).0, latest, "late {n:?}\n{nodes:?}\n{edges:?}");
                let free = last(&|s, f| bound(&|x| (x.es_index, x.ef_index), s, f));
                assert_eq!(n.free_float, free - n.es_index, "free {n:?}");
                assert!(0 <= n.free_float && n.free_float <= n.total_float, "{n:?}");
            }
        }
    }
}
