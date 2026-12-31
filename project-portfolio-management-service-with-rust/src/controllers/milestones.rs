//! Milestones as a concept: a dated promise that can be tied to the schedule.
//! The rules are [`crate::milestones`]; this is the wiring.
//!
//! * `GET /api/milestones` — every milestone across the plans the caller can
//!   read, with derived status, achievement, schedule forecast and slip;
//! * `GET /api/milestones/{pid}` — one, with its linked tasks and slip history;
//! * `PUT …/milestones/{m_pid}/tasks` — the tasks a milestone waits for, and
//!   whether it completes from them (`linked`) or by hand (`manual`);
//! * `PUT …/milestones/{m_pid}/ownership` — accountable owner, role, post
//!   status and authority declaration (OF-6);
//! * `GET /api/milestones/authority-findings` — open milestones where
//!   `authority_held = "no"` (OF-6);
//! * `GET /api/milestones/owner-role-load` — alphabetical, non-ranked count of
//!   open milestones per owner role (OF-6);
//! * `POST …/milestones/{m_pid}/reopen` — reopen a milestone marked done, with a
//!   reason. (Completing and rescheduling stay where they were, in
//!   `visibility.rs`, and now write the completion reason and the slip history.)
//!
//! Schedule, status, slip, authority findings and role load are **derived on read**
//! from the milestone, its linked tasks and the critical-path analysis; the stored
//! facts are the links, ownership/authority fields, manual completion and the
//! append-only reschedule history.

use super::conflict;
use std::collections::{BTreeMap, HashMap, HashSet};

use crate::datetime::Date;
use crate::prelude::*;
use serde::Deserialize;
use uuid::Uuid;

use super::unprocessable_entity as unprocessable;
use crate::auth::MaybeAuthUser;
use crate::milestones::{self as rules, Achieved, Mode, ScheduleState, Slip};
use crate::models::_entities::{milestone_slips, milestones, tasks};
use crate::models::audit_logs::Model as AuditModel;
use crate::models::visibility as vis_models;
use crate::workflow::{Category, work_category};

/// Most tasks one milestone may wait for.
const MAX_LINKS: usize = 100;
/// Most findings listed in one `GET /api/milestones/authority-findings` answer; `truncated` says when there were more.
const MAX_FINDINGS: usize = 500;
/// Default "due soon" window, in calendar days.
const DUE_SOON_DAYS: i64 = 14;
/// Default risk window, in business days between the forecast and the due date.
const AT_RISK_DAYS: i64 = 5;

/// Optional patch field distinguishing omitted (keep existing) from explicit JSON `null` (clear).
#[derive(Debug, Default)]
enum PatchOpt<T> {
    /// Field omitted from JSON: preserve existing stored value.
    #[default]
    Missing,
    /// Explicit JSON `null`: clear stored value to `None`.
    Null,
    /// Explicit non-null value.
    Set(T),
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for PatchOpt<T> {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        Option::<T>::deserialize(deserializer).map(|opt| match opt {
            Some(v) => Self::Set(v),
            None => Self::Null,
        })
    }
}

impl<T: schemars::JsonSchema> schemars::JsonSchema for PatchOpt<T> {
    fn inline_schema() -> bool {
        Option::<T>::inline_schema()
    }

    fn schema_name() -> std::borrow::Cow<'static, str> {
        Option::<T>::schema_name()
    }

    fn json_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        Option::<T>::json_schema(generator)
    }
}

/// The tasks each milestone waits for, as pids.
async fn links_of(ctx: &AppContext, milestone_pids: &[Uuid]) -> Result<HashMap<Uuid, Vec<Uuid>>> {
    let mut out: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    if milestone_pids.is_empty() {
        return Ok(out);
    }
    let rows: Vec<(Uuid, Uuid)> = sqlx::query_as(
        "SELECT milestone_pid, task_pid FROM milestone_tasks WHERE milestone_pid = ANY($1) ORDER BY id",
    )
    .bind(milestone_pids)
    .fetch_all(crate::db::pool(ctx))
    .await?;
    for (milestone_pid, task_pid) in rows {
        out.entry(milestone_pid).or_default().push(task_pid);
    }
    Ok(out)
}

/// Whether each linked task of a milestone is done (a deleted task no longer
/// counts as waited for).
pub(crate) async fn linked_progress(ctx: &AppContext, m: &milestones::Model) -> Result<Vec<bool>> {
    let links = links_of(ctx, &[m.pid]).await?;
    let pids = links.get(&m.pid).cloned().unwrap_or_default();
    if pids.is_empty() {
        return Ok(Vec::new());
    }
    let workflow = super::workflow::in_force(ctx, m.plan_pid, "task").await?;
    let statuses: Vec<String> =
        sqlx::query_scalar("SELECT status FROM tasks WHERE pid = ANY($1) AND deleted_at IS NULL")
            .bind(pids)
            .fetch_all(crate::db::pool(ctx))
            .await?;
    Ok(statuses
        .iter()
        .map(|s| matches!(work_category(&workflow, s), Some(Category::Done)))
        .collect())
}

/// The subset of `rows` (linked milestones) whose every linked task is done: used by the due-date sweep and the list of
/// repeated slips, so that neither chases an achieved milestone. Read at once, and the workflow once for each plan (AU-118).
pub(crate) async fn achieved_by_tasks(
    ctx: &AppContext,
    rows: &[milestones::Model],
) -> Result<HashSet<Uuid>> {
    let linked: Vec<&milestones::Model> = rows
        .iter()
        .filter(|m| m.completion_mode == "linked")
        .collect();
    let pids: Vec<Uuid> = linked.iter().map(|m| m.pid).collect();
    let links = links_of(ctx, &pids).await?;
    if links.is_empty() {
        return Ok(HashSet::new());
    }
    let tasks: Vec<Uuid> = links.values().flatten().copied().collect();
    let statuses: HashMap<Uuid, String> = sqlx::query_as::<_, (Uuid, String)>(
        "SELECT pid, status FROM tasks WHERE pid = ANY($1) AND deleted_at IS NULL",
    )
    .bind(tasks)
    .fetch_all(crate::db::pool(ctx))
    .await?
    .into_iter()
    .collect();
    let mut workflows: HashMap<Uuid, crate::workflow::WorkflowDef> = HashMap::new();
    let mut out = HashSet::new();
    for m in linked {
        let Some(waits_for) = links.get(&m.pid) else {
            continue;
        };
        if let std::collections::hash_map::Entry::Vacant(slot) = workflows.entry(m.plan_pid) {
            slot.insert(super::workflow::in_force(ctx, m.plan_pid, "task").await?);
        }
        let progress: Vec<bool> = waits_for
            .iter()
            .filter_map(|t| statuses.get(t))
            .map(|s| {
                matches!(
                    work_category(&workflows[&m.plan_pid], s),
                    Some(Category::Done)
                )
            })
            .collect();
        if rules::achieved(Mode::Linked, false, &progress) == Achieved::Tasks {
            out.insert(m.pid);
        }
    }
    Ok(out)
}

/// Everything derived for a set of milestones.
pub(crate) struct Derived {
    /// One entry per milestone as (due date, milestone id, JSON view), sorted by due date then id.
    pub(crate) json: Vec<(Date, i64, serde_json::Value)>,
}

/// Classify each milestone (achieved, late, due soon, upcoming), forecast it from its linked tasks, and shape the JSON views. `due_soon` is a calendar-day window and `at_risk` is business days of slack; `with_history` adds the forecast history.
#[expect(clippy::too_many_lines)] // one linear pipeline: load, classify, forecast, shape
pub(crate) async fn derive(
    ctx: &AppContext,
    rows: &[milestones::Model],
    today: Date,
    due_soon: i64,
    at_risk: i64,
    with_history: bool,
) -> Result<Derived> {
    let pids: Vec<Uuid> = rows.iter().map(|m| m.pid).collect();
    let links = links_of(ctx, &pids).await?;
    let mut all_tasks: Vec<Uuid> = links.values().flatten().copied().collect();
    all_tasks.sort();
    all_tasks.dedup();
    let task_rows: HashMap<Uuid, tasks::Model> = if all_tasks.is_empty() {
        HashMap::new()
    } else {
        sqlx::query_as::<_, tasks::Model>(
            "SELECT * FROM tasks WHERE pid = ANY($1) AND deleted_at IS NULL",
        )
        .bind(all_tasks)
        .fetch_all(crate::db::pool(ctx))
        .await?
        .into_iter()
        .map(|t| (t.pid, t))
        .collect()
    };
    let slips: Vec<milestone_slips::Model> = if pids.is_empty() {
        Vec::new()
    } else {
        sqlx::query_as("SELECT * FROM milestone_slips WHERE milestone_pid = ANY($1) ORDER BY id")
            .bind(&pids)
            .fetch_all(crate::db::pool(ctx))
            .await?
    };

    // One workflow and one critical-path analysis per plan that needs them.
    let mut workflows: HashMap<Uuid, crate::workflow::WorkflowDef> = HashMap::new();
    let mut networks: HashMap<Uuid, Option<(super::cpm::Network, crate::cpm::CpmResult)>> =
        HashMap::new();
    let plan_pids: HashSet<Uuid> = rows.iter().map(|m| m.plan_pid).collect();
    for plan in &plan_pids {
        if rows
            .iter()
            .any(|m| m.plan_pid == *plan && links.contains_key(&m.pid))
        {
            workflows.insert(*plan, super::workflow::in_force(ctx, *plan, "task").await?);
        }
    }
    let complete = |plan: Uuid, t: &tasks::Model| {
        workflows
            .get(&plan)
            .is_some_and(|w| matches!(work_category(w, &t.status), Some(Category::Done)))
    };

    let mut out = Vec::with_capacity(rows.len());
    for m in rows {
        let mode = Mode::parse(&m.completion_mode).unwrap_or(Mode::Manual);
        let linked: Vec<&tasks::Model> = links
            .get(&m.pid)
            .map_or_default(|p| p.iter().filter_map(|t| task_rows.get(t)).collect());
        let progress: Vec<bool> = linked.iter().map(|t| complete(m.plan_pid, t)).collect();
        let how = rules::achieved(mode, m.done, &progress);
        let is_achieved = how != Achieved::No;
        let achieved_on = match how {
            Achieved::Tasks => linked
                .iter()
                .filter_map(|t| t.done_at.map(|d| crate::tz::deployment_date(d.to_utc())))
                .max(),
            Achieved::Manual => m.done_at.map(|d| crate::tz::deployment_date(d.to_utc())),
            Achieved::No => None,
        };
        let status = rules::status(is_achieved, m.due, today, due_soon);

        // Forecast from the critical-path analysis of the milestone's plan.
        let open: Vec<&&tasks::Model> =
            linked.iter().filter(|t| !complete(m.plan_pid, t)).collect();
        let mut schedule = serde_json::json!({ "state": null, "forecast": null, "slack_days": null,
            "reason": null, "partial": false, "unforecast_tasks": [] });
        let mut link_view: BTreeMap<Uuid, serde_json::Value> = BTreeMap::new();
        for t in &linked {
            link_view.insert(
                t.pid,
                serde_json::json!({ "task_pid": t.pid, "title": t.title,
                "complete": complete(m.plan_pid, t), "early_finish": null, "total_float": null }),
            );
        }
        if is_achieved {
            schedule["reason"] = serde_json::json!("achieved");
        } else if open.is_empty() {
            schedule["state"] = serde_json::json!(ScheduleState::NoForecast);
            schedule["reason"] = serde_json::json!("no_linked_tasks");
        } else {
            if let std::collections::hash_map::Entry::Vacant(slot) = networks.entry(m.plan_pid) {
                let loaded = match super::cpm::load_network(ctx, m.plan_pid).await {
                    Ok(net) => net.analyze(0).ok().map(|r| (net, r)),
                    Err(_) => None,
                };
                slot.insert(loaded);
            }
            match networks.get(&m.plan_pid).and_then(Option::as_ref) {
                None => {
                    schedule["state"] = serde_json::json!(ScheduleState::NoForecast);
                    schedule["reason"] = serde_json::json!("cycle");
                }
                Some((net, result)) => {
                    let by_pid: HashMap<Uuid, &crate::cpm::NodeResult> =
                        result.nodes.iter().map(|n| (n.pid, n)).collect();
                    let mut finish: Option<Date> = None;
                    let mut unforecast = Vec::new();
                    for t in &open {
                        if let Some(n) = by_pid.get(&t.pid) {
                            finish = finish.max(Some(n.early_finish));
                            if let Some(v) = link_view.get_mut(&t.pid) {
                                v["early_finish"] = serde_json::json!(n.early_finish);
                                v["total_float"] = serde_json::json!(n.total_float);
                            }
                        } else {
                            unforecast.push(t.pid);
                        }
                    }
                    match finish {
                        None => {
                            schedule["state"] = serde_json::json!(ScheduleState::NoForecast);
                            schedule["reason"] = serde_json::json!("no_scheduled_tasks");
                        }
                        Some(f) => {
                            let slack = net.plan_cal.index_of(m.due).unwrap_or(0)
                                - net.plan_cal.index_of(f).unwrap_or(0);
                            schedule["state"] =
                                serde_json::json!(rules::schedule_state(slack, at_risk));
                            schedule["forecast"] = serde_json::json!(f);
                            schedule["slack_days"] = serde_json::json!(slack);
                            schedule["partial"] = serde_json::json!(!unforecast.is_empty());
                        }
                    }
                    schedule["unforecast_tasks"] = serde_json::json!(unforecast);
                }
            }
        }

        let history: Vec<&milestone_slips::Model> =
            slips.iter().filter(|s| s.milestone_pid == m.pid).collect();
        let summary = rules::slip_summary(
            &history
                .iter()
                .map(|s| Slip {
                    from: s.from_due,
                    to: s.to_due,
                })
                .collect::<Vec<_>>(),
            m.due,
        );
        let mut v = serde_json::json!({
            "pid": m.pid,
            "plan_pid": m.plan_pid,
            "name": m.name,
            "kind": m.kind.as_deref().unwrap_or("milestone"),
            "due": m.due,
            "completion_mode": mode,
            "achieved": is_achieved,
            "achieved_by": match how { Achieved::No => None, Achieved::Manual => Some("manual"), Achieved::Tasks => Some("tasks") },
            "achieved_on": achieved_on,
            "done_reason": m.done_reason,
            "status": status,
            "schedule": schedule,
            "linked_tasks": linked.len(),
            "open_tasks": open.len(),
            "links": link_view.into_values().collect::<Vec<_>>(),
            "slip": summary,
            "owner_ref": m.owner_ref,
            "owner_role": m.owner_role,
            "owner_status": m.owner_status,
            "authority_held": m.authority_held,
            "authority_missing": m.authority_missing,
        });
        if with_history {
            v["history"] = serde_json::json!(
                history
                    .iter()
                    .map(|s| serde_json::json!({
                "from": s.from_due, "to": s.to_due, "reason": s.reason, "actor": s.actor,
                "at": s.created_at }))
                    .collect::<Vec<_>>()
            );
        }
        out.push((m.due, m.id, v));
    }
    // Partner sign-off (EX-4): delivered keeps its meaning; met is separate. Only a milestone that requires
    // sign-off carries a `signoff` object.
    let delivered: HashMap<Uuid, Option<Date>> = out
        .iter()
        .filter_map(|(_, _, v)| {
            let pid = Uuid::parse_str(v["pid"].as_str()?).ok()?;
            let on = v["achieved_on"]
                .as_str()
                .and_then(|s| s.parse().ok())
                .or_else(|| {
                    v["achieved"]
                        .as_bool()
                        .filter(|a| *a)
                        .and(v["due"].as_str().and_then(|s| s.parse().ok()))
                });
            Some((pid, on))
        })
        .collect();
    let assessed = super::milestone_signoffs::assessments(ctx, &delivered).await?;
    for (_, _, v) in &mut out {
        if let Some(a) = v["pid"]
            .as_str()
            .and_then(|s| Uuid::parse_str(s).ok())
            .and_then(|p| assessed.get(&p))
        {
            v["signoff"] = super::milestone_signoffs::assessment_json(a);
        }
    }
    out.sort_by_key(|(due, id, _)| (*due, *id));
    Ok(Derived { json: out })
}

/// Query parameters for listing milestones.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct ListParams {
    /// Only this plan's milestones.
    #[serde(default)]
    plan: Option<Uuid>,
    /// `achieved`, `late`, `due_soon` or `upcoming`.
    #[serde(default)]
    status: Option<String>,
    /// A milestone kind.
    #[serde(default)]
    kind: Option<String>,
    /// Due on or after.
    #[serde(default)]
    from: Option<Date>,
    /// Due on or before.
    #[serde(default)]
    to: Option<Date>,
    /// "Due soon" window in calendar days (default 14).
    #[serde(default)]
    due_soon_days: Option<i64>,
    /// Business days of slack under which a forecast is at risk (default 5).
    #[serde(default)]
    at_risk_days: Option<i64>,
    /// The date "today" means (default today).
    #[serde(default)]
    as_of: Option<Date>,
}

/// Validate an optional day-count window (0 to 3650), applying the default when absent; 422 when out of range.
fn window(v: Option<i64>, default: i64, name: &str) -> Result<i64> {
    let v = v.unwrap_or(default);
    if (0..=3650).contains(&v) {
        Ok(v)
    } else {
        Err(unprocessable(&format!("{name} must be 0 to 3650")))
    }
}

/// `GET /api/milestones` — the portfolio view.
#[debug_handler]
async fn list(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Query(q): Query<ListParams>,
) -> Result<Response> {
    let due_soon = window(q.due_soon_days, DUE_SOON_DAYS, "due_soon_days")?;
    let at_risk = window(q.at_risk_days, AT_RISK_DAYS, "at_risk_days")?;
    let wanted = match q.status.as_deref() {
        None => None,
        Some(s @ ("achieved" | "late" | "due_soon" | "upcoming")) => Some(s),
        Some(_) => {
            return Err(unprocessable(
                "status must be achieved, late, due_soon or upcoming",
            ));
        }
    };
    if let (Some(a), Some(b)) = (q.from, q.to)
        && b < a
    {
        return Err(unprocessable("to is before from"));
    }
    let today = q.as_of.unwrap_or_else(crate::tz::deployment_today);
    let mut rows: Vec<milestones::Model> = sqlx::query_as(
        "SELECT * FROM milestones
         WHERE deleted_at IS NULL
           AND ($1::uuid IS NULL OR plan_pid = $1)
           AND ($2::text IS NULL OR kind = $2)
           AND ($3::date IS NULL OR due >= $3)
           AND ($4::date IS NULL OR due <= $4)
         ORDER BY due",
    )
    .bind(q.plan)
    .bind(q.kind.as_deref())
    .bind(q.from)
    .bind(q.to)
    .fetch_all(crate::db::pool(&ctx))
    .await?;
    // Plans the caller cannot read are left out without a trace.
    let mut plans: Vec<Uuid> = rows.iter().map(|m| m.plan_pid).collect();
    plans.sort();
    plans.dedup();
    let readable = super::plan_access::readable_plans(&ctx, &caller, &plans).await;
    rows.retain(|m| readable.contains(&m.plan_pid));

    let derived = derive(&ctx, &rows, today, due_soon, at_risk, false).await?;
    let mut by_status: BTreeMap<&str, usize> = [
        ("achieved", 0),
        ("late", 0),
        ("due_soon", 0),
        ("upcoming", 0),
    ]
    .into_iter()
    .collect();
    let mut by_state: BTreeMap<String, usize> = BTreeMap::new();
    let mut shown = Vec::new();
    for (_, _, v) in derived.json {
        let s = v["status"].as_str().unwrap_or("upcoming").to_string();
        if let Some(c) = by_status.get_mut(s.as_str()) {
            *c += 1;
        }
        if let Some(state) = v["schedule"]["state"].as_str() {
            *by_state.entry(state.to_string()).or_default() += 1;
        }
        if wanted.is_none_or(|w| w == s) {
            shown.push(v);
        }
    }
    format::json(serde_json::json!({
        "as_of": today,
        "due_soon_days": due_soon,
        "at_risk_days": at_risk,
        "milestones": shown,
        "summary": { "by_status": by_status, "by_schedule_state": by_state },
        "note": "Status is against the calendar: achieved, late (past due and not achieved), due_soon (within due_soon_days) or upcoming. A linked milestone is achieved when every task it waits for is done; a manual one when marked. schedule.state comes from the critical-path forecast of the tasks still open: forecast_late when they finish after the due date, at_risk when they finish within at_risk_days business days before it, on_track otherwise; a milestone with nothing to forecast from is no_forecast with a reason, never on_track. slip reads the append-only reschedule history. The summary counts every milestone visible to the caller, whatever the status filter.",
    }))
}

/// `GET /api/milestones/{pid}` — one milestone, its linked tasks and its slip history.
#[debug_handler]
async fn get_one(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
) -> Result<Response> {
    let pid = super::parse_pid(&pid)?;
    let m = vis_models::find_milestone(&ctx, pid).await?;
    let readable = super::plan_access::readable_plans(&ctx, &caller, &[m.plan_pid]).await;
    if !readable.contains(&m.plan_pid) {
        return Err(Error::NotFound);
    }
    let today = crate::tz::deployment_today();
    let derived = derive(&ctx, &[m], today, DUE_SOON_DAYS, AT_RISK_DAYS, true).await?;
    let (_, _, v) = derived.json.into_iter().next().ok_or(Error::NotFound)?;
    format::json(v)
}

/// `PUT …/milestones/{m_pid}/tasks` body.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct LinksBody {
    /// The tasks the milestone waits for (replaces the set).
    task_pids: Vec<Uuid>,
    /// `manual` or `linked`; by default `linked` when there are tasks, else `manual`.
    #[serde(default)]
    completion_mode: Option<String>,
}

/// `PUT /api/plans/{pid}/milestones/{m_pid}/tasks` — set the tasks a milestone
/// waits for, and whether it is completed from them.
#[debug_handler]
async fn set_links(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path((pid, m_pid)): Path<(String, String)>,
    Json(b): Json<LinksBody>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let m_pid = super::parse_pid(&m_pid)?;
    let m = vis_models::find_milestone(&ctx, m_pid).await?;
    if m.plan_pid != plan.pid {
        return Err(Error::NotFound);
    }
    let mut seen = HashSet::new();
    if !b.task_pids.iter().all(|t| seen.insert(*t)) {
        return Err(unprocessable("a task may appear once"));
    }
    if b.task_pids.len() > MAX_LINKS {
        return Err(unprocessable(&format!("at most {MAX_LINKS} tasks")));
    }
    let mode = match b.completion_mode.as_deref() {
        None if b.task_pids.is_empty() => Mode::Manual,
        None => Mode::Linked,
        Some(s) => Mode::parse(s)
            .ok_or_else(|| unprocessable("completion_mode must be manual or linked"))?,
    };
    if mode == Mode::Linked && b.task_pids.is_empty() {
        return Err(unprocessable(
            "a linked milestone must wait for at least one task",
        ));
    }
    if !b.task_pids.is_empty() {
        let found = sqlx::query_scalar::<_, Uuid>(
            "SELECT pid FROM tasks WHERE pid = ANY($1) AND plan_pid = $2 AND deleted_at IS NULL",
        )
        .bind(&b.task_pids)
        .bind(plan.pid)
        .fetch_all(crate::db::pool(&ctx))
        .await?
        .len();
        if found != b.task_pids.len() {
            return Err(unprocessable(
                "every task must be a live task of this milestone's plan",
            ));
        }
    }
    let was = links_of(&ctx, &[m.pid])
        .await?
        .remove(&m.pid)
        .unwrap_or_default();
    let was_mode = m.completion_mode.clone();
    let mut tx = crate::db::begin(&ctx).await?;
    sqlx::query("DELETE FROM milestone_tasks WHERE milestone_pid = $1")
        .bind(m.pid)
        .execute(tx.conn())
        .await?;
    for t in &b.task_pids {
        sqlx::query(
            "INSERT INTO milestone_tasks (pid, milestone_pid, task_pid) VALUES ($1, $2, $3) RETURNING id",
        )
        .bind(Uuid::new_v4())
        .bind(m.pid)
        .bind(t)
        .fetch_one(tx.conn())
        .await?;
    }
    sqlx::query("UPDATE milestones SET completion_mode = $1 WHERE id = $2 RETURNING id")
        .bind(match mode {
            Mode::Manual => "manual",
            Mode::Linked => "linked",
        })
        .bind(m.id)
        .fetch_one(tx.conn())
        .await?;
    AuditModel::record_on(
        tx.conn(),
        m.pid,
        "milestone_links_set",
        caller.actor(),
        Some(
            serde_json::json!({ "from": { "tasks": was, "mode": was_mode },
            "to": { "tasks": b.task_pids, "mode": mode } }),
        ),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;

    format::json(
        serde_json::json!({ "pid": m.pid, "completion_mode": mode, "task_pids": b.task_pids }),
    )
}

/// `POST …/milestones/{m_pid}/reopen` body.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct ReopenBody {
    /// Why it is being reopened (required).
    reason: String,
}

/// `POST /api/plans/{pid}/milestones/{m_pid}/reopen` — undo a manual completion.
/// A reason is required and audited. A milestone achieved only because its linked
/// tasks are done cannot be reopened here: reopen a task.
#[debug_handler]
async fn reopen(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path((pid, m_pid)): Path<(String, String)>,
    Json(b): Json<ReopenBody>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let m_pid = super::parse_pid(&m_pid)?;
    let m = vis_models::find_milestone(&ctx, m_pid).await?;
    if m.plan_pid != plan.pid {
        return Err(Error::NotFound);
    }
    let reason = b.reason.trim();
    if reason.is_empty() || reason.chars().count() > 500 {
        return Err(unprocessable("a reason is required (up to 500 characters)"));
    }
    let progress = linked_progress(&ctx, &m).await?;
    let mode = Mode::parse(&m.completion_mode).unwrap_or(Mode::Manual);
    if !m.done {
        return Err(conflict(
            if rules::achieved(mode, false, &progress) == Achieved::Tasks {
                "this milestone is achieved because its linked tasks are done; reopen a task instead"
            } else {
                "this milestone is not marked done"
            },
        ));
    }
    let was = (m.done_at, m.done_reason.clone());
    let row_pid = m.pid;
    let mut tx = crate::db::begin(&ctx).await?;
    let row: milestones::Model = sqlx::query_as(
        "UPDATE milestones SET done = FALSE, done_at = NULL, done_reason = NULL WHERE id = $1 RETURNING *",
    )
    .bind(m.id)
    .fetch_one(tx.conn())
    .await?;
    AuditModel::record_on(
        tx.conn(),
        row_pid,
        "milestone_reopened",
        caller.actor(),
        Some(serde_json::json!({ "reason": reason, "was_done_at": was.0, "was_reason": was.1 })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    let still = rules::achieved(mode, false, &progress) == Achieved::Tasks;
    format::json(serde_json::json!({ "pid": row.pid, "done": row.done, "achieved": still }))
}

/// `PUT /api/plans/{pid}/milestones/{m_pid}/ownership` body (OF-6).
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct OwnershipBody {
    /// Accountable owner (`person:` / `worker:` URN); omit to keep, `null` to clear.
    #[serde(default)]
    owner_ref: PatchOpt<String>,
    /// Owner role label for non-ranked role load views; omit to keep, `null` to clear.
    #[serde(default)]
    owner_role: PatchOpt<String>,
    /// Owner post state: `confirmed`, `interim`, or `vacant`; omit to keep (`null` refused).
    #[serde(default)]
    owner_status: PatchOpt<String>,
    /// Owner's authority declaration: `yes`, `in_part`, `no`, or `not_asked`; omit to keep (`null` refused).
    #[serde(default)]
    authority_held: PatchOpt<String>,
    /// What authority is missing (required for `no`, optional for `in_part`, refused for `yes`/`not_asked`).
    /// Omit to keep (automatically cleared when `authority_held` changes to `yes` or `not_asked`), `null` to clear.
    #[serde(default)]
    authority_missing: PatchOpt<String>,
}

/// JSON snapshot of a milestone's ownership fields for auditing and responses.
fn ownership_snapshot(m: &milestones::Model) -> serde_json::Value {
    serde_json::json!({
        "owner_ref": m.owner_ref,
        "owner_role": m.owner_role,
        "owner_status": m.owner_status,
        "authority_held": m.authority_held,
        "authority_missing": m.authority_missing,
    })
}

/// Resolve and validate an `OwnershipBody` against a locked milestone row.
fn resolve_ownership(
    m: &milestones::Model,
    b: OwnershipBody,
) -> Result<(Option<String>, rules::ValidatedOwnership)> {
    let next_owner_ref = match b.owner_ref {
        PatchOpt::Missing => m.owner_ref.clone(),
        PatchOpt::Null => None,
        PatchOpt::Set(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty()
                || trimmed.chars().count() > 200
                || !super::governance::valid_ref(trimmed, &["person", "worker"])
            {
                return Err(unprocessable(
                    "owner_ref must be a person:/worker: URN (at most 200 characters)",
                ));
            }
            Some(trimmed.to_string())
        }
    };
    let next_role_raw: Option<String> = match b.owner_role {
        PatchOpt::Missing => m.owner_role.clone(),
        PatchOpt::Null => None,
        PatchOpt::Set(s) => Some(s),
    };
    let next_status: String = match b.owner_status {
        PatchOpt::Missing => m.owner_status.clone(),
        PatchOpt::Null => return Err(unprocessable("owner_status cannot be null")),
        PatchOpt::Set(s) => s,
    };
    let next_authority: String = match b.authority_held {
        PatchOpt::Missing => m.authority_held.clone(),
        PatchOpt::Null => return Err(unprocessable("authority_held cannot be null")),
        PatchOpt::Set(s) => s,
    };
    let next_missing_raw: Option<String> = match b.authority_missing {
        PatchOpt::Missing => {
            if matches!(next_authority.as_str(), "yes" | "not_asked") {
                None
            } else {
                m.authority_missing.clone()
            }
        }
        PatchOpt::Null => None,
        PatchOpt::Set(s) => Some(s),
    };
    let validated = rules::validate_ownership(
        next_role_raw.as_deref(),
        &next_status,
        &next_authority,
        next_missing_raw.as_deref(),
    )
    .map_err(|msg| unprocessable(&msg))?;
    Ok((next_owner_ref, validated))
}

/// `PUT /api/plans/{pid}/milestones/{m_pid}/ownership` — set or update a milestone's accountable owner,
/// role, post status, and authority declaration (OF-6). Locks the milestone row `FOR UPDATE` inside
/// the transaction and audits `from` and `to`.
#[debug_handler]
async fn set_ownership(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path((pid, m_pid)): Path<(String, String)>,
    Json(b): Json<OwnershipBody>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let m_pid = super::parse_pid(&m_pid)?;
    let mut tx = crate::db::begin(&ctx).await?;
    let m: milestones::Model = sqlx::query_as(
        "SELECT * FROM milestones
         WHERE pid = $1 AND plan_pid = $2 AND deleted_at IS NULL
         FOR UPDATE",
    )
    .bind(m_pid)
    .bind(plan.pid)
    .fetch_optional(tx.conn())
    .await?
    .ok_or(Error::NotFound)?;

    let (next_owner_ref, validated) = resolve_ownership(&m, b)?;
    let from_snapshot = ownership_snapshot(&m);
    let row: milestones::Model = sqlx::query_as(
        "UPDATE milestones
         SET owner_ref = $1,
             owner_role = $2,
             owner_status = $3,
             authority_held = $4,
             authority_missing = $5,
             updated_at = now()
         WHERE id = $6
         RETURNING *",
    )
    .bind(next_owner_ref.as_deref())
    .bind(validated.owner_role.as_deref())
    .bind(validated.owner_status)
    .bind(validated.authority_held)
    .bind(validated.authority_missing.as_deref())
    .bind(m.id)
    .fetch_one(tx.conn())
    .await?;
    AuditModel::record_on(
        tx.conn(),
        row.pid,
        "milestone_ownership_updated",
        caller.actor(),
        Some(serde_json::json!({ "from": from_snapshot, "to": ownership_snapshot(&row) })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;

    format::json(serde_json::json!({
        "pid": row.pid,
        "plan_pid": row.plan_pid,
        "owner_ref": row.owner_ref,
        "owner_role": row.owner_role,
        "owner_status": row.owner_status,
        "authority_held": row.authority_held,
        "authority_missing": row.authority_missing,
    }))
}

/// Optional plan filter for portfolio milestone ownership reads (OF-6).
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct OwnershipQuery {
    /// Only this plan's milestones.
    #[serde(default)]
    plan: Option<Uuid>,
}

/// Load open (not achieved, non-deleted) milestones on live plans the caller can read.
async fn open_readable_milestones(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
    plan: Option<Uuid>,
) -> Result<Vec<milestones::Model>> {
    let mut rows: Vec<milestones::Model> = sqlx::query_as(
        "SELECT m.* FROM milestones m
         WHERE m.deleted_at IS NULL
           AND NOT m.done
           AND ($1::uuid IS NULL OR m.plan_pid = $1)
           AND EXISTS (SELECT 1 FROM plans p WHERE p.pid = m.plan_pid AND p.deleted_at IS NULL)
         ORDER BY m.due, m.id",
    )
    .bind(plan)
    .fetch_all(crate::db::pool(ctx))
    .await?;
    let mut plans: Vec<Uuid> = rows.iter().map(|m| m.plan_pid).collect();
    plans.sort();
    plans.dedup();
    let readable = super::plan_access::readable_plans(ctx, caller, &plans).await;
    rows.retain(|m| readable.contains(&m.plan_pid));
    let achieved = achieved_by_tasks(ctx, &rows).await?;
    rows.retain(|m| !achieved.contains(&m.pid));
    Ok(rows)
}

/// `GET /api/milestones/authority-findings` — open milestones where the accountable owner declared
/// `authority_held = "no"` (OF-6). A finding for whoever set the work, never for the owner (OF-P4).
#[debug_handler]
async fn authority_findings(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Query(q): Query<OwnershipQuery>,
) -> Result<Response> {
    let rows = open_readable_milestones(&ctx, &caller, q.plan).await?;
    let today = crate::tz::deployment_today();
    let mut yes_count = 0usize;
    let mut in_part_count = 0usize;
    let mut findings_count = 0usize;
    let mut not_asked_count = 0usize;
    let mut confirmed_count = 0usize;
    let mut interim_count = 0usize;
    let mut vacant_count = 0usize;
    let mut findings = Vec::new();
    for m in &rows {
        match m.authority_held.as_str() {
            "yes" => yes_count += 1,
            "in_part" => in_part_count += 1,
            "no" => findings_count += 1,
            _ => not_asked_count += 1,
        }
        match m.owner_status.as_str() {
            "interim" => interim_count += 1,
            "vacant" => vacant_count += 1,
            _ => confirmed_count += 1,
        }
        if rules::is_authority_finding(false, &m.authority_held) {
            findings.push(serde_json::json!({
                "pid": m.pid,
                "plan_pid": m.plan_pid,
                "name": m.name,
                "kind": m.kind.as_deref().unwrap_or("milestone"),
                "due": m.due,
                "owner_role": m.owner_role,
                "owner_status": m.owner_status,
                "authority_held": m.authority_held,
                "authority_missing": m.authority_missing,
            }));
        }
    }
    let truncated = super::cut(&mut findings, MAX_FINDINGS);
    format::json(serde_json::json!({
        "as_of": today,
        "rule": {
            "finding_when": "milestone is open (not achieved) and authority_held == \"no\"",
            "addressed_to": "whoever_set_the_work",
            "order": "due_date_ascending",
        },
        "counts": {
            "open_milestones": rows.len(),
            "findings": findings_count,
            "in_part": in_part_count,
            "yes": yes_count,
            "not_asked": not_asked_count,
            "by_owner_status": {
                "confirmed": confirmed_count,
                "interim": interim_count,
                "vacant": vacant_count,
            },
        },
        "findings": findings,
        "truncated": truncated,
        "note": "An authority_held value of \"no\" on an open milestone is a finding for whoever set the work, not for the owner (OF-6). Milestones whose owner has not been asked are counted separately as not_asked, never as yes or zero (OF-P2). No person identifier is included (OF-P4). Ordered by due date; at most 500 findings are listed (truncated says when there were more).",
    }))
}

/// Counts of open milestones for one owner role (OF-6).
#[derive(Default)]
struct RoleCounts {
    open_milestones: usize,
    confirmed: usize,
    interim: usize,
    vacant: usize,
    yes: usize,
    in_part: usize,
    no: usize,
    not_asked: usize,
}

/// `GET /api/milestones/owner-role-load` — open milestones grouped by `owner_role`, sorted
/// alphabetically by role name (never ranked; OF-6, OF-P4).
#[debug_handler]
async fn owner_role_load(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Query(q): Query<OwnershipQuery>,
) -> Result<Response> {
    let rows = open_readable_milestones(&ctx, &caller, q.plan).await?;
    let today = crate::tz::deployment_today();
    let mut by_role: BTreeMap<String, RoleCounts> = BTreeMap::new();
    let mut without_owner_role = 0usize;
    for m in &rows {
        let Some(role) = m.owner_role.as_deref() else {
            without_owner_role += 1;
            continue;
        };
        let entry = by_role.entry(role.to_string()).or_default();
        entry.open_milestones += 1;
        match m.owner_status.as_str() {
            "interim" => entry.interim += 1,
            "vacant" => entry.vacant += 1,
            _ => entry.confirmed += 1,
        }
        match m.authority_held.as_str() {
            "yes" => entry.yes += 1,
            "in_part" => entry.in_part += 1,
            "no" => entry.no += 1,
            _ => entry.not_asked += 1,
        }
    }
    let mut role_entries: Vec<(String, RoleCounts)> = by_role.into_iter().collect();
    role_entries.sort_by(|(a, _), (b, _)| {
        a.to_lowercase()
            .cmp(&b.to_lowercase())
            .then_with(|| a.cmp(b))
    });
    let roles: Vec<serde_json::Value> = role_entries
        .into_iter()
        .map(|(role, c)| {
            serde_json::json!({
                "owner_role": role,
                "open_milestones": c.open_milestones,
                "by_owner_status": {
                    "confirmed": c.confirmed,
                    "interim": c.interim,
                    "vacant": c.vacant,
                },
                "by_authority": {
                    "yes": c.yes,
                    "in_part": c.in_part,
                    "no": c.no,
                    "not_asked": c.not_asked,
                },
            })
        })
        .collect();
    format::json(serde_json::json!({
        "as_of": today,
        "rule": {
            "scope": "open (not achieved) milestones on live plans the caller can read",
            "order": "alphabetical_by_owner_role",
            "ranked": false,
        },
        "total_open_milestones": rows.len(),
        "without_owner_role": without_owner_role,
        "recommendations_included": false,
        "roles": roles,
        "note": "Counts open milestones per owner role in alphabetical order, never ranked and never broken down by person (OF-6, OF-P4). Milestones without an owner_role are counted separately in without_owner_role (OF-P2). Recommendations are not yet included because OF-1 is not built. Vacancy and interim cover are stored as states without names; workforce-service bridge sync is not yet wired.",
    }))
}

/// The milestone routes.
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/milestones", get(list))
        .add("/milestones/authority-findings", get(authority_findings))
        .add("/milestones/owner-role-load", get(owner_role_load))
        .add("/milestones/{pid}", get(get_one))
        .add("/plans/{pid}/milestones/{m_pid}/tasks", put(set_links))
        .add(
            "/plans/{pid}/milestones/{m_pid}/ownership",
            put(set_ownership),
        )
        .add("/plans/{pid}/milestones/{m_pid}/reopen", post(reopen))
}
