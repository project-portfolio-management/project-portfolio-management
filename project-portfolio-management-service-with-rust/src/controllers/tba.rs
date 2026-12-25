//! **Time-based analysis** (TBA) — the read surface over [`crate::tba`].
//!
//! There is deliberately **no recording endpoint**: transitions are
//! written by the existing task-create and board-move calls, so the
//! measurement is a by-product of the work rather than another thing to
//! keep up to date. A method that asks engineers to log hours gets
//! logged hours, not true ones.
//!
//! Every figure is derived on read — there is no stored
//! `flow_efficiency` column, so appending a transition corrects the
//! analysis rather than leaving a stale number behind.
//!
//! See `spec/time-based-analysis.md` §10. Nothing here is per-person
//! (§12.4): handoff counts describe an item's journey, and there is no
//! per-assignee cycle time by design.

use crate::prelude::*;
use uuid::Uuid;

use super::find_live_task as find_task;
use crate::models::_entities::{plans, task_transitions, tasks};
use crate::tba;

/// The flow classes in force for one plan.
///
/// Precedence: an explicit `PROJECT_PORTFOLIO_MANAGEMENT_FLOW_CLASSES`
/// override wins outright; otherwise the plan's **workflow** supplies
/// the classes its own vocabulary implies
/// (`crate::workflow::default_flow_classes`), falling back to the
/// built-in map.
///
/// Without this, a board that renamed `in_progress` to `hacking` would
/// report **no value-adding time at all** — the classes are keyed on
/// status names, and a custom vocabulary matches none of the built-in
/// keys. A silently empty figure is worse than a missing one.
async fn classes_for(
    ctx: &AppContext,
    plan_pid: Uuid,
) -> std::collections::BTreeMap<String, String> {
    if let Some(override_map) = tba::parse_classes(
        std::env::var("PROJECT_PORTFOLIO_MANAGEMENT_FLOW_CLASSES")
            .ok()
            .as_deref(),
    ) {
        return override_map;
    }
    match super::workflow::in_force(ctx, plan_pid, "task").await {
        Ok(def) => {
            // Derivation fills the gaps; the **disclosed default map
            // still wins for any status it names**. Otherwise adopting
            // this would silently reclassify existing boards: the
            // built-in `in_review` is *necessary* non-value-adding,
            // while a four-category derivation can only call it
            // `active` and therefore value-adding. That would have
            // raised every untouched board's flow efficiency for no
            // reason anyone asked for — a measurement changing because
            // of an unrelated feature.
            let mut classes = crate::workflow::default_flow_classes(&def);
            classes.extend(tba::default_classes());
            classes
        }
        // A resolution failure falls back to the disclosed default
        // rather than failing the read: an analysis with the built-in
        // classification is still an analysis.
        Err(_) => tba::default_classes(),
    }
}

/// Plan reads are capped so an unbounded board cannot become an
/// unbounded query (spec §11): so many unfinished tasks, and so many finished ones.
const MAX_TASKS: i64 = 1000;

/// Per-task transition cap, for the same reason.
const MAX_TRANSITIONS: usize = 5000;

/// The flow-analysis window default (spec §9).
const DEFAULT_WINDOW_DAYS: i64 = 90;

/// The service-level-expectation percentile default (spec §7.3).
const DEFAULT_SLE_PERCENTILE: f64 = 0.85;

/// `422` with a reason.
fn refuse(reason: &str) -> Error {
    Error::CustomError(
        axum::http::StatusCode::UNPROCESSABLE_ENTITY,
        axa::error::ErrorDetail::new("unprocessable_entity", reason),
    )
}

/// The task's clock: created and (first) finished.
fn clock_of(task: &tasks::Model) -> tba::TaskClock {
    tba::TaskClock {
        created_ms: task.created_at.timestamp_millis(),
        done_ms: task.done_at.map(|at| at.timestamp_millis()),
    }
}

/// A `{pid, title, status}` reference for a task.
fn task_ref(task: &tasks::Model) -> serde_json::Value {
    serde_json::json!({
        "pid": task.pid,
        "title": task.title,
        "status": task.status,
        "assignee_ref": task.assignee_ref,
    })
}

/// A plan's tasks as read, and how many there are.
pub(crate) struct Board {
    /// The tasks read, oldest first; at most [`MAX_TASKS`] unfinished and as many finished.
    pub(crate) tasks: Vec<tasks::Model>,
    /// Every transition of those tasks, oldest first.
    pub(crate) transitions: Vec<task_transitions::Model>,
    /// The plan's live tasks, read or not.
    live: i64,
}

impl Board {
    /// Whether the plan has more tasks than were read.
    pub(crate) fn truncated(&self) -> bool {
        i64::try_from(self.tasks.len()).is_ok_and(|read| read < self.live)
    }

    /// What every answer made from this board says of it (AU-172).
    fn said(&self) -> serde_json::Value {
        serde_json::json!({
            "tasks": self.live,
            "tasks_read": self.tasks.len(),
            "truncated": self.truncated(),
        })
    }
}

/// One task with the count of all the tasks its query matched.
#[derive(sqlx::FromRow)]
struct CountedTask {
    #[sqlx(flatten)]
    task: tasks::Model,
    live: i64,
}

/// Load one plan's live tasks (capped) plus every transition belonging
/// to them, in bounded queries — no N+1 (spec §13). A plan past the cap has a limit for its unfinished tasks (the oldest
/// are kept) and one for its finished tasks (the last finished are kept), so that neither uses up the other's (AU-172).
pub(crate) async fn load_board(
    ctx: &AppContext,
    plan_pid: Uuid,
    sprint: Option<Uuid>,
) -> Result<Board> {
    // The window counts every match, before the limit.
    let mut counted: Vec<CountedTask> = sqlx::query_as(
        "SELECT t.*, count(*) OVER () AS live FROM tasks t
         WHERE t.plan_pid = $1 AND t.deleted_at IS NULL AND ($2::uuid IS NULL OR t.sprint_pid = $2)
         ORDER BY t.id LIMIT $3",
    )
    .bind(plan_pid)
    .bind(sprint)
    .bind(MAX_TASKS)
    .fetch_all(crate::db::pool(ctx))
    .await?;
    let live = counted.first().map_or(0, |c| c.live);
    if live > MAX_TASKS {
        // Told apart by what the state means: a reopened task keeps its `done_at` and is unfinished.
        let workflow = super::workflow::in_force(ctx, plan_pid, "task").await?;
        counted = sqlx::query_as(
            "SELECT ranked.*, $5::bigint AS live FROM (
                 SELECT t.*, row_number() OVER (
                     PARTITION BY t.status = ANY($3)
                     ORDER BY CASE WHEN t.status = ANY($3) THEN t.done_at END DESC NULLS LAST, t.id
                 ) AS place
                 FROM tasks t
                 WHERE t.plan_pid = $1 AND t.deleted_at IS NULL AND ($2::uuid IS NULL OR t.sprint_pid = $2)
             ) ranked WHERE ranked.place <= $4",
        )
        .bind(plan_pid)
        .bind(sprint)
        .bind(crate::workflow::done_states(&workflow))
        .bind(MAX_TASKS)
        .bind(live)
        .fetch_all(crate::db::pool(ctx))
        .await?;
    }
    let mut tasks: Vec<tasks::Model> = counted.into_iter().map(|c| c.task).collect();
    tasks.sort_by_key(|t| t.id);
    let transitions: Vec<task_transitions::Model> = if tasks.is_empty() {
        Vec::new()
    } else {
        let pids: Vec<Uuid> = tasks.iter().map(|t| t.pid).collect();
        sqlx::query_as(r#"SELECT * FROM task_transitions WHERE task_pid = ANY($1) ORDER BY "at""#)
            .bind(&pids)
            .fetch_all(crate::db::pool(ctx))
            .await?
    };
    Ok(Board {
        tasks,
        transitions,
        live,
    })
}

/// Analyse every task of a board, pairing each with its analysis.
pub(crate) fn analyze_board(
    tasks_rows: &[tasks::Model],
    transitions: &[task_transitions::Model],
    classes: &std::collections::BTreeMap<String, String>,
    as_of_ms: i64,
) -> Result<Vec<(tasks::Model, tba::TaskAnalysis)>> {
    let mut per_task: std::collections::HashMap<Uuid, Vec<tba::Transition>> =
        std::collections::HashMap::new();
    for row in transitions {
        per_task
            .entry(row.task_pid)
            .or_default()
            .push(tba::to_transition(row));
    }
    tasks_rows
        .iter()
        .map(|task| {
            let empty: Vec<tba::Transition> = Vec::new();
            let its = per_task.get(&task.pid).unwrap_or(&empty);
            tba::check_times(its, clock_of(task), as_of_ms)
                .map_err(|reason| Error::Message(reason.to_string()))?;
            let analysis = tba::analyze(its, clock_of(task), classes, as_of_ms);
            Ok((task.clone(), analysis))
        })
        .collect()
}

/// One task's transitions, oldest first, capped at [`MAX_TRANSITIONS`], and whether there are more.
async fn task_transitions_of(
    ctx: &AppContext,
    task_pid: Uuid,
) -> Result<(Vec<task_transitions::Model>, bool)> {
    let mut rows = sqlx::query_as(
        r#"SELECT * FROM task_transitions WHERE task_pid = $1 ORDER BY "at", id LIMIT $2"#,
    )
    .bind(task_pid)
    .bind(super::one_more(MAX_TRANSITIONS))
    .fetch_all(crate::db::pool(ctx))
    .await?;
    let truncated = super::cut(&mut rows, MAX_TRANSITIONS);
    Ok((rows, truncated))
}

/// The classification map, echoed on every response so a figure can
/// never be compared across two deployments without the difference
/// being visible (spec §5.3).
fn classes_note(classes: &std::collections::BTreeMap<String, String>) -> serde_json::Value {
    serde_json::json!({
        "classes": classes,
        "overridden": *classes != tba::default_classes(),
        "source": "PROJECT_PORTFOLIO_MANAGEMENT_FLOW_CLASSES, else the disclosed default",
    })
}

/// `GET /api/plans/{pid}/tasks/{t_pid}/transitions` — the append-only
/// log for one task.
///
/// Read-only by design: there is no edit or delete route, because an
/// editable flow log measures whatever the editor wanted (spec §5.1
/// invariant 2). Correcting history means moving the card, which is
/// itself recorded.
#[debug_handler]
async fn list_transitions(
    State(ctx): State<AppContext>,
    Path((pid, t_pid)): Path<(String, String)>,
) -> Result<Response> {
    let item = super::governance::find_item(&ctx, &pid).await?;
    let task = find_task(&ctx, item.pid, &t_pid).await?;
    let (rows, truncated) = task_transitions_of(&ctx, task.pid).await?;
    format::json(serde_json::json!({
        "task": task_ref(&task),
        "note": "append-only; there is no edit or delete. `backfilled` marks a \
                 transition synthesized by the migration rather than observed",
        "transitions": rows,
        "truncated": truncated,
    }))
}

/// `GET /api/plans/{pid}/tasks/{t_pid}/time-analysis` — the per-task
/// analysis (spec §6).
#[debug_handler]
async fn task_time_analysis(
    State(ctx): State<AppContext>,
    Path((pid, t_pid)): Path<(String, String)>,
) -> Result<Response> {
    let now = crate::datetime::Timestamp::now();
    let item = super::governance::find_item(&ctx, &pid).await?;
    let task = find_task(&ctx, item.pid, &t_pid).await?;
    let (rows, truncated) = task_transitions_of(&ctx, task.pid).await?;
    let transitions: Vec<tba::Transition> = rows.iter().map(tba::to_transition).collect();
    let classes = classes_for(&ctx, item.pid).await;
    tba::check_times(&transitions, clock_of(&task), now.timestamp_millis())
        .map_err(|reason| Error::Message(reason.to_string()))?;
    let analysis = tba::analyze(
        &transitions,
        clock_of(&task),
        &classes,
        now.timestamp_millis(),
    );
    format::json(serde_json::json!({
        "as_of": now,
        "task": task_ref(&task),
        "note": "cycle_time is what the team controls (first started → \
                 finished); lead_time is what the requester waits (created → \
                 finished). They are different numbers and the difference is \
                 the backlog dwell — quoting the first as delivery time is the \
                 commonest misreport in flow measurement. flow_efficiency is \
                 work over cycle time; by_status and by_category partition the \
                 lead time, so nothing is lost.",
        "classification": classes_note(&classes),
        // The figures are of the log as it was read.
        "truncated": truncated,
        "analysis": analysis,
    }))
}

/// Plan-level query parameters.
#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub(crate) struct PlanQuery {
    /// The service-level-expectation percentile (default 0.85).
    #[serde(default)]
    sle_percentile: Option<f64>,
    /// A commitment to score against, in calendar days.
    #[serde(default)]
    target_days: Option<f64>,
    /// Restrict to one sprint.
    #[serde(default)]
    sprint: Option<String>,
}

/// The query of `aging-wip`.
#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub(crate) struct AgingQuery {
    /// The service-level-expectation percentile (default 0.85).
    #[serde(default)]
    sle_percentile: Option<f64>,
    /// Restrict to one sprint.
    #[serde(default)]
    sprint: Option<String>,
}

/// The query of `constraints`.
#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub(crate) struct ConstraintsQuery {
    /// Restrict to one sprint.
    #[serde(default)]
    sprint: Option<String>,
}

/// The requested percentile, validated.
fn percentile_of(asked: Option<f64>) -> Result<f64> {
    match asked {
        None => Ok(DEFAULT_SLE_PERCENTILE),
        Some(p) if p.is_finite() && (0.0..=1.0).contains(&p) => Ok(p),
        Some(_) => Err(refuse("sle_percentile must be between 0 and 1")),
    }
}

/// The sprint filter, parsed.
fn sprint_of(asked: Option<&str>) -> Result<Option<Uuid>> {
    asked
        .map(|raw| Uuid::parse_str(raw).map_err(|_| refuse("sprint must be a uuid")))
        .transpose()
}

/// `GET /api/plans/{pid}/time-analysis` — the plan cohort (spec §7).
#[debug_handler]
async fn plan_time_analysis(
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Query(query): Query<PlanQuery>,
) -> Result<Response> {
    let now = crate::datetime::Timestamp::now();
    let percentile = percentile_of(query.sle_percentile)?;
    let sprint = sprint_of(query.sprint.as_deref())?;
    if query
        .target_days
        .is_some_and(|d| !d.is_finite() || d <= 0.0)
    {
        return Err(refuse("target_days must be a positive number"));
    }
    let item = super::governance::find_item(&ctx, &pid).await?;
    let board = load_board(&ctx, item.pid, sprint).await?;
    let classes = classes_for(&ctx, item.pid).await;
    let paired = analyze_board(
        &board.tasks,
        &board.transitions,
        &classes,
        now.timestamp_millis(),
    )?;
    let analyses: Vec<tba::TaskAnalysis> = paired.iter().map(|(_, a)| a.clone()).collect();
    let summary = tba::plan(&analyses);

    let cycle_times: Vec<i64> = analyses
        .iter()
        .filter(|a| a.finished)
        .filter_map(|a| a.cycle_time_ms)
        .collect();
    let sle = tba::service_level_expectation(&cycle_times, percentile, query.target_days);

    format::json(serde_json::json!({
        "as_of": now,
        "plan": plan_ref(&item),
        "board": board.said(),
        "note": "cycle-time percentiles are nearest-rank, so every one is an \
                 observed item. The lead-time distribution is always reported \
                 beside it, so the flattering number cannot travel alone. \
                 Throughput is reported beside rolled_first_pass_yield for the \
                 same reason: throughput rising while yield falls is not going \
                 faster, it is shipping work back to yourself.",
        "classification": classes_note(&classes),
        "service_level_expectation": sle,
        "plan_analysis": summary,
    }))
}

/// `GET /api/plans/{pid}/constraints` — the ranked constraints
/// (spec §8).
#[debug_handler]
async fn plan_constraints(
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Query(query): Query<ConstraintsQuery>,
) -> Result<Response> {
    let now = crate::datetime::Timestamp::now();
    let sprint = sprint_of(query.sprint.as_deref())?;
    let item = super::governance::find_item(&ctx, &pid).await?;
    let board = load_board(&ctx, item.pid, sprint).await?;
    let classes = classes_for(&ctx, item.pid).await;
    let paired = analyze_board(
        &board.tasks,
        &board.transitions,
        &classes,
        now.timestamp_millis(),
    )?;
    let analyses: Vec<tba::TaskAnalysis> = paired.iter().map(|(_, a)| a.clone()).collect();
    let summary = tba::plan(&analyses);
    let findings = tba::constraints(&analyses, &summary);
    format::json(serde_json::json!({
        "as_of": now,
        "plan": plan_ref(&item),
        "board": board.said(),
        "note": "findings ordered by recoverable time; each names the rule that \
                 produced it and the threshold that fired. Deliberately not a \
                 composite score, and deliberately never per-person.",
        "classification": classes_note(&classes),
        "tasks": summary.tasks,
        "findings": findings,
    }))
}

/// `GET /api/plans/{pid}/aging-wip` — open items ranked by age against
/// the service level expectation (spec §8).
///
/// The only view here about work that can still be helped: cycle time,
/// throughput and WIP are all history, while an item's age is a fact
/// about today.
#[debug_handler]
async fn aging_wip(
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Query(query): Query<AgingQuery>,
) -> Result<Response> {
    let now = crate::datetime::Timestamp::now();
    let percentile = percentile_of(query.sle_percentile)?;
    let sprint = sprint_of(query.sprint.as_deref())?;
    let item = super::governance::find_item(&ctx, &pid).await?;
    let board = load_board(&ctx, item.pid, sprint).await?;
    let classes = classes_for(&ctx, item.pid).await;
    let paired = analyze_board(
        &board.tasks,
        &board.transitions,
        &classes,
        now.timestamp_millis(),
    )?;

    let cycle_times: Vec<i64> = paired
        .iter()
        .filter(|(_, a)| a.finished)
        .filter_map(|(_, a)| a.cycle_time_ms)
        .collect();
    let sle = tba::service_level_expectation(&cycle_times, percentile, None);

    let mut open: Vec<serde_json::Value> = paired
        .iter()
        .filter_map(|(task, analysis)| {
            analysis.age_ms.map(|age| {
                let scored = tba::aging(age, sle.within_ms);
                serde_json::json!({
                    "task": task_ref(task),
                    "status": task.status,
                    "aging": scored,
                    "blocked_time_ms": analysis.blocked_time_ms,
                    "rework_count": analysis.rework_count,
                })
            })
        })
        .collect();
    open.sort_by_key(|row| std::cmp::Reverse(row["aging"]["age_ms"].as_i64().unwrap_or(0)));

    format::json(serde_json::json!({
        "as_of": now,
        "plan": plan_ref(&item),
        "board": board.said(),
        "note": "open items ranked by age, scored against the plan's own \
                 service level expectation. Items with no expectation to \
                 compare against are still listed, with a null ratio, rather \
                 than dropped.",
        "classification": classes_note(&classes),
        "service_level_expectation": sle,
        "aging": open,
    }))
}

/// Flow query parameters.
#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub(crate) struct FlowQuery {
    /// Look-back window in days for the flow figures; between 1 and 3650, absent means the default window.
    #[serde(default)]
    window_days: Option<i64>,
}

/// `GET /api/plans/{pid}/flow` — queueing-theory flow (spec §9).
#[debug_handler]
async fn plan_flow(
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Query(query): Query<FlowQuery>,
) -> Result<Response> {
    let now = crate::datetime::Timestamp::now();
    let window_days = query.window_days.unwrap_or(DEFAULT_WINDOW_DAYS);
    if window_days <= 0 || window_days > 3650 {
        return Err(refuse("window_days must be between 1 and 3650"));
    }
    let since = super::timestamp_before(now, window_days, "window_days")?;
    let item = super::governance::find_item(&ctx, &pid).await?;
    let board = load_board(&ctx, item.pid, None).await?;
    let classes = classes_for(&ctx, item.pid).await;
    let paired = analyze_board(
        &board.tasks,
        &board.transitions,
        &classes,
        now.timestamp_millis(),
    )?;

    let arrivals = board.tasks.iter().filter(|t| t.created_at >= since).count();
    let finished_in_window: Vec<&(tasks::Model, tba::TaskAnalysis)> = paired
        .iter()
        .filter(|(task, _)| task.done_at.is_some_and(|at| at >= since))
        .collect();
    let work_in_progress = paired
        .iter()
        .filter(|(_, a)| !a.finished && a.cycle_time_ms.is_some())
        .count();

    let mut observed: Vec<i64> = finished_in_window
        .iter()
        .filter_map(|(_, a)| a.cycle_time_ms)
        .collect();
    observed.sort_unstable();
    let observed_p50 = tba::percentile(&observed, 0.50);

    let analysis = tba::flow(
        window_days,
        arrivals,
        finished_in_window.len(),
        work_in_progress,
        observed_p50,
    );

    // WIP against the configured caps: the one lever Little's Law
    // identifies, since cycle time = WIP / throughput.
    let limits = crate::engineering::parse_wip_limits(
        std::env::var("PROJECT_PORTFOLIO_MANAGEMENT_WIP_LIMITS")
            .ok()
            .as_deref(),
    );
    let occupancy: Vec<serde_json::Value> = crate::engineering::TASK_STATUSES
        .iter()
        .map(|status| {
            let count = board.tasks.iter().filter(|t| t.status == *status).count();
            serde_json::json!({
                "status": status,
                "count": count,
                "limit": limits.as_ref().and_then(|l| l.get(*status)),
                "over_limit": limits
                    .as_ref()
                    .and_then(|l| l.get(*status))
                    .is_some_and(|cap| count > *cap),
            })
        })
        .collect();

    format::json(serde_json::json!({
        "as_of": now,
        "plan": plan_ref(&item),
        "board": board.said(),
        "window_since": since,
        "note": "Little's Law κ = λτ used as a consistency check on observed \
                 figures, not as a forecast — it assumes arrivals and \
                 departures balance over the window, so a short window on a \
                 volatile board should not be quoted. Column occupancy is \
                 reported here rather than in a separate capacity view because \
                 utilization near 1 and long queues are the same observation: \
                 lowering a WIP cap shortens cycle time without anyone working \
                 faster.",
        "flow": analysis,
        "columns": occupancy,
    }))
}

/// Cumulative-flow query parameters.
#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub(crate) struct CumulativeFlowQuery {
    /// How far back to sample, in calendar days (default 60).
    #[serde(default)]
    days: Option<i64>,
}

/// `GET /api/plans/{pid}/cumulative-flow` — the board's composition
/// sampled daily across a window (spec §10.2).
///
/// Served here rather than assembled in the browser because it needs
/// every task's whole history at once: an API that shipped the log to
/// the client to re-derive this would be sending far more data to
/// compute what the server already indexes.
#[debug_handler]
async fn cumulative_flow(
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Query(query): Query<CumulativeFlowQuery>,
) -> Result<Response> {
    let now = crate::datetime::Timestamp::now();
    let days = query.days.unwrap_or(60);
    if days <= 0 || days > 365 {
        return Err(refuse("days must be between 1 and 365 calendar days"));
    }
    let item = super::governance::find_item(&ctx, &pid).await?;
    let board = load_board(&ctx, item.pid, None).await?;

    let mut per_task: std::collections::HashMap<Uuid, Vec<tba::Transition>> =
        std::collections::HashMap::new();
    for row in &board.transitions {
        per_task
            .entry(row.task_pid)
            .or_default()
            .push(tba::to_transition(row));
    }
    let histories: Vec<tba::TaskHistory> = board
        .tasks
        .iter()
        .map(|task| tba::TaskHistory {
            created_ms: task.created_at.timestamp_millis(),
            transitions: per_task.get(&task.pid).cloned().unwrap_or_default(),
        })
        .collect();

    let to_ms = now.timestamp_millis();
    let from_ms = super::or_overflow(
        days.checked_mul(tba::DAY_MS)
            .and_then(|window| to_ms.checked_sub(window)),
        "cumulative flow window",
    )?;
    let workflow = super::workflow::in_force(&ctx, item.pid, "task").await?;
    let samples = tba::cumulative_flow(&histories, from_ms, to_ms, tba::DAY_MS, |status| {
        crate::workflow::work_category(&workflow, status)
    });

    format::json(serde_json::json!({
        "as_of": now,
        "plan": plan_ref(&item),
        "board": board.said(),
        "days": days,
        "note": "the board's composition sampled daily. Every status band is                  present at every sample, including at zero, so a stacked chart                  never has to decide whether a missing band means zero. A task                  does not appear before it was created, and one whose history                  predates its first recorded transition reads as `todo` rather                  than vanishing and reappearing. The vertical gap between the                  total and the done band is work in progress; its width is                  approximately the cycle time, which is Little's Law read off                  the chart.",
        "classification": classes_note(&tba::classes_in_force()),
        "samples": samples,
    }))
}

/// Rollup query parameters.
#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub(crate) struct RollupQuery {
    /// Cap the containment depth walked (default and maximum 32).
    #[serde(default)]
    depth: Option<usize>,
}

/// Build a rollup's attrition record (spec §15 TBA-12) from the
/// already-computed walk and combined analysis — split out of
/// `rollup()` itself purely to keep that handler under the line-count
/// lint, not because this deserves its own testing surface (the pure
/// logic it wraps, `tba::rollup_attrition_trail`, is unit-tested).
fn rollup_attrition(
    root_pid: Uuid,
    walk: &tba::RollupWalk,
    combined: &tba::PlanAnalysis,
    tasks_capped_plans: usize,
) -> Vec<tba::AttritionStep> {
    tba::rollup_attrition_trail(&tba::RollupAttritionInputs {
        root_note: format!("plan {root_pid}"),
        walked_plans: walk.nodes.len(),
        walk_truncated: walk.truncated,
        walk_revisits: walk.revisits,
        tasks_scanned: combined.tasks,
        tasks_capped_plans,
        finished: combined.finished,
        work_in_progress: combined.work_in_progress,
        not_started: combined.not_started,
    })
}

/// The containment tree under one root, as [`tba::walk_descendants`] reads it.
pub(crate) struct Subtree {
    /// Each walked plan's live, visible direct children, in creation order.
    pub(crate) children: std::collections::BTreeMap<Uuid, Vec<Uuid>>,
    /// The names of the plans below the root.
    pub(crate) names: std::collections::HashMap<Uuid, String>,
}

/// Load the tree under `root` one level at a time, so what is read depends on the tree and not on how many other plans
/// there are (AU-5). Hidden plans are left out before their children are looked for. It reads one level past
/// `max_depth` and one plan past `max_nodes`, which is how the walk knows to say `truncated`.
pub(crate) async fn load_subtree(
    ctx: &AppContext,
    scope: &super::plan_access::HiddenScope,
    root: Uuid,
    max_nodes: usize,
    max_depth: usize,
) -> Result<Subtree> {
    let hidden = scope.plan_pids();
    let mut tree = Subtree {
        children: std::collections::BTreeMap::new(),
        names: std::collections::HashMap::new(),
    };
    let mut seen = std::collections::HashSet::from([root]);
    let mut frontier = vec![root];
    for _ in 0..=max_depth.min(max_nodes) {
        if frontier.is_empty() || seen.len() > max_nodes {
            break;
        }
        // One more than the walk needs to see, and one for the root itself, which a cycle can return: each other plan
        // has one parent, so it cannot come back.
        // RCA-INT-4: the loop stops once `seen` passes `max_nodes`, so this cannot underflow; an overflow of the cap is
        // refused rather than read as some other limit.
        let wanted = max_nodes
            .checked_add(2)
            .and_then(|n| n.checked_sub(seen.len()))
            .ok_or_else(|| {
                Error::Message("the plan walk's node limit is out of range".to_string())
            })?;
        let rows: Vec<(Uuid, Uuid, String)> = sqlx::query_as(
            "SELECT pid, parent_pid, name FROM plans
             WHERE parent_pid = ANY($1) AND pid <> ALL($2) AND deleted_at IS NULL
             ORDER BY id LIMIT $3",
        )
        .bind(&frontier)
        .bind(&hidden)
        .bind(i64::try_from(wanted).unwrap_or(i64::MAX))
        .fetch_all(crate::db::pool(ctx))
        .await?;
        frontier = Vec::new();
        for (pid, parent, name) in rows {
            tree.children.entry(parent).or_default().push(pid);
            if seen.insert(pid) {
                tree.names.insert(pid, name);
                frontier.push(pid);
            }
        }
    }
    Ok(tree)
}

/// `GET /api/plans/{pid}/rollup` — flow across a plan and everything it
/// contains (spec §15 TBA-9; the `attrition` key is TBA-12).
///
/// **The aggregate is the union of the descendants' tasks, not the
/// average of their ratios** — the same reasoning as §7.2: an average
/// of ratios weights a five-task plan equally with a five-hundred-task
/// one. The per-plan table is returned alongside, and for a portfolio
/// it is usually the more useful half: a rollup mixes boards whose
/// teams mean different things by `in_progress`, so *which child is
/// different* is a firmer finding than the combined number. The
/// response also carries an `attrition` record (TBA-12) — a named,
/// ordered, parent-linked trail from the root plan through the walked
/// subtree down to the finished/work-in-progress/not-started split, so
/// the denominator behind `combined` is explained rather than left for
/// the caller to reconstruct from `tree` by hand.
#[debug_handler]
async fn rollup(
    State(ctx): State<AppContext>,
    caller: crate::auth::MaybeAuthUser,
    Path(pid): Path<String>,
    Query(query): Query<RollupQuery>,
) -> Result<Response> {
    let scope = super::plan_access::HiddenScope::of(&ctx, &caller).await?;
    let now = crate::datetime::Timestamp::now();
    let as_of_ms = now.timestamp_millis();
    let depth = query.depth.unwrap_or(tba::MAX_ROLLUP_DEPTH);
    if depth == 0 || depth > tba::MAX_ROLLUP_DEPTH {
        return Err(refuse(&format!(
            "depth must be between 1 and {}",
            tba::MAX_ROLLUP_DEPTH
        )));
    }
    let root = super::governance::find_item(&ctx, &pid).await?;

    // Child plans the caller may not see are not part of the rollup they are given.
    let tree = load_subtree(&ctx, &scope, root.pid, tba::MAX_ROLLUP_NODES, depth).await?;
    let mut name_of: std::collections::HashMap<Uuid, &str> = tree
        .names
        .iter()
        .map(|(pid, name)| (*pid, name.as_str()))
        .collect();
    name_of.insert(root.pid, root.name.as_str());

    let walk = tba::walk_descendants(&tree.children, root.pid, tba::MAX_ROLLUP_NODES, depth);
    let classes = classes_for(&ctx, root.pid).await;

    // Per plan: its own board only. The union is assembled from the
    // same analyses, so the two halves cannot disagree.
    let mut per_plan: Vec<serde_json::Value> = Vec::with_capacity(walk.nodes.len());
    let mut union: Vec<tba::TaskAnalysis> = Vec::new();
    let mut tasks_capped_plans = 0usize;
    for node in &walk.nodes {
        let board = load_board(&ctx, node.pid, None).await?;
        if board.truncated() {
            tasks_capped_plans += 1;
        }
        let paired = analyze_board(&board.tasks, &board.transitions, &classes, as_of_ms)?;
        let analyses: Vec<tba::TaskAnalysis> = paired.into_iter().map(|(_, a)| a).collect();
        let summary = tba::plan(&analyses);
        let cycle_times: Vec<i64> = analyses
            .iter()
            .filter(|a| a.finished)
            .filter_map(|a| a.cycle_time_ms)
            .collect();
        let sle = tba::service_level_expectation(&cycle_times, DEFAULT_SLE_PERCENTILE, None);
        per_plan.push(serde_json::json!({
            "plan": {
                "pid": node.pid,
                "name": name_of.get(&node.pid).copied().unwrap_or_default(),
            },
            "depth": node.depth,
            "board": board.said(),
            "tasks": summary.tasks,
            "finished": summary.finished,
            "work_in_progress": summary.work_in_progress,
            "flow_efficiency": summary.aggregate_flow_efficiency,
            "rolled_first_pass_yield": summary.rolled_first_pass_yield,
            "service_level_expectation": sle,
        }));
        union.extend(analyses);
    }

    let combined = tba::plan(&union);
    let union_cycle_times: Vec<i64> = union
        .iter()
        .filter(|a| a.finished)
        .filter_map(|a| a.cycle_time_ms)
        .collect();
    let combined_sle =
        tba::service_level_expectation(&union_cycle_times, DEFAULT_SLE_PERCENTILE, None);
    let attrition = rollup_attrition(root.pid, &walk, &combined, tasks_capped_plans);

    format::json(serde_json::json!({
        "as_of": now,
        "root": plan_ref(&root),
        "note": "the combined figures are the union of every task under this                  plan, not an average of the children's ratios — averaging                  would weight a five-task plan equally with a five-hundred-task                  one. For a portfolio the per-plan table is usually the more                  useful half: a rollup mixes boards whose teams mean different                  things by `in_progress`, so which child differs is a firmer                  finding than the combined number.",
        "classification": classes_note(&classes),
        "tree": {
            "plans": walk.nodes.len(),
            "max_depth": walk.nodes.iter().map(|n| n.depth).max().unwrap_or(0),
            "depth_limit": depth,
            "truncated": walk.truncated,
            "truncation_note": walk.truncated.then_some(
                "a depth or node cap stopped the walk: these figures cover part                  of the tree, not all of it"
            ),
            "revisits": walk.revisits,
            "revisit_note": (walk.revisits > 0).then_some(
                "a plan was reached by more than one path. Containment should be                  a tree — a non-zero count means the data holds a cycle or a                  shared child that the write path should have refused. Each                  plan is still counted once."
            ),
        },
        "combined": combined,
        "combined_service_level_expectation": combined_sle,
        "by_plan": per_plan,
        "attrition": attrition,
    }))
}

/// Forecast query parameters.
#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub(crate) struct ForecastQuery {
    /// How many items to forecast a completion date for.
    #[serde(default)]
    items: Option<usize>,
    /// How many periods ahead to forecast a delivered count for.
    #[serde(default)]
    periods: Option<usize>,
    /// Periods of history to sample (default 12).
    #[serde(default)]
    history_periods: Option<usize>,
    /// Calendar days per period (default 7).
    #[serde(default)]
    period_days: Option<i64>,
    /// Simulation trials, 1 to 100,000 (default 10,000); outside that, `422`.
    #[serde(default)]
    trials: Option<usize>,
    /// Seed, so a caller can vary the draw deliberately.
    #[serde(default)]
    seed: Option<u64>,
}

/// `GET /api/plans/{pid}/forecast` — Monte-Carlo delivery forecasting
/// (spec §15 TBA-11).
///
/// Answers both directions at once, because quoting one without the
/// other is how a forecast gets misread: *how long will N items take*
/// and *how many will land in N periods*. Both sample the plan's own
/// **throughput** history — not its cycle-time distribution, which
/// answers a question about one item and would be roughly a factor of
/// the team's parallelism too pessimistic for a batch.
#[debug_handler]
async fn forecast(
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Query(query): Query<ForecastQuery>,
) -> Result<Response> {
    let now = crate::datetime::Timestamp::now();
    let period_days = query.period_days.unwrap_or(tba::DEFAULT_PERIOD_DAYS);
    if period_days <= 0 || period_days > 90 {
        return Err(refuse("period_days must be between 1 and 90"));
    }
    let history_periods = query.history_periods.unwrap_or(12);
    if history_periods == 0 || history_periods > 260 {
        return Err(refuse("history_periods must be between 1 and 260"));
    }
    let trials = query.trials.unwrap_or(tba::DEFAULT_TRIALS);
    if trials == 0 || trials > tba::MAX_TRIALS {
        return Err(refuse(&format!(
            "trials must be from 1 to {}",
            tba::MAX_TRIALS
        )));
    }

    let item = super::governance::find_item(&ctx, &pid).await?;
    let board = load_board(&ctx, item.pid, None).await?;
    let classes = classes_for(&ctx, item.pid).await;
    let paired = analyze_board(
        &board.tasks,
        &board.transitions,
        &classes,
        now.timestamp_millis(),
    )?;

    // Completion instants, from the tasks' own `done_at` stamps.
    let completed_ms: Vec<i64> = board
        .tasks
        .iter()
        .filter_map(|task| task.done_at.map(|at| at.timestamp_millis()))
        .collect();
    let period_ms = super::or_overflow(period_days.checked_mul(tba::DAY_MS), "period length")?;
    let (from_ms, to_ms) = super::or_overflow(
        tba::history_window(now.timestamp_millis(), history_periods, period_ms),
        "history window",
    )?;
    let history = tba::throughput_history(&completed_ms, from_ms, to_ms, period_ms);

    // What is left to do, so the default question is the useful one.
    let open = paired.iter().filter(|(_, a)| !a.finished).count();
    let items = query.items.unwrap_or(open);
    let periods = query.periods.unwrap_or(4);
    let seed = query.seed.unwrap_or(0x5EED_5EED_5EED_5EED);

    format::json(serde_json::json!({
        "as_of": now,
        "plan": plan_ref(&item),
        "board": board.said(),
        "note": "both forecasts sample the plan's own throughput history — how                  many items it actually finished per period — rather than its                  cycle-time distribution. Cycle time answers a question about                  one item (that is the service level expectation); using it for                  a batch assumes items are worked one at a time, which for a                  team running several in parallel is pessimistic by roughly                  that factor. Sampling is with replacement, and the seed is                  fixed unless you pass one, so the same question gives the same                  answer.",
        "throughput_history": history,
        "open_items": open,
        "batch": tba::forecast_batch(&history, items, trials, period_days, seed),
        "horizon": tba::forecast_items(&history, periods, trials, period_days, seed),
    }))
}

/// `GET /api/flow-classes` — the classification map in force and the
/// vocabularies behind it (spec §5.3).
#[debug_handler]
async fn flow_classes() -> Result<Response> {
    let classes = tba::classes_in_force();
    format::json(serde_json::json!({
        "note": "the status → VSM category map every figure is computed with. \
                 `todo` is `inventory` waste rather than merely not-started: \
                 work bought and not yet used, aging while it waits. An \
                 unclassified status falls back to unnecessary_non_value_adding \
                 so that adding a board column cannot silently improve the flow \
                 efficiency. Override with \
                 PROJECT_PORTFOLIO_MANAGEMENT_FLOW_CLASSES; an unparsable or \
                 unknown-category override falls back whole rather than \
                 half-applying.",
        "classification": classes_note(&classes),
        "default": tba::default_classes(),
        "categories": tba::CATEGORIES,
        "board_order": tba::BOARD_ORDER,
        "finished_status": tba::FINISHED_STATUS,
        "backlog_status": tba::BACKLOG_STATUS,
        "blocked_status": tba::BLOCKED_STATUS,
        "minimum_sle_sample": tba::MIN_SLE_SAMPLE,
    }))
}

/// A `{pid, name}` reference for a plan.
fn plan_ref(item: &plans::Model) -> serde_json::Value {
    serde_json::json!({ "pid": item.pid, "name": item.name })
}

/// The time-based-analysis routes (all read-only GETs; transitions are
/// written by the existing task endpoints — spec §10.1).
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/flow-classes", get(flow_classes))
        .add(
            "/plans/{pid}/tasks/{t_pid}/transitions",
            get(list_transitions),
        )
        .add(
            "/plans/{pid}/tasks/{t_pid}/time-analysis",
            get(task_time_analysis),
        )
        .add("/plans/{pid}/time-analysis", get(plan_time_analysis))
        .add("/plans/{pid}/constraints", get(plan_constraints))
        .add("/plans/{pid}/aging-wip", get(aging_wip))
        .add("/plans/{pid}/flow", get(plan_flow))
        .add("/plans/{pid}/cumulative-flow", get(cumulative_flow))
        .add("/plans/{pid}/forecast", get(forecast))
        .add("/plans/{pid}/rollup", get(rollup))
}
