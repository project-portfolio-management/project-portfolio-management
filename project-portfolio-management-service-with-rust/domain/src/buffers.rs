//! Project, feeding and resource buffers (CC-3). Pure rules; the database work is in
//! `project_portfolio_management::controllers::buffers`.
//!
//! Tasks are scheduled at their **aggressive** estimates and the safety taken out (safe minus aggressive,
//! per task) is pooled into buffers, in business days of the plan's calendar:
//!
//! * the **project buffer** sits at the end of the critical chain and is sized from the chain's tasks;
//! * a **feeding buffer** sits where a chain of non-critical tasks joins the critical chain and is sized
//!   from that feeding chain's tasks;
//! * **resource buffers** are not time but readiness alerts (see the controller).
//!
//! Two sizing rules, chosen by `PROJECT_PORTFOLIO_MANAGEMENT_BUFFER_RULE` and printed with every answer:
//! `cut_and_paste` (half of the removed safety) and `root_sum_squares` (the square root of the sum of the
//! squares of each task's safety). Both round up to a whole business day, and a pool with any safety is
//! never smaller than one day. The rules are conventions of the method, not laws.

#![expect(missing_docs)]

use std::collections::{HashMap, HashSet};

use serde::Serialize;
use uuid::Uuid;

use crate::cpm::{Edge, Kind, Node, NodeResult, WorkCalendar, link_slack};
use crate::datetime::Date;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SizeRule {
    CutAndPaste,
    RootSumSquares,
}

impl SizeRule {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::CutAndPaste => "cut_and_paste",
            Self::RootSumSquares => "root_sum_squares",
        }
    }
}

/// The rule in force; the flag is true when a value was set but unusable (the default is then used).
#[must_use]
pub fn configured_rule() -> (SizeRule, bool) {
    rule_from(
        std::env::var("PROJECT_PORTFOLIO_MANAGEMENT_BUFFER_RULE")
            .ok()
            .as_deref(),
    )
}

/// [`configured_rule`] from the setting's value (`None` when it is not set).
#[must_use]
pub fn rule_from(value: Option<&str>) -> (SizeRule, bool) {
    match value.map(str::trim) {
        None | Some("cut_and_paste") => (SizeRule::CutAndPaste, false),
        Some("root_sum_squares") => (SizeRule::RootSumSquares, false),
        Some(_) => (SizeRule::CutAndPaste, true),
    }
}

/// A buffer's size in business days from each task's removed safety.
#[must_use]
pub fn size(rule: SizeRule, safety: &[i64]) -> i64 {
    // A negative safety (safe shorter than aggressive) counts as none.
    let total: i64 = safety.iter().map(|s| (*s).max(0)).sum();
    if total == 0 {
        return 0;
    }
    let days = match rule {
        SizeRule::CutAndPaste => (total + 1) / 2,
        SizeRule::RootSumSquares => {
            let squares: i64 = safety.iter().map(|s| (*s).max(0)).map(|s| s * s).sum();
            isqrt_ceil(squares)
        }
    };
    days.max(1)
}

/// The smallest `n` with `n * n >= x`.
fn isqrt_ceil(x: i64) -> i64 {
    let mut n: i64 = 0;
    while n * n < x {
        n += 1;
    }
    n
}

/// A chain of non-critical tasks that joins the critical chain.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Feeding {
    /// The critical-chain task it feeds.
    pub joins: Uuid,
    /// The feeding tasks, first to last.
    pub tasks: Vec<Uuid>,
    /// Summed aggressive duration of those tasks.
    pub duration_days: i64,
    /// The link from the last of them into the chain.
    pub kind: Kind,
    /// That link's lag in business days; negative is a lead.
    pub lag: i64,
}

impl Feeding {
    /// Business days the feeding chain's last task can slip, on the days its person works, before it pushes the task it
    /// joins over the link that joins them. `last` is that task and where it is scheduled, `join` the chain's; the
    /// calendars are those of the schedule. Below zero when the link is broken already.
    #[must_use]
    pub fn room(
        &self,
        last: (&Node, &NodeResult),
        join: &NodeResult,
        calendar: &WorkCalendar,
        own_calendars: &[WorkCalendar],
    ) -> i64 {
        let link = Edge {
            pid: Uuid::nil(),
            pred: last.0.pid,
            succ: self.joins,
            kind: self.kind,
            lag: self.lag,
        };
        link_slack(&link, last.0, calendar, own_calendars, last.1, join)
    }
}

/// Find the feeding chains: for each dependency from outside the chain into it, the longest path (by
/// `duration`) of tasks outside the chain that ends at the dependency's predecessor. A task belongs to
/// one feeding chain only (the one joining earliest on the chain); a later join whose feeder is already
/// taken is not repeated. `chain` is in order. The result is in chain order, then input order.
#[must_use]
#[expect(clippy::implicit_hasher)]
pub fn feeding_chains(
    chain: &[Uuid],
    nodes: &[Uuid],
    edges: &[Edge],
    duration: &HashMap<Uuid, i64>,
) -> Vec<Feeding> {
    let on_chain: HashSet<Uuid> = chain.iter().copied().collect();
    let mut preds: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    for e in edges {
        preds.entry(e.succ).or_default().push(e.pred);
    }
    // Topological order of the nodes outside the chain (Kahn), so the longest-path pass needs no recursion.
    let outside: Vec<Uuid> = nodes
        .iter()
        .copied()
        .filter(|n| !on_chain.contains(n))
        .collect();
    let outside_set: HashSet<Uuid> = outside.iter().copied().collect();
    let mut indegree: HashMap<Uuid, usize> = outside.iter().map(|n| (*n, 0)).collect();
    let mut succs: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    for e in edges {
        if outside_set.contains(&e.pred) && outside_set.contains(&e.succ) {
            *indegree.entry(e.succ).or_default() += 1;
            succs.entry(e.pred).or_default().push(e.succ);
        }
    }
    let mut queue: Vec<Uuid> = outside
        .iter()
        .copied()
        .filter(|n| indegree[n] == 0)
        .collect();
    let mut order = Vec::new();
    let mut head = 0;
    while head < queue.len() {
        let n = queue[head];
        head += 1;
        order.push(n);
        for s in succs.get(&n).into_iter().flatten() {
            // Every successor is in the map and each edge was counted once; a miss or a zero is skipped.
            let left = indegree.get_mut(s).and_then(|d| {
                *d = d.checked_sub(1)?;
                Some(*d)
            });
            if left == Some(0) {
                queue.push(*s);
            }
        }
    }
    // longest[n]: the greatest summed duration of a path of outside tasks ending at n; via[n]: its previous task.
    let mut longest: HashMap<Uuid, i64> = HashMap::new();
    let mut via: HashMap<Uuid, Option<Uuid>> = HashMap::new();
    for n in &order {
        let mut best: Option<(i64, Uuid)> = None;
        for p in preds.get(n).into_iter().flatten() {
            if let Some(l) = longest.get(p)
                && best.is_none_or(|(b, _)| *l > b)
            {
                best = Some((*l, *p));
            }
        }
        longest.insert(
            *n,
            duration.get(n).copied().unwrap_or(0) + best.map_or(0, |b| b.0),
        );
        via.insert(*n, best.map(|b| b.1));
    }
    let position: HashMap<Uuid, usize> = chain.iter().enumerate().map(|(i, c)| (*c, i)).collect();
    let mut joins: Vec<(usize, usize, &Edge)> = Vec::new();
    for (i, e) in edges.iter().enumerate() {
        if let Some(pos) = position.get(&e.succ)
            && !on_chain.contains(&e.pred)
            && longest.contains_key(&e.pred)
        {
            joins.push((*pos, i, e));
        }
    }
    joins.sort_by_key(|j| (j.0, j.1));
    let mut taken: HashSet<Uuid> = HashSet::new();
    let mut out = Vec::new();
    for (_, _, link) in joins {
        if taken.contains(&link.pred) {
            continue;
        }
        let mut tasks = Vec::new();
        let mut cur = Some(link.pred);
        while let Some(t) = cur {
            if taken.contains(&t) {
                break;
            }
            tasks.push(t);
            cur = via.get(&t).copied().flatten();
        }
        tasks.reverse();
        for t in &tasks {
            taken.insert(*t);
        }
        let duration_days = tasks
            .iter()
            .map(|t| duration.get(t).copied().unwrap_or(0))
            .sum();
        out.push(Feeding {
            joins: link.succ,
            tasks,
            duration_days,
            kind: link.kind,
            lag: link.lag,
        });
    }
    out
}

/// The date `days` business days past the chain's finish as published (a milestone's own date included), or `None`
/// when that many days cannot be counted (RCA-INT-4: never a saturated date).
#[must_use]
pub fn finish_with_buffer(calendar: &WorkCalendar, chain_finish: Date, days: i64) -> Option<Date> {
    calendar
        .index_of(chain_finish)
        .unwrap_or(0)
        .checked_add(days)
        .map(|index| calendar.date_of(index))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }

    fn edge(n: u128, a: u128, b: u128) -> Edge {
        Edge {
            pid: id(n),
            pred: id(a),
            succ: id(b),
            kind: Kind::Fs,
            lag: 0,
        }
    }

    #[test]
    fn cut_and_paste_is_half_the_removed_safety_rounded_up() {
        // safety 4, 6, 3: total 13, half 6.5, rounded up 7.
        assert_eq!(size(SizeRule::CutAndPaste, &[4, 6, 3]), 7);
        assert_eq!(size(SizeRule::CutAndPaste, &[4, 6]), 5);
        assert_eq!(
            size(SizeRule::CutAndPaste, &[1]),
            1,
            "never below a day when there is safety"
        );
        assert_eq!(
            size(SizeRule::CutAndPaste, &[0, 0]),
            0,
            "no safety, no buffer"
        );
    }

    #[test]
    fn root_sum_squares_is_the_root_of_the_squares_rounded_up() {
        // 3 and 4: root of 25 is exactly 5.
        assert_eq!(size(SizeRule::RootSumSquares, &[3, 4]), 5);
        // 2 and 2: root of 8 is 2.83, rounded up 3.
        assert_eq!(size(SizeRule::RootSumSquares, &[2, 2]), 3);
        assert_eq!(size(SizeRule::RootSumSquares, &[0]), 0);
        // It is smaller than cut and paste for many tasks, which is the point of the rule.
        let many = [2; 16];
        assert!(size(SizeRule::RootSumSquares, &many) < size(SizeRule::CutAndPaste, &many));
    }

    #[test]
    fn a_feeding_chain_is_the_longest_run_of_outside_tasks_into_the_chain() {
        // Chain: 10 -> 11. Feeders: 1 -> 2 -> 11 (durations 3, 2) and 3 -> 11 (duration 4).
        let nodes = [id(10), id(11), id(1), id(2), id(3)];
        let edges = [
            edge(1, 10, 11),
            edge(2, 1, 2),
            edge(3, 2, 11),
            edge(4, 3, 11),
        ];
        let dur: HashMap<Uuid, i64> = [(10, 5), (11, 5), (1, 3), (2, 2), (3, 4)]
            .iter()
            .map(|(n, d)| (id(*n), *d))
            .collect();
        let f = feeding_chains(&[id(10), id(11)], &nodes, &edges, &dur);
        assert_eq!(f.len(), 2);
        assert_eq!(
            (f[0].joins, &f[0].tasks[..], f[0].duration_days),
            (id(11), &[id(1), id(2)][..], 5)
        );
        assert_eq!(
            (f[1].joins, &f[1].tasks[..], f[1].duration_days),
            (id(11), &[id(3)][..], 4)
        );
    }

    #[test]
    fn a_task_feeding_two_joins_is_buffered_once() {
        // Chain 10 -> 11 -> 12. Task 1 feeds both 11 and 12: the earlier join takes it.
        let nodes = [id(10), id(11), id(12), id(1)];
        let edges = [
            edge(1, 10, 11),
            edge(2, 11, 12),
            edge(3, 1, 11),
            edge(4, 1, 12),
        ];
        let dur: HashMap<Uuid, i64> = [(1, 3)].iter().map(|(n, d)| (id(*n), *d)).collect();
        let f = feeding_chains(&[id(10), id(11), id(12)], &nodes, &edges, &dur);
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].joins, id(11));
    }

    /// AU-7: the buffer is counted from the chain's published finish, which for a milestone is its own date.
    #[test]
    fn the_buffer_is_counted_from_the_published_finish() {
        let cal = WorkCalendar::mon_fri();
        let d = |day| Date::from_ymd_opt(2026, 12, day).unwrap();
        assert_eq!(
            finish_with_buffer(&cal, d(4), 2),
            Some(d(8)),
            "Friday and two days"
        );
        assert_eq!(
            finish_with_buffer(&cal, d(7), 0),
            Some(d(7)),
            "a milestone, no buffer"
        );
        assert_eq!(
            finish_with_buffer(&cal, d(4), i64::MAX),
            None,
            "a buffer too long to count is no date, not a saturated one"
        );
    }

    #[test]
    fn no_outside_task_means_no_feeding_chain() {
        let nodes = [id(10), id(11)];
        let f = feeding_chains(
            &[id(10), id(11)],
            &nodes,
            &[edge(1, 10, 11)],
            &HashMap::new(),
        );
        assert!(f.is_empty());
    }

    #[test]
    fn the_rule_is_named_and_read_from_its_setting() {
        assert_eq!(SizeRule::CutAndPaste.name(), "cut_and_paste");
        assert_eq!(SizeRule::RootSumSquares.name(), "root_sum_squares");
        assert_eq!(rule_from(None), (SizeRule::CutAndPaste, false));
        assert_eq!(
            rule_from(Some(" cut_and_paste ")),
            (SizeRule::CutAndPaste, false)
        );
        assert_eq!(
            rule_from(Some("root_sum_squares")),
            (SizeRule::RootSumSquares, false)
        );
        assert_eq!(
            rule_from(Some("rss")),
            (SizeRule::CutAndPaste, true),
            "unusable: the default, flagged"
        );
    }

    #[test]
    fn a_negative_safety_counts_as_none() {
        assert_eq!(size(SizeRule::CutAndPaste, &[-6, 4]), 2);
        assert_eq!(size(SizeRule::RootSumSquares, &[-6, 4]), 4);
        assert_eq!(size(SizeRule::CutAndPaste, &[-3]), 0);
    }

    fn dur(pairs: &[(u128, i64)]) -> HashMap<Uuid, i64> {
        pairs.iter().map(|(n, d)| (id(*n), *d)).collect()
    }

    #[test]
    fn a_chain_task_before_an_outside_one_does_not_hide_it() {
        // Chain 10 -> 11; 10 -> 1 -> 11. The edge from the chain into task 1 is not a dependency between outside tasks.
        let nodes = [id(10), id(11), id(1)];
        let edges = [edge(1, 10, 11), edge(2, 10, 1), edge(3, 1, 11)];
        let f = feeding_chains(&[id(10), id(11)], &nodes, &edges, &dur(&[(1, 3)]));
        assert_eq!(f.len(), 1);
        assert_eq!(
            (f[0].joins, &f[0].tasks[..], f[0].duration_days),
            (id(11), &[id(1)][..], 3)
        );
    }

    #[test]
    fn outside_tasks_are_walked_in_dependency_order_whatever_order_they_are_given() {
        // 1 -> 2 -> 11, with 2 listed before 1.
        let nodes = [id(10), id(11), id(2), id(1)];
        let edges = [edge(1, 10, 11), edge(2, 1, 2), edge(3, 2, 11)];
        let f = feeding_chains(&[id(10), id(11)], &nodes, &edges, &dur(&[(1, 3), (2, 2)]));
        assert_eq!(f.len(), 1);
        assert_eq!(
            (&f[0].tasks[..], f[0].duration_days),
            (&[id(1), id(2)][..], 5)
        );
    }

    #[test]
    fn the_longer_path_by_summed_days_wins_and_a_tie_keeps_the_first() {
        // Chain 10 -> 11; task 5 feeds 11. Into 5: task 1 alone (first edge), or 3 -> 4 (second edge).
        let nodes = [id(10), id(11), id(1), id(3), id(4), id(5)];
        let edges = [
            edge(1, 10, 11),
            edge(2, 1, 5),
            edge(3, 4, 5),
            edge(4, 3, 4),
            edge(5, 5, 11),
        ];
        let run = |d1: i64, d3: i64, d4: i64| {
            feeding_chains(
                &[id(10), id(11)],
                &nodes,
                &edges,
                &dur(&[(1, d1), (3, d3), (4, d4), (5, 1)]),
            )
            .remove(0)
            .tasks
        };
        // 1 + 4 = 5 beats 4: the summed path, not one task.
        assert_eq!(run(4, 1, 4), vec![id(3), id(4), id(5)]);
        // 6 beats 2 + 2 = 4: the longer path is taken, not the later one.
        assert_eq!(run(6, 2, 2), vec![id(1), id(5)]);
        // 5 against 2 + 3 = 5: a tie keeps the first.
        assert_eq!(run(5, 2, 3), vec![id(1), id(5)]);
    }

    /// AU-167: the room before a join is read over the link that joins, its kind and its lag.
    #[test]
    fn the_room_before_a_join_counts_the_links_lag_and_kind() {
        use crate::cpm::{Options, analyze};
        // Chain 10 (ten days) -> 11 (four days). Task 1 (three days, from the first day) feeds 11.
        let start = Date::from_ymd_opt(2026, 10, 5);
        let node = |n: u128, days: i64, planned_start: Option<Date>| Node {
            pid: id(n),
            duration: Some(days),
            planned_start,
            ..Node::default()
        };
        let nodes = [node(10, 10, start), node(11, 4, None), node(1, 3, start)];
        let room = |kind: Kind, lag: i64| {
            let join = Edge {
                kind,
                lag,
                ..edge(2, 1, 11)
            };
            let edges = [edge(1, 10, 11), join];
            let every_day = WorkCalendar::seven_day();
            let r = analyze(&nodes, &edges, &every_day, Options::default()).unwrap();
            let of = |n: u128| r.nodes.iter().find(|x| x.pid == id(n)).unwrap();
            let pids = [id(10), id(11), id(1)];
            let f = feeding_chains(&pids[..2], &pids, &edges, &dur(&[(1, 3)])).remove(0);
            f.room((&nodes[2], of(1)), of(11), &every_day, &[])
        };
        // It ends on day 3 and the chain task starts on day 10.
        assert_eq!(room(Kind::Fs, 0), 7);
        assert_eq!(room(Kind::Fs, 5), 2);
        assert_eq!(room(Kind::Fs, -2), 9);
        // Start to start: from day 0 to day 10.
        assert_eq!(room(Kind::Ss, 4), 6);
        // The chain task ends on day 14.
        assert_eq!(room(Kind::Ff, 1), 10);
        assert_eq!(room(Kind::Sf, 12), 2);
    }

    /// AU-167: the room is what the feeding task can slip on its own person's days, its free float, not the days between.
    #[test]
    fn the_room_before_a_join_leaves_out_days_the_feeders_person_does_not_work() {
        use crate::cpm::{Options, analyze_with};
        // Chain 10 (from Monday 5 October) -> 11. Task 1, three days, is done by a person who works Monday to Wednesday.
        let start = Date::from_ymd_opt(2026, 10, 5);
        let node = |n: u128, days: i64, planned_start: Option<Date>| Node {
            pid: id(n),
            duration: Some(days),
            planned_start,
            ..Node::default()
        };
        let week = WorkCalendar::mon_fri();
        let theirs =
            [WorkCalendar::new([true, true, true, false, false, false, false], []).unwrap()];
        let room = |chain_days: i64, kind: Kind, lag: i64| {
            let feeder = Node {
                own_calendar: Some(0),
                ..node(1, 3, start)
            };
            let nodes = [node(10, chain_days, start), node(11, 4, None), feeder];
            let join = Edge {
                kind,
                lag,
                ..edge(2, 1, 11)
            };
            let edges = [edge(1, 10, 11), join];
            let r = analyze_with(&nodes, &edges, &week, &theirs, Options::default()).unwrap();
            let of = |n: u128| r.nodes.iter().find(|x| x.pid == id(n)).unwrap();
            let pids = [id(10), id(11), id(1)];
            let f = feeding_chains(&pids[..2], &pids, &edges, &dur(&[(1, 3)])).remove(0);
            let room = f.room((&nodes[2], of(1)), of(11), &week, &theirs);
            assert_eq!(room, of(1).free_float, "{chain_days} {kind:?} {lag}");
            room
        };
        // It ends on Wednesday and the chain task starts on Monday: Thursday and Friday are no room.
        assert_eq!(room(5, Kind::Fs, 0), 0);
        // From the Wednesday after, it can end on Monday or Tuesday, and so start on Tuesday or Wednesday.
        assert_eq!(room(6, Kind::Fs, 0), 1);
        assert_eq!(room(7, Kind::Fs, 0), 2);
        assert_eq!(room(8, Kind::Fs, 0), 5);
        assert_eq!(room(8, Kind::Fs, 3), 0);
        // Held by its start: Friday would do for the link, and they start by Wednesday.
        assert_eq!(room(4, Kind::Ss, 0), 2);
    }
}
