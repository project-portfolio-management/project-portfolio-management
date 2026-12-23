//! Earned value (SC-4): PV, EV, AC, SV, CV, SPI, CPI and earned-schedule SPI(t)
//! per currency, from the plan's phased budget baseline (T-28b), its tasks'
//! percent complete, and its recorded actual cost. Pure rules in
//! [`crate::earned_value`].
//!
//! **What it is built from, said plainly.** *Planned value* follows the budget
//! baseline (the latest version per currency). *Percent complete* is physical: each
//! task is counted 0/100, 0/50/100, or by a person-entered percent (always flagged,
//! always with a note), weighted equally or by story points. *Actual cost* is the
//! plan's recorded budget-line actuals in that currency; timesheets × a rate is not
//! offered because cost rates do not exist yet (PJ-2).
//!
//! **Measured as of today (UTC date).** Actuals carry no date and a task's
//! intermediate progress is not stored by date, so the past is not reconstructed;
//! `as_of` is always today and is stated in the response. (Period-by-period
//! history for an S-curve comes with the EVM analytics, SC-5.)
//!
//! **Currencies never merge.** One block per baseline currency; budget lines in a
//! currency with no baseline are listed, not added in.

use axum::http::{StatusCode, header};
use std::fmt::Write as _;

use crate::prelude::*;
use axa::error::ErrorDetail;
use axum::response::IntoResponse;
use serde::Deserialize;
use uuid::Uuid;

use super::unprocessable_entity as unprocessable;
use crate::auth::MaybeAuthUser;
use crate::earned_value::{self as ev, DefaultMethod, Method, Period, TaskInput, TaskState};
use crate::evm::{self, Thresholds};
use crate::models::_entities::{budget_baselines, earned_value_snapshots, plans};
use crate::models::audit_logs::Model as AuditModel;

/// The plan's configured default percent-complete method; falls back to zero/hundred when no live setting exists or the stored token is unrecognized.
async fn default_method(ctx: &AppContext, plan: Uuid) -> Result<DefaultMethod> {
    Ok(setting_of(ctx, plan)
        .await?
        .and_then(|(_, m)| DefaultMethod::parse(&m))
        .unwrap_or(DefaultMethod::ZeroHundred))
}

/// The plan's live earned-value setting, as `(id, default method)`, if one exists.
async fn setting_of(ctx: &AppContext, plan: Uuid) -> Result<Option<(i64, String)>> {
    Ok(sqlx::query_as(
        "SELECT id, default_method FROM earned_value_settings
         WHERE plan_pid = $1 AND deleted_at IS NULL
         LIMIT 1",
    )
    .bind(plan)
    .fetch_optional(crate::db::pool(ctx))
    .await?)
}

/// What earned value reads of a task.
#[derive(sqlx::FromRow)]
struct TaskRow {
    /// The task.
    pid: Uuid,
    /// Its story points.
    points: Option<i32>,
    /// Its workflow state.
    status: String,
    /// Its own percent-complete method, if any.
    percent_method: Option<String>,
    /// Its person-entered percent, if any.
    percent_manual: Option<i32>,
}

/// A baseline's periods, in order (at most 5,000).
async fn periods_of(ctx: &AppContext, baseline: Uuid) -> Result<Vec<Period>> {
    Ok(
        sqlx::query_as::<_, (crate::datetime::Date, crate::datetime::Date, i64)>(
            "SELECT period_start, period_end, planned_minor FROM budget_baseline_periods
         WHERE baseline_pid = $1
         ORDER BY period_start
         LIMIT $2",
        )
        .bind(baseline)
        .bind(5_000_i64)
        .fetch_all(crate::db::pool(ctx))
        .await?
        .into_iter()
        .map(|(start, end, planned_minor)| Period {
            start,
            end,
            planned_minor,
        })
        .collect(),
    )
}

/// A plan's budget baselines, newest version first.
async fn baselines_of(ctx: &AppContext, plan: Uuid) -> Result<Vec<budget_baselines::Model>> {
    Ok(
        sqlx::query_as("SELECT * FROM budget_baselines WHERE plan_pid = $1 ORDER BY version DESC")
            .bind(plan)
            .fetch_all(crate::db::pool(ctx))
            .await?,
    )
}

/// Builds earned-value inputs for every live task of a plan but its hammocks, which are spans over other tasks and no work of their own (AU-178): points, workflow-derived state (done, started, or todo), and any per-task method and manual percent (converted to basis points).
async fn task_inputs(ctx: &AppContext, plan: Uuid) -> Result<Vec<TaskInput>> {
    let workflow = super::workflow::in_force(ctx, plan, "task").await?;
    Ok(sqlx::query_as::<_, TaskRow>(
        "SELECT pid, points, status, percent_method, percent_manual FROM tasks
         WHERE plan_pid = $1 AND deleted_at IS NULL AND is_hammock = $2
         ORDER BY id",
    )
    .bind(plan)
    .bind(false)
    .fetch_all(crate::db::pool(ctx))
    .await?
    .into_iter()
    .map(|t| TaskInput {
        pid: t.pid,
        points: t.points,
        state: match crate::workflow::work_category(&workflow, &t.status) {
            Some(crate::workflow::Category::Done) => TaskState::Done,
            Some(crate::workflow::Category::Active | crate::workflow::Category::Waiting) => {
                TaskState::Started
            }
            Some(crate::workflow::Category::Todo) | None => TaskState::Todo,
        },
        method: t.percent_method.as_deref().and_then(Method::parse),
        manual_bp: t.percent_manual.map(|p| i64::from(p) * 100),
    })
    .collect())
}

/// A line of a task's log of moves, as [`finish_of`] reads it.
#[derive(sqlx::FromRow)]
struct MoveRow {
    /// The task.
    task_pid: Uuid,
    /// The plan it was in.
    plan_pid: Uuid,
    /// The state it left; none for its creation.
    from_status: Option<String>,
    /// The state it entered.
    to_status: String,
    /// When.
    at: crate::datetime::OffsetDateTime,
    /// Whether the line was made up for a task older than the log.
    backfilled: bool,
}

/// Whether the plan's weighted work is finished, and the day the last of it was (AU-171), in the deployment's zone.
///
/// A task's day is that of its last move into a finished state ([`ev::finished_at`]). A task complete only by a person's
/// percent, or put into its finished state by an import, a copy or a move between plans, has none.
async fn finish_of(ctx: &AppContext, plan: Uuid, pc: &ev::PercentComplete) -> Result<ev::Finish> {
    type At = crate::datetime::OffsetDateTime;
    if !pc.is_complete() {
        return Ok(ev::Finish::Open);
    }
    let workflow = super::workflow::in_force(ctx, plan, "task").await?;
    let is_done = |status: &str| crate::workflow::is_done(&workflow, status);
    let pids: Vec<Uuid> = pc.tasks.iter().map(|t| t.pid).collect();
    let moves: Vec<MoveRow> = sqlx::query_as(
        "SELECT task_pid, plan_pid, from_status, to_status, at, backfilled FROM task_transitions
         WHERE task_pid = ANY($1)
         ORDER BY at, id",
    )
    .bind(&pids)
    .fetch_all(crate::db::pool(ctx))
    .await?;
    let mut logs: std::collections::HashMap<Uuid, Vec<ev::LogLine<At>>> =
        std::collections::HashMap::new();
    let mut was_in: std::collections::HashMap<Uuid, Uuid> = std::collections::HashMap::new();
    for m in moves {
        let before = was_in.insert(m.task_pid, m.plan_pid);
        let done = is_done(&m.to_status);
        let line = match m.from_status.as_deref() {
            None => ev::LogLine::Made {
                done,
                backfilled: m.backfilled,
            },
            // A move between plans is logged only when the new plan does not declare the state, which it then replaces.
            Some(from)
                if before.is_some_and(|b| b != m.plan_pid)
                    && crate::workflow::category_of(&workflow, from).is_none() =>
            {
                ev::LogLine::Restamped { done }
            }
            Some(from) => ev::LogLine::Moved {
                from_done: is_done(from),
                to_done: done,
                at: m.at,
            },
        };
        logs.entry(m.task_pid).or_default().push(line);
    }
    let tasks: Vec<(Uuid, String, Option<At>, At)> = sqlx::query_as(
        "SELECT pid, status, done_at, status_changed_at FROM tasks WHERE pid = ANY($1)",
    )
    .bind(&pids)
    .fetch_all(crate::db::pool(ctx))
    .await?;
    let zone = crate::tz::today_zone();
    Ok(ev::Finish::of(tasks.into_iter().map(
        |(task, status, first, changed)| {
            let log = logs.remove(&task).unwrap_or_default();
            ev::finished_at(log, first, changed)
                .filter(|_| is_done(&status))
                .map(|at| crate::tz::local_today(at.to_utc(), zone))
        },
    )))
}

/// What the figures came to.
pub(crate) enum Outcome {
    /// No phased budget baseline exists.
    NoBaseline,
    /// A baseline exists but nothing carries weight to be a percent of.
    NoPercent,
    /// The figures.
    Figures {
        /// Plan-wide default percent-complete method used for tasks without their own.
        default: DefaultMethod,
        /// Computed percent complete for the plan, including which tasks were counted or unweighted.
        pc: Box<ev::PercentComplete>,
        /// Per-block figures as (currency, baseline version, block); currencies are never merged.
        blocks: Vec<(String, i32, ev::Block)>,
        /// Currencies that have spend or budget lines but no phased baseline, listed so they are not silently omitted.
        unbaselined_currencies: Vec<String>,
        /// Currencies with a baseline whose figures cannot be worked out (no periods, or a total too large), so they
        /// have no block (AU-39).
        unreadable_currencies: Vec<String>,
    },
}

/// Where actual cost (AC) comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AcSource {
    /// The plan's recorded budget-line actuals (the default, and what every other
    /// endpoint uses).
    BudgetLines,
    /// Recorded labour cost (PJ-2): time entries priced at the rate in force, with
    /// the rate stored. Finance data.
    Labour,
    /// Both added: **only right when budget lines do not already include labour**,
    /// which the API cannot know — the caller says so by asking for it.
    Both,
}

impl AcSource {
    /// Parses the `ac_source` query token (`budget_lines`, `labour` or `both`); `None` when unrecognized.
    pub(crate) fn parse(s: &str) -> Option<Self> {
        match s {
            "budget_lines" => Some(Self::BudgetLines),
            "labour" => Some(Self::Labour),
            "both" => Some(Self::Both),
            _ => None,
        }
    }
    /// The token reported in responses naming which cost basis actual cost used.
    fn token(self) -> &'static str {
        match self {
            Self::BudgetLines => "budget_line_actuals",
            Self::Labour => "labour_costs",
            Self::Both => "budget_line_actuals_plus_labour_costs",
        }
    }
}

/// Compute a plan's earned-value figures as of `as_of`, from budget-line actuals.
pub(crate) async fn compute(
    ctx: &AppContext,
    plan: Uuid,
    as_of: crate::datetime::Date,
) -> Result<Outcome> {
    compute_with(ctx, plan, as_of, AcSource::BudgetLines).await
}

/// Compute a plan's earned-value figures as of `as_of`, with the AC from `source`.
pub(crate) async fn compute_with(
    ctx: &AppContext,
    plan: Uuid,
    as_of: crate::datetime::Date,
    source: AcSource,
) -> Result<Outcome> {
    let baselines = baselines_of(ctx, plan).await?;
    if baselines.is_empty() {
        return Ok(Outcome::NoBaseline);
    }
    let default = default_method(ctx, plan).await?;
    let Some(pc) = ev::percent_complete(default, &task_inputs(ctx, plan).await?) else {
        return Ok(Outcome::NoPercent);
    };
    let finish = finish_of(ctx, plan, &pc).await?;
    // The latest version of each currency's baseline (newest first, so the first seen wins).
    let mut seen: Vec<&budget_baselines::Model> = Vec::new();
    for b in &baselines {
        if !seen.iter().any(|s| s.currency == b.currency) {
            seen.push(b);
        }
    }
    // (currency, actual) of each live budget line, and (currency, cost) of each labour cost.
    let lines: Vec<(String, i64)> = sqlx::query_as(
        "SELECT currency, actual_minor FROM budget_lines WHERE plan_pid = $1 AND deleted_at IS NULL",
    )
    .bind(plan)
    .fetch_all(crate::db::pool(ctx))
    .await?;
    let labour_rows: Vec<(String, i64)> = if source == AcSource::BudgetLines {
        Vec::new()
    } else {
        sqlx::query_as("SELECT currency, cost_minor FROM time_entry_costs WHERE plan_pid = $1")
            .bind(plan)
            .fetch_all(crate::db::pool(ctx))
            .await?
    };
    let mut blocks = Vec::new();
    let mut unreadable = Vec::new();
    for b in seen {
        let periods = periods_of(ctx, b.pid).await?;
        let budget_ac = super::or_overflow(
            lines
                .iter()
                .filter(|(currency, _)| *currency == b.currency)
                .try_fold(0_i64, |a, (_, actual)| a.checked_add(*actual)),
            "actual cost",
        )?;
        let labour: Vec<i64> = labour_rows
            .iter()
            .filter(|(currency, _)| *currency == b.currency)
            .map(|(_, cost)| *cost)
            .collect();
        let labour_ac = super::or_overflow(
            labour.iter().try_fold(0_i64, |a, c| a.checked_add(*c)),
            "labour cost",
        )?;
        // No labour recorded in this currency is "no actuals" (null), never a zero.
        let ac = match source {
            AcSource::BudgetLines => Some(budget_ac),
            AcSource::Labour => (!labour.is_empty()).then_some(labour_ac),
            AcSource::Both => Some(super::or_overflow(
                budget_ac.checked_add(labour_ac),
                "actual and labour cost",
            )?),
        };
        match ev::block(&periods, pc.numerator, pc.denominator, ac, as_of, finish) {
            Some(block) => blocks.push((b.currency.clone(), b.version, block)),
            None => unreadable.push(b.currency.clone()),
        }
    }
    unreadable.sort();
    let mut unbaselined: Vec<String> = lines
        .iter()
        .map(|(currency, _)| currency.clone())
        .filter(|c| !blocks.iter().any(|(bc, _, _)| bc == c) && !unreadable.contains(c))
        .collect();
    unbaselined.sort();
    unbaselined.dedup();
    Ok(Outcome::Figures {
        default,
        pc: Box::new(pc),
        blocks,
        unbaselined_currencies: unbaselined,
        unreadable_currencies: unreadable,
    })
}

/// Renders the percent-complete block of a response, including the weighting, the counts and which tasks were manual.
fn pc_view(default: DefaultMethod, pc: &ev::PercentComplete) -> serde_json::Value {
    serde_json::json!({
        "percent_bp": pc.percent_bp,
        "default_method": default,
        "weighting": pc.weighting,
        "tasks_counted": pc.tasks.len(),
        "unweighted_tasks": pc.unweighted,
        "manual_tasks": pc.manual,
        "manual": !pc.manual.is_empty(),
        "tasks": pc.tasks,
    })
}

/// `?ac=` on `GET …/earned-value`.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct EarnedValueParams {
    /// `budget_lines` (default), `labour` or `both`.
    #[serde(default)]
    ac: Option<String>,
}

/// The actual cost `?ac=` asks for. Labour cost is finance data, so asking for it needs the same admission as the rates
/// (SA-5), for one plan and for the portfolio.
fn asked_source(q: &EarnedValueParams, caller: &MaybeAuthUser) -> Result<AcSource> {
    let source = match q.ac.as_deref() {
        None => AcSource::BudgetLines,
        Some(a) => AcSource::parse(a)
            .ok_or_else(|| unprocessable("ac must be budget_lines, labour or both"))?,
    };
    if source != AcSource::BudgetLines && !super::cost_rates::may_see_rates(caller) {
        return Err(Error::CustomError(
            StatusCode::FORBIDDEN,
            ErrorDetail::new("forbidden", "actual cost from labour needs finance access"),
        ));
    }
    Ok(source)
}

/// `GET /api/plans/{pid}/earned-value` — the plan's earned-value figures today.
#[debug_handler]
async fn earned_value(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
    Query(q): Query<EarnedValueParams>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let source = asked_source(&q, &caller)?;
    let as_of = crate::tz::deployment_today();
    let body = match compute_with(&ctx, plan.pid, as_of, source).await? {
        Outcome::NoBaseline => serde_json::json!({
            "plan_pid": plan.pid, "as_of": as_of, "blocks": null, "absent": "no_baseline",
            "reason": "no phased budget baseline: a plan without one is unmeasured, not on track",
        }),
        Outcome::NoPercent => serde_json::json!({
            "plan_pid": plan.pid, "as_of": as_of, "blocks": null, "absent": "no_weighted_tasks",
            "reason": "there is nothing to measure percent complete against: the plan has no tasks (or, counting by story points, no task has points)",
        }),
        Outcome::Figures {
            default,
            pc,
            blocks,
            unbaselined_currencies,
            unreadable_currencies,
        } => serde_json::json!({
            "plan_pid": plan.pid,
            "as_of": as_of,
            "percent_complete": pc_view(default, &pc),
            "blocks": blocks.iter().map(|(currency, version, b)| {
                let mut v = serde_json::to_value(b).unwrap_or_default();
                v["currency"] = serde_json::json!(currency);
                v["baseline_version"] = serde_json::json!(version);
                v
            }).collect::<Vec<_>>(),
            "unbaselined_currencies": unbaselined_currencies,
            "unreadable_currencies": unreadable_currencies,
            "ac_source": source.token(),
            "note": "Measured as of today: actuals carry no date and intermediate task progress is not stored by date, so the past is not reconstructed. Planned value is linear within each baseline period. Percent complete is physical (work finished), not elapsed time. Cost per currency is never added across currencies. Actual cost defaults to the recorded budget-line actuals; ac=labour uses recorded labour cost (time entries x the rate in force, rate stored) and ac=both adds the two, which is only right when the budget lines do not already include labour. A currency with no recorded labour has no actual cost (null), never zero. The forecast, S-curve, snapshots and roll-up use budget-line actuals.",
        }),
    };
    format::json(body)
}

/// `PUT …/earned-value-settings` body.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct SettingsBody {
    /// `zero_hundred`, `fifty_fifty` or `points`.
    default_method: String,
}

/// `PUT /api/plans/{pid}/earned-value-settings` — how the plan's tasks are counted by default.
#[debug_handler]
async fn put_settings(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
    Json(b): Json<SettingsBody>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    if DefaultMethod::parse(&b.default_method).is_none() {
        return Err(unprocessable(
            "default_method must be zero_hundred, fifty_fifty or points",
        ));
    }
    let existing = setting_of(&ctx, plan.pid).await?;
    let was = existing.as_ref().map(|(_, m)| m.clone());
    let mut tx = crate::db::begin(&ctx).await?;
    match existing {
        Some((id, _)) => {
            sqlx::query(
                "UPDATE earned_value_settings SET default_method = $1 WHERE id = $2 RETURNING id",
            )
            .bind(&b.default_method)
            .bind(id)
            .fetch_one(tx.conn())
            .await?;
        }
        None => {
            sqlx::query(
                "INSERT INTO earned_value_settings (pid, plan_pid, default_method, deleted_at)
                 VALUES ($1, $2, $3, $4)",
            )
            .bind(Uuid::new_v4())
            .bind(plan.pid)
            .bind(&b.default_method)
            .bind(None::<crate::datetime::OffsetDateTime>)
            .execute(tx.conn())
            .await?;
        }
    }
    AuditModel::record_on(
        tx.conn(),
        plan.pid,
        "earned_value_method_set",
        caller.actor(),
        Some(serde_json::json!({ "from": was, "to": b.default_method })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(serde_json::json!({ "plan_pid": plan.pid, "default_method": b.default_method }))
}

/// `PUT …/tasks/{pid}/percent-complete` body.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct PercentBody {
    /// `zero_hundred`, `fifty_fifty` or `manual`; absent or null clears the override.
    #[serde(default)]
    method: Option<String>,
    /// 0–100; required with `manual`.
    #[serde(default)]
    percent: Option<i32>,
    /// Why; required with `manual`.
    #[serde(default)]
    note: Option<String>,
}

/// A task's percent-complete override, as `put_percent` reads and writes it.
#[derive(sqlx::FromRow)]
struct Override {
    /// The task's row id.
    id: i32,
    /// The task.
    pid: Uuid,
    /// Its own method, if any.
    percent_method: Option<String>,
    /// Its person-entered percent, if any.
    percent_manual: Option<i32>,
    /// Why, with a manual percent.
    percent_note: Option<String>,
    /// Whether it is a span over other tasks.
    is_hammock: bool,
}

/// `PUT /api/plans/{pid}/tasks/{t_pid}/percent-complete` — count this task another way.
#[debug_handler]
async fn put_percent(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path((pid, t_pid)): Path<(String, String)>,
    Json(b): Json<PercentBody>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let t_pid = super::parse_pid(&t_pid)?;
    let task: Override = sqlx::query_as(
        "SELECT id, pid, percent_method, percent_manual, percent_note, is_hammock FROM tasks
         WHERE pid = $1 AND plan_pid = $2 AND deleted_at IS NULL
         LIMIT 1",
    )
    .bind(t_pid)
    .bind(plan.pid)
    .fetch_optional(crate::db::pool(&ctx))
    .await?
    .ok_or(Error::NotFound)?;
    let method =
        match b.method.as_deref() {
            None => None,
            Some(m) => Some(Method::parse(m).ok_or_else(|| {
                unprocessable("method must be zero_hundred, fifty_fifty or manual")
            })?),
        };
    if task.is_hammock && method.is_some() {
        return Err(unprocessable(
            "a hammock is a span over the tasks it links to: it has no percent complete of its own",
        ));
    }
    let (manual, note) = if method == Some(Method::Manual) {
        let percent = b
            .percent
            .ok_or_else(|| unprocessable("a manual percent needs percent, 0 to 100"))?;
        if !(0..=100).contains(&percent) {
            return Err(unprocessable("percent must be 0 to 100"));
        }
        let note = b.note.as_deref().map(str::trim).filter(|n| !n.is_empty());
        let Some(note) = note else {
            return Err(unprocessable(
                "a manual percent needs a note saying why it is what it is",
            ));
        };
        if crate::validation::too_long(note, crate::validation::MAX_TEXT_LEN) {
            return Err(unprocessable("note exceeds the text cap"));
        }
        (Some(percent), Some(note.to_string()))
    } else {
        if b.percent.is_some() || b.note.is_some() {
            return Err(unprocessable("percent and note go with method manual only"));
        }
        (None, None)
    };
    let was = (task.percent_method.clone(), task.percent_manual);
    let mut tx = crate::db::begin(&ctx).await?;
    let row: Override = sqlx::query_as(
        "UPDATE tasks SET percent_method = $1, percent_manual = $2, percent_note = $3
         WHERE id = $4
         RETURNING id, pid, percent_method, percent_manual, percent_note, is_hammock",
    )
    .bind(&b.method)
    .bind(manual)
    .bind(&note)
    .bind(task.id)
    .fetch_one(tx.conn())
    .await?;
    AuditModel::record_on(
        tx.conn(),
        row.pid,
        "percent_complete_method_set",
        caller.actor(),
        Some(
            serde_json::json!({ "from": { "method": was.0, "percent": was.1 },
                                  "to": { "method": b.method, "percent": manual, "note": note } }),
        ),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(
        serde_json::json!({ "task_pid": row.pid, "method": row.percent_method,
        "percent": row.percent_manual, "note": row.percent_note }),
    )
}

// ───────────────────────── SC-5: forecasts, series, roll-up ─────────────────────────

/// Reads the RAG thresholds from the environment variable, falling back to the defaults on a malformed value; the bool is true when the defaults were used.
fn thresholds() -> (Thresholds, bool) {
    evm::parse_thresholds(
        std::env::var("PROJECT_PORTFOLIO_MANAGEMENT_EV_THRESHOLDS")
            .ok()
            .as_deref(),
    )
}

/// Serializes a RAG light for JSON; an unserializable value becomes null rather than an error.
fn rag_json(r: evm::Rag) -> serde_json::Value {
    serde_json::to_value(r).unwrap_or_default()
}

/// One block's forecast: every EAC variant named by its formula, the rule-chosen
/// one marked, ETC, VAC, TCPI to the budget and to the chosen forecast, lights.
fn forecast_view(
    currency: &str,
    version: i32,
    b: &ev::Block,
    bottom_up_eac: Option<i64>,
    t: &Thresholds,
) -> serde_json::Value {
    let variants = evm::eac_variants(
        b.bac_minor,
        b.ev_minor,
        b.ac_minor,
        b.cpi.bp,
        b.spi.bp,
        bottom_up_eac,
    );
    let (chosen, why) = evm::recommended(b.cpi.bp, b.spi.bp, t);
    let chosen_eac = variants
        .iter()
        .find(|v| v.variant == chosen)
        .and_then(|v| v.eac.minor);
    let tcpi_budget = evm::tcpi(b.bac_minor, b.ev_minor, b.ac_minor, b.bac_minor);
    let tcpi_forecast = chosen_eac.map(|e| evm::tcpi(b.bac_minor, b.ev_minor, b.ac_minor, e));
    serde_json::json!({
        "currency": currency,
        "baseline_version": version,
        "spi": { "bp": b.spi.bp, "rag": rag_json(evm::rag_ratio(b.spi.bp, t)) },
        "cpi": { "bp": b.cpi.bp, "rag": rag_json(evm::rag_ratio(b.cpi.bp, t)) },
        "variants": variants,
        "recommended": { "variant": chosen, "why": why, "eac_minor": chosen_eac },
        "tcpi_to_budget": { "tcpi": tcpi_budget, "rag": rag_json(evm::rag_tcpi(tcpi_budget.bp, t)) },
        "tcpi_to_recommended_eac": tcpi_forecast.map(|x| serde_json::json!({ "tcpi": x, "rag": rag_json(evm::rag_tcpi(x.bp, t)) })),
        "bac_minor": b.bac_minor, "ev_minor": b.ev_minor, "ac_minor": b.ac_minor,
    })
}

/// `GET /api/plans/{pid}/earned-value/forecast` — where the plan is heading.
#[debug_handler]
async fn forecast(State(ctx): State<AppContext>, Path(pid): Path<String>) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let as_of = crate::tz::deployment_today();
    let (t, defaulted) = thresholds();
    let body = match compute(&ctx, plan.pid, as_of).await? {
        Outcome::NoBaseline => {
            serde_json::json!({ "plan_pid": plan.pid, "as_of": as_of, "forecasts": null,
            "absent": "no_baseline", "reason": "no phased budget baseline, so there is nothing to forecast against" })
        }
        Outcome::NoPercent => {
            serde_json::json!({ "plan_pid": plan.pid, "as_of": as_of, "forecasts": null,
            "absent": "no_weighted_tasks", "reason": "nothing to measure percent complete against, so no forecast" })
        }
        Outcome::Figures {
            blocks,
            unreadable_currencies,
            ..
        } => {
            // The plan's own forecast is in its newest baseline's currency, and sums that baseline. With no figures for
            // that currency there is no block to give it to, and its sums may not fit, so it is not asked for.
            let newest: Option<String> = sqlx::query_scalar(
                "SELECT currency FROM budget_baselines WHERE plan_pid = $1 ORDER BY version DESC LIMIT 1",
            )
            .bind(plan.pid)
            .fetch_optional(crate::db::pool(&ctx))
            .await?;
            let own = if newest.is_some_and(|c| unreadable_currencies.contains(&c)) {
                None
            } else {
                Some(super::financials::forecast_of(&ctx, plan.pid).await?)
            };
            let forecasts: Vec<serde_json::Value> = blocks
                .iter()
                .map(|(cur, ver, b)| {
                    // Only a real estimate counts as bottom-up (a TPC cost-estimate-to-complete).
                    // The baseline's not-yet-elapsed periods is a schedule-driven fallback, not
                    // someone re-estimating, so it is not offered as one.
                    let bottom_up = own.as_ref().and_then(|own| {
                        (own.currency.as_deref() == Some(cur.as_str())
                            && own.etc_source == Some(crate::financials::EtcSource::Tpc))
                        .then_some(own.estimate_at_completion_minor)
                        .flatten()
                    });
                    forecast_view(cur, *ver, b, bottom_up, &t)
                })
                .collect();
            serde_json::json!({
                "plan_pid": plan.pid, "as_of": as_of, "forecasts": forecasts,
                "unreadable_currencies": unreadable_currencies,
                "thresholds": { "values": t, "source": if defaulted { "default" } else { "PROJECT_PORTFOLIO_MANAGEMENT_EV_THRESHOLDS" } },
                "note": "Every EAC names its formula; none is the answer, because which is right depends on whether past overruns will continue. `recommended` is a stated rule, and the others are returned beside it. A TCPI above 1.00 means the remaining work must be done more efficiently than the work so far; a target already spent is budget_exhausted, not infinity. Currencies are never added together.",
            })
        }
    };
    format::json(body)
}

/// Record today's figures for a plan (one row per currency; a second call the
/// same day replaces the first). Returns how many currencies were recorded. The
/// currencies commit together or not at all (AU-25). Also returns the currencies whose figures could not be worked out.
pub(crate) async fn snapshot_plan(ctx: &AppContext, plan: Uuid) -> Result<(usize, Vec<String>)> {
    let today = crate::tz::deployment_today();
    let Outcome::Figures {
        mut blocks,
        unreadable_currencies,
        ..
    } = compute(ctx, plan, today).await?
    else {
        return Ok((0, Vec::new()));
    };
    // Written in currency order, so two snapshots of one plan take their rows in the same order.
    blocks.sort_by(|a, b| a.0.cmp(&b.0));
    let mut tx = crate::db::begin(ctx).await?;
    // One statement per currency, so two snapshots on the same day cannot race into a
    // unique-index error: the second replaces the first (CQ-11).
    let now: crate::datetime::OffsetDateTime = crate::datetime::Timestamp::now().into();
    for (currency, version, b) in &blocks {
        sqlx::query(
            "INSERT INTO earned_value_snapshots
                 (pid, plan_pid, currency, as_of, baseline_version, bac_minor, pv_minor, ev_minor, ac_minor,
                  updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
             ON CONFLICT (plan_pid, currency, as_of) DO UPDATE SET
                 baseline_version = EXCLUDED.baseline_version, bac_minor = EXCLUDED.bac_minor,
                 pv_minor = EXCLUDED.pv_minor, ev_minor = EXCLUDED.ev_minor, ac_minor = EXCLUDED.ac_minor,
                 updated_at = EXCLUDED.updated_at",
        )
        .bind(Uuid::new_v4())
        .bind(plan)
        .bind(currency)
        .bind(today)
        .bind(*version)
        .bind(b.bac_minor)
        .bind(b.pv_minor)
        .bind(b.ev_minor)
        .bind(b.ac_minor)
        .bind(now)
        .execute(tx.conn())
        .await?;
    }
    tx.commit().await?;
    Ok((blocks.len(), unreadable_currencies))
}

/// Snapshot every plan that has a baseline and no snapshot yet today. The
/// scheduler calls this; it is idempotent and cheap on the second pass of a day.
///
/// # Errors
///
/// Propagates database errors from finding the plans. A plan that cannot be recorded does not stop the others;
/// the pass then ends with an error naming each such plan.
pub async fn snapshot_all(ctx: &AppContext) -> Result<usize> {
    let today = crate::tz::deployment_today();
    let with_baseline: std::collections::BTreeSet<Uuid> = sqlx::query_scalar::<_, Uuid>(
        "SELECT b.plan_pid FROM budget_baselines b
             JOIN plans p ON p.pid = b.plan_pid AND p.deleted_at IS NULL",
    )
    .fetch_all(crate::db::pool(ctx))
    .await?
    .into_iter()
    .collect();
    let done: std::collections::BTreeSet<Uuid> = sqlx::query_scalar::<_, Uuid>(
        "SELECT plan_pid FROM earned_value_snapshots WHERE as_of = $1",
    )
    .bind(today)
    .fetch_all(crate::db::pool(ctx))
    .await?
    .into_iter()
    .collect();
    let mut n = 0;
    let mut failed = Vec::new();
    for plan in with_baseline.difference(&done) {
        match snapshot_plan(ctx, *plan).await {
            Ok((recorded, unreadable)) => {
                n += recorded;
                if !unreadable.is_empty() {
                    failed.push(format!("{plan}: no figures for {}", unreadable.join(", ")));
                }
            }
            Err(err) => failed.push(format!("{plan}: {err}")),
        }
    }
    if !failed.is_empty() {
        // The count is complete; the list is cut, so a widespread fault stays one readable line.
        let count = failed.len();
        failed.truncate(10);
        return Err(Error::string(&format!(
            "recorded {n}; not recorded for {count} plan(s), the first being: {}",
            failed.join("; ")
        )));
    }
    Ok(n)
}

/// `POST /api/plans/{pid}/earned-value/snapshot` — record today's figures now.
#[debug_handler]
async fn snapshot(State(ctx): State<AppContext>, Path(pid): Path<String>) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let (n, unreadable) = snapshot_plan(&ctx, plan.pid).await?;
    format::json(
        serde_json::json!({ "plan_pid": plan.pid, "as_of": crate::tz::deployment_today(), "snapshotted": n,
                                     "unreadable_currencies": unreadable }),
    )
}

/// Query parameters for `GET /api/plans/{pid}/earned-value/series`.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct SeriesParams {
    /// `csv` for a spreadsheet.
    #[serde(default)]
    format: Option<String>,
}

/// `GET /api/plans/{pid}/earned-value/series[?format=csv]` — the S-curve data: the
/// planned-value curve from the baseline (complete), and earned value and actual
/// cost on the days they were **recorded** (never filled in between).
#[debug_handler]
async fn series(
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Query(p): Query<SeriesParams>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let baselines = baselines_of(&ctx, plan.pid).await?;
    let snaps: Vec<earned_value_snapshots::Model> =
        sqlx::query_as("SELECT * FROM earned_value_snapshots WHERE plan_pid = $1 ORDER BY as_of")
            .bind(plan.pid)
            .fetch_all(crate::db::pool(&ctx))
            .await?;
    let mut seen: Vec<&budget_baselines::Model> = Vec::new();
    for b in &baselines {
        if !seen.iter().any(|s| s.currency == b.currency) {
            seen.push(b);
        }
    }
    let mut curves = Vec::new();
    let mut unreadable = Vec::new();
    for b in seen {
        let periods = periods_of(&ctx, b.pid).await?;
        let (Some(start), Some(bac)) = (ev::baseline_start(&periods), ev::bac(&periods)) else {
            unreadable.push(b.currency.clone());
            continue;
        };
        let mine: Vec<&earned_value_snapshots::Model> =
            snaps.iter().filter(|s| s.currency == b.currency).collect();
        let mut dates: Vec<crate::datetime::Date> = periods
            .iter()
            .map(|r| r.end)
            .chain(mine.iter().map(|s| s.as_of))
            .collect();
        // No day before the first date a `Date` holds, so no opening point then.
        dates.extend(start.pred_opt());
        dates.sort_unstable();
        dates.dedup();
        let points: Vec<serde_json::Value> = dates
            .iter()
            .map(|d| {
                let t = if *d < start {
                    0
                } else {
                    (*d - start).num_days() + 1
                };
                let snap = mine.iter().find(|s| s.as_of == *d);
                serde_json::json!({
                    "date": d,
                    "pv_minor": ev::pv_after(&periods, start, t),
                    "ev_minor": snap.map(|s| s.ev_minor),
                    "ac_minor": snap.and_then(|s| s.ac_minor),
                })
            })
            .collect();
        curves.push(serde_json::json!({
            "currency": b.currency, "baseline_version": b.version, "bac_minor": bac,
            "snapshots": mine.len(), "points": points,
        }));
    }
    if p.format.as_deref() == Some("csv") {
        let mut out = String::from("currency,date,pv_minor,ev_minor,ac_minor\n");
        // A currency with no figures keeps one row, empty past its code, so the file does not just lack it.
        for currency in &unreadable {
            let _ = writeln!(out, "{currency},,,,");
        }
        for c in &curves {
            for pt in c["points"].as_array().into_iter().flatten() {
                let cell = |k: &str| pt[k].as_i64().map_or(String::new(), |n| n.to_string());
                let _ = writeln!(
                    out,
                    "{},{},{},{},{}",
                    c["currency"].as_str().unwrap_or(""),
                    pt["date"].as_str().unwrap_or(""),
                    cell("pv_minor"),
                    cell("ev_minor"),
                    cell("ac_minor")
                );
            }
        }
        return Ok((
            [
                (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
                (
                    header::CONTENT_DISPOSITION,
                    "attachment; filename=\"earned-value-series.csv\"",
                ),
            ],
            out,
        )
            .into_response());
    }
    format::json(serde_json::json!({
        "plan_pid": plan.pid,
        "curves": curves,
        "unreadable_currencies": unreadable,
        "note": "The planned-value curve is the whole baseline. Earned value and actual cost appear only on the days a snapshot was recorded (daily by the scheduler, or POST …/earned-value/snapshot): they carry no date at source, so the past cannot be reconstructed and is never filled in between.",
    }))
}

/// The most plans one roll-up works figures out for. Each takes several queries.
const MAX_ROLLUP_PLANS: usize = 500;

/// `root` and every live plan beneath it, at any depth, `root` first. `UNION` drops a plan already found, so a loop of
/// parents ends.
pub(crate) async fn subtree_ids(ctx: &AppContext, root: Uuid) -> Result<Vec<Uuid>> {
    Ok(sqlx::query_scalar(
        "WITH RECURSIVE tree(pid) AS (
             SELECT $1::uuid
             UNION
             SELECT p.pid FROM plans p JOIN tree t ON p.parent_pid = t.pid WHERE p.deleted_at IS NULL)
         SELECT tree.pid FROM tree LEFT JOIN plans p ON p.pid = tree.pid
         ORDER BY tree.pid <> $1::uuid, p.id",
    )
    .bind(root)
    .fetch_all(crate::db::pool(ctx))
    .await?)
}

/// The plans of a tree that are in `include`, at most [`MAX_ROLLUP_PLANS`], and how many more there are (AU-171). The
/// limit is taken after `include`, so a plan the caller cannot read neither uses it up nor shows in the count.
fn counted(mut tree: Vec<Uuid>, include: &std::collections::HashSet<Uuid>) -> (Vec<Uuid>, usize) {
    tree.retain(|p| include.contains(p));
    let past = tree.split_off(tree.len().min(MAX_ROLLUP_PLANS));
    (tree, past.len())
}

/// The figures for `plans`, summed **per currency**: one JSON entry per currency, and how many plans had
/// no figures. The one place the roll-up is computed, so the live roll-up, the portfolio view and the
/// director pack cannot differ. With `bac_thresholds`, a currency whose summed BAC is under its threshold
/// is reported as below the earned-value threshold, with no ratios.
pub(crate) async fn rollup_over(
    ctx: &AppContext,
    plans: &[Uuid],
    as_of: crate::datetime::Date,
    t: &Thresholds,
    source: AcSource,
    bac_thresholds: Option<&std::collections::BTreeMap<String, i64>>,
) -> Result<(Vec<serde_json::Value>, usize, usize)> {
    let mut totals = std::collections::BTreeMap::new();
    let mut eac: std::collections::BTreeMap<String, (i64, usize)> =
        std::collections::BTreeMap::new();
    let mut variants_used: std::collections::BTreeMap<
        String,
        std::collections::BTreeSet<&'static str>,
    > = std::collections::BTreeMap::new();
    let mut without = 0_usize;
    // Plans with a baselined currency that has no figures, so the totals below are short of it (AU-39).
    let mut left_out = 0_usize;
    for plan in plans {
        match compute_with(ctx, *plan, as_of, source).await? {
            Outcome::Figures {
                blocks,
                unreadable_currencies,
                ..
            } => {
                left_out += usize::from(!unreadable_currencies.is_empty());
                for (cur, _, b) in &blocks {
                    super::or_overflow(
                        evm::add(
                            &mut totals,
                            cur,
                            b.bac_minor,
                            b.pv_minor,
                            b.ev_minor,
                            b.ac_minor,
                        ),
                        "portfolio earned value totals",
                    )?;
                    let variants = evm::eac_variants(
                        b.bac_minor,
                        b.ev_minor,
                        b.ac_minor,
                        b.cpi.bp,
                        b.spi.bp,
                        None,
                    );
                    let (chosen, _) = evm::recommended(b.cpi.bp, b.spi.bp, t);
                    if let Some(e) = variants
                        .iter()
                        .find(|v| v.variant == chosen)
                        .and_then(|v| v.eac.minor)
                    {
                        let slot = eac.entry(cur.clone()).or_insert((0, 0));
                        slot.0 =
                            super::or_overflow(slot.0.checked_add(e), "estimate at completion")?;
                        slot.1 += 1;
                        variants_used.entry(cur.clone()).or_default().insert(chosen);
                    }
                }
            }
            _ => without += 1,
        }
    }
    let currencies = totals
        .iter()
        .map(|(cur, tot)| {
            if let Some(map) = bac_thresholds
                && !evm::meets_bac_threshold(tot.bac_minor, cur, map)
            {
                return serde_json::json!({
                    "currency": cur, "state": "below EVM threshold",
                    "bac_minor": tot.bac_minor, "threshold_minor": map.get(cur),
                    "reason": "the budget at completion is under the inclusion threshold for this currency, so no ratios are shown",
                });
            }
            let spi = evm::ratio_bp(tot.ev_minor, tot.pv_minor);
            let cpi = (tot.plans_without_ac == 0)
                .then(|| evm::ratio_bp(tot.ev_minor, tot.ac_minor))
                .flatten();
            let (eac_minor, eac_plans) = eac.get(cur).copied().unwrap_or((0, 0));
            serde_json::json!({
                "currency": cur, "state": "included", "totals": tot,
                "ac_source": source.token(),
                "spi": { "bp": spi, "rag": rag_json(evm::rag_ratio(spi, t)) },
                "cpi": { "bp": cpi, "rag": rag_json(evm::rag_ratio(cpi, t)),
                         "absent": (cpi.is_none()).then_some("cost_unknown_for_some_plans_or_zero") },
                "eac": { "minor": (eac_plans == tot.plans).then_some(eac_minor), "plans_counted": eac_plans, "plans_total": tot.plans,
                         "variants_used": variants_used.get(cur).map_or_default(|v| v.iter().copied().collect::<Vec<_>>()),
                         "note": "the sum of each plan's own recommended EAC; absent unless every plan has one" },
                "vac_minor": (eac_plans == tot.plans).then(|| tot.bac_minor - eac_minor),
            })
        })
        .collect();
    Ok((currencies, without, left_out))
}

/// `GET /api/plans/{pid}/earned-value/rollup` — the plan and everything beneath it,
/// summed **per currency**. Plans the caller cannot read are left out without a
/// trace; plans with no figures are counted, not guessed at.
#[debug_handler]
async fn rollup(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
) -> Result<Response> {
    let root = super::governance::find_item(&ctx, &pid).await?;
    let as_of = crate::tz::deployment_today();
    let (t, defaulted) = thresholds();
    let all = subtree_ids(&ctx, root.pid).await?;
    let readable = super::plan_access::readable_plans(&ctx, &caller, &all).await;
    let (plans, not_counted) = counted(all, &readable);
    let (currencies, without, left_out) =
        rollup_over(&ctx, &plans, as_of, &t, AcSource::BudgetLines, None).await?;
    format::json(serde_json::json!({
        "root_plan_pid": root.pid, "as_of": as_of, "currencies": currencies,
        "plans_without_figures": without,
        "plans_with_a_currency_left_out": left_out,
        "truncated": not_counted > 0,
        "plans_not_counted": not_counted,
        "thresholds": { "values": t, "source": if defaulted { "default" } else { "PROJECT_PORTFOLIO_MANAGEMENT_EV_THRESHOLDS" } },
        "note": "Summed per currency, never across currencies. A partial cost (some plans with no recorded cost) gives no CPI rather than a flattering one. At most 500 plans are counted, at any depth; truncated and plans_not_counted say when there are more. Plans you cannot read are not included.",
    }))
}

/// Where the pack takes actual cost from: `PROJECT_PORTFOLIO_MANAGEMENT_EVM_AC_SOURCE`
/// (`budget_lines`, `labour` or `both`), default `budget_lines`.
pub(crate) fn pack_ac_source() -> AcSource {
    std::env::var("PROJECT_PORTFOLIO_MANAGEMENT_EVM_AC_SOURCE")
        .ok()
        .as_deref()
        .and_then(AcSource::parse)
        .unwrap_or(AcSource::BudgetLines)
}

/// The earned-value section over the programmes in `include`: for each, its roll-up per currency,
/// with currencies under the inclusion threshold reported as below it. Figures come from
/// [`rollup_over`], the same code as `GET …/earned-value/rollup`.
///
/// # Errors
///
/// When a database read fails.
pub(crate) async fn portfolio_section(
    ctx: &AppContext,
    include: &std::collections::HashSet<Uuid>,
    as_of: crate::datetime::Date,
    source: AcSource,
) -> Result<serde_json::Value> {
    let (t, defaulted) = thresholds();
    let (bac, bac_bad) = evm::parse_bac_thresholds(
        std::env::var("PROJECT_PORTFOLIO_MANAGEMENT_EVM_BAC_THRESHOLDS")
            .ok()
            .as_deref(),
    );
    let mut progs: Vec<plans::Model> =
        sqlx::query_as::<_, plans::Model>("SELECT * FROM plans WHERE deleted_at IS NULL")
            .fetch_all(crate::db::pool(ctx))
            .await?
            .into_iter()
            .filter(|p| p.kind.as_deref() == Some("Program") && include.contains(&p.pid))
            .collect();
    progs.sort_by(|a, b| a.name.cmp(&b.name).then(a.pid.cmp(&b.pid)));
    let methods: std::collections::HashMap<Uuid, String> =
        sqlx::query_as::<_, (Uuid, String)>("SELECT plan_pid, method FROM programme_profiles")
            .fetch_all(crate::db::pool(ctx))
            .await?
            .into_iter()
            .collect();
    let mut out = Vec::new();
    for p in &progs {
        let (plans, not_counted) = counted(subtree_ids(ctx, p.pid).await?, include);
        let mut entry = serde_json::json!({ "plan_pid": p.pid, "name": p.name,
            "truncated": not_counted > 0, "plans_not_counted": not_counted });
        // A product programme reports burn-up and flow, not earned value (EX-14).
        if methods.get(&p.pid).map(String::as_str) == Some("product") {
            entry["method"] = "product".into();
            if let Some(f) = product_flow(ctx, &plans, as_of).await? {
                entry["state"] = "product".into();
                entry["flow"] = serde_json::to_value(&f).unwrap_or_default();
            } else {
                entry["state"] = "no_flow_data".into();
                entry["reason"] = "this product programme has no tasks yet, so there is no burn-up or flow to show".into();
            }
            out.push(entry);
            continue;
        }
        let (currencies, without, left_out) =
            rollup_over(ctx, &plans, as_of, &t, source, Some(&bac)).await?;
        entry["plans_without_figures"] = without.into();
        entry["plans_with_a_currency_left_out"] = left_out.into();
        entry["method"] = "evm".into();
        if currencies.is_empty() && left_out > 0 {
            entry["state"] = "unreadable_baseline".into();
            entry["reason"] =
                "the programme has budget baselines whose figures cannot be worked out".into();
        } else if currencies.is_empty() {
            entry["state"] = "no_baseline".into();
            entry["reason"] = "no plan in the programme has a phased budget baseline with something to measure percent complete against, so there are no earned-value figures".into();
        } else {
            entry["currencies"] = currencies.into();
        }
        out.push(entry);
    }
    Ok(serde_json::json!({
        "as_of": as_of,
        "ac_source": source.token(),
        "bac_inclusion_threshold": {
            "minor_by_currency": bac,
            "configured": !bac.is_empty(),
            "setting_unusable_so_none_applied": bac_bad,
            "note": "A programme whose summed budget at completion in a currency is under its threshold is shown as below the earned-value threshold, with no ratios. With no threshold set, every programme with figures is included.",
        },
        "ratio_thresholds": { "values": t, "source": if defaulted { "default" } else { "PROJECT_PORTFOLIO_MANAGEMENT_EV_THRESHOLDS" } },
        "programmes": out,
        "note": "Per programme, summed per currency, never across currencies. The figures are those of GET /api/plans/{pid}/earned-value/rollup for the same date, restricted to plans that are neither private nor marked in the pack. A programme with no baseline is no_baseline, not zero. A programme whose reporting method is product (EX-14) shows burn-up and throughput of its tasks instead of earned value, never a blank.",
    }))
}

/// The burn-up and flow of the tasks of `plans` (live, not deleted, not hammocks).
async fn product_flow(
    ctx: &AppContext,
    plans: &[Uuid],
    as_of: crate::datetime::Date,
) -> Result<Option<crate::product_flow::Flow>> {
    type At = crate::datetime::OffsetDateTime;
    let rows: Vec<(At, Option<At>)> = sqlx::query_as(
        "SELECT created_at, done_at FROM tasks
         WHERE plan_pid = ANY($1) AND deleted_at IS NULL AND is_hammock = $2",
    )
    .bind(plans)
    .bind(false)
    .fetch_all(crate::db::pool(ctx))
    .await?;
    let items: Vec<crate::product_flow::Item> = rows
        .iter()
        .map(|(created, done)| crate::product_flow::Item {
            created: crate::tz::deployment_date(created.to_utc()),
            done: done.map(|d| crate::tz::deployment_date(d.to_utc())),
        })
        .collect();
    Ok(crate::product_flow::flow(&items, as_of, 8))
}

/// `GET /api/portfolio-earned-value[?ac=]` — earned value over the threshold for the programmes you can read.
#[debug_handler]
async fn portfolio(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Query(q): Query<EarnedValueParams>,
) -> Result<Response> {
    let source = asked_source(&q, &caller)?;
    let all: Vec<Uuid> = sqlx::query_scalar("SELECT pid FROM plans WHERE deleted_at IS NULL")
        .fetch_all(crate::db::pool(&ctx))
        .await?;
    let readable = super::plan_access::readable_plans(&ctx, &caller, &all).await;
    format::json(portfolio_section(&ctx, &readable, crate::tz::deployment_today(), source).await?)
}

/// The earned-value routes.
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/plans/{pid}/earned-value", get(earned_value))
        .add("/plans/{pid}/earned-value/forecast", get(forecast))
        .add("/plans/{pid}/earned-value/series", get(series))
        .add("/plans/{pid}/earned-value/rollup", get(rollup))
        .add("/portfolio-earned-value", get(portfolio))
        .add("/plans/{pid}/earned-value/snapshot", post(snapshot))
        .add("/plans/{pid}/earned-value-settings", put(put_settings))
        .add(
            "/plans/{pid}/tasks/{t_pid}/percent-complete",
            put(put_percent),
        )
}
