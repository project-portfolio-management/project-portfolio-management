//! The critical-path view of a plan's **task network** (SC-1, PJ-1, PJ-8).
//! The maths is [`crate::cpm`]; this is the wiring.
//!
//! A task is a node when it has a duration; its planned `start_date` is a lower
//! bound. Edges are the `plan_dependencies` whose two ends are tasks of the plan
//! (with a relationship kind and a lag or lead) plus the task `precedes`
//! relations (finish-to-start, no lag); a dependency wins when both name the
//! same pair. Nodes with no duration, or with no start and no scheduled
//! predecessor, are **listed as unscheduled with the reason** — never given a
//! float of zero.
//!
//! Changing a task's schedule goes through `PUT …/tasks/{pid}/schedule`, which
//! answers with **what moved** across the whole network (PJ-8), not just the
//! task that was edited.

use std::collections::{HashMap, HashSet};

use crate::datetime::Date;
use crate::prelude::*;
use axa::error::ErrorDetail;
use axum::http::StatusCode;
use serde::Deserialize;
use uuid::Uuid;

use super::unprocessable_entity as unprocessable;
use crate::auth::MaybeAuthUser;
use crate::cpm::{self, Edge, Kind, Node, Options, WorkCalendar};
use crate::models::_entities::{plan_dependencies, task_relations, tasks};
use crate::models::audit_logs::Model as AuditModel;

/// A plan's task network, ready for [`cpm::analyze`].
pub(crate) struct Network {
    /// CPM nodes: the plan's own non-hammock tasks first, then any linked tasks of other plans.
    pub nodes: Vec<Node>,
    /// Dependency edges among `nodes` (finish-to-start and the other relation kinds).
    pub edges: Vec<Edge>,
    /// The plan's own task rows, parallel to the plan-owned prefix of `nodes`, for building the response.
    pub rows: Vec<tasks::Model>,
    /// The plan's calendar and where it came from (`plan` or `default`).
    pub plan_cal: WorkCalendar,
    /// Where the plan calendar came from: `plan` for a configured one, `default` otherwise.
    pub cal_source: &'static str,
    /// Per-assignee calendars (the plan's intersected with theirs); a node's
    /// `own_calendar` indexes into it.
    pub own: Vec<WorkCalendar>,
    /// Assignees whose calendar shares no business day with the plan's.
    pub conflicts: Vec<String>,
    /// Tasks of **other plans** that this plan's tasks depend on or are depended on by
    /// (PJ-13), keyed by task pid. Their nodes follow the plan's own in `nodes`.
    pub external: HashMap<Uuid, ExternalTask>,
    /// Dependencies to a plan the caller may not read: counted and placed, never named.
    pub restricted: Vec<Restricted>,
    /// More plans or tasks were linked than are followed.
    pub truncated: bool,
}

/// A task of another plan, as the plan's network sees it.
#[derive(Debug, Clone)]
pub(crate) struct ExternalTask {
    /// Title of the other plan's task.
    pub title: String,
    /// Pid of the plan that owns the task.
    pub plan_pid: Uuid,
    /// Display name of the owning plan (only plans the caller may read are named).
    pub plan_name: String,
}

/// A dependency whose other end the caller may not read.
#[derive(Debug, Clone)]
pub(crate) struct Restricted {
    /// Pid of the dependency edge whose other end is hidden from the caller.
    pub edge_pid: Uuid,
    /// This plan's own task on the edge.
    pub task_pid: Uuid,
    /// Whether the hidden side is the `predecessor` or the `successor`.
    pub side: &'static str,
}

impl Network {
    /// The tasks that have dates. None when the dependencies form a cycle: then nothing has.
    pub(crate) fn scheduled(&self) -> std::collections::HashSet<Uuid> {
        self.analyze(0)
            .map_or_default(|r| r.nodes.iter().map(|n| n.pid).collect())
    }

    /// Run the engine on this network.
    pub(crate) fn analyze(&self, near: i64) -> std::result::Result<cpm::CpmResult, cpm::CpmError> {
        cpm::analyze_with(
            &self.nodes,
            &self.edges,
            &self.plan_cal,
            &self.own,
            Options {
                near_critical_days: near,
                ..Options::default()
            },
        )
    }
}

/// Converts a task row into a CPM node: absent duration or start stay `None` (never zero), and a constraint counts only when both its kind and date are present and valid.
fn node_of(t: &tasks::Model, own_calendar: Option<usize>) -> Node {
    Node {
        pid: t.pid,
        duration: t.duration_days.map(i64::from),
        planned_start: t.start_date,
        constraint: t
            .constraint_kind
            .as_deref()
            .and_then(cpm::ConstraintKind::parse)
            .zip(t.constraint_date)
            .map(|(kind, date)| cpm::Constraint { kind, date }),
        deadline: t.deadline,
        own_calendar,
    }
}

/// The dependencies with at least one end among `ids`: the query is bounded by the plan(s)
/// asked about, never the whole table.
pub(crate) async fn deps_touching(
    ctx: &AppContext,
    ids: Vec<Uuid>,
) -> Result<Vec<plan_dependencies::Model>> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    Ok(sqlx::query_as(
        "SELECT * FROM plan_dependencies
         WHERE predecessor_pid = ANY($1) OR successor_pid = ANY($1)
         ORDER BY id",
    )
    .bind(ids)
    .fetch_all(crate::db::pool(ctx))
    .await?)
}

/// Load a plan's tasks and the edges among them.
pub(crate) async fn load_network(ctx: &AppContext, plan_pid: Uuid) -> Result<Network> {
    // A hammock is a derived span, not work: it is not in the network.
    let rows: Vec<tasks::Model> = sqlx::query_as(
        "SELECT * FROM tasks
         WHERE plan_pid = $1 AND deleted_at IS NULL AND is_hammock = $2
         ORDER BY id",
    )
    .bind(plan_pid)
    .bind(false)
    .fetch_all(crate::db::pool(ctx))
    .await?;
    let pids: std::collections::HashSet<Uuid> = rows.iter().map(|t| t.pid).collect();
    let (plan_cal, cal_source) = super::calendars::plan_calendar(ctx, plan_pid).await?;
    let mut refs: Vec<String> = rows.iter().filter_map(|t| t.assignee_ref.clone()).collect();
    refs.sort();
    refs.dedup();
    let (person, conflicts) = super::calendars::person_calendars(ctx, &plan_cal, &refs).await?;
    let mut own: Vec<WorkCalendar> = Vec::new();
    let mut index_of: HashMap<String, usize> = HashMap::new();
    for (r, cal) in person {
        index_of.insert(r, own.len());
        own.push(cal);
    }
    let nodes = rows
        .iter()
        .map(|t| {
            node_of(
                t,
                t.assignee_ref
                    .as_ref()
                    .and_then(|r| index_of.get(r).copied()),
            )
        })
        .collect();
    let mut edges: Vec<Edge> = Vec::new();
    let mut seen: std::collections::HashSet<(Uuid, Uuid)> = std::collections::HashSet::new();
    for d in deps_touching(ctx, pids.iter().copied().collect()).await? {
        if pids.contains(&d.predecessor_pid) && pids.contains(&d.successor_pid) {
            seen.insert((d.predecessor_pid, d.successor_pid));
            edges.push(Edge {
                pid: d.pid,
                pred: d.predecessor_pid,
                succ: d.successor_pid,
                kind: Kind::parse(&d.kind).unwrap_or(Kind::Fs),
                lag: i64::from(d.lag_days),
            });
        }
    }
    let relations: Vec<task_relations::Model> = sqlx::query_as(
        "SELECT * FROM task_relations
         WHERE deleted_at IS NULL AND kind = $1 AND from_task_pid = ANY($2)
         ORDER BY id",
    )
    .bind("precedes")
    .bind(pids.iter().copied().collect::<Vec<_>>())
    .fetch_all(crate::db::pool(ctx))
    .await?;
    for r in relations {
        if pids.contains(&r.from_task_pid)
            && pids.contains(&r.to_task_pid)
            && seen.insert((r.from_task_pid, r.to_task_pid))
        {
            edges.push(Edge {
                pid: r.pid,
                pred: r.from_task_pid,
                succ: r.to_task_pid,
                kind: Kind::Fs,
                lag: 0,
            });
        }
    }
    Ok(Network {
        nodes,
        edges,
        rows,
        plan_cal,
        cal_source,
        own,
        conflicts,
        external: HashMap::new(),
        restricted: Vec::new(),
        truncated: false,
    })
}

/// The most plans (besides its own) and tasks a cross-plan network follows.
const MAX_LINKED_PLANS: usize = 8;
/// The most tasks (own and linked) a cross-plan network follows before it is flagged `truncated`.
const MAX_LINKED_TASKS: usize = 3000;

/// The plans among `pids` whose tasks the caller may see across a link: readable by
/// the plan rules, and, for a guest, covered by a live grant.
async fn linkable_plans(ctx: &AppContext, caller: &MaybeAuthUser, pids: &[Uuid]) -> HashSet<Uuid> {
    let mut ok = super::plan_access::readable_plans(ctx, caller, pids).await;
    if super::guests::caller_is_guest(caller) {
        let mut covered = HashSet::new();
        for p in &ok {
            if super::guests::guest_covers_plan(ctx, caller, *p, "read").await {
                covered.insert(*p);
            }
        }
        ok = covered;
    }
    ok
}

/// A plan's network **with the tasks of other plans it is linked to** (PJ-13).
///
/// Dependencies may join tasks of different plans. Those the caller may read on
/// both ends are part of the network: the linked plans' tasks come in as nodes (on
/// their own plan's calendar intersected with this plan's, the same rule as an
/// assignee's calendar), so float is computed across the link. A link to a plan the
/// caller may **not** read is left out of the calculation and recorded only as a
/// [`Restricted`] edge: no name, owner or date of the hidden side is read into the
/// result, so nothing downstream can show it.
#[expect(clippy::too_many_lines)]
pub(crate) async fn load_network_cross(
    ctx: &AppContext,
    plan_pid: Uuid,
    caller: &MaybeAuthUser,
) -> Result<Network> {
    let mut net = load_network(ctx, plan_pid).await?;
    let own: HashSet<Uuid> = net.rows.iter().map(|t| t.pid).collect();
    // Discover the plans reachable through links, cap and all (readability comes after).
    let mut known_tasks: HashMap<Uuid, Uuid> = own.iter().map(|t| (*t, plan_pid)).collect();
    let mut plans_seen: Vec<Uuid> = vec![plan_pid];
    let mut truncated = false;
    for _ in 0..MAX_LINKED_PLANS {
        let deps = deps_touching(ctx, known_tasks.keys().copied().collect()).await?;
        let others: Vec<Uuid> = deps
            .iter()
            .filter(|d| {
                known_tasks.contains_key(&d.predecessor_pid)
                    != known_tasks.contains_key(&d.successor_pid)
            })
            .map(|d| {
                if known_tasks.contains_key(&d.predecessor_pid) {
                    d.successor_pid
                } else {
                    d.predecessor_pid
                }
            })
            .collect();
        if others.is_empty() {
            break;
        }
        let found: Vec<tasks::Model> = sqlx::query_as(
            "SELECT * FROM tasks WHERE pid = ANY($1) AND deleted_at IS NULL AND is_hammock = $2",
        )
        .bind(others)
        .bind(false)
        .fetch_all(crate::db::pool(ctx))
        .await?;
        let fresh: Vec<Uuid> = found
            .iter()
            .map(|t| t.plan_pid)
            .filter(|p| !plans_seen.contains(p))
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();
        if fresh.is_empty() {
            for t in &found {
                known_tasks.insert(t.pid, t.plan_pid);
            }
            break;
        }
        for p in fresh {
            if plans_seen.len() > MAX_LINKED_PLANS {
                truncated = true;
                break;
            }
            plans_seen.push(p);
        }
        let all: Vec<tasks::Model> = sqlx::query_as(
            "SELECT * FROM tasks WHERE plan_pid = ANY($1) AND deleted_at IS NULL AND is_hammock = $2",
        )
        .bind(plans_seen.clone())
        .bind(false)
        .fetch_all(crate::db::pool(ctx))
        .await?;
        for t in &all {
            known_tasks.insert(t.pid, t.plan_pid);
        }
        if known_tasks.len() > MAX_LINKED_TASKS {
            truncated = true;
            break;
        }
    }
    let deps = deps_touching(ctx, known_tasks.keys().copied().collect()).await?;
    let candidates: Vec<Uuid> = plans_seen
        .iter()
        .copied()
        .filter(|p| *p != plan_pid)
        .collect();
    let readable = linkable_plans(ctx, caller, &candidates).await;
    // Dependencies from this plan's tasks to a plan the caller may not read: place, never name.
    for d in &deps {
        let (ours, other, side) =
            if own.contains(&d.predecessor_pid) && !own.contains(&d.successor_pid) {
                (d.predecessor_pid, d.successor_pid, "successor")
            } else if own.contains(&d.successor_pid) && !own.contains(&d.predecessor_pid) {
                (d.successor_pid, d.predecessor_pid, "predecessor")
            } else {
                continue;
            };
        if let Some(other_plan) = known_tasks.get(&other)
            && candidates.contains(other_plan)
            && !readable.contains(other_plan)
        {
            net.restricted.push(Restricted {
                edge_pid: d.pid,
                task_pid: ours,
                side,
            });
        }
    }
    let ext_plans: Vec<Uuid> = candidates
        .iter()
        .copied()
        .filter(|p| readable.contains(p))
        .collect();
    if ext_plans.is_empty() {
        net.truncated = truncated;
        return Ok(net);
    }
    let names: HashMap<Uuid, String> =
        sqlx::query_as::<_, (Uuid, String)>("SELECT pid, name FROM plans WHERE pid = ANY($1)")
            .bind(ext_plans.clone())
            .fetch_all(crate::db::pool(ctx))
            .await?
            .into_iter()
            .collect();
    for p in &ext_plans {
        let (plan_cal, _) = super::calendars::plan_calendar(ctx, *p).await?;
        let shared = net.plan_cal.intersect(&plan_cal);
        let idx = if let Ok(c) = shared {
            net.own.push(c);
            Some(net.own.len() - 1)
        } else {
            net.conflicts.push(format!("plan:{p}"));
            None
        };
        let rows: Vec<tasks::Model> = sqlx::query_as(
            "SELECT * FROM tasks
             WHERE plan_pid = $1 AND deleted_at IS NULL AND is_hammock = $2
             ORDER BY id",
        )
        .bind(*p)
        .bind(false)
        .fetch_all(crate::db::pool(ctx))
        .await?;
        for t in rows {
            net.nodes.push(node_of(&t, idx));
            net.external.insert(
                t.pid,
                ExternalTask {
                    title: t.title.clone(),
                    plan_pid: *p,
                    plan_name: names.get(p).cloned().unwrap_or_default(),
                },
            );
        }
    }
    // Edges among everything in the network that the plan's own loader did not already take.
    let in_net: HashSet<Uuid> = own
        .iter()
        .copied()
        .chain(net.external.keys().copied())
        .collect();
    let have: HashSet<Uuid> = net.edges.iter().map(|e| e.pid).collect();
    for d in &deps {
        if in_net.contains(&d.predecessor_pid)
            && in_net.contains(&d.successor_pid)
            && !have.contains(&d.pid)
        {
            net.edges.push(Edge {
                pid: d.pid,
                pred: d.predecessor_pid,
                succ: d.successor_pid,
                kind: Kind::parse(&d.kind).unwrap_or(Kind::Fs),
                lag: i64::from(d.lag_days),
            });
        }
    }
    net.truncated = truncated;
    Ok(net)
}

/// The nodes among `pids` (task or plan pids) the caller may read: a node is readable
/// when the plan it is, or belongs to, is readable (and, for a guest, granted).
pub(crate) async fn readable_endpoints(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
    pids: &[Uuid],
) -> Result<HashSet<Uuid>> {
    if pids.is_empty() {
        return Ok(HashSet::new());
    }
    let task_plan: HashMap<Uuid, Uuid> = sqlx::query_as::<_, (Uuid, Uuid)>(
        "SELECT pid, plan_pid FROM tasks WHERE pid = ANY($1) AND deleted_at IS NULL",
    )
    .bind(pids.to_vec())
    .fetch_all(crate::db::pool(ctx))
    .await?
    .into_iter()
    .collect();
    let mut plan_ids: Vec<Uuid> = pids.to_vec();
    plan_ids.extend(task_plan.values().copied());
    plan_ids.sort();
    plan_ids.dedup();
    let ok = linkable_plans(ctx, caller, &plan_ids).await;
    Ok(pids
        .iter()
        .copied()
        .filter(|p| match task_plan.get(p) {
            Some(plan) => ok.contains(plan),
            None => ok.contains(p),
        })
        .collect())
}

/// Hold the live plans among `pids`, or whose live tasks `pids` name, until the transaction ends, and return those of
/// `pids` that are live. A delete of one of the plans waits for the transaction and then sees the link it made; one
/// already under way is waited for, and its plan is not returned (AU-111).
pub(crate) async fn hold_endpoints(tx: &mut crate::db::Tx, pids: &[Uuid]) -> Result<HashSet<Uuid>> {
    // In one order, so that two links between the same plans do not wait for each other.
    let plans: Vec<Uuid> = sqlx::query_scalar(
        "SELECT pid FROM plans
         WHERE deleted_at IS NULL
           AND (pid = ANY($1) OR pid IN (SELECT plan_pid FROM tasks WHERE pid = ANY($1) AND deleted_at IS NULL))
         ORDER BY id FOR SHARE",
    )
    .bind(pids)
    .fetch_all(tx.conn())
    .await?;
    let tasks: Vec<Uuid> = sqlx::query_scalar(
        "SELECT pid FROM tasks WHERE pid = ANY($1) AND plan_pid = ANY($2) AND deleted_at IS NULL",
    )
    .bind(pids)
    .bind(&plans)
    .fetch_all(tx.conn())
    .await?;
    Ok(plans
        .into_iter()
        .chain(tasks)
        .filter(|pid| pids.contains(pid))
        .collect())
}

/// The reachable dependencies and `precedes` relations, held together for cycle checks.
#[derive(Default)]
pub(crate) struct ScheduleLinks(crate::visibility::LinkGraph);

/// The lock on the schedule's links, without reading them: the last lock a transaction takes.
pub(crate) async fn lock_schedule_links(tx: &mut crate::db::Tx) -> Result<()> {
    super::advisory_lock_on(tx, "schedule-links", "all").await
}

/// A cycle created by a new link must follow a path from one of its ends. UNION visits each
/// node once, even if an old cycle is present. Keep the lateral lookups parameterized (OFFSET 0)
/// so both indexes on the first end can be used instead of scanning all links per generation.
async fn downstream(tx: &mut crate::db::Tx, ends: &[Uuid]) -> Result<Vec<(Uuid, Uuid)>> {
    Ok(sqlx::query_as(
        "WITH RECURSIVE edges(a, b) AS NOT MATERIALIZED (
            SELECT predecessor_pid, successor_pid FROM plan_dependencies
            UNION ALL
            SELECT from_task_pid, to_task_pid FROM task_relations
             WHERE deleted_at IS NULL AND kind = 'precedes'
         ), reached(pid) AS (
            SELECT unnest($1::uuid[])
            UNION
            SELECT e.b FROM reached r
            CROSS JOIN LATERAL (SELECT * FROM edges WHERE a = r.pid OFFSET 0) e
         )
         SELECT e.a, e.b FROM reached r
            CROSS JOIN LATERAL (SELECT * FROM edges WHERE a = r.pid OFFSET 0) e",
    )
    .bind(ends)
    .fetch_all(tx.conn())
    .await?)
}

/// A bounded set of advisory lock keys also works for a large import. A collision only adds a wait.
fn bucket(pid: Uuid) -> i32 {
    let bytes = pid.as_bytes();
    i32::from(u16::from_be_bytes([bytes[14], bytes[15]]) & 4095)
}

/// Every writer includes both ends of every proposed link. Lock downstream nodes too: two
/// disjoint pairs can close a cycle through existing paths. Lock in one order and read again
/// after waiting. A path into an unlocked bucket requires a fresh transaction (AU-237).
pub(crate) async fn hold_schedule_links(
    tx: &mut crate::db::Tx,
    ends: &[Uuid],
) -> Result<ScheduleLinks> {
    sqlx::query("SELECT pg_advisory_xact_lock_shared(hashtext('schedule-links:all'))")
        .execute(tx.conn())
        .await?;
    let mut keys: Vec<i32> = ends.iter().copied().map(bucket).collect();
    keys.extend(
        downstream(tx, ends)
            .await?
            .into_iter()
            .map(|(_, b)| bucket(b)),
    );
    keys.sort_unstable();
    keys.dedup();
    sqlx::query(
        "SELECT pg_advisory_xact_lock(hashtext('schedule-node'), k)
         FROM unnest($1::int[]) WITH ORDINALITY AS slots(k, n) ORDER BY n",
    )
    .bind(&keys)
    .execute(tx.conn())
    .await?;
    let links = downstream(tx, ends).await?;
    if links
        .iter()
        .any(|&(_, b)| keys.binary_search(&bucket(b)).is_err())
    {
        return Err(super::conflict(
            "the schedule changed during the cycle check; try again",
        ));
    }
    Ok(ScheduleLinks(links.into_iter().collect()))
}

impl ScheduleLinks {
    /// Whether the pair is linked already, by a dependency or a relation.
    pub(crate) fn contains(&self, predecessor: Uuid, successor: Uuid) -> bool {
        self.0.contains(predecessor, successor)
    }

    /// Count a link that was just stored.
    pub(crate) fn insert(&mut self, predecessor: Uuid, successor: Uuid) {
        self.0.insert(predecessor, successor);
    }

    /// Whether the link would close a loop. A deleted task or plan orders nothing, so a way through one is no loop; what is
    /// deleted is looked up only when there is a loop at all.
    pub(crate) async fn closes_loop(
        &self,
        tx: &mut crate::db::Tx,
        predecessor: Uuid,
        successor: Uuid,
    ) -> Result<bool> {
        let after = self.0.after(successor, &[]);
        if !after.contains(&predecessor) {
            return Ok(false);
        }
        let gone = not_live(tx.conn(), after.into_iter().collect()).await?;
        Ok(self.0.after(successor, &gone).contains(&predecessor))
    }
}

/// Those of `pids` that are neither a live plan nor a live task of one.
pub(crate) async fn not_live<'c>(
    db: impl sqlx::PgExecutor<'c>,
    pids: Vec<Uuid>,
) -> Result<Vec<Uuid>> {
    Ok(sqlx::query_scalar(
        "SELECT e.pid FROM unnest($1::uuid[]) AS e (pid)
         WHERE NOT EXISTS (SELECT 1 FROM plans p WHERE p.pid = e.pid AND p.deleted_at IS NULL)
           AND NOT EXISTS (SELECT 1 FROM tasks t JOIN plans p ON p.pid = t.plan_pid AND p.deleted_at IS NULL
                           WHERE t.pid = e.pid AND t.deleted_at IS NULL)",
    )
    .bind(pids)
    .fetch_all(db)
    .await?)
}

/// The other live plans whose work this plan holds: a dependency between the plans, or between any of their live tasks,
/// and a `precedes` or `blocks` relation between live tasks (AU-115). The other kinds of relation constrain nothing.
/// Run on the transaction that holds the plan, it is the last word on whether the plan may be deleted.
pub(crate) async fn linked_plans<'c>(
    db: impl sqlx::PgExecutor<'c>,
    plan_pid: Uuid,
) -> Result<Vec<(Uuid, String)>> {
    Ok(sqlx::query_as(
        "WITH own AS (
             SELECT $1::uuid AS pid
             UNION ALL SELECT pid FROM tasks WHERE plan_pid = $1 AND deleted_at IS NULL
         ), ends AS (
             SELECT d.successor_pid AS pid FROM own JOIN plan_dependencies d ON d.predecessor_pid = own.pid
             UNION SELECT d.predecessor_pid FROM own JOIN plan_dependencies d ON d.successor_pid = own.pid
             UNION SELECT r.to_task_pid FROM own JOIN task_relations r ON r.from_task_pid = own.pid
                   WHERE r.deleted_at IS NULL AND r.kind IN ('precedes', 'blocks')
             UNION SELECT r.from_task_pid FROM own JOIN task_relations r ON r.to_task_pid = own.pid
                   WHERE r.deleted_at IS NULL AND r.kind IN ('precedes', 'blocks')
         ), others AS (
             SELECT pid FROM ends
             UNION SELECT t.plan_pid FROM ends JOIN tasks t ON t.pid = ends.pid WHERE t.deleted_at IS NULL
         )
         SELECT p.pid, p.name FROM others JOIN plans p ON p.pid = others.pid
         WHERE p.pid <> $1 AND p.deleted_at IS NULL
         ORDER BY p.name, p.pid",
    )
    .bind(plan_pid)
    .fetch_all(db)
    .await?)
}

/// [`linked_plans`] as the caller may know them: `(readable plans with their names, how many the caller may not read)`.
pub(crate) async fn external_dependants(
    ctx: &AppContext,
    plan_pid: Uuid,
    caller: &MaybeAuthUser,
) -> Result<(Vec<(Uuid, String)>, usize)> {
    let live = linked_plans(crate::db::pool(ctx), plan_pid).await?;
    let pids: Vec<Uuid> = live.iter().map(|(p, _)| *p).collect();
    let readable = linkable_plans(ctx, caller, &pids).await;
    let all = live.len();
    let named: Vec<(Uuid, String)> = live
        .into_iter()
        .filter(|(p, _)| readable.contains(p))
        .collect();
    let restricted = all - named.len();
    Ok((named, restricted))
}

/// Builds the 422 returned when the dependency graph is cyclic, naming the pids on or behind the cycle so the user can find and break it.
fn cycle_error(on: &[Uuid]) -> Error {
    unprocessable(&format!(
        "the dependencies contain a cycle, so no schedule can be computed (on or behind it: {})",
        on.iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(", ")
    ))
}

/// Query parameters for `GET /api/plans/{pid}/cpm`.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct CpmParams {
    /// Business days of float that count as near-critical (default 5).
    #[serde(default)]
    near: Option<i64>,
    /// `critical` keeps only the critical and near-critical tasks (and the dependencies between
    /// them): the answer for a very large plan, where the full list is megabytes.
    #[serde(default)]
    only: Option<String>,
    /// `true` asks for the full answer of a plan over [`FULL_MAX_TASKS`] tasks.
    #[serde(default)]
    full: Option<bool>,
}

/// The default size above which the full critical-path answer is refused unless asked for with
/// `?full=true` (RG-16). At 12,667 tasks the full answer was 10.8 MB; this keeps an everyday request
/// from becoming that by accident. Override with `PROJECT_PORTFOLIO_MANAGEMENT_CPM_FULL_MAX_TASKS`.
pub const FULL_MAX_TASKS: usize = 5_000;

/// The configured size above which the full answer needs `?full=true`.
fn full_max_tasks() -> usize {
    std::env::var("PROJECT_PORTFOLIO_MANAGEMENT_CPM_FULL_MAX_TASKS")
        .ok()
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(FULL_MAX_TASKS)
}

/// Refuse the full answer for a plan over the size, with the two ways out named.
fn check_full_size(tasks: usize, full: bool, only_critical: bool) -> Result<()> {
    let max = full_max_tasks();
    if full_answer_allowed(tasks, max, full, only_critical) {
        return Ok(());
    }
    Err(Error::CustomError(
        StatusCode::PAYLOAD_TOO_LARGE,
        ErrorDetail::new(
            "too_large",
            format!(
                "this plan has {tasks} tasks, over the {max} for which the full critical-path answer is sent by default (it can be megabytes): ask for ?only=critical, or for ?full=true if you really want all of it"
            ),
        ),
    ))
}

/// Whether a plan of `tasks` tasks may be answered in full now: it is within the size, or the caller
/// asked for the full answer knowingly, or asked only for the critical part. Pure, so it is unit-tested.
#[must_use]
pub fn full_answer_allowed(tasks: usize, max: usize, full: bool, only_critical: bool) -> bool {
    only_critical || full || tasks <= max
}

/// `GET /api/plans/{pid}/cpm` — float, critical and near-critical tasks, and
/// every critical chain.
#[debug_handler]
#[expect(clippy::too_many_lines)]
async fn plan_cpm(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
    Query(p): Query<CpmParams>,
) -> Result<Response> {
    // Read the epoch before any data (response_cache.rs), then try the cache. The privacy gates ran in
    // middleware, so a hit has passed them; the key carries the caller because the answer depends on
    // which linked plans they can read.
    let epoch = crate::response_cache::epoch(&ctx).await;
    let scope = crate::response_cache::caller_scope(&caller);
    let cache_key = crate::response_cache::key(
        &epoch,
        Some(&scope),
        &format!("cpm:{pid}:{:?}:{:?}:{:?}", p.near, p.only, p.full),
    );
    if let Ok(Some(hit)) = crate::cache::Cache::of(&ctx)
        .get::<serde_json::Value>(&cache_key)
        .await
    {
        return format::json(hit);
    }
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let net = load_network_cross(&ctx, plan.pid, &caller).await?;
    let near = p.near.unwrap_or(5);
    let only_critical = match p.only.as_deref() {
        None | Some("all") => false,
        Some("critical") => true,
        Some(_) => return Err(unprocessable("only must be `critical` or `all`")),
    };
    if !(0..=cpm::MAX_DAYS).contains(&near) {
        return Err(unprocessable(&format!(
            "near must be 0 to {}",
            cpm::MAX_DAYS
        )));
    }
    check_full_size(net.rows.len(), p.full == Some(true), only_critical)?;
    let result = net
        .analyze(near)
        .map_err(|cpm::CpmError::Cycle(on)| cycle_error(&on))?;
    let by: HashMap<Uuid, &tasks::Model> = net.rows.iter().map(|t| (t.pid, t)).collect();
    // Looked up once per node below; a linear scan here made the answer quadratic in the plan's size.
    let own_calendar: HashMap<Uuid, bool> = net
        .nodes
        .iter()
        .map(|x| (x.pid, x.own_calendar.is_some()))
        .collect();
    let shown: Vec<&cpm::NodeResult> = result
        .nodes
        .iter()
        .filter(|n| !only_critical || n.critical || n.near_critical)
        .collect();
    let shown_pids: HashSet<Uuid> = shown.iter().map(|n| n.pid).collect();
    let name = |pid: Uuid| {
        by.get(&pid)
            .map(|t| t.title.clone())
            .or_else(|| net.external.get(&pid).map(|x| x.title.clone()))
    };
    // The plan's own finish, and the finish of everything it is linked to.
    let own_finish = result
        .nodes
        .iter()
        .filter(|n| by.contains_key(&n.pid))
        .map(|n| n.early_finish)
        .max();
    let answer = serde_json::json!({
        "plan_pid": plan.pid,
        "calendar": net.cal_source,
        "calendar_conflicts": net.conflicts,
        "project_finish": if net.external.is_empty() { result.project_finish } else { own_finish },
        "network_finish": result.project_finish,
        "only": if only_critical { "critical" } else { "all" },
        "nodes_total": result.nodes.len(),
        "nodes": shown.iter().map(|n| {
            let t = by.get(&n.pid);
            let mut v = serde_json::to_value(n).unwrap_or_default();
            v["title"] = serde_json::json!(name(n.pid));
            v["status"] = serde_json::json!(t.map(|t| t.status.clone()));
            v["duration_days"] = serde_json::json!(t.and_then(|t| t.duration_days));
            v["duration_optimistic_days"] = serde_json::json!(t.and_then(|t| t.duration_optimistic_days));
            v["duration_pessimistic_days"] = serde_json::json!(t.and_then(|t| t.duration_pessimistic_days));
            v["work_minutes"] = serde_json::json!(t.and_then(|t| t.work_minutes));
            v["units_percent"] = serde_json::json!(t.and_then(|t| t.units_percent));
            v["scheduling_rule"] = serde_json::json!(t.and_then(|t| t.scheduling_rule.clone()));
            v["contour"] = serde_json::json!(t.map(|t| t.contour.clone()));
            v["constraint_date"] = serde_json::json!(t.and_then(|t| t.constraint_date));
            v["deadline"] = serde_json::json!(t.and_then(|t| t.deadline));
            let own = own_calendar.get(&n.pid).copied().unwrap_or(false);
            v["calendar"] = serde_json::json!(if own { "plan+person" } else { "plan" });
            match net.external.get(&n.pid) {
                Some(x) => {
                    v["external"] = serde_json::json!(true);
                    v["plan_pid"] = serde_json::json!(x.plan_pid);
                    v["plan_name"] = serde_json::json!(x.plan_name);
                }
                None => v["external"] = serde_json::json!(false),
            }
            v
        }).collect::<Vec<_>>(),
        // With what is stored, as a form that saves all of it must first show it (AU-162).
        "unscheduled": result.unscheduled.iter().map(|u| {
            let t = by.get(&u.pid);
            serde_json::json!({
                "pid": u.pid, "title": name(u.pid), "reason": u.reason,
                "external": net.external.contains_key(&u.pid),
                "planned_start": t.and_then(|t| t.start_date),
                "duration_days": t.and_then(|t| t.duration_days),
                "duration_optimistic_days": t.and_then(|t| t.duration_optimistic_days),
                "duration_pessimistic_days": t.and_then(|t| t.duration_pessimistic_days),
                "constraint": t.and_then(|t| t.constraint_kind.clone()),
                "constraint_date": t.and_then(|t| t.constraint_date),
                "deadline": t.and_then(|t| t.deadline),
            })
        }).collect::<Vec<_>>(),
        "edges": net.edges.iter().filter(|e| !only_critical || (shown_pids.contains(&e.pred) && shown_pids.contains(&e.succ))).map(|e| serde_json::json!({
            "pid": e.pid, "predecessor_pid": e.pred, "successor_pid": e.succ,
            "kind": e.kind, "lag_days": e.lag,
            "cross_plan": net.external.contains_key(&e.pred) != net.external.contains_key(&e.succ) })).collect::<Vec<_>>(),
        "restricted_edges": net.restricted.iter().map(|r| serde_json::json!({
            "pid": r.edge_pid, "task_pid": r.task_pid, "side": r.side,
            "label": "external dependency (restricted)" })).collect::<Vec<_>>(),
        "external_truncated": net.truncated,
        "hammocks": super::hammock::spans_for(&ctx, plan.pid, Some(&result)).await?,
        "ignored_edges": result.ignored_edges,
        "critical_chains": result.chains,
        "chains_truncated": result.chains_truncated,
        "note": "Float is computed over the plan's tasks and the tasks of other plans they are linked to (cross_plan edges, external nodes, each on its own plan's calendar intersected with this one); a link to a plan you cannot read is left out of the calculation and shown only as a restricted edge, with nothing about the other side. Float is computed over the plan's tasks only, in business days of the plan calendar named above (a task whose assignee has their own calendar or recorded absences runs its work on the days both work). Negative float means a constraint or deadline cannot be met; a hard constraint (mso, mfo) overrides logic, and a node whose pin cannot hold (predecessors or an earlier start push past it, or its assignee cannot finish on an mfo day) is flagged hard_conflict. A task with no duration, or with no start and no scheduled predecessor, is unscheduled; completed tasks are included and carry their status.",
    });
    // Only worth storing when it is not enormous; a failure to store never fails the request.
    if net.rows.len() <= 5_000 {
        let _ = crate::cache::Cache::of(&ctx)
            .insert_with_expiry(&cache_key, &answer, crate::response_cache::TTL)
            .await;
    }
    format::json(answer)
}

/// `PUT …/tasks/{pid}/schedule` body. An absent or `null` field **clears** it.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct ScheduleBody {
    /// New planned start; `None` clears it.
    #[serde(default)]
    start_date: Option<Date>,
    /// New duration in business days; `None` clears it (unknown, not zero).
    #[serde(default)]
    duration_days: Option<i32>,
    /// `snet`, `snlt`, `fnet`, `fnlt`, `mso` or `mfo`; with `constraint_date`.
    #[serde(default)]
    constraint_kind: Option<String>,
    /// Constraint date paired with `constraint_kind`; `None` clears the constraint.
    #[serde(default)]
    constraint_date: Option<Date>,
    /// A soft deadline: late dates only (negative float), never early dates.
    #[serde(default)]
    deadline: Option<Date>,
    /// Required (and audited) when setting a hard constraint.
    #[serde(default)]
    reason: Option<String>,
}

/// Whether the caller may set a **hard** constraint (`mso` / `mfo`), which
/// overrides the schedule's logic. With authentication off there is no caller to
/// refuse (the deployment's posture for every write); with it on, the token needs
/// `access=admin` or `scheduling=hard_constraints`.
pub(crate) fn may_set_hard_constraint(caller: &MaybeAuthUser) -> bool {
    caller.holds_or_open(|c| {
        let has = |key: &str, want: &str| {
            c.attrs
                .get(key)
                .is_some_and(|v| v.iter().any(|a| a == want))
        };
        has("access", "admin") || has("scheduling", "hard_constraints")
    })
}

/// `PUT /api/plans/{pid}/tasks/{t_pid}/schedule` — set a task's planned start
/// and working duration; answers with the task and **what moved** (PJ-8).
#[debug_handler]
#[expect(clippy::too_many_lines)]
async fn set_schedule(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path((pid, t_pid)): Path<(String, String)>,
    Json(b): Json<ScheduleBody>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let t_pid = super::parse_pid(&t_pid)?;
    let mut problems = cpm::schedule_problems(b.start_date, b.duration_days);
    problems.extend(cpm::constraint_problems(
        b.constraint_kind.as_deref(),
        b.constraint_date,
        b.deadline,
    ));
    if !problems.is_empty() {
        return Err(unprocessable(&problems.join("; ")));
    }
    let kind = b.constraint_kind.as_deref().map(str::to_ascii_lowercase);
    let hard = kind
        .as_deref()
        .and_then(cpm::ConstraintKind::parse)
        .is_some_and(cpm::ConstraintKind::is_hard);
    if hard {
        if !may_set_hard_constraint(&caller) {
            return Err(Error::CustomError(
                StatusCode::FORBIDDEN,
                ErrorDetail::new(
                    "forbidden",
                    "a hard constraint (mso, mfo) overrides the schedule's logic and needs access=admin or scheduling=hard_constraints",
                ),
            ));
        }
        if b.reason.as_deref().is_none_or(|r| r.trim().is_empty()) {
            return Err(unprocessable("a hard constraint needs a reason"));
        }
    }
    let analyse = |net: &Network| net.analyze(Options::default().near_critical_days);
    let before = analyse(&load_network(&ctx, plan.pid).await?);
    // The change and its audit row (with the reason) land together or not at all.
    let mut tx = crate::db::begin(&ctx).await?;
    // The same lock a what-if commit holds: a plain edit cannot slip in between its freshness check and its writes.
    super::advisory_lock_on(&mut tx, "sandbox", plan.pid).await?;
    // Read under the row lock: what is recomputed starts from the task as it is when written (AU-27).
    let task: tasks::Model = sqlx::query_as(
        "SELECT * FROM tasks WHERE pid = $1 AND plan_pid = $2 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(t_pid)
    .bind(plan.pid)
    .fetch_optional(tx.conn())
    .await?
    .ok_or(Error::NotFound)?;
    if task.is_hammock {
        return Err(unprocessable(
            "a hammock's span is derived from the tasks it links to: it has no schedule of its own to set",
        ));
    }
    // A task that carries an assignment (units and work) has its third quantity
    // recomputed, per its rule, when its duration changes (PJ-6).
    let assignment = super::assignments::recompute_for_duration(&task, b.duration_days)
        .map_err(|m| unprocessable(&m))?;
    let was = (
        task.start_date,
        task.duration_days,
        task.constraint_kind.clone(),
        task.constraint_date,
        task.deadline,
    );
    // The columns the schedule sets, and the assignment's two when the rule recomputed them.
    let row: tasks::Model = if let Some(r) = &assignment {
        sqlx::query_as(
            "UPDATE tasks
             SET start_date = $1, duration_days = $2, constraint_kind = $3, constraint_date = $4, deadline = $5,
                 units_percent = $6, work_minutes = $7
             WHERE id = $8
             RETURNING *",
        )
        .bind(b.start_date)
        .bind(b.duration_days)
        .bind(kind.clone())
        .bind(b.constraint_date)
        .bind(b.deadline)
        .bind(i32::try_from(r.triple.units_percent).ok())
        .bind(Some(r.triple.work_minutes))
        .bind(task.id)
        .fetch_one(tx.conn())
        .await?
    } else {
        sqlx::query_as(
            "UPDATE tasks
             SET start_date = $1, duration_days = $2, constraint_kind = $3, constraint_date = $4, deadline = $5
             WHERE id = $6
             RETURNING *",
        )
        .bind(b.start_date)
        .bind(b.duration_days)
        .bind(kind.clone())
        .bind(b.constraint_date)
        .bind(b.deadline)
        .bind(task.id)
        .fetch_one(tx.conn())
        .await?
    };
    AuditModel::record_on(
        tx.conn(),
        row.pid,
        "task_schedule_updated",
        caller.actor(),
        Some(serde_json::json!({
            "from": { "start_date": was.0, "duration_days": was.1, "constraint_kind": was.2,
                      "constraint_date": was.3, "deadline": was.4 },
            "to": { "start_date": row.start_date, "duration_days": row.duration_days,
                    "constraint_kind": row.constraint_kind, "constraint_date": row.constraint_date,
                    "deadline": row.deadline },
            "reason": b.reason, "hard": hard,
        })),
    )
    .await?;
    tx.commit().await?;
    let after = analyse(&load_network(&ctx, plan.pid).await?);
    let (moved, note) = match (&before, &after) {
        (Ok(b), Ok(a)) => (Some(cpm::diff(b, a)), None),
        _ => (
            None,
            Some("the network has a cycle, so what moved cannot be computed"),
        ),
    };
    format::json(serde_json::json!({
        "task": { "pid": row.pid, "start_date": row.start_date, "duration_days": row.duration_days,
                  "constraint_kind": row.constraint_kind, "constraint_date": row.constraint_date,
                  "deadline": row.deadline },
        "moved": moved,
        "note": note,
        // Present when the task carries work: what the rule recomputed.
        "assignment": assignment.map(|r| serde_json::json!({
            "derived": r.derived, "exact": r.exact,
            "units_percent": r.triple.units_percent, "work_minutes": r.triple.work_minutes,
            "duration_days": r.triple.duration_days })),
    }))
}

/// The CPM routes.
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/plans/{pid}/cpm", get(plan_cpm))
        .add("/plans/{pid}/tasks/{t_pid}/schedule", put(set_schedule))
}

#[cfg(test)]
mod size_tests {
    use super::{FULL_MAX_TASKS, full_answer_allowed};

    #[test]
    fn a_big_plan_needs_to_ask_for_all_of_it_or_for_the_critical_part() {
        let m = FULL_MAX_TASKS;
        assert!(full_answer_allowed(10, m, false, false));
        assert!(
            full_answer_allowed(m, m, false, false),
            "exactly the size is fine"
        );
        assert!(!full_answer_allowed(m + 1, m, false, false));
        assert!(
            full_answer_allowed(m + 1, m, true, false),
            "asked for it knowingly"
        );
        assert!(
            full_answer_allowed(100_000, m, false, true),
            "the critical part is always allowed"
        );
    }
}
