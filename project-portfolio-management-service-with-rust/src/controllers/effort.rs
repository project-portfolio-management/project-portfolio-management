//! **Recorded effort** and **utilization** — the surface over
//! [`crate::effort`] (entity spec §9.2c / FR-28, FR-35).
//!
//! # What this deliberately does not serve
//!
//! Per-person **utilization** is here, by the owner decision of
//! 2026-08-25. Per-person **cycle time, throughput and flow
//! efficiency** are not, and there is no endpoint from which they could
//! be derived by arithmetic — that refusal
//! (`agents/share/time-based-analysis.md` §7.1) was narrowed, not
//! repealed.
//!
//! # Why the roll-ups are not sorted by utilization
//!
//! Obligation 4: it is never the sole ranking key. The per-person view
//! returns in a stable `actor_ref` order and ships each figure beside
//! its numerator, its denominator, and the deduction that produced the
//! denominator — so a reader has to look at the working, not just the
//! ratio.

use super::unprocessable;
use crate::prelude::*;
use axum::http::HeaderMap;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use uuid::Uuid;

use super::find_live_plan as find_plan;
use crate::auth::MaybeAuthUser;
use crate::effort as rules;
use crate::models::_entities::{non_working_periods, time_entries, working_time_configs};
use crate::models::audit_logs::Model as AuditModel;

/// Rows scanned per read.
const MAX_ROWS: i64 = 5000;

/// Default window for a utilization read.
const DEFAULT_WINDOW_DAYS: i64 = 28;

/// `POST /api/plans/{pid}/time-entries` body.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct EntryPayload {
    /// `person:` or `worker:` URN of who spent the effort (a reference, not a name).
    actor_ref: String,
    /// Calendar date the effort was spent on; an approved timesheet week rejects new entries.
    spent_on: crate::datetime::Date,
    /// Minutes spent, 1 to 1440 (one day).
    minutes: i64,
    /// Task the effort belongs to; absent means plan-level effort not tied to a task.
    #[serde(default)]
    task_pid: Option<Uuid>,
    /// Effort category token; unknown or absent values are normalized by the effort rules.
    #[serde(default)]
    category: Option<String>,
    /// Whether the time is billable; defaults to false.
    #[serde(default)]
    billable: bool,
    /// Free-text note on the entry; absent means none.
    #[serde(default)]
    note: Option<String>,
}

/// `POST /api/plans/{pid}/time-entries` — record effort.
#[debug_handler]
async fn create_entry(
    Path(pid): Path<String>,
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Json(payload): Json<EntryPayload>,
) -> Result<Response> {
    let plan = find_plan(&ctx, &pid).await?;
    if !payload.actor_ref.starts_with("person:") && !payload.actor_ref.starts_with("worker:") {
        return Err(unprocessable("actor_ref must be a person: or worker: URN"));
    }
    // A day has 1440 minutes. More than that against one date is a
    // typo or a fabrication, and either way it is not effort.
    if payload.minutes <= 0 || payload.minutes > 1_440 {
        return Err(unprocessable(
            "minutes must be between 1 and 1440 — a single day cannot hold more",
        ));
    }

    // Time counts on the task it names, so that task must be this plan's.
    if let Some(task) = payload.task_pid {
        let known = sqlx::query(
            "SELECT 1 FROM tasks WHERE pid = $1 AND plan_pid = $2 AND deleted_at IS NULL LIMIT 1",
        )
        .bind(task)
        .bind(plan.pid)
        .fetch_optional(crate::db::pool(&ctx))
        .await?
        .is_some();
        if !known {
            return Err(unprocessable("task_pid is not a task of this plan"));
        }
    }
    let mut tx = crate::db::begin(&ctx).await?;
    // LT-11: an approved week is locked against new entries, checked under the week's lock.
    if super::timesheets::week_is_locked(&mut tx, &payload.actor_ref, payload.spent_on).await? {
        return Err(Error::CustomError(
            axum::http::StatusCode::CONFLICT,
            axa::error::ErrorDetail::new(
                "conflict",
                "that person's week is approved and locked; it cannot take new entries",
            ),
        ));
    }
    let row_pid: Uuid = sqlx::query_scalar(
        "INSERT INTO time_entries
             (pid, plan_pid, task_pid, actor_ref, spent_on, minutes, category, billable, note, deleted_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, NULL)
         RETURNING pid",
    )
    .bind(Uuid::new_v4())
    .bind(plan.pid)
    .bind(payload.task_pid)
    .bind(&payload.actor_ref)
    .bind(payload.spent_on)
    .bind(payload.minutes)
    .bind(rules::EffortCategory::parse(payload.category.as_deref()).token())
    .bind(payload.billable)
    .bind(&payload.note)
    .fetch_one(tx.conn())
    .await?;

    AuditModel::record_on(tx.conn(), plan.pid, "effort_recorded", caller.actor(), None)
        .await
        .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(serde_json::json!({ "pid": row_pid.to_string() }))
}

/// `GET /api/plans/{pid}/time-entries` — newest first.
#[debug_handler]
async fn list_entries(Path(pid): Path<String>, State(ctx): State<AppContext>) -> Result<Response> {
    let plan = find_plan(&ctx, &pid).await?;
    let limit = usize::try_from(MAX_ROWS).unwrap_or(usize::MAX);
    let mut rows: Vec<time_entries::Model> = sqlx::query_as(
        "SELECT * FROM time_entries WHERE plan_pid = $1 AND deleted_at IS NULL ORDER BY spent_on DESC, id DESC LIMIT $2",
    )
    .bind(plan.pid)
    .bind(super::one_more(limit))
    .fetch_all(crate::db::pool(&ctx))
    .await?;
    let truncated = super::cut(&mut rows, limit);
    Ok(super::say_cut(format::json(rows)?, truncated))
}

/// Reduce time-entry rows to the facts the effort rules roll up (actor, minutes, category, billable).
fn facts_of(rows: &[time_entries::Model]) -> Vec<rules::EffortFact> {
    rows.iter()
        .map(|row| rules::EffortFact {
            actor_ref: row.actor_ref.clone(),
            minutes: row.minutes,
            category: rules::EffortCategory::parse(Some(&row.category)),
            billable: row.billable,
        })
        .collect()
}

/// The roll-up of `rows`, or an error when a total does not fit an `i64`: the stored minutes are corrupt, and there is
/// no total to report (RCA-IN-6), not a bound.
fn totals_of(rows: &[time_entries::Model]) -> Result<rules::EffortTotals> {
    rules::totals(&facts_of(rows))
        .ok_or_else(|| Error::Message("the effort totals are outside the range of a figure".into()))
}

/// `GET /api/plans/{pid}/effort` — roll-ups per plan, per task and per
/// assignee, every one labelled **asserted**.
#[debug_handler]
async fn effort_rollup(
    Path(pid): Path<String>,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
) -> Result<Response> {
    let plan = find_plan(&ctx, &pid).await?;
    // One row more than the limit, to say whether the totals stop short (AU-24).
    let mut rows: Vec<time_entries::Model> = sqlx::query_as(
        "SELECT * FROM time_entries WHERE plan_pid = $1 AND deleted_at IS NULL ORDER BY id LIMIT $2",
    )
    .bind(plan.pid)
    .bind(MAX_ROWS + 1)
    .fetch_all(crate::db::pool(&ctx))
    .await?;
    let limit = usize::try_from(MAX_ROWS).unwrap_or(usize::MAX);
    let truncated = rows.len() > limit;
    rows.truncate(limit);

    let mut by_actor: std::collections::BTreeMap<String, Vec<time_entries::Model>> =
        std::collections::BTreeMap::new();
    let mut by_task: std::collections::BTreeMap<String, Vec<time_entries::Model>> =
        std::collections::BTreeMap::new();
    for row in &rows {
        by_actor
            .entry(row.actor_ref.clone())
            .or_default()
            .push(row.clone());
        if let Some(task_pid) = row.task_pid {
            by_task
                .entry(task_pid.to_string())
                .or_default()
                .push(row.clone());
        }
    }

    let plan_totals = totals_of(&rows)?;
    let assignees = by_actor
        .iter()
        .map(|(actor, entries)| {
            Ok(serde_json::json!({ "actor_ref": actor, "totals": totals_of(entries)? }))
        })
        .collect::<Result<Vec<_>>>()?;
    let tasks = by_task
        .iter()
        .map(|(task, entries)| {
            Ok(serde_json::json!({ "task_pid": task, "totals": totals_of(entries)? }))
        })
        .collect::<Result<Vec<_>>>()?;
    let body = serde_json::json!({
        "plan_pid": plan.pid.to_string(),
        "plan": plan_totals,
        // Stable key order, and deliberately not sorted by size:
        // obligation 4, never the sole ranking key.
        "by_assignee": assignees,
        "by_task": tasks,
        "truncated": truncated,
        "as_of": crate::datetime::Timestamp::now(),
    });
    let etag = super::etag_of(&body);
    super::conditional_json(&headers, &etag, &body)
}

/// `POST /api/working-time` body.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct WorkingTimePayload {
    /// `plan:` and a plan's pid for that plan's own working time; absent is the organization's default. A second
    /// declaration for the same scope replaces the first.
    #[serde(default)]
    scope_ref: Option<String>,
    /// Working minutes in a day, 1 to 1440.
    minutes_per_day: i32,
    /// Working days in a week, 1 to 7.
    working_days_per_week: i32,
}

/// The working times in force: the organization's, and the plans' own.
pub(crate) struct WorkingTimes(HashMap<Option<Uuid>, working_time_configs::Model>);

impl WorkingTimes {
    /// The plan's own working time, else the organization's; `None` when neither is declared.
    pub(crate) fn in_force(&self, plan: Option<Uuid>) -> Option<&working_time_configs::Model> {
        self.0.get(&plan).or_else(|| self.0.get(&None))
    }
}

/// The scope a plan's own working time is stored under.
fn plan_scope(plan: Uuid) -> String {
    format!("plan:{plan}")
}

/// Read the organization's working time and those of `plans`: the latest of each scope, since a version before AU-169
/// could leave two for the organization.
pub(crate) async fn working_times(ctx: &AppContext, plans: &[Uuid]) -> Result<WorkingTimes> {
    let rows: Vec<working_time_configs::Model> = sqlx::query_as(
        "SELECT * FROM working_time_configs
         WHERE deleted_at IS NULL AND (scope_ref IS NULL OR scope_ref = ANY($1::text[]))
         ORDER BY id",
    )
    .bind(plans.iter().copied().map(plan_scope).collect::<Vec<_>>())
    .fetch_all(crate::db::pool(ctx))
    .await?;
    Ok(WorkingTimes(
        rows.into_iter()
            .map(|row| (row.scope_ref.as_deref().and_then(plan_of_scope), row))
            .collect(),
    ))
}

/// The plan a `plan:<pid>` scope names.
fn plan_of_scope(scope: &str) -> Option<Uuid> {
    scope
        .strip_prefix("plan:")
        .and_then(|p| Uuid::parse_str(p).ok())
}

/// `POST /api/working-time` — declare the capacity basis of the organization or of one plan, in place of the last.
#[debug_handler]
async fn set_working_time(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Json(payload): Json<WorkingTimePayload>,
) -> Result<Response> {
    if payload.minutes_per_day <= 0 || payload.minutes_per_day > 1_440 {
        return Err(unprocessable("minutes_per_day must be between 1 and 1440"));
    }
    if !(1..=7).contains(&payload.working_days_per_week) {
        return Err(unprocessable(
            "working_days_per_week must be between 1 and 7",
        ));
    }
    let scope_ref = match payload.scope_ref.as_deref() {
        None => None,
        Some(scope) => {
            let plan = plan_of_scope(scope).ok_or_else(|| {
                unprocessable("scope_ref is plan: and a plan's pid, or absent for the organization")
            })?;
            super::plan_access::require_readable(&ctx, &caller, plan).await?;
            Some(plan_scope(plan))
        }
    };
    let mut tx = crate::db::begin(&ctx).await?;
    // One working time is in force per scope: a correction retires the one before it, in the same transaction (AU-169).
    let key = scope_ref.as_deref().unwrap_or("organization");
    super::advisory_lock_on(&mut tx, "working_time", key).await?;
    let retired: Vec<Uuid> = sqlx::query_scalar(
        "UPDATE working_time_configs SET deleted_at = now(), updated_at = now()
         WHERE deleted_at IS NULL AND scope_ref IS NOT DISTINCT FROM $1
         RETURNING pid",
    )
    .bind(&scope_ref)
    .fetch_all(tx.conn())
    .await?;
    for pid in retired {
        AuditModel::record_on(
            tx.conn(),
            pid,
            "working_time_replaced",
            caller.actor(),
            None,
        )
        .await
        .map_err(super::audit_failed)?;
    }
    let row_pid: Uuid = sqlx::query_scalar(
        "INSERT INTO working_time_configs (pid, scope_ref, minutes_per_day, working_days_per_week, deleted_at)
         VALUES ($1, $2, $3, $4, NULL)
         RETURNING pid",
    )
    .bind(Uuid::new_v4())
    .bind(&scope_ref)
    .bind(payload.minutes_per_day)
    .bind(payload.working_days_per_week)
    .fetch_one(tx.conn())
    .await?;
    AuditModel::record_on(
        tx.conn(),
        row_pid,
        "working_time_declared",
        caller.actor(),
        None,
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(serde_json::json!({ "pid": row_pid.to_string() }))
}

/// `POST /api/non-working` body.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct NonWorkingPayload {
    /// `person:` reference of the person who is away.
    person_ref: String,
    /// First day of the period (inclusive).
    starts_on: crate::datetime::Date,
    /// Last day of the period (inclusive); not before `starts_on`.
    ends_on: crate::datetime::Date,
    /// One of `leave`, `holiday`, `study_leave` or `non_project_duty`.
    kind: String,
    /// Free-text note; absent means none.
    #[serde(default)]
    note: Option<String>,
}

/// `POST /api/non-working` — record leave or other non-working time.
///
/// This is what stops somebody on leave reporting 0% utilization, which
/// would read as measured idleness.
#[debug_handler]
async fn create_non_working(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Json(payload): Json<NonWorkingPayload>,
) -> Result<Response> {
    if !["leave", "holiday", "study_leave", "non_project_duty"].contains(&payload.kind.as_str()) {
        return Err(unprocessable(
            "kind must be leave, holiday, study_leave or non_project_duty",
        ));
    }
    if payload.ends_on < payload.starts_on {
        return Err(unprocessable("ends_on must not precede starts_on"));
    }
    let mut tx = crate::db::begin(&ctx).await?;
    let row_pid: Uuid = sqlx::query_scalar(
        "INSERT INTO non_working_periods (pid, person_ref, starts_on, ends_on, kind, note, deleted_at)
         VALUES ($1, $2, $3, $4, $5, $6, NULL)
         RETURNING pid",
    )
    .bind(Uuid::new_v4())
    .bind(&payload.person_ref)
    .bind(payload.starts_on)
    .bind(payload.ends_on)
    .bind(&payload.kind)
    .bind(&payload.note)
    .fetch_one(tx.conn())
    .await?;
    AuditModel::record_on(
        tx.conn(),
        row_pid,
        "non_working_recorded",
        caller.actor(),
        None,
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(serde_json::json!({ "pid": row_pid.to_string() }))
}

/// `GET /api/capacity/utilization` query.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct UtilizationParams {
    /// Grouping: `plan`, `team` or `person`; absent means `team`.
    #[serde(default)]
    by: Option<String>,
    /// Window length in days, counted back from today; absent means 28, and a value outside 1 to 366 is `422`.
    #[serde(default)]
    window_days: Option<i64>,
    /// Restrict the entries to one plan; absent includes all visible plans.
    #[serde(default)]
    plan_pid: Option<Uuid>,
}

/// Minutes of declared capacity in a window, from the config in force.
///
/// Integer arithmetic throughout, matching the rest of this crate: a
/// capacity denominator is the sort of figure people reconcile against
/// a payroll system, and a float would introduce a discrepancy nobody
/// could explain. `window_days × working_days ÷ 7 × minutes_per_day`,
/// with the division last so the truncation is a whole minute rather
/// than a fraction of a working week.
fn declared_minutes(config: Option<&working_time_configs::Model>, window_days: i64) -> i64 {
    let Some(config) = config else { return 0 };
    window_days
        .checked_mul(i64::from(config.working_days_per_week))
        .and_then(|d| d.checked_mul(i64::from(config.minutes_per_day)))
        .map_or(0, |total| total / 7)
}

/// The effort entries from `from` to `to` and the non-working periods that touch those days, each cut at [`MAX_ROWS`],
/// and whether either was cut.
async fn capacity_rows(
    ctx: &AppContext,
    (from, to): (crate::datetime::Date, crate::datetime::Date),
    plan_pid: Option<Uuid>,
    hidden: Vec<Uuid>,
) -> Result<(
    Vec<time_entries::Model>,
    Vec<non_working_periods::Model>,
    bool,
)> {
    // Hidden plans are left out in the query, so that they do not use up the row limit (AU-24).
    // One row past each limit, to say whether the figures stop short (AU-37).
    let mut entries = sqlx::query_as::<_, time_entries::Model>(
        "SELECT * FROM time_entries
         WHERE deleted_at IS NULL AND spent_on BETWEEN $1 AND $5
           AND ($2::uuid IS NULL OR plan_pid = $2) AND plan_pid <> ALL($4::uuid[])
         ORDER BY id
         LIMIT $3",
    )
    .bind(from)
    .bind(plan_pid)
    .bind(MAX_ROWS + 1)
    .bind(hidden)
    .bind(to)
    .fetch_all(crate::db::pool(ctx))
    .await?;

    let mut absences: Vec<non_working_periods::Model> = sqlx::query_as(
        "SELECT * FROM non_working_periods
         WHERE deleted_at IS NULL AND ends_on >= $1 AND starts_on <= $3
         ORDER BY id
         LIMIT $2",
    )
    .bind(from)
    .bind(MAX_ROWS + 1)
    .bind(to)
    .fetch_all(crate::db::pool(ctx))
    .await?;
    let limit = usize::try_from(MAX_ROWS).unwrap_or(usize::MAX);
    let truncated = entries.len() > limit || absences.len() > limit;
    entries.truncate(limit);
    absences.truncate(limit);
    Ok((entries, absences, truncated))
}

/// The week absences are read on: the plan's own calendar, else the deployment's working week.
async fn working_week(ctx: &AppContext, plan: Option<Uuid>) -> Result<crate::cpm::WorkCalendar> {
    if let Some(plan) = plan
        && let Some((weekdays, holidays)) = super::calendars::plan_calendar_spec(ctx, plan).await?
        && let Ok(own) = crate::calendars::build(&weekdays, &holidays)
    {
        return Ok(own);
    }
    Ok(
        crate::calendars::build(&crate::working_time::working_week(), &[])
            .unwrap_or_else(|_| crate::cpm::WorkCalendar::mon_fri()),
    )
}

/// One fact per person who recorded effort or was away on a working day of the window. Somebody entirely on leave has no
/// effort rows, and is listed so that the answer is "on leave" rather than a silent absence; somebody away on
/// none of its working days is not listed for it, as they would read as idle.
fn capacity_facts<'a>(
    entries: impl IntoIterator<Item = &'a time_entries::Model>,
    absences: impl IntoIterator<Item = &'a non_working_periods::Model>,
    declared: i64,
    days_away: impl Fn(&[(crate::datetime::Date, crate::datetime::Date)]) -> rules::DaysAway,
) -> Result<Vec<rules::CapacityFact>> {
    let mut effort: BTreeMap<&str, i64> = BTreeMap::new();
    for entry in entries {
        *effort.entry(&entry.actor_ref).or_default() += entry.minutes;
    }
    let mut spans: BTreeMap<&str, Vec<_>> = BTreeMap::new();
    for a in absences {
        spans
            .entry(&a.person_ref)
            .or_default()
            .push((a.starts_on, a.ends_on));
    }
    let mut away: BTreeMap<&str, i64> = BTreeMap::new();
    for (person, spans) in spans {
        let days = days_away(&spans);
        // By days, not minutes: with no working time declared they take nothing off, and the person is still away.
        if days.away > 0 {
            let minutes = super::or_overflow(days.minutes(declared), "absence minutes")?;
            effort.entry(person).or_insert(0);
            away.insert(person, minutes);
        }
    }
    Ok(effort
        .into_iter()
        .map(|(person, effort_minutes)| rules::CapacityFact {
            actor_ref: person.to_string(),
            declared_minutes: declared,
            non_working_minutes: away.get(person).copied().unwrap_or(0),
            effort_minutes,
        })
        .collect())
}

/// The longest window utilization is read over, in days.
const MAX_WINDOW_DAYS: i64 = 366;

/// `by=plan`: one group figure for each plan with effort in the window that the caller may read, in plan order. A
/// plan's figure is over the people who recorded effort on it, their absences, its working time and its calendar, and
/// is withheld for a small group as a team's is (AU-270). Also the people counted across those plans, and how many
/// plans were left out as unreadable.
async fn plan_figures(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
    (entries, absences): (&[time_entries::Model], &[non_working_periods::Model]),
    (from, to): (crate::datetime::Date, crate::datetime::Date),
    window_days: i64,
    (floor, min_people): (i64, usize),
) -> Result<(Vec<serde_json::Value>, usize, usize)> {
    let mut by_plan: BTreeMap<Uuid, Vec<&time_entries::Model>> = BTreeMap::new();
    for entry in entries {
        by_plan.entry(entry.plan_pid).or_default().push(entry);
    }
    let mut away: BTreeMap<&str, Vec<&non_working_periods::Model>> = BTreeMap::new();
    for absence in absences {
        away.entry(&absence.person_ref).or_default().push(absence);
    }
    let pids: Vec<Uuid> = by_plan.keys().copied().collect();
    let readable = super::plan_access::readable_plans(ctx, caller, &pids).await;
    let times = working_times(ctx, &pids).await?;
    let mut calendars = super::calendars::plan_calendar_specs(ctx, &pids).await?;
    let deployment = working_week(ctx, None).await?;

    let mut rows = Vec::new();
    let mut counted: BTreeSet<&str> = BTreeSet::new();
    let omitted = pids.iter().filter(|p| !readable.contains(p)).count();
    for (plan, entries) in by_plan {
        if !readable.contains(&plan) {
            continue;
        }
        let people: BTreeSet<&str> = entries.iter().map(|e| e.actor_ref.as_str()).collect();
        let own = calendars
            .remove(&plan)
            .and_then(|(weekdays, holidays)| crate::calendars::build(&weekdays, &holidays).ok());
        let week = own.as_ref().unwrap_or(&deployment);
        let facts = capacity_facts(
            entries.iter().copied(),
            people.iter().filter_map(|p| away.get(p)).flatten().copied(),
            declared_minutes(times.in_force(Some(plan)), window_days),
            |spans| rules::DaysAway::in_window(spans, from, to, |day| week.is_working(day)),
        )?;
        let figure = super::or_overflow(
            rules::group_utilization(&facts, floor, min_people),
            "group utilization",
        )?;
        let mut row = serde_json::to_value(figure).map_err(|e| Error::Any(e.into()))?;
        row["plan_pid"] = serde_json::json!(plan);
        row["people_counted"] = serde_json::json!(facts.len());
        rows.push(row);
        counted.extend(people);
    }
    Ok((rows, counted.len(), omitted))
}

/// `GET /api/capacity/utilization?by=plan|team|person` — effort against
/// declared capacity. `window_days` outside 1 to 366 is `422`.
///
/// **No per-person cycle time, throughput or flow efficiency is served
/// from here or derivable from what it returns.**
#[debug_handler]
async fn utilization(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Query(params): Query<UtilizationParams>,
    headers: HeaderMap,
) -> Result<Response> {
    let by = params.by.unwrap_or_else(|| "team".to_string());
    if !["plan", "team", "person"].contains(&by.as_str()) {
        return Err(unprocessable("by must be plan, team or person"));
    }
    let window_days = params.window_days.unwrap_or(DEFAULT_WINDOW_DAYS);
    if !(1..=MAX_WINDOW_DAYS).contains(&window_days) {
        return Err(unprocessable("window_days must be between 1 and 366"));
    }
    let scope = super::plan_access::HiddenScope::of_totals(&ctx, &caller).await?;
    // The window is that many days, the last of them today.
    let to = crate::tz::deployment_today();
    let from = super::date_before(to, window_days - 1, "window_days")?;

    let (entries, absences, truncated) =
        capacity_rows(&ctx, (from, to), params.plan_pid, scope.plan_pids()).await?;
    // WW-1.6: both thresholds are the deployment's; the answer says which were used.
    let floor = rules::floor_minutes();
    let min_people = rules::min_group_people();
    let suppression = serde_json::json!({ "floor_minutes": floor, "min_group_people": min_people });
    if by == "plan" {
        let (rows, people_counted, omitted) = plan_figures(
            &ctx,
            &caller,
            (&entries, &absences),
            (from, to),
            window_days,
            (floor, min_people),
        )
        .await?;
        let body = serde_json::json!({
            "by": by,
            "window_days": window_days,
            "utilization": rows,
            "people_counted": people_counted,
            "omitted_unreadable": omitted,
            "suppression": suppression,
            "truncated": truncated,
        });
        let etag = super::etag_of(&body);
        return super::conditional_json(&headers, &etag, &body);
    }
    let plan = params.plan_pid.filter(|p| !scope.plan(p));
    let times = working_times(&ctx, plan.as_slice()).await?;
    let declared = declared_minutes(times.in_force(plan), window_days);
    let week = working_week(&ctx, plan).await?;
    let facts = capacity_facts(&entries, &absences, declared, |spans| {
        rules::DaysAway::in_window(spans, from, to, |day| week.is_working(day))
    })?;

    let body = match by.as_str() {
        "person" => serde_json::json!({
            "by": "person",
            "window_days": window_days,
            // Stable order by actor, **not** sorted by utilization.
            "utilization": super::or_overflow(
                facts.iter().map(|f| rules::utilization(f, floor)).collect::<Option<Vec<_>>>(),
                "person utilization",
            )?,
            "suppression": suppression,
            "truncated": truncated,
            "note": "Utilization near or above 100% is a warning about the queue, \
                     not an achievement. No per-person cycle time, throughput or \
                     flow efficiency is served here or derivable from it.",
        }),
        _ => serde_json::json!({
            "by": by,
            "window_days": window_days,
            "utilization": super::or_overflow(
                rules::group_utilization(&facts, floor, min_people),
                "group utilization",
            )?,
            "people_counted": facts.len(),
            "suppression": suppression,
            "truncated": truncated,
        }),
    };
    let etag = super::etag_of(&body);
    super::conditional_json(&headers, &etag, &body)
}

/// The effort and utilization routes.
#[must_use]
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/plans/{pid}/time-entries", post(create_entry))
        .add("/plans/{pid}/time-entries", get(list_entries))
        .add("/plans/{pid}/effort", get(effort_rollup))
        .add("/working-time", post(set_working_time))
        .add("/non-working", post(create_non_working))
        .add("/capacity/utilization", get(utilization))
}
