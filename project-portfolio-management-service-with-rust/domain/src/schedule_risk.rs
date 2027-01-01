//! Schedule-risk Monte Carlo (SC-8): the pure engine. DB-free, seeded,
//! deterministic.
//!
//! Each iteration draws a duration for every task from its optimistic / likely /
//! pessimistic estimate (triangular or PERT), lets each **risk event** strike with
//! its probability (adding its business days to the task it names), and re-runs the
//! critical-path analysis ([`crate::cpm`]) on those durations. Across iterations
//! it reports the finish-date percentiles, how often each task was critical (its
//! **criticality index**), and how closely each task's duration tracks the finish
//! (a **sensitivity** correlation).
//!
//! # What it does not claim
//!
//! * **Inputs are independent.** Every draw is made without regard to any other:
//!   there is no correlation between tasks, so a shared cause (one team slipping
//!   everything) is not modelled and the spread is narrower than a correlated
//!   one would be. The response says so.
//! * **A task with no estimate** uses a stated fallback — the likely duration
//!   plus and minus a band — and is listed as such, never treated as certain.
//! * **A risk event with no probability** (or no task, or no impact) is skipped
//!   and named, never guessed at.
//! * The same seed gives the same result; with no uncertainty at all every
//!   iteration is the deterministic CPM schedule, so every percentile equals the
//!   CPM finish exactly.

// The sampling maths uses the standard names (o, m, p, u, a, b, c, d, x, v).
#![expect(clippy::many_single_char_names)]

use std::collections::{HashMap, HashSet};

use crate::datetime::Date;
use serde::Serialize;
use uuid::Uuid;

use crate::cpm::{CpmError, Edge, Node, Options, WorkCalendar, analyze_with};

/// Iterations when none are asked for.
pub const DEFAULT_ITERATIONS: usize = 2_000;
/// The most iterations one run may ask for.
pub const MAX_ITERATIONS: usize = 20_000;
/// The most work (iterations × nodes) one run may ask for.
pub const MAX_WORK: usize = 5_000_000;
/// The seed when none is given.
pub const DEFAULT_SEED: u64 = 1;
/// The fallback band for a task with no estimate, in percent of its duration.
pub const DEFAULT_BAND_PERCENT: i64 = 20;
/// Most distinct finish dates returned in the histogram.
const MAX_HISTOGRAM: usize = 400;

/// How an estimate is turned into a draw.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Distribution {
    /// Triangular over optimistic, likely, pessimistic.
    Triangular,
    /// Beta-PERT (weight 4): likelier to stay near the likely value.
    Pert,
}

impl Distribution {
    /// Parse `triangular` or `pert`.
    #[must_use]
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "triangular" => Some(Self::Triangular),
            "pert" => Some(Self::Pert),
            _ => None,
        }
    }
}

/// One task's three-point estimate, in business days.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Estimate {
    /// Optimistic.
    pub optimistic: i64,
    /// Pessimistic.
    pub pessimistic: i64,
}

/// A risk that strikes a named task with a probability.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Event {
    /// The risk's identity.
    pub risk: Uuid,
    /// The task it adds time to.
    pub task: Uuid,
    /// Chance it happens, in basis points (0–10 000).
    pub probability_bp: i64,
    /// Business days it adds.
    pub impact_days: i64,
}

/// Run options.
#[derive(Debug, Clone, Copy)]
pub struct Params {
    /// Iterations (1..=[`MAX_ITERATIONS`]).
    pub iterations: usize,
    /// The seed.
    pub seed: u64,
    /// The draw distribution.
    pub distribution: Distribution,
    /// The band for a task with no estimate, in percent of its likely duration.
    pub fallback_band_percent: i64,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            iterations: DEFAULT_ITERATIONS,
            seed: DEFAULT_SEED,
            distribution: Distribution::Triangular,
            fallback_band_percent: DEFAULT_BAND_PERCENT,
        }
    }
}

/// Where a task's spread came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    /// Its own optimistic and/or pessimistic estimate.
    Estimated,
    /// The fallback band: it has no estimate.
    Fallback,
    /// A milestone (zero duration): nothing to vary.
    Milestone,
}

/// One task's result.
#[derive(Debug, Clone, Serialize)]
pub struct TaskResult {
    /// The task.
    pub pid: Uuid,
    /// Optimistic duration used.
    pub optimistic: i64,
    /// Likely duration.
    pub likely: i64,
    /// Pessimistic duration used.
    pub pessimistic: i64,
    /// Where the spread came from.
    pub source: Source,
    /// The estimate was not ordered around the likely value and was widened to
    /// include it.
    pub widened: bool,
    /// Share of iterations in which the task had no float, in basis points.
    pub criticality_bp: i64,
    /// Correlation of its duration with the project finish (−1..1, rounded to
    /// 2 places), or `None` when either did not vary.
    pub sensitivity: Option<f64>,
}

/// The finish at a percentile.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Percentile {
    /// The percentile (10, 50, 80, 90).
    pub p: u32,
    /// The finish date at least this share of iterations finished by.
    pub finish: Date,
}

/// The run.
#[derive(Debug, Clone, Serialize)]
pub struct Outcome {
    /// Iterations run.
    pub iterations: usize,
    /// The deterministic critical-path finish.
    pub cpm_finish: Option<Date>,
    /// Finish percentiles, ascending.
    pub percentiles: Vec<Percentile>,
    /// Share of iterations finishing on or before the CPM finish, in basis
    /// points: how likely the plan's own date is.
    pub cpm_finish_confidence_bp: i64,
    /// Earliest simulated finish.
    pub earliest: Option<Date>,
    /// Latest simulated finish.
    pub latest: Option<Date>,
    /// Finish date counts, in date order: the earliest 400 dates.
    pub histogram: Vec<(Date, usize)>,
    /// Whether later dates were left out of the histogram. The percentiles count every iteration.
    pub histogram_truncated: bool,
    /// Per-task results, in input order.
    pub tasks: Vec<TaskResult>,
}

/// Why the run could not start.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum RunError {
    /// The dependencies contain a cycle.
    Cycle(Vec<Uuid>),
    /// Nothing could be scheduled.
    NothingScheduled,
    /// `iterations` is 0 or over the cap, or the work is over the cap.
    TooMuchWork(String),
}

/// A deterministic generator (PCG-XSL-RR 128/64, from the vetted `rand_pcg` crate), seeded from a `u64`: the same seed
/// always gives the same stream, which is what makes a simulation repeatable. The workspace's own code does not wrap
/// (RCA-EXC-3), so the generator is not written here.
pub struct Rng(rand_pcg::Pcg64);

/// [`Rng::unit`] from 64 random bits: the top 52, centred in their step.
#[must_use]
pub(crate) fn unit_from(bits: u64) -> f64 {
    #[expect(clippy::cast_precision_loss)]
    let v = ((bits >> 12) as f64 + 0.5) / (1u64 << 52) as f64;
    v
}

impl Rng {
    /// A generator for `seed`; `rand_pcg` expands the seed so nearby seeds give unrelated streams.
    pub(crate) fn new(seed: u64) -> Self {
        Self(<rand_pcg::Pcg64 as rand_core::SeedableRng>::seed_from_u64(
            seed,
        ))
    }

    /// The next 64 bits of the stream.
    pub(crate) fn next_u64(&mut self) -> u64 {
        rand_core::Rng::next_u64(&mut self.0)
    }

    /// Uniform in `(0, 1)`, both ends excluded: `(k + 0.5) / 2^52` for a 52-bit `k` needs at most 53 significant bits,
    /// so it is exact and below 1. (Until 2026-12-12 it used 53 bits, and `2^53 - 0.5` rounded to `2^53`, so it could
    /// return exactly 1.0 and an event certain to happen could miss, about once in 2^52 draws.)
    pub(crate) fn unit(&mut self) -> f64 {
        unit_from(self.next_u64())
    }

    /// Standard normal (Box–Muller).
    fn normal(&mut self) -> f64 {
        let (u1, u2) = (self.unit(), self.unit());
        (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
    }

    /// Gamma(shape >= 1, 1) (Marsaglia–Tsang).
    fn gamma(&mut self, shape: f64) -> f64 {
        let d = shape - 1.0 / 3.0;
        let c = 1.0 / (9.0 * d).sqrt();
        // For a shape of 1 or more this accepts over nine draws in ten, so a thousand rejections running is a fault in
        // the sampler or its inputs, not chance: a debug build says so instead of looping (AU-278).
        let mut rejected = 0_u32;
        loop {
            debug_assert!(
                {
                    rejected += 1;
                    rejected <= 1_000
                },
                "gamma({shape}) rejected a thousand draws"
            );
            let x = self.normal();
            let v = (1.0 + c * x).powi(3);
            if v <= 0.0 {
                continue;
            }
            let u = self.unit();
            if u.ln() < 0.5 * x * x + d - d * v + d * v.ln() {
                return d * v;
            }
        }
    }
}

/// Draw a duration in `[o, p]` with mode `m`.
pub(crate) fn draw(rng: &mut Rng, o: f64, m: f64, p: f64, dist: Distribution) -> f64 {
    if p <= o {
        return o;
    }
    match dist {
        Distribution::Triangular => {
            let u = rng.unit();
            let f = (m - o) / (p - o);
            if u < f {
                o + (u * (p - o) * (m - o)).sqrt()
            } else {
                p - ((1.0 - u) * (p - o) * (p - m)).sqrt()
            }
        }
        Distribution::Pert => {
            let a = 1.0 + 4.0 * (m - o) / (p - o);
            let b = 1.0 + 4.0 * (p - m) / (p - o);
            let (x, y) = (rng.gamma(a), rng.gamma(b));
            o + (p - o) * x / (x + y)
        }
    }
}

/// The three-point estimate each task is simulated with, and where it came from.
fn resolve<S: std::hash::BuildHasher>(
    nodes: &[Node],
    estimates: &HashMap<Uuid, Estimate, S>,
    band_percent: i64,
) -> Vec<(i64, i64, i64, Source, bool)> {
    nodes
        .iter()
        .map(|n| {
            let m = n.duration.unwrap_or(0).max(0);
            if m == 0 {
                return (0, 0, 0, Source::Milestone, false);
            }
            if let Some(e) = estimates.get(&n.pid) {
                let (o, p) = (e.optimistic, e.pessimistic);
                let widened = o > m || p < m;
                (o.min(m), m, p.max(m), Source::Estimated, widened)
            } else {
                let band = (m * band_percent + 50) / 100;
                ((m - band).max(0), m, m + band, Source::Fallback, false)
            }
        })
        .collect()
}

/// Pearson correlation of two series, or `None` when either has no variance.
pub(crate) fn correlation(x: &[f64], y: &[f64]) -> Option<f64> {
    #[expect(clippy::cast_precision_loss)]
    let n = x.len() as f64;
    if n < 2.0 {
        return None;
    }
    let (mx, my) = (x.iter().sum::<f64>() / n, y.iter().sum::<f64>() / n);
    let (mut sxy, mut sxx, mut syy) = (0.0, 0.0, 0.0);
    for (a, b) in x.iter().zip(y) {
        let (da, db) = (a - mx, b - my);
        sxy += da * db;
        sxx += da * da;
        syy += db * db;
    }
    if sxx < 1e-12 || syy < 1e-12 {
        return None;
    }
    Some(((sxy / (sxx * syy).sqrt()).clamp(-1.0, 1.0) * 100.0).round() / 100.0)
}

/// Nearest-rank percentile of an ascending slice.
pub(crate) fn nearest_rank<T: Copy>(sorted: &[T], p: u32) -> T {
    let n = sorted.len();
    let rank = (n * usize::try_from(p).unwrap_or(100)).div_ceil(100).max(1);
    sorted[rank.min(n) - 1]
}

/// Run the simulation.
///
/// # Errors
///
/// [`RunError`] when the network has a cycle, nothing can be scheduled, or the
/// requested work is over the caps.
pub fn simulate<S: std::hash::BuildHasher>(
    nodes: &[Node],
    edges: &[Edge],
    calendar: &WorkCalendar,
    own: &[WorkCalendar],
    estimates: &HashMap<Uuid, Estimate, S>,
    events: &[Event],
    params: Params,
) -> Result<Outcome, RunError> {
    simulate_with(
        nodes,
        edges,
        calendar,
        own,
        estimates,
        events,
        params,
        |_, _, _, _, _| {},
    )
}

/// [`simulate`], calling `hook(iteration, finish, delay_days, struck, rng)` after each
/// iteration's schedule is drawn and analysed. `delay_days` is how many business
/// days later than the critical-path finish this iteration finished (negative if
/// earlier) and `struck` the risks that struck in it. The hook draws from the **same** random stream, so a second model
/// (cost) rides along deterministically with the first.
///
/// # Errors
///
/// As [`simulate`].
#[expect(clippy::too_many_arguments, clippy::too_many_lines)]
pub fn simulate_with<S: std::hash::BuildHasher, H: FnMut(usize, Date, i64, &[Uuid], &mut Rng)>(
    nodes: &[Node],
    edges: &[Edge],
    calendar: &WorkCalendar,
    own: &[WorkCalendar],
    estimates: &HashMap<Uuid, Estimate, S>,
    events: &[Event],
    params: Params,
    mut hook: H,
) -> Result<Outcome, RunError> {
    if params.iterations == 0 || params.iterations > MAX_ITERATIONS {
        return Err(RunError::TooMuchWork(format!(
            "iterations must be 1 to {MAX_ITERATIONS}"
        )));
    }
    // A product past `usize` is over the cap too: it is refused, not saturated (FIG-1).
    if params
        .iterations
        .checked_mul(nodes.len().max(1))
        .is_none_or(|work| work > MAX_WORK)
    {
        return Err(RunError::TooMuchWork(format!(
            "iterations x tasks may be at most {MAX_WORK}; lower the iterations"
        )));
    }
    // Only `critical` and the finish are read, so the near-critical threshold does not matter.
    let options = Options::default();
    let base = analyze_with(nodes, edges, calendar, own, options)
        .map_err(|CpmError::Cycle(on)| RunError::Cycle(on))?;
    let Some(cpm_finish) = base.project_finish else {
        return Err(RunError::NothingScheduled);
    };
    let spread = resolve(nodes, estimates, params.fallback_band_percent);
    let index_of: HashMap<Uuid, usize> =
        nodes.iter().enumerate().map(|(i, n)| (n.pid, i)).collect();
    // Events in a fixed order, only those that can fire on a task that has dates: on another they would move nothing.
    let scheduled: HashSet<Uuid> = base.nodes.iter().map(|r| r.pid).collect();
    let mut events: Vec<Event> = events
        .iter()
        .copied()
        .filter(|e| scheduled.contains(&e.task) && e.probability_bp > 0)
        .collect();
    events.sort_by_key(|e| e.risk);

    let mut rng = Rng::new(params.seed);
    let n = nodes.len();
    let mut finishes: Vec<Date> = Vec::with_capacity(params.iterations);
    let mut on_time = 0_usize;
    let mut finish_idx: Vec<f64> = Vec::with_capacity(params.iterations);
    let mut critical = vec![0usize; n];
    let mut durations: Vec<Vec<f64>> = vec![Vec::with_capacity(params.iterations); n];
    let mut trial: Vec<Node> = nodes.to_vec();
    for _ in 0..params.iterations {
        let mut drawn: Vec<i64> = Vec::with_capacity(n);
        for (i, node) in trial.iter_mut().enumerate() {
            let (o, m, p, _, _) = spread[i];
            #[expect(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
            // A milestone's spread is (0, 0, 0), so `p <= o` covers it.
            let d = if p <= o {
                m
            } else {
                draw(&mut rng, o as f64, m as f64, p as f64, params.distribution).round() as i64
            };
            drawn.push(d);
            // A task with no duration stays without one: the critical path leaves it out, and so does every trial (AU-126).
            node.duration = node.duration.map(|_| d);
        }
        let mut struck: Vec<Uuid> = Vec::new();
        for e in &events {
            let hit = {
                #[expect(clippy::cast_precision_loss)]
                let p = e.probability_bp as f64 / 10_000.0;
                rng.unit() < p
            };
            if hit && let Some(&i) = index_of.get(&e.task) {
                drawn[i] += e.impact_days;
                trial[i].duration = trial[i].duration.map(|_| drawn[i]);
                struck.push(e.risk);
            }
        }
        let res = analyze_with(&trial, edges, calendar, own, options)
            .map_err(|CpmError::Cycle(on)| RunError::Cycle(on))?;
        let Some(f) = res.project_finish else {
            return Err(RunError::NothingScheduled);
        };
        finishes.push(f);
        // By position, not by date: a final milestone's date and a task's can stand for different positions.
        let delay = res.finish_index().unwrap_or(0) - base.finish_index().unwrap_or(0);
        // On time by position too, so it agrees with the delay.
        on_time += usize::from(delay <= 0);
        hook(finishes.len() - 1, f, delay, &struck, &mut rng);
        finish_idx.push(f64::from(f.num_days_from_ce()));
        for r in &res.nodes {
            if r.critical
                && let Some(&i) = index_of.get(&r.pid)
            {
                critical[i] += 1;
            }
        }
        #[expect(clippy::cast_precision_loss)]
        for (i, d) in drawn.iter().enumerate() {
            durations[i].push(*d as f64);
        }
    }

    let mut sorted = finishes.clone();
    sorted.sort_unstable();
    let percentiles = [10_u32, 50, 80, 90]
        .iter()
        .map(|p| Percentile {
            p: *p,
            finish: nearest_rank(&sorted, *p),
        })
        .collect();
    let mut histogram: Vec<(Date, usize)> = Vec::new();
    for f in &sorted {
        match histogram.last_mut() {
            Some((d, c)) if d == f => *c += 1,
            _ => histogram.push((*f, 1)),
        }
    }
    let histogram_truncated = keep_earliest(&mut histogram);
    let tasks = nodes
        .iter()
        .enumerate()
        .map(|(i, node)| {
            let (o, m, p, source, widened) = spread[i];
            TaskResult {
                pid: node.pid,
                optimistic: o,
                likely: m,
                pessimistic: p,
                source,
                widened,
                criticality_bp: i64::try_from(critical[i] * 10_000 / params.iterations)
                    .unwrap_or(0),
                // A task with no dates moves nothing, so any correlation would be chance.
                sensitivity: scheduled
                    .contains(&node.pid)
                    .then(|| correlation(&durations[i], &finish_idx))
                    .flatten(),
            }
        })
        .collect();
    Ok(Outcome {
        iterations: params.iterations,
        cpm_finish: Some(cpm_finish),
        percentiles,
        cpm_finish_confidence_bp: i64::try_from(on_time * 10_000 / params.iterations).unwrap_or(0),
        earliest: sorted.first().copied(),
        latest: sorted.last().copied(),
        histogram,
        histogram_truncated,
        tasks,
    })
}

/// Keeps the earliest [`MAX_HISTOGRAM`] dates of a histogram in date order, and says whether there were more.
fn keep_earliest(histogram: &mut Vec<(Date, usize)>) -> bool {
    let more = histogram.len() > MAX_HISTOGRAM;
    histogram.truncate(MAX_HISTOGRAM);
    more
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cpm::Kind;

    fn id(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }
    fn monday() -> Date {
        Date::from_ymd_opt(2026, 10, 5).unwrap()
    }
    fn node(n: u128, dur: i64, start: bool) -> Node {
        Node {
            pid: id(n),
            duration: Some(dur),
            planned_start: start.then(monday),
            ..Node::default()
        }
    }
    fn fs(n: u128, a: u128, b: u128) -> Edge {
        Edge {
            pid: id(1000 + n),
            pred: id(a),
            succ: id(b),
            kind: Kind::Fs,
            lag: 0,
        }
    }
    /// A (5) -> C (3) and B (4) -> C: A is the longer chain.
    fn diamond() -> (Vec<Node>, Vec<Edge>) {
        (
            vec![node(1, 5, true), node(2, 4, true), node(3, 3, false)],
            vec![fs(1, 1, 3), fs(2, 2, 3)],
        )
    }
    fn run(
        nodes: &[Node],
        edges: &[Edge],
        est: &HashMap<Uuid, Estimate>,
        events: &[Event],
        params: Params,
    ) -> Outcome {
        simulate(
            nodes,
            edges,
            &WorkCalendar::mon_fri(),
            &[],
            est,
            events,
            params,
        )
        .unwrap()
    }
    fn estimates(v: &[(u128, i64, i64)]) -> HashMap<Uuid, Estimate> {
        v.iter()
            .map(|(n, o, p)| {
                (
                    id(*n),
                    Estimate {
                        optimistic: *o,
                        pessimistic: *p,
                    },
                )
            })
            .collect()
    }

    #[test]
    fn same_seed_gives_the_same_result_and_another_seed_a_different_one() {
        let (nodes, edges) = diamond();
        let est = estimates(&[(1, 3, 9), (2, 2, 10), (3, 2, 6)]);
        let p = Params::default();
        let (a, b) = (
            run(&nodes, &edges, &est, &[], p),
            run(&nodes, &edges, &est, &[], p),
        );
        assert_eq!(
            serde_json::to_string(&a).unwrap(),
            serde_json::to_string(&b).unwrap()
        );
        let c = run(&nodes, &edges, &est, &[], Params { seed: 99, ..p });
        assert_ne!(
            serde_json::to_string(&a.histogram).unwrap(),
            serde_json::to_string(&c.histogram).unwrap()
        );
    }

    /// AU-7: a run that takes the work a day past a final milestone's position is not "on time", although its
    /// finish date equals the milestone's.
    #[test]
    fn a_run_a_day_longer_is_not_on_time_beside_a_final_milestone() {
        // A (5) then a milestone, dated the next Monday; B (5) beside them, which every run makes 6.
        let nodes = vec![node(1, 5, true), node(2, 0, false), node(3, 5, true)];
        let est = estimates(&[(1, 5, 5), (3, 5, 5)]);
        let certain = Event {
            risk: id(900),
            task: id(3),
            probability_bp: 10_000,
            impact_days: 1,
        };
        let out = run(&nodes, &[fs(1, 1, 2)], &est, &[certain], Params::default());
        assert_eq!(
            Some(out.percentiles[0].finish),
            out.cpm_finish,
            "the dates cannot tell"
        );
        assert_eq!(out.cpm_finish_confidence_bp, 0);
    }

    /// AU-126: a task with no duration is left out of the critical path, so it is left out of every trial, a risk on it
    /// included.
    #[test]
    fn a_task_with_no_duration_stays_unscheduled_in_every_trial() {
        let no_duration = Node {
            duration: None,
            ..node(2, 0, false)
        };
        let nodes = vec![node(1, 5, true), no_duration, node(3, 5, true)];
        let edges = [fs(1, 1, 2), fs(2, 2, 3)];
        // With a range of its own the task still moves nothing, so it has no sensitivity.
        let wide = estimates(&[(1, 3, 9), (2, 1, 9), (3, 3, 9)]);
        let o = run(&nodes, &edges, &wide, &[], Params::default());
        assert!(
            o.tasks
                .iter()
                .find(|t| t.pid == id(3))
                .unwrap()
                .sensitivity
                .is_some()
        );
        assert_eq!(
            o.tasks.iter().find(|t| t.pid == id(2)).unwrap().sensitivity,
            None
        );
        let est = estimates(&[(1, 5, 5), (3, 5, 5)]);
        let on_it = Event {
            risk: id(900),
            task: id(2),
            probability_bp: 10_000,
            impact_days: 4,
        };
        for events in [vec![], vec![on_it]] {
            let o = run(&nodes, &edges, &est, &events, Params::default());
            assert_eq!(o.cpm_finish, Date::from_ymd_opt(2026, 10, 9));
            assert!(o.percentiles.iter().all(|p| Some(p.finish) == o.cpm_finish));
            assert_eq!(o.cpm_finish_confidence_bp, 10_000);
        }
    }

    #[test]
    fn with_no_uncertainty_every_percentile_is_the_cpm_finish() {
        let (nodes, edges) = diamond();
        let est = estimates(&[(1, 5, 5), (2, 4, 4), (3, 3, 3)]);
        for dist in [Distribution::Triangular, Distribution::Pert] {
            let o = run(
                &nodes,
                &edges,
                &est,
                &[],
                Params {
                    distribution: dist,
                    ..Params::default()
                },
            );
            assert_eq!(o.cpm_finish, o.percentiles.first().map(|p| p.finish));
            assert!(o.percentiles.iter().all(|p| Some(p.finish) == o.cpm_finish));
            assert_eq!(o.cpm_finish_confidence_bp, 10_000);
            assert_eq!(o.histogram.len(), 1);
        }
        // The fallback band at zero is the same thing.
        let o = run(
            &nodes,
            &edges,
            &HashMap::new(),
            &[],
            Params {
                fallback_band_percent: 0,
                ..Params::default()
            },
        );
        assert!(o.percentiles.iter().all(|p| Some(p.finish) == o.cpm_finish));
    }

    #[test]
    fn a_histogram_that_was_cut_says_so() {
        let first = Date::from_ymd_opt(2026, 1, 1).unwrap();
        let dates = |n: i64| -> Vec<(Date, usize)> {
            (0..n).map(|i| (first.plus_days(i).unwrap(), 1)).collect()
        };
        for (n, kept, more) in [(3, 3, false), (400, 400, false), (401, 400, true)] {
            let mut histogram = dates(n);
            assert_eq!(keep_earliest(&mut histogram), more, "{n}");
            assert_eq!(histogram, dates(kept), "{n}");
        }
        // A wide estimate ends on more dates than that; the percentiles still count every iteration.
        let (nodes, edges) = diamond();
        let wide = estimates(&[(1, 1, 3_000), (2, 1, 3_000), (3, 1, 3_000)]);
        let o = run(&nodes, &edges, &wide, &[], Params::default());
        assert!(o.histogram_truncated);
        assert!(o.latest > o.histogram.last().map(|(d, _)| *d));
    }

    #[test]
    fn percentiles_are_ordered_and_bracket_the_range() {
        let (nodes, edges) = diamond();
        let est = estimates(&[(1, 3, 12), (2, 2, 12), (3, 1, 8)]);
        let o = run(&nodes, &edges, &est, &[], Params::default());
        let p: Vec<Date> = o.percentiles.iter().map(|x| x.finish).collect();
        assert!(
            p.windows(2).all(|w| w[0] <= w[1]),
            "P10 <= P50 <= P80 <= P90"
        );
        assert!(o.earliest.unwrap() <= p[0] && p[3] <= o.latest.unwrap());
        assert_eq!(
            o.histogram.iter().map(|(_, c)| c).sum::<usize>(),
            o.iterations
        );
    }

    #[test]
    fn criticality_follows_the_longer_chain_and_shifts_with_uncertainty() {
        let (nodes, edges) = diamond();
        // Certain: A is always critical, B never, C always.
        let est = estimates(&[(1, 5, 5), (2, 4, 4), (3, 3, 3)]);
        let o = run(&nodes, &edges, &est, &[], Params::default());
        let ci = |o: &Outcome, n: u128| {
            o.tasks
                .iter()
                .find(|t| t.pid == id(n))
                .unwrap()
                .criticality_bp
        };
        assert_eq!((ci(&o, 1), ci(&o, 2), ci(&o, 3)), (10_000, 0, 10_000));
        // B wildly uncertain: it is critical some of the time, A less than always.
        let est = estimates(&[(1, 5, 5), (2, 1, 14), (3, 3, 3)]);
        let o = run(&nodes, &edges, &est, &[], Params::default());
        assert!(ci(&o, 2) > 0 && ci(&o, 2) < 10_000);
        assert!(ci(&o, 1) < 10_000);
        assert_eq!(ci(&o, 3), 10_000, "the join is always on the path");
    }

    #[test]
    fn sensitivity_is_high_for_the_driver_and_absent_without_variance() {
        let (nodes, edges) = diamond();
        let est = estimates(&[(1, 2, 14), (2, 4, 4), (3, 3, 3)]);
        let o = run(&nodes, &edges, &est, &[], Params::default());
        let s = |n: u128| o.tasks.iter().find(|t| t.pid == id(n)).unwrap().sensitivity;
        assert!(s(1).unwrap() > 0.5, "A drives the finish");
        assert_eq!(s(2), None, "B never varies");
        assert_eq!(s(3), None);
    }

    #[test]
    fn a_risk_event_pushes_the_finish_and_probability_zero_does_nothing() {
        let (nodes, edges) = diamond();
        let est = estimates(&[(1, 5, 5), (2, 4, 4), (3, 3, 3)]);
        let ev = |bp: i64| {
            [Event {
                risk: id(500),
                task: id(1),
                probability_bp: bp,
                impact_days: 5,
            }]
        };
        let none = run(&nodes, &edges, &est, &ev(0), Params::default());
        assert!(
            none.percentiles
                .iter()
                .all(|p| Some(p.finish) == none.cpm_finish)
        );
        let always = run(&nodes, &edges, &est, &ev(10_000), Params::default());
        assert!(
            always
                .percentiles
                .iter()
                .all(|p| Some(p.finish) > always.cpm_finish)
        );
        assert_eq!(always.cpm_finish_confidence_bp, 0);
        let half = run(&nodes, &edges, &est, &ev(5_000), Params::default());
        let c = half.cpm_finish_confidence_bp;
        assert!((4_000..=6_000).contains(&c), "about half on time, got {c}");
    }

    #[test]
    fn a_task_with_no_estimate_uses_the_stated_fallback_and_is_marked() {
        let (nodes, edges) = diamond();
        let est = estimates(&[(1, 3, 9)]);
        let o = run(&nodes, &edges, &est, &[], Params::default());
        let t = |n: u128| o.tasks.iter().find(|t| t.pid == id(n)).unwrap();
        assert_eq!(t(1).source, Source::Estimated);
        assert_eq!(t(2).source, Source::Fallback);
        assert_eq!(
            (t(2).optimistic, t(2).likely, t(2).pessimistic),
            (3, 4, 5),
            "4 +/- 20% rounds to 1"
        );
        assert_eq!(t(3).source, Source::Fallback);
    }

    #[test]
    fn an_estimate_not_around_the_likely_value_is_widened_and_flagged() {
        let (nodes, edges) = diamond();
        let est = estimates(&[(1, 6, 9)]); // likely is 5, below optimistic 6
        let o = run(&nodes, &edges, &est, &[], Params::default());
        let a = o.tasks.iter().find(|t| t.pid == id(1)).unwrap();
        assert!(a.widened);
        assert_eq!((a.optimistic, a.pessimistic), (5, 9));
    }

    #[test]
    fn caps_and_cycles_are_refused() {
        let (nodes, edges) = diamond();
        let cal = WorkCalendar::mon_fri();
        let go = |it: usize| {
            simulate(
                &nodes,
                &edges,
                &cal,
                &[],
                &HashMap::new(),
                &[],
                Params {
                    iterations: it,
                    ..Params::default()
                },
            )
        };
        assert!(matches!(go(0), Err(RunError::TooMuchWork(_))));
        assert!(matches!(
            go(MAX_ITERATIONS + 1),
            Err(RunError::TooMuchWork(_))
        ));
        let cyc = [fs(1, 1, 3), fs(2, 3, 1)];
        assert!(matches!(
            simulate(
                &nodes,
                &cyc,
                &cal,
                &[],
                &HashMap::new(),
                &[],
                Params::default()
            ),
            Err(RunError::Cycle(_))
        ));
    }

    #[test]
    fn parser_degenerate_draw_milestone_and_work_caps_are_explicit() {
        assert_eq!(
            Distribution::parse("triangular"),
            Some(Distribution::Triangular)
        );
        assert_eq!(Distribution::parse("pert"), Some(Distribution::Pert));
        assert_eq!(Distribution::parse("PERT"), None);
        let mut rng = Rng::new(0);
        assert_eq!(draw(&mut rng, 4.0, 4.0, 4.0, Distribution::Pert), 4.0);
        assert_eq!(correlation(&[1.0], &[2.0]), None);

        let milestone = [node(1, 0, true)];
        let outcome = run(
            &milestone,
            &[],
            &HashMap::new(),
            &[],
            Params {
                iterations: 2,
                ..Params::default()
            },
        );
        assert_eq!(outcome.tasks[0].source, Source::Milestone);

        // Unanchored, so a cap that let this through would answer "nothing scheduled" at once, not simulate it (AU-278).
        let too_many = vec![node(1, 1, false); MAX_WORK / MAX_ITERATIONS + 1];
        assert!(matches!(
            simulate(
                &too_many,
                &[],
                &WorkCalendar::mon_fri(),
                &[],
                &HashMap::new(),
                &[],
                Params {
                    iterations: MAX_ITERATIONS,
                    ..Params::default()
                }
            ),
            Err(RunError::TooMuchWork(_))
        ));
        assert!(matches!(
            simulate(
                &[],
                &[],
                &WorkCalendar::mon_fri(),
                &[],
                &HashMap::new(),
                &[],
                Params {
                    iterations: 1,
                    ..Params::default()
                }
            ),
            Err(RunError::NothingScheduled)
        ));
    }

    #[test]
    fn pert_stays_nearer_the_likely_value_than_triangular() {
        let nodes = vec![node(1, 10, true)];
        let est = estimates(&[(1, 2, 30)]);
        let spread = |d: Distribution| {
            let o = run(
                &nodes,
                &[],
                &est,
                &[],
                Params {
                    distribution: d,
                    iterations: 4000,
                    ..Params::default()
                },
            );
            let p = |q: u32| o.percentiles.iter().find(|x| x.p == q).unwrap().finish;
            (p(90) - p(10)).num_days()
        };
        assert!(spread(Distribution::Pert) < spread(Distribution::Triangular));
    }

    #[test]
    fn a_unit_draw_is_strictly_between_zero_and_one_at_both_extremes() {
        assert!(
            unit_from(u64::MAX) < 1.0,
            "the old 53-bit form gave exactly 1.0 here"
        );
        assert!(unit_from(0) > 0.0);
        assert_eq!(unit_from(0), 0.5 / 4_503_599_627_370_496.0);
        // So a probability of 1 (10,000 basis points) is always above the draw: a certain event always strikes.
    }

    /// Mean and (population) variance of `n` draws.
    fn moments(n: usize, mut draw_one: impl FnMut() -> f64) -> (f64, f64) {
        let xs: Vec<f64> = (0..n).map(|_| draw_one()).collect();
        #[expect(clippy::cast_precision_loss)]
        let len = n as f64;
        let mean = xs.iter().sum::<f64>() / len;
        let var = xs.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / len;
        (mean, var)
    }

    /// Share of `n` draws below `at`.
    fn share_below(n: usize, at: f64, mut draw_one: impl FnMut() -> f64) -> f64 {
        let below = (0..n).filter(|_| draw_one() < at).count();
        #[expect(clippy::cast_precision_loss)]
        let share = below as f64 / n as f64;
        share
    }

    fn near(got: f64, want: f64, tolerance: f64, what: &str) {
        assert!(
            (got - want).abs() <= tolerance,
            "{what}: got {got}, want {want} +/- {tolerance}"
        );
    }

    /// Box-Muller gives a standard normal: mean 0, variance 1, and the normal's share below -1, 0 and 1. With 100 000
    /// draws the standard error of the mean is 0.003 and of each share at most 0.0016, so the tolerances are five or
    /// more standard errors wide.
    #[test]
    fn the_normal_sampler_is_standard_normal() {
        let mut rng = Rng::new(7);
        let (mean, var) = moments(100_000, || rng.normal());
        near(mean, 0.0, 0.02, "mean");
        near(var, 1.0, 0.03, "variance");
        for (at, want) in [(-1.0, 0.158_655), (0.0, 0.5), (1.0, 0.841_345)] {
            let mut rng = Rng::new(8);
            near(
                share_below(100_000, at, || rng.normal()),
                want,
                0.01,
                "share",
            );
        }
    }

    /// Gamma(shape, 1) has mean and variance both equal to the shape, and the PERT draw uses shapes from 1 to 5. 50 000
    /// draws put the mean within a few hundredths; the tolerance is 3 % of the shape (at least five standard errors)
    /// and 8 % for the variance. The share below the shape is checked too: 0.632 for shape 1 (the exponential).
    #[test]
    fn the_gamma_sampler_has_mean_and_variance_equal_to_its_shape() {
        for shape in [1.0, 1.5, 2.5, 5.0] {
            let mut rng = Rng::new(11);
            let (mean, var) = moments(50_000, || rng.gamma(shape));
            near(mean, shape, 0.03 * shape, "mean");
            near(var, shape, 0.08 * shape, "variance");
        }
        let mut rng = Rng::new(12);
        let exponential = share_below(50_000, 1.0, || rng.gamma(1.0));
        near(exponential, 1.0 - (-1.0_f64).exp(), 0.01, "P(X < 1)");
        let mut rng = Rng::new(13);
        assert!((0..10_000).all(|_| rng.gamma(1.0) > 0.0), "always positive");
    }

    /// Triangular(o, m, p): mean (o + m + p) / 3, variance (o² + m² + p² - om - op - mp) / 18, and a share
    /// (m - o) / (p - o) below the mode; every draw in [o, p]. 100 000 draws; tolerances five or more standard errors.
    #[test]
    fn the_triangular_draw_matches_its_closed_form() {
        for (o, m, p) in [
            (2.0, 5.0, 14.0),
            (0.0, 9.0, 10.0),
            (3.0, 3.0, 7.0),
            (10.0, 13.0, 14.0),
        ] {
            let want_mean = (o + m + p) / 3.0;
            let want_var = (o * o + m * m + p * p - o * m - o * p - m * p) / 18.0;
            let mut rng = Rng::new(21);
            let (mean, var) = moments(100_000, || {
                draw(&mut rng, o, m, p, Distribution::Triangular)
            });
            // Six standard errors of the mean, whatever the offset `o`.
            near(mean, want_mean, 6.0 * (want_var / 100_000.0).sqrt(), "mean");
            near(var, want_var, 0.04 * want_var, "variance");
            let mut rng = Rng::new(22);
            let below = share_below(100_000, m, || {
                draw(&mut rng, o, m, p, Distribution::Triangular)
            });
            near(below, (m - o) / (p - o), 0.01, "share below the mode");
            let mut rng = Rng::new(23);
            assert!((0..10_000).all(|_| {
                let x = draw(&mut rng, o, m, p, Distribution::Triangular);
                (o..=p).contains(&x)
            }));
        }
    }

    /// Beta-PERT(o, m, p) with weight 4: mean (o + 4m + p) / 6 and variance (mean - o)(p - mean) / 7; every draw in
    /// [o, p]. 50 000 draws; tolerances five or more standard errors.
    #[test]
    fn the_pert_draw_matches_its_closed_form() {
        for (o, m, p) in [(2.0, 5.0, 14.0), (0.0, 9.0, 10.0), (4.0, 4.0, 10.0)] {
            let want_mean = (o + 4.0 * m + p) / 6.0;
            let want_var = (want_mean - o) * (p - want_mean) / 7.0;
            let mut rng = Rng::new(31);
            let (mean, var) = moments(50_000, || draw(&mut rng, o, m, p, Distribution::Pert));
            near(mean, want_mean, 6.0 * (want_var / 50_000.0).sqrt(), "mean");
            near(var, want_var, 0.05 * want_var, "variance");
            let mut rng = Rng::new(32);
            assert!((0..10_000).all(|_| {
                let x = draw(&mut rng, o, m, p, Distribution::Pert);
                (o..=p).contains(&x)
            }));
        }
    }

    #[test]
    fn correlation_matches_hand_computed_values() {
        let x = [1.0, 2.0, 3.0, 4.0, 5.0];
        // sxy 10, sxx 10, syy 14.8: 10 / sqrt(148) = 0.82199..., rounded to 0.82.
        assert_eq!(correlation(&x, &[2.0, 1.0, 4.0, 3.0, 6.0]), Some(0.82));
        assert_eq!(correlation(&x, &[5.0, 7.0, 9.0, 11.0, 13.0]), Some(1.0));
        assert_eq!(correlation(&x, &[10.0, 8.0, 6.0, 4.0, 2.0]), Some(-1.0));
        // Independent by construction: y is symmetric about the middle of x.
        assert_eq!(correlation(&x, &[3.0, 1.0, 0.0, 1.0, 3.0]), Some(0.0));
        // Two points are enough.
        assert_eq!(correlation(&[1.0, 2.0], &[3.0, 5.0]), Some(1.0));
        assert_eq!(correlation(&[1.0, 2.0], &[5.0, 3.0]), Some(-1.0));
        assert_eq!(correlation(&[], &[]), None);
    }

    /// No variance (a sum of squares below 1e-12) is `None`; exactly 1e-12 is variance.
    #[test]
    fn correlation_needs_variance_on_both_sides() {
        let flat = [4.0, 4.0, 4.0, 4.0];
        let moving = [1.0, 2.0, 3.0, 5.0];
        assert_eq!(correlation(&flat, &moving), None);
        assert_eq!(correlation(&moving, &flat), None);
        let tiny = [0.0, 0.0, 1e-9, 1e-9];
        assert_eq!(
            correlation(&moving, &tiny),
            None,
            "a sum of squares of 1e-18"
        );
        assert_eq!(correlation(&tiny, &moving), None);
        // 4 x (5e-7)² is exactly 1e-12 in f64, and the mean is exactly 0.
        let edge = [-5e-7, -5e-7, 5e-7, 5e-7];
        let signs = [-1.0, -1.0, 1.0, 1.0];
        assert_eq!(correlation(&edge, &signs), Some(1.0));
        assert_eq!(correlation(&signs, &edge), Some(1.0));
    }

    #[test]
    fn an_estimate_is_widened_only_when_the_likely_value_lies_outside_it() {
        let nodes = [node(1, 5, true)];
        let widened = |o: i64, p: i64| resolve(&nodes, &estimates(&[(1, o, p)]), 20)[0].4;
        assert!(!widened(3, 9));
        assert!(!widened(5, 9), "optimistic equal to likely");
        assert!(!widened(3, 5), "pessimistic equal to likely");
        assert!(!widened(5, 5));
        assert!(widened(6, 9));
        assert!(widened(3, 4));
        assert_eq!(resolve(&nodes, &estimates(&[(1, 3, 4)]), 20)[0].2, 5);
    }

    /// Work of exactly [`MAX_WORK`] is allowed: the run goes on to the network (here one with no anchor) instead of
    /// refusing. Nothing in it can be simulated, so a fault in the network check cannot start the whole run (AU-278).
    #[test]
    fn work_of_exactly_the_cap_is_allowed() {
        let nodes: Vec<Node> = (1..=250).map(|n| node(n, 1, false)).collect();
        assert_eq!(nodes.len() * MAX_ITERATIONS, MAX_WORK);
        let out = simulate(
            &nodes,
            &[],
            &WorkCalendar::mon_fri(),
            &[],
            &HashMap::new(),
            &[],
            Params {
                iterations: MAX_ITERATIONS,
                ..Params::default()
            },
        );
        assert!(matches!(out, Err(RunError::NothingScheduled)), "{out:?}");
    }

    /// An event that cannot fire (no probability, or a task not in the network) takes no draw from the stream, so
    /// the run is the same as without it.
    #[test]
    fn an_event_that_cannot_fire_does_not_disturb_the_draws() {
        let (nodes, edges) = diamond();
        let est = estimates(&[(1, 2, 14), (2, 1, 12), (3, 1, 8)]);
        let p = Params {
            iterations: 300,
            ..Params::default()
        };
        let plain = serde_json::to_string(&run(&nodes, &edges, &est, &[], p)).unwrap();
        let ev = |task: u128, probability_bp: i64| Event {
            risk: id(700 + task),
            task: id(task),
            probability_bp,
            impact_days: 3,
        };
        for idle in [ev(1, 0), ev(2, -5), ev(99, 5_000)] {
            let with = serde_json::to_string(&run(&nodes, &edges, &est, &[idle], p)).unwrap();
            assert_eq!(plain, with, "{idle:?}");
        }
    }

    /// The gamma stream for seed 1 is pinned, as every published simulation depends on it. Some changes to
    /// Marsaglia-Tsang keep the distribution but not the draws (a larger `c`, the normal's sign flipped, a lower
    /// acceptance bound): the statistical tests cannot see those, and this can. Values taken from the code of
    /// 2026-12-12 (the 52-bit [`unit_from`]).
    #[test]
    fn the_gamma_stream_for_a_seed_is_pinned() {
        let mut rng = Rng::new(1);
        let want = [
            (1.0, 1.270_335_795_973_36),
            (1.0, 0.788_931_362_994_939_8),
            (1.0, 0.053_030_250_446_219_57),
            (1.0, 2.006_308_723_325_959),
            (4.0, 5.133_309_912_081_336),
            (4.0, 1.888_500_002_522_097_5),
            (4.0, 2.366_480_221_900_698_4),
            (4.0, 6.211_964_973_032_622_5),
        ];
        for (shape, value) in want {
            near(rng.gamma(shape), value, 1e-12, "pinned draw");
        }
    }

    #[test]
    fn the_hook_sees_each_iteration_by_its_index() {
        let (nodes, edges) = diamond();
        let mut seen = Vec::new();
        simulate_with(
            &nodes,
            &edges,
            &WorkCalendar::mon_fri(),
            &[],
            &HashMap::<Uuid, Estimate>::new(),
            &[],
            Params {
                iterations: 5,
                ..Params::default()
            },
            |i, _, _, _, _| seen.push(i),
        )
        .unwrap();
        assert_eq!(seen, [0, 1, 2, 3, 4]);
    }
}
