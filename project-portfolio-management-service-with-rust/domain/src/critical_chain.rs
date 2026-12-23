//! The critical chain (CC-1). Pure rules; the database work is in `project_portfolio_management::controllers::critical_chain`.
//!
//! The critical **path** is the longest chain through dependencies alone ([`crate::cpm`]). The critical
//! **chain** is the longest chain through dependencies *and resource links*, taken from a schedule that has
//! already been levelled ([`crate::leveling`]): a task that waits for a person is linked to the task that
//! person was on. The two are reported side by side and never blended.
//!
//! # The rule
//!
//! On the levelled schedule, a **dependency link** joins a finish-to-start dependency whose successor starts
//! exactly when the predecessor finishes plus its lag (the dependency is what held it back). A **resource
//! link** joins a task to each task of the same person that finishes exactly when it starts (it started when
//! the person came free). "Exactly when" is the first day from there on which the task's own person works, so
//! a part-time person's days off do not break a link (AU-167). The chain is the path of such links with the greatest summed duration that ends at
//! a task finishing on the project's last day. Links are followed in their own topological order, so two
//! milestones on the same day stay linked whatever their input order; of equally long chains the one whose
//! tasks' input positions sort first wins, and a zero-day milestone that follows another end extends the chain
//! (AU-91). The answer is a pure function of the tasks' order, not the edges'.
//!
//! Stated limits: only finish-to-start dependencies are followed (the other three kinds still shape the
//! schedule, but are not chain links); a milestone carries no work and is not a resource link; only the
//! first of several equally long chains is returned, and `tied_chains` says whether there was another.

#![expect(missing_docs)]

use std::collections::{HashMap, HashSet};

use serde::Serialize;
use uuid::Uuid;

use crate::cpm::{CpmResult, Edge, Kind, Node, WorkCalendar, earliest_start};

/// What held each task back: (earlier task, link kind, the person for a resource link), by task.
type Into = HashMap<Uuid, Vec<(Uuid, LinkKind, Option<String>)>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LinkKind {
    Dependency,
    Resource,
}

/// One link of the chain: `to` could not start before `from` finished.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Link {
    pub from: Uuid,
    pub to: Uuid,
    pub kind: LinkKind,
    /// The person the resource link waits for (set only for a resource link).
    pub person: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ChainTask {
    pub pid: Uuid,
    pub duration_days: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Chain {
    /// In order, first to last.
    pub tasks: Vec<ChainTask>,
    /// One fewer than the tasks: how each is held to the one before.
    pub links: Vec<Link>,
    /// Summed duration of the chain's tasks, in business days.
    pub chain_days: i64,
    /// The chain has at least one resource link, so it is not the critical path.
    pub crosses_paths: bool,
    /// Another chain of the same length ends the project.
    pub tied_chains: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Outcome {
    Chain(Chain),
    /// No chain, and why: `no_assignments` or `no_scheduled_tasks`.
    NoCriticalChain {
        reason: &'static str,
    },
}

/// Find the critical chain on a levelled schedule. `people` maps a task to the person doing it (only
/// assigned, unfinished tasks); the calendars are those the schedule was made with ([`crate::cpm::analyze_with`]).
#[must_use]
#[expect(clippy::too_many_lines, clippy::implicit_hasher)]
pub fn find(
    nodes: &[Node],
    edges: &[Edge],
    levelled: &CpmResult,
    people: &HashMap<Uuid, String>,
    calendar: &WorkCalendar,
    own_calendars: &[WorkCalendar],
) -> Outcome {
    if people.is_empty() {
        return Outcome::NoCriticalChain {
            reason: "no_assignments",
        };
    }
    let dur: HashMap<Uuid, i64> = nodes
        .iter()
        .map(|n| (n.pid, n.duration.unwrap_or(0)))
        .collect();
    let position: HashMap<Uuid, usize> =
        nodes.iter().enumerate().map(|(i, n)| (n.pid, i)).collect();
    let mut order: Vec<&crate::cpm::NodeResult> = levelled.nodes.iter().collect();
    order.sort_by_key(|n| (n.es_index, n.ef_index, position.get(&n.pid).copied()));
    if order.is_empty() {
        return Outcome::NoCriticalChain {
            reason: "no_scheduled_tasks",
        };
    }
    let rank: HashMap<Uuid, usize> = order.iter().enumerate().map(|(i, n)| (n.pid, i)).collect();
    let at: HashMap<Uuid, &crate::cpm::NodeResult> = order.iter().map(|n| (n.pid, *n)).collect();

    let node: HashMap<Uuid, &Node> = nodes.iter().map(|n| (n.pid, n)).collect();
    // Where a task starts when it may start at a position or later: its person's next day at work, so their days off
    // between two tasks are no gap (AU-167).
    let starts_from = |pid: Uuid, position: i64| {
        node.get(&pid).map_or(position, |n| {
            earliest_start(n, calendar, own_calendars, position)
        })
    };
    // When each task leaves its person free: their next day at work (one person's tasks share a calendar).
    let free: HashMap<Uuid, i64> = order
        .iter()
        .map(|n| (n.pid, starts_from(n.pid, n.ef_index)))
        .collect();

    // What held each task back, as (earlier task, link).
    let mut into: Into = HashMap::new();
    let mut seen: HashSet<(Uuid, Uuid)> = HashSet::new();
    for e in edges.iter().filter(|e| e.kind == Kind::Fs) {
        let (Some(p), Some(s)) = (at.get(&e.pred), at.get(&e.succ)) else {
            continue;
        };
        // A link runs forward in (start, finish), or between tasks that share both (two milestones on the same day),
        // whichever is listed first (AU-91). A lead can make a tight dependency run backwards; it is no link, since
        // with a resource link it could close a loop. Resource links always run strictly forward (both tasks take a
        // day or more), and dependency links alone are acyclic (cpm refuses a cycle), so the links are acyclic.
        if s.es_index == starts_from(e.succ, p.ef_index + e.lag)
            && e.pred != e.succ
            && (p.es_index, p.ef_index) <= (s.es_index, s.ef_index)
            && seen.insert((e.pred, e.succ))
        {
            into.entry(e.succ)
                .or_default()
                .push((e.pred, LinkKind::Dependency, None));
        }
    }
    for b in &order {
        let Some(person) = people.get(&b.pid) else {
            continue;
        };
        if dur.get(&b.pid).copied().unwrap_or(0) == 0 {
            continue;
        }
        for a in &order {
            if a.pid != b.pid
                && people.get(&a.pid) == Some(person)
                && dur.get(&a.pid).copied().unwrap_or(0) > 0
                && free.get(&a.pid) == Some(&b.es_index)
                && seen.insert((a.pid, b.pid))
            {
                into.entry(b.pid).or_default().push((
                    a.pid,
                    LinkKind::Resource,
                    Some(person.clone()),
                ));
            }
        }
    }

    // Longest path over the links, in a topological order of the links themselves (Kahn's algorithm, the schedule
    // order breaking ties), so a link between two same-day milestones is followed whichever is listed first (AU-91).
    let topo = link_order(&order, &rank, &into);
    // Per task: the chain's length to it and which link it took. A tie between equally long chains goes to the one
    // whose tasks' input positions, from the first, sort first (AU-91); the paths are walked only on a tie, so memory
    // stays linear in the tasks.
    let mut best: Best = HashMap::new();
    for pid in &topo {
        let own = dur.get(pid).copied().unwrap_or(0);
        let mut pick: Option<(i64, usize, Uuid)> = None;
        for (i, (from, _, _)) in into.get(pid).into_iter().flatten().enumerate() {
            let Some((len, _)) = best.get(from) else {
                continue;
            };
            let better = match pick {
                None => true,
                Some((l, _, other)) => match len.cmp(&l) {
                    std::cmp::Ordering::Greater => true,
                    std::cmp::Ordering::Less => false,
                    std::cmp::Ordering::Equal => {
                        path_of(*from, &best, &into, &position)
                            < path_of(other, &best, &into, &position)
                    }
                },
            };
            if better {
                pick = Some((*len, i, *from));
            }
        }
        best.insert(*pid, (own + pick.map_or(0, |p| p.0), pick.map(|p| p.1)));
    }

    let finish = order.iter().map(|n| n.ef_index).max().unwrap_or(0);
    let ends: Vec<&&crate::cpm::NodeResult> =
        order.iter().filter(|n| n.ef_index == finish).collect();
    let top = ends.iter().map(|n| best[&n.pid].0).max().unwrap_or(0);
    let mut at_top: Vec<&&crate::cpm::NodeResult> = ends
        .iter()
        .copied()
        .filter(|n| best[&n.pid].0 == top)
        .collect();
    // A zero-day milestone linked from another end has the same length; the chain runs on to it (AU-91).
    let top_set: HashSet<Uuid> = at_top.iter().map(|n| n.pid).collect();
    let followed: HashSet<Uuid> = into
        .iter()
        .filter(|(to, _)| top_set.contains(*to))
        .flat_map(|(_, froms)| froms.iter().map(|(from, _, _)| *from))
        .collect();
    // Some end is always left: the links are acyclic, so not every end can be followed by another.
    at_top.retain(|n| !followed.contains(&n.pid));
    at_top.sort_by_cached_key(|n| path_of(n.pid, &best, &into, &position));
    let Some(end) = at_top.first() else {
        return Outcome::NoCriticalChain {
            reason: "no_scheduled_tasks",
        };
    };

    let mut tasks = vec![end.pid];
    let mut links: Vec<Link> = Vec::new();
    let mut cur = end.pid;
    let mut tied = at_top.len() > 1;
    while let Some(i) = best[&cur].1 {
        let longest = best[&into[&cur][i].0].0;
        tied |= into[&cur]
            .iter()
            .filter(|(f, _, _)| best[f].0 == longest)
            .count()
            > 1;
        let (from, kind, person) = into[&cur][i].clone();
        links.push(Link {
            from,
            to: cur,
            kind,
            person,
        });
        tasks.push(from);
        cur = from;
    }
    tasks.reverse();
    links.reverse();
    let chain_days = tasks.iter().map(|p| dur.get(p).copied().unwrap_or(0)).sum();
    Outcome::Chain(Chain {
        crosses_paths: links.iter().any(|l| l.kind == LinkKind::Resource),
        tied_chains: tied,
        tasks: tasks
            .iter()
            .map(|p| ChainTask {
                pid: *p,
                duration_days: dur.get(p).copied().unwrap_or(0),
            })
            .collect(),
        links,
        chain_days,
    })
}

/// Per task: the chain's length to it, and the index in its `Into` entry of the link it took.
type Best = HashMap<Uuid, (i64, Option<usize>)>;

/// The input positions of the tasks on the best chain to `pid`, from the first.
fn path_of(pid: Uuid, best: &Best, into: &Into, position: &HashMap<Uuid, usize>) -> Vec<usize> {
    let mut path = vec![position.get(&pid).copied().unwrap_or(usize::MAX)];
    let mut cur = pid;
    while let Some(i) = best.get(&cur).and_then(|b| b.1) {
        cur = into[&cur][i].0;
        path.push(position.get(&cur).copied().unwrap_or(usize::MAX));
    }
    path.reverse();
    path
}

/// The tasks in an order where every link's earlier task comes first (Kahn's algorithm), taking the task first in
/// schedule order (`rank`) whenever several are free. The links are acyclic (see `find`); were a task ever on a
/// cycle, it would be put last in schedule order rather than dropped.
fn link_order(
    order: &[&crate::cpm::NodeResult],
    rank: &HashMap<Uuid, usize>,
    into: &Into,
) -> Vec<Uuid> {
    let mut waiting: HashMap<Uuid, usize> = order.iter().map(|n| (n.pid, 0)).collect();
    let mut out_of: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    for (to, froms) in into {
        for (from, _, _) in froms {
            if let Some(count) = waiting.get_mut(to) {
                *count += 1;
            }
            out_of.entry(*from).or_default().push(*to);
        }
    }
    let mut ready: std::collections::BTreeSet<(usize, Uuid)> = waiting
        .iter()
        .filter(|(_, count)| **count == 0)
        .map(|(pid, _)| (rank.get(pid).copied().unwrap_or(usize::MAX), *pid))
        .collect();
    let mut sorted = Vec::with_capacity(order.len());
    while let Some(first) = ready.pop_first() {
        sorted.push(first.1);
        for to in out_of.get(&first.1).into_iter().flatten() {
            if let Some(count) = waiting.get_mut(to) {
                *count -= 1;
                if *count == 0 {
                    ready.insert((rank.get(to).copied().unwrap_or(usize::MAX), *to));
                }
            }
        }
    }
    // Nothing is left when every task was placed, as it always is outside a hand-made cycle.
    let placed: HashSet<Uuid> = sorted.iter().copied().collect();
    sorted.extend(
        order
            .iter()
            .map(|n| n.pid)
            .filter(|pid| !placed.contains(pid)),
    );
    sorted
}

#[cfg(test)]
mod tests {
    use crate::datetime::Date;

    use super::*;
    use crate::cpm::{Options, analyze, analyze_with};

    /// [`super::find`] on a plan with one calendar, every day working.
    fn find(
        nodes: &[Node],
        edges: &[Edge],
        levelled: &CpmResult,
        people: &HashMap<Uuid, String>,
    ) -> Outcome {
        let every_day = WorkCalendar::seven_day();
        super::find(nodes, edges, levelled, people, &every_day, &[])
    }

    fn id(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }

    fn node(n: u128, days: i64, start: Option<Date>) -> Node {
        Node {
            pid: id(n),
            duration: Some(days),
            planned_start: start,
            ..Node::default()
        }
    }

    fn fs(n: u128, a: u128, b: u128) -> Edge {
        Edge {
            pid: id(n),
            pred: id(a),
            succ: id(b),
            kind: Kind::Fs,
            lag: 0,
        }
    }

    fn day() -> Date {
        Date::from_ymd_opt(2026, 1, 5).unwrap()
    }

    fn run(nodes: &[Node], edges: &[Edge]) -> CpmResult {
        analyze(nodes, edges, &WorkCalendar::seven_day(), Options::default()).unwrap()
    }

    fn who(pairs: &[(u128, &str)]) -> HashMap<Uuid, String> {
        pairs
            .iter()
            .map(|(n, p)| (id(*n), (*p).to_string()))
            .collect()
    }

    fn pids(c: &Chain) -> Vec<Uuid> {
        c.tasks.iter().map(|t| t.pid).collect()
    }

    #[test]
    fn a_shared_person_makes_the_chain_cross_paths() {
        // A(3) -> B(2) and C(2) -> D(2). One person does B and D. Unlevelled, B ends day 5 and D
        // ends day 4 (the critical path is A, B). Levelled, D waits for that person and starts day 5.
        let edges = [fs(1, 1, 2), fs(2, 3, 4)];
        let plain = [
            node(1, 3, Some(day())),
            node(2, 2, None),
            node(3, 2, Some(day())),
            node(4, 2, None),
        ];
        let path: Vec<Uuid> = run(&plain, &edges).chains[0].clone();
        assert_eq!(path, [id(1), id(2)]);
        let mut levelled = plain;
        levelled[3].planned_start = Some(
            day()
                .checked_add_signed(crate::datetime::Duration::days(5))
                .unwrap(),
        );
        let r = run(&levelled, &edges);
        let out = find(&levelled, &edges, &r, &who(&[(2, "x"), (4, "x")]));
        let Outcome::Chain(c) = out else {
            panic!("a chain")
        };
        assert_eq!(
            pids(&c),
            [id(1), id(2), id(4)],
            "A, B, then D: it crosses to the other path"
        );
        assert_eq!(c.chain_days, 7);
        assert!(c.crosses_paths);
        assert_eq!(c.links[1].kind, LinkKind::Resource);
        assert_eq!(c.links[1].person.as_deref(), Some("x"));
        assert_eq!(c.links[0].kind, LinkKind::Dependency);
        assert!(!c.tied_chains);
    }

    #[test]
    fn without_contention_the_chain_is_the_critical_path() {
        let edges = [fs(1, 1, 2), fs(2, 2, 3), fs(3, 4, 3)];
        let nodes = [
            node(1, 3, Some(day())),
            node(2, 4, None),
            node(3, 2, None),
            node(4, 2, Some(day())),
        ];
        let r = run(&nodes, &edges);
        let people = who(&[(1, "a"), (2, "b"), (3, "c"), (4, "d")]);
        let Outcome::Chain(c) = find(&nodes, &edges, &r, &people) else {
            panic!("a chain")
        };
        assert_eq!(pids(&c), r.chains[0], "the same tasks in the same order");
        assert!(!c.crosses_paths);
        assert!(c.links.iter().all(|l| l.kind == LinkKind::Dependency));
        assert_eq!(c.chain_days, 9);
    }

    #[test]
    fn no_assignments_is_no_chain_with_the_reason() {
        let nodes = [node(1, 3, Some(day()))];
        let r = run(&nodes, &[]);
        assert_eq!(
            find(&nodes, &[], &r, &HashMap::new()),
            Outcome::NoCriticalChain {
                reason: "no_assignments"
            }
        );
    }

    #[test]
    fn equally_long_chains_are_reported_as_tied() {
        let edges = [fs(1, 1, 3), fs(2, 2, 3)];
        let nodes = [
            node(1, 2, Some(day())),
            node(2, 2, Some(day())),
            node(3, 1, None),
        ];
        let r = run(&nodes, &edges);
        let Outcome::Chain(c) = find(&nodes, &edges, &r, &who(&[(1, "a")])) else {
            panic!("a chain")
        };
        assert_eq!(
            pids(&c),
            [id(1), id(3)],
            "the earlier task in the input wins"
        );
        assert_eq!(c.chain_days, 3);
        assert!(c.tied_chains);
    }

    #[test]
    fn a_gap_in_a_persons_day_is_not_a_wait() {
        // B starts three days after the person finished A: they were not waiting for A.
        let nodes = [
            node(1, 2, Some(day())),
            node(
                2,
                2,
                Some(
                    day()
                        .checked_add_signed(crate::datetime::Duration::days(5))
                        .unwrap(),
                ),
            ),
        ];
        let r = run(&nodes, &[]);
        let Outcome::Chain(c) = find(&nodes, &[], &r, &who(&[(1, "x"), (2, "x")])) else {
            panic!("a chain")
        };
        assert_eq!(pids(&c), [id(2)]);
        assert!(c.links.is_empty());
    }

    fn milestone(n: u128) -> Node {
        Node {
            pid: id(n),
            duration: Some(0),
            ..Node::default()
        }
    }

    #[test]
    fn same_day_milestones_keep_their_link_whichever_is_listed_first() {
        // A(2) -> M1 -> M2, both milestones on A's finish day, M2 listed before M1 (AU-91).
        let edges = [fs(1, 1, 11), fs(2, 11, 12)];
        let nodes = [milestone(12), node(1, 2, Some(day())), milestone(11)];
        let r = run(&nodes, &edges);
        let Outcome::Chain(c) = find(&nodes, &edges, &r, &who(&[(1, "a")])) else {
            panic!("a chain")
        };
        assert_eq!(
            pids(&c),
            [id(1), id(11), id(12)],
            "the chain runs through both milestones"
        );
        assert!(c.links.iter().all(|l| l.kind == LinkKind::Dependency));
        assert_eq!(c.chain_days, 2);
        assert!(!c.tied_chains);
    }

    #[test]
    fn equally_long_chains_break_the_tie_by_input_order_whatever_the_edge_order() {
        // A(2) -> C(1) and B(2) -> C(1): two equal chains into C. The edges list B's link first; the answer follows
        // the tasks' input order (A before B), and says it was a tie (AU-91).
        let edges = [fs(1, 2, 3), fs(2, 1, 3)];
        let nodes = [
            node(1, 2, Some(day())),
            node(2, 2, Some(day())),
            node(3, 1, None),
        ];
        let r = run(&nodes, &edges);
        let people = who(&[(1, "a"), (2, "b"), (3, "c")]);
        let Outcome::Chain(c) = find(&nodes, &edges, &r, &people) else {
            panic!("a chain")
        };
        assert_eq!(pids(&c), [id(1), id(3)]);
        assert!(c.tied_chains);
    }

    #[test]
    fn a_lead_that_runs_a_link_backwards_closes_no_loop() {
        // One person does A(2) and B(1). C(2) holds B to day 2, so A -> B is a resource link (A ends as B starts).
        // B -> A with a lead of three days is tight too (A starts at B's finish less three) but runs backwards, so it
        // is no link and B and A are no loop (review of AU-91). The fallback order of the code before also answered
        // this case; the test guards the filter.
        let edges = [
            fs(1, 3, 2),
            Edge {
                pid: id(2),
                pred: id(2),
                succ: id(1),
                kind: Kind::Fs,
                lag: -3,
            },
        ];
        let nodes = [
            node(1, 2, Some(day())),
            node(2, 1, None),
            node(3, 2, Some(day())),
        ];
        let r = run(&nodes, &edges);
        let Outcome::Chain(c) = find(&nodes, &edges, &r, &who(&[(1, "x"), (2, "x")])) else {
            panic!("a chain")
        };
        assert_eq!(c.chain_days, 3, "{:?}", pids(&c));
        assert_eq!(pids(&c).last(), Some(&id(2)));
    }

    fn at(n: u128, days: i64, offset: i64) -> Node {
        node(n, days, day().plus_days(offset))
    }

    fn chain(nodes: &[Node], edges: &[Edge], people: &[(u128, &str)]) -> Chain {
        let r = run(nodes, edges);
        let Outcome::Chain(c) = find(nodes, edges, &r, &who(people)) else {
            panic!("a chain")
        };
        c
    }

    #[test]
    fn a_dependency_with_a_gap_after_it_is_no_link() {
        // A(2) -> B(1), but B starts two days after A finishes: the dependency did not hold it back.
        let c = chain(
            &[at(1, 2, 0), at(2, 1, 4)],
            &[fs(1, 1, 2)],
            &[(1, "a"), (2, "b")],
        );
        assert_eq!(pids(&c), [id(2)]);
        assert_eq!(c.chain_days, 1);
    }

    #[test]
    fn a_dependency_with_a_lag_links_when_the_successor_starts_after_the_lag() {
        // A(2) -> B(1) with a lag of two days: B starts on day 4, exactly when the lag ends.
        let mut edge = fs(1, 1, 2);
        edge.lag = 2;
        let c = chain(
            &[at(1, 2, 0), node(2, 1, None)],
            &[edge],
            &[(1, "a"), (2, "b")],
        );
        assert_eq!(pids(&c), [id(1), id(2)]);
        assert_eq!(c.links[0].kind, LinkKind::Dependency);
        assert_eq!(c.chain_days, 3);
    }

    #[test]
    fn a_persons_milestone_is_no_resource_link() {
        // One person has a milestone on day 2 and a task starting on day 2: the milestone holds no work, so the task
        // was not waiting for them.
        let mut m = at(1, 0, 2);
        m.duration = Some(0);
        let c = chain(&[m, at(2, 3, 2)], &[], &[(1, "x"), (2, "x")]);
        assert_eq!(pids(&c), [id(2)]);
        assert!(!c.crosses_paths);
    }

    #[test]
    fn the_longer_chain_into_a_task_wins_whatever_the_edge_order() {
        // A(1) from day 2 and B(3) from day 0 both finish on day 3, when C(2) starts. A is listed first, but B's chain
        // is longer, so the chain is B, C in either edge order.
        let nodes = [at(1, 1, 2), at(2, 3, 0), node(3, 2, None)];
        let people = [(1, "a"), (2, "b"), (3, "c")];
        for edges in [[fs(1, 1, 3), fs(2, 2, 3)], [fs(2, 2, 3), fs(1, 1, 3)]] {
            let c = chain(&nodes, &edges, &people);
            assert_eq!(pids(&c), [id(2), id(3)], "{edges:?}");
            assert_eq!(c.chain_days, 5);
            assert!(!c.tied_chains);
        }
    }

    #[test]
    fn two_unlinked_ends_of_the_same_length_are_a_tie() {
        let c = chain(&[at(1, 2, 0), at(2, 2, 0)], &[], &[(1, "a"), (2, "b")]);
        assert_eq!(pids(&c), [id(1)], "the first in input order");
        assert!(c.tied_chains);
    }

    #[test]
    fn a_task_on_a_cycle_of_links_is_put_last_in_schedule_order() {
        // The links are acyclic (see `find`), so only a hand-made set can hold a cycle: A and B wait for each other.
        let r = run(&[at(1, 1, 0), at(2, 1, 0), at(3, 1, 0)], &[]);
        let order: Vec<&crate::cpm::NodeResult> = r.nodes.iter().collect();
        let rank: HashMap<Uuid, usize> =
            order.iter().enumerate().map(|(i, n)| (n.pid, i)).collect();
        let mut into: Into = HashMap::new();
        into.insert(id(1), vec![(id(2), LinkKind::Dependency, None)]);
        into.insert(id(2), vec![(id(1), LinkKind::Dependency, None)]);
        let sorted = link_order(&order, &rank, &into);
        let free: Vec<Uuid> = order
            .iter()
            .map(|n| n.pid)
            .filter(|p| *p == id(3))
            .collect();
        let stuck: Vec<Uuid> = order
            .iter()
            .map(|n| n.pid)
            .filter(|p| *p != id(3))
            .collect();
        assert_eq!(sorted, [free, stuck].concat());
    }

    /// Works Monday to Wednesday, on a Monday to Friday plan: the chain over `nodes` and `edges`.
    fn part_time_chain(nodes: &[Node], edges: &[Edge], people: &[(u128, &str)]) -> Chain {
        let week = WorkCalendar::mon_fri();
        let own = [WorkCalendar::new([true, true, true, false, false, false, false], []).unwrap()];
        let r = analyze_with(nodes, edges, &week, &own, Options::default()).unwrap();
        let Outcome::Chain(c) = super::find(nodes, edges, &r, &who(people), &week, &own) else {
            panic!("a chain")
        };
        c
    }

    fn part_time(n: u128, days: i64, start: Option<Date>) -> Node {
        Node {
            own_calendar: Some(0),
            ..node(n, days, start)
        }
    }

    /// AU-167: Thursday and Friday, which they do not work, are not a gap: the second task starts on their next day.
    #[test]
    fn a_part_time_persons_days_off_do_not_break_a_dependency_link() {
        let c = part_time_chain(
            &[part_time(1, 3, Some(day())), part_time(2, 3, None)],
            &[fs(1, 1, 2)],
            &[(1, "x"), (2, "x")],
        );
        assert_eq!(pids(&c), [id(1), id(2)]);
        assert_eq!((c.chain_days, c.links[0].kind), (6, LinkKind::Dependency));
    }

    #[test]
    fn a_part_time_persons_days_off_do_not_break_a_resource_link() {
        // Not linked; levelling started the second on the Monday after, when the person was next at work.
        let after = |days: i64| {
            part_time_chain(
                &[
                    part_time(1, 3, Some(day())),
                    part_time(2, 3, day().plus_days(days)),
                ],
                &[],
                &[(1, "x"), (2, "x")],
            )
        };
        let c = after(7);
        assert_eq!(pids(&c), [id(1), id(2)]);
        assert_eq!((c.chain_days, c.links[0].kind), (6, LinkKind::Resource));
        // A Monday later still is a gap: they were free for a week.
        assert_eq!(pids(&after(14)), [id(2)]);
    }
}
