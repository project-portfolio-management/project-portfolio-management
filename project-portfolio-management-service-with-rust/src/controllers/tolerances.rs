//! Project tolerances: how far a plan may drift on time, cost, risk and resources, and a red/amber/green view of
//! how much of each limit is used. Rules in [`crate::tolerances`]; inheritance in [`crate::inherit`].
//!
//! * `GET /api/plans/{pid}/tolerances`: the five dimensions in force for a plan (its own limit, else the nearest
//!   ancestor's), each with what was measured, how it was measured, and the colour.
//! * `PUT /api/plans/{pid}/tolerances/{dimension}`: set the plan's own limit for one dimension.
//! * `DELETE` (and a POST twin) `/api/plans/{pid}/tolerances/{dimension}`: remove it, so the plan inherits again.
//! * `GET /api/tolerances?status=&dimension=`: every plan the caller can read that has any tolerance, worst first.
//!
//! A limit with no usable measurement is `unknown`, never green. A figure that depends on other plans (the
//! over-booking of the plan's people) counts only the plans the caller can read, so it can differ between callers;
//! the answer says so.

use std::collections::{HashMap, HashSet};

use crate::datetime::Date;
use crate::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use super::governance::find_item;
use super::unprocessable;
use crate::auth::MaybeAuthUser;
use crate::inherit::{Source, resolve};
use crate::models::_entities::{allocations, plan_tolerances, plans, risks, schedule_baselines};
use crate::models::audit_logs::Model as AuditModel;
use crate::models::plans::Model as PlanModel;
use crate::tolerances::{self as rules, Dimension, Status};

/// Most plans the portfolio view measures in one request.
const BOARD_CAP: u64 = 200;
/// How far ahead over-booking is looked for, in days.
const BOOKING_WINDOW_DAYS: u64 = 90;

/// A measurement, or why there is none.
struct Measure {
    /// The measured value in the dimension's own unit (days, basis points, score or percent); None means it could not be measured, and `reason` says why.
    value: Option<i64>,
    /// Why there is no value; set exactly when `value` is None. Absent evidence is reported, never as zero.
    reason: Option<String>,
}

impl Measure {
    /// A successful measurement of `value`.
    const fn of(value: i64) -> Self {
        Self {
            value: Some(value),
            reason: None,
        }
    }
    /// No measurement, with the human-readable reason it is unavailable.
    fn none(reason: &str) -> Self {
        Self {
            value: None,
            reason: Some(reason.to_string()),
        }
    }
}

/// The critical-path forecast finish of the plan, or why there is none.
async fn forecast_finish(ctx: &AppContext, plan: Uuid) -> Result<Result<Date, Measure>> {
    let net = super::cpm::load_network(ctx, plan).await?;
    let Ok(result) = net.analyze(0) else {
        return Ok(Err(Measure::none(
            "the schedule has a dependency cycle, so there is no forecast finish",
        )));
    };
    Ok(result
        .project_finish
        .ok_or_else(|| Measure::none("no task could be scheduled, so there is no forecast finish")))
}

/// The last day a plan's target allows: a month or a year is meant to its end, and one stored with a time (before AU-29)
/// is read by its day.
fn target_day(text: &str) -> Option<Date> {
    let read = |text| crate::visibility::parse_flex_date(text, true);
    read(text).or_else(|| read(text.get(..10)?))
}

/// Time dimension: days the forecast finish is late against the plan's `target_date`, or no measure when there is no target or no forecast.
async fn measure_time(ctx: &AppContext, plan: &plans::Model) -> Result<Measure> {
    let target = plan
        .to_plan()
        .ok()
        .and_then(|p| p.target_date)
        .and_then(|d| target_day(&d));
    let Some(target) = target else {
        return Ok(Measure::none(
            "the plan has no target_date that can be read, to hold the forecast against",
        ));
    };
    Ok(match forecast_finish(ctx, plan.pid).await? {
        Ok(finish) => Measure::of(rules::days_late(finish, target)),
        Err(none) => none,
    })
}

/// Slip against the finish the plan's latest schedule baseline recorded.
async fn measure_schedule(ctx: &AppContext, plan: Uuid) -> Result<Measure> {
    let latest: Option<schedule_baselines::Model> = sqlx::query_as(
        "SELECT * FROM schedule_baselines WHERE plan_pid = $1 ORDER BY version DESC LIMIT 1",
    )
    .bind(plan)
    .fetch_optional(crate::db::pool(ctx))
    .await?;
    let Some(baseline) = latest else {
        return Ok(Measure::none(
            "the plan has no schedule baseline to hold the forecast against",
        ));
    };
    let Some(baseline_finish) = baseline.project_finish else {
        return Ok(Measure::none(
            "the latest schedule baseline could not place a finish date",
        ));
    };
    Ok(match forecast_finish(ctx, plan).await? {
        Ok(finish) => Measure::of(rules::days_late(finish, baseline_finish)),
        Err(none) => none,
    })
}

/// Why cost is unmeasured when the stored baseline cannot be totalled.
const UNREADABLE_BASELINE: &str =
    "the latest budget baseline's periods total more than the service can hold";

/// Cost dimension: overrun of the estimate at completion against the approved budget baseline total, in basis points. No measure when the estimate, baseline or a non-zero total is missing.
async fn measure_cost(ctx: &AppContext, plan: Uuid) -> Result<Measure> {
    let forecast = super::financials::forecast_of(ctx, plan).await?;
    if forecast.absent == Some(crate::financials::ForecastAbsent::UnreadableBaseline) {
        return Ok(Measure::none(UNREADABLE_BASELINE));
    }
    let Some(eac) = forecast.estimate_at_completion_minor else {
        return Ok(Measure::none(
            "there is no estimate at completion (no budget baseline or cost-to-complete observation)",
        ));
    };
    let Some(baseline) = super::financials::latest_baseline(ctx, plan).await? else {
        return Ok(Measure::none(
            "there is no approved budget baseline to hold the estimate against",
        ));
    };
    // A total no figure can hold leaves this dimension unmeasured, not the whole board failed (AU-57).
    let Some(total) = baseline
        .periods
        .iter()
        .try_fold(0_i64, |a, p| a.checked_add(p.planned_minor))
    else {
        return Ok(Measure::none(UNREADABLE_BASELINE));
    };
    Ok(rules::overrun_bps(eac, total).map_or_else(
        || Measure::none("the approved baseline totals zero, so an overrun has no percentage"),
        Measure::of,
    ))
}

/// Risk dimension: the highest score among open or mitigating risks. No risks recorded is a reason, not a score of zero.
async fn measure_risk(ctx: &AppContext, plan: Uuid) -> Result<Measure> {
    let rows: Vec<risks::Model> =
        sqlx::query_as("SELECT * FROM risks WHERE plan_pid = $1 AND deleted_at IS NULL")
            .bind(plan)
            .fetch_all(crate::db::pool(ctx))
            .await?;
    if rows.is_empty() {
        return Ok(Measure::none(
            "no risks are recorded for the plan, which is not the same as no risk",
        ));
    }
    let worst = rows
        .iter()
        .filter(|r| matches!(r.status.as_str(), "open" | "mitigating"))
        .map(|r| rules::risk_score(r.probability, r.impact))
        .max()
        .unwrap_or(0);
    Ok(Measure::of(i64::from(worst)))
}

/// Over-booking of the plan's named, committed people over the next 90 days, across `readable` allocations.
fn measure_resources(readable: &[allocations::Model], plan: Uuid, today: Date) -> Measure {
    let named = |a: &allocations::Model| {
        !crate::portfolio_resources::is_placeholder(&a.person_ref) && a.booking != "proposed"
    };
    let mut people: Vec<&str> = readable
        .iter()
        .filter(|a| a.plan_pid == plan && named(a))
        .map(|a| a.person_ref.as_str())
        .collect();
    people.sort_unstable();
    people.dedup();
    if people.is_empty() {
        return Measure::none("no named, committed people are booked on the plan");
    }
    let Some(to) = today.checked_add_days(crate::datetime::Days::new(BOOKING_WINDOW_DAYS - 1))
    else {
        return Measure::none("the booking window is outside the range of dates");
    };
    let worst = people
        .iter()
        .map(|person| {
            let bookings: Vec<rules::Booking> = readable
                .iter()
                .filter(|a| a.person_ref == *person && named(a))
                .map(|a| (a.start_date, a.end_date, a.percent))
                .collect();
            rules::peak_overbooking(&bookings, today, to)
        })
        .max()
        .unwrap_or(0);
    Measure::of(worst)
}

/// The live allocations the caller may read (their plans are readable).
async fn readable_allocations(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
) -> Result<Vec<allocations::Model>> {
    let rows = crate::models::visibility::all_allocations_with_placeholders(ctx).await?;
    let mut pids: Vec<Uuid> = rows.iter().map(|a| a.plan_pid).collect();
    pids.sort();
    pids.dedup();
    let readable = super::plan_access::readable_plans(ctx, caller, &pids).await;
    Ok(rows
        .into_iter()
        .filter(|a| readable.contains(&a.plan_pid))
        .collect())
}

/// Every tolerance row of `plans`, keyed by `(plan, dimension)`.
async fn rows_for(
    ctx: &AppContext,
    plan_pids: Vec<Uuid>,
) -> Result<HashMap<(Uuid, String), plan_tolerances::Model>> {
    let rows: Vec<plan_tolerances::Model> =
        sqlx::query_as("SELECT * FROM plan_tolerances WHERE plan_pid = ANY($1)")
            .bind(plan_pids)
            .fetch_all(crate::db::pool(ctx))
            .await?;
    Ok(rows
        .into_iter()
        .map(|r| ((r.plan_pid, r.dimension.clone()), r))
        .collect())
}

/// The five dimensions in force for one plan, measured and coloured.
async fn picture(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
    plan: &plans::Model,
    allocs: &[allocations::Model],
) -> Result<Value> {
    let ancestors = PlanModel::ancestor_pids(ctx, plan.pid).await?;
    let mut chain = vec![plan.pid];
    chain.extend(&ancestors);
    let rows = rows_for(ctx, chain).await?;
    let today = crate::tz::deployment_today();
    // Live escalations that cite a tolerance dimension, so a red one nobody has escalated is visible.
    let mut escalated: HashMap<String, usize> = HashMap::new();
    let cited: Vec<Option<String>> = sqlx::query_scalar(
        "SELECT tolerance_dimension FROM escalations
         WHERE plan_pid = $1 AND deleted_at IS NULL AND reason_kind = 'tolerance'
           AND status IN ('open', 'acknowledged')",
    )
    .bind(plan.pid)
    .fetch_all(crate::db::pool(ctx))
    .await?;
    for d in cited.into_iter().flatten() {
        *escalated.entry(d).or_insert(0) += 1;
    }
    let mut needs_escalation = false;
    let mut dimensions = Vec::new();
    let mut statuses = Vec::new();
    for dim in Dimension::ALL {
        let own = rows
            .get(&(plan.pid, dim.token().to_string()))
            .map(|r| r.pid);
        let up: Vec<(Uuid, Option<Uuid>)> = ancestors
            .iter()
            .map(|a| (*a, rows.get(&(*a, dim.token().to_string())).map(|r| r.pid)))
            .collect();
        let r = resolve(plan.pid, own, &up);
        let row = r.value.and_then(|pid| rows.values().find(|x| x.pid == pid));
        let Some(row) = row else {
            statuses.push(Status::NotSet);
            dimensions.push(json!({
                "dimension": dim.token(), "unit": dim.unit(), "basis": dim.basis(),
                "status": Status::NotSet, "limit": null, "source": Source::None,
                "reason": "no limit is set for this plan or any plan above it",
            }));
            continue;
        };
        let measure = match dim {
            Dimension::Time => measure_time(ctx, plan).await?,
            Dimension::Schedule => measure_schedule(ctx, plan.pid).await?,
            Dimension::Cost => measure_cost(ctx, plan.pid).await?,
            Dimension::Risk => measure_risk(ctx, plan.pid).await?,
            Dimension::Resources => measure_resources(allocs, plan.pid, today),
        };
        let (status, used) = rules::classify(
            measure.value,
            row.limit_value,
            i64::from(row.amber_from_percent),
        );
        statuses.push(status);
        let open_escalations = escalated.get(dim.token()).copied().unwrap_or(0);
        let escalation_needed = status == Status::Red && open_escalations == 0;
        needs_escalation |= escalation_needed;
        let from = r.from_plan.filter(|p| *p != plan.pid);
        let from_readable = match from {
            Some(p) => super::plan_access::readable_plans(ctx, caller, &[p])
                .await
                .contains(&p),
            None => true,
        };
        dimensions.push(json!({
            "dimension": dim.token(), "unit": dim.unit(), "basis": dim.basis(),
            "status": status, "limit": row.limit_value, "amber_from_percent": row.amber_from_percent,
            "measured": measure.value, "usage_percent": used, "reason": measure.reason,
            "source": r.source, "from_plan_pid": if from_readable { from } else { None },
            "note": row.note,
            "open_escalations": open_escalations, "escalation_needed": escalation_needed,
        }));
    }
    Ok(json!({
        "plan_pid": plan.pid, "plan_name": plan.name, "overall": rules::overall(&statuses),
        "escalation_needed": needs_escalation,
        "as_of": crate::datetime::Timestamp::now(), "dimensions": dimensions,
        "how_to_read": "Green: below amber_from_percent of the limit. Amber: from there up to the limit. Red: beyond it. \
    Unknown: a limit is set but could not be measured (the reason says why); it is never shown as green. not_set: no limit here or above.",
    }))
}

/// `GET /api/plans/{pid}/tolerances`.
#[debug_handler]
async fn get_plan(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
) -> Result<Response> {
    let plan = find_item(&ctx, &pid).await?;
    let allocs = readable_allocations(&ctx, &caller).await?;
    format::json(picture(&ctx, &caller, &plan, &allocs).await?)
}

/// `PUT /api/plans/{pid}/tolerances/{dimension}` body.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct SetBody {
    /// The limit for the dimension, in the dimension's unit; validated by the tolerance rules.
    limit: i64,
    /// Percentage of the limit at which status turns amber; absent uses the default.
    #[serde(default)]
    amber_from_percent: Option<i64>,
    /// Optional note explaining the tolerance; trimmed, and blank is stored as none.
    #[serde(default)]
    note: Option<String>,
}

/// Parse a dimension token from the URL or query, or answer 422 listing the valid dimensions.
fn dimension_of(raw: &str) -> Result<Dimension> {
    Dimension::parse(raw).ok_or_else(|| {
        unprocessable(&format!(
            "dimension must be one of time, schedule, cost, risk, resources, not {raw:?}"
        ))
    })
}

/// The plan's own tolerance row for one dimension, if it has one.
async fn find_tolerance(
    ctx: &AppContext,
    plan: Uuid,
    dim: Dimension,
) -> Result<Option<plan_tolerances::Model>> {
    Ok(sqlx::query_as(
        "SELECT * FROM plan_tolerances WHERE plan_pid = $1 AND dimension = $2 LIMIT 1",
    )
    .bind(plan)
    .bind(dim.token())
    .fetch_optional(crate::db::pool(ctx))
    .await?)
}

/// Every live (not deleted) plan, oldest first.
async fn live_plans(ctx: &AppContext) -> Result<Vec<plans::Model>> {
    Ok(
        sqlx::query_as("SELECT * FROM plans WHERE deleted_at IS NULL ORDER BY id")
            .fetch_all(crate::db::pool(ctx))
            .await?,
    )
}

/// `PUT /api/plans/{pid}/tolerances/{dimension}`.
#[debug_handler]
async fn set_one(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path((pid, dimension)): Path<(String, String)>,
    Json(b): Json<SetBody>,
) -> Result<Response> {
    let plan = find_item(&ctx, &pid).await?;
    let dim = dimension_of(&dimension)?;
    let amber = b
        .amber_from_percent
        .unwrap_or(rules::DEFAULT_AMBER_FROM_PERCENT);
    let note = b
        .note
        .as_deref()
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .map(str::to_string);
    let problems = rules::problems(dim, b.limit, amber, note.as_deref());
    if !problems.is_empty() {
        return Err(unprocessable(&problems.join("; ")));
    }
    let existing = find_tolerance(&ctx, plan.pid, dim).await?;
    let amber = i32::try_from(amber).unwrap_or(75);
    let mut tx = crate::db::begin(&ctx).await?;
    if let Some(row) = existing {
        sqlx::query(
            "UPDATE plan_tolerances SET limit_value = $1, amber_from_percent = $2, note = $3, set_by = $4
             WHERE id = $5
             RETURNING id",
        )
        .bind(b.limit)
        .bind(amber)
        .bind(&note)
        .bind(caller.actor())
        .bind(row.id)
        .fetch_one(tx.conn())
        .await?;
    } else {
        sqlx::query(
            "INSERT INTO plan_tolerances (pid, plan_pid, dimension, limit_value, amber_from_percent, note, set_by)
             VALUES ($1, $2, $3, $4, $5, $6, $7)
             RETURNING id",
        )
        .bind(Uuid::new_v4())
        .bind(plan.pid)
        .bind(dim.token())
        .bind(b.limit)
        .bind(amber)
        .bind(&note)
        .bind(caller.actor())
        .fetch_one(tx.conn())
        .await?;
    }
    AuditModel::record_on(
        tx.conn(),
        plan.pid,
        "tolerance_set",
        caller.actor(),
        Some(json!({ "dimension": dim.token(), "limit": b.limit, "amber_from_percent": amber })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    let allocs = readable_allocations(&ctx, &caller).await?;
    format::json(picture(&ctx, &caller, &plan, &allocs).await?)
}

/// `DELETE /api/plans/{pid}/tolerances/{dimension}` and its POST twin.
#[debug_handler]
async fn remove_one(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path((pid, dimension)): Path<(String, String)>,
) -> Result<Response> {
    let plan = find_item(&ctx, &pid).await?;
    let dim = dimension_of(&dimension)?;
    let row = find_tolerance(&ctx, plan.pid, dim)
        .await?
        .ok_or(Error::NotFound)?;
    let mut tx = crate::db::begin(&ctx).await?;
    sqlx::query("DELETE FROM plan_tolerances WHERE id = $1")
        .bind(row.id)
        .execute(tx.conn())
        .await?;
    AuditModel::record_on(
        tx.conn(),
        plan.pid,
        "tolerance_removed",
        caller.actor(),
        Some(json!({ "dimension": dim.token() })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    let allocs = readable_allocations(&ctx, &caller).await?;
    format::json(picture(&ctx, &caller, &plan, &allocs).await?)
}

/// `GET /api/tolerances` query.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct BoardQuery {
    /// Filter to one status: green, amber, red, unknown or `not_set`; anything else is a 422.
    #[serde(default)]
    status: Option<String>,
    /// Filter to one dimension token; an unknown one is a 422.
    #[serde(default)]
    dimension: Option<String>,
}

/// The plans of `all` with a tolerance, of `dimension` when one is named, of their own or of a plan above them.
async fn with_a_tolerance(
    ctx: &AppContext,
    all: &[plans::Model],
    dimension: Option<Dimension>,
) -> Result<Vec<Uuid>> {
    let limited: HashSet<Uuid> = sqlx::query_scalar(
        "SELECT DISTINCT plan_pid FROM plan_tolerances WHERE $1::text IS NULL OR dimension = $1",
    )
    .bind(dimension.map(Dimension::token))
    .fetch_all(crate::db::pool(ctx))
    .await?
    .into_iter()
    .collect();
    let parent: HashMap<Uuid, Option<Uuid>> = all.iter().map(|p| (p.pid, p.parent_pid)).collect();
    // The plan and at most 64 above it, as `PlanModel::ancestor_pids` walks them.
    let has = |start: Uuid| {
        std::iter::successors(Some(start), |at| parent.get(at).copied().flatten())
            .take(65)
            .any(|at| limited.contains(&at))
    };
    Ok(all.iter().map(|p| p.pid).filter(|p| has(*p)).collect())
}

/// The tolerance picture of each plan the caller can read that has a tolerance (at most [`BOARD_CAP`]), and whether more
/// were left out. A plan with none is passed over before the limit, so that it takes no place in it (AU-172).
pub(crate) async fn pictures(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
    dimension: Option<Dimension>,
) -> Result<(Vec<Value>, bool)> {
    let all = live_plans(ctx).await?;
    let pids = with_a_tolerance(ctx, &all, dimension).await?;
    let readable = super::plan_access::readable_plans(ctx, caller, &pids).await;
    let visible: Vec<&plans::Model> = all.iter().filter(|p| readable.contains(&p.pid)).collect();
    let truncated = visible.len() as u64 > BOARD_CAP;
    let allocs = readable_allocations(ctx, caller).await?;
    let mut out = Vec::new();
    for plan in visible
        .into_iter()
        .take(usize::try_from(BOARD_CAP).unwrap_or(usize::MAX))
    {
        out.push(picture(ctx, caller, plan, &allocs).await?);
    }
    Ok((out, truncated))
}

/// `GET /api/tolerances?status=&dimension=`: the readable plans that have any tolerance, worst first.
#[debug_handler]
async fn board(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Query(q): Query<BoardQuery>,
) -> Result<Response> {
    let want_status = match q.status.as_deref() {
        None => None,
        Some(s) => Some(
            ["green", "amber", "red", "unknown", "not_set"]
                .iter()
                .find(|x| **x == s)
                .copied()
                .ok_or_else(|| {
                    unprocessable("status must be green, amber, red, unknown or not_set")
                })?,
        ),
    };
    let want_dimension = q.dimension.as_deref().map(dimension_of).transpose()?;
    let (pictures, truncated) = pictures(&ctx, &caller, want_dimension).await?;
    let mut out: Vec<Value> = Vec::new();
    for p in pictures {
        let overall: Status =
            serde_json::from_value(p["overall"].clone()).unwrap_or(Status::NotSet);
        if overall == Status::NotSet {
            continue;
        }
        if let Some(want) = want_status
            && p["overall"] != want
        {
            continue;
        }
        if let Some(d) = want_dimension
            && !p["dimensions"].as_array().is_some_and(|ds| {
                ds.iter()
                    .any(|x| x["dimension"] == d.token() && x["status"] != "not_set")
            })
        {
            continue;
        }
        out.push(p);
    }
    let rank = |v: &Value| match v["overall"].as_str() {
        Some("red") => 0,
        Some("amber") => 1,
        Some("unknown") => 2,
        _ => 3,
    };
    out.sort_by_key(rank);
    format::json(json!({
        "plans": out, "truncated": truncated, "measured_at_most": BOARD_CAP,
        "note": "Plans you can read that have a tolerance (their own or inherited), worst first. Measuring each plan reads its schedule, budget, risks and bookings, so at most 200 plans that have one are measured per request; truncated says that more have.",
    }))
}

/// `POST /api/plans/{pid}/tolerances/escalate`: raise one escalation, at the first level of the governance path, for
/// every red dimension that has no live escalation. Nothing happens on its own: a person asks for it, and asking
/// twice raises nothing the second time.
#[debug_handler]
async fn escalate(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
) -> Result<Response> {
    let plan = find_item(&ctx, &pid).await?;
    let allocs = readable_allocations(&ctx, &caller).await?;
    let p = picture(&ctx, &caller, &plan, &allocs).await?;
    let mut raised = Vec::new();
    for d in p["dimensions"].as_array().into_iter().flatten() {
        if d["escalation_needed"] != true {
            continue;
        }
        let token = d["dimension"].as_str().unwrap_or_default();
        let unit = d["unit"].as_str().unwrap_or_default();
        let row = super::escalations::insert(
            &ctx,
            &caller,
            plan.pid,
            super::escalations::New {
                title: format!("{token} tolerance exceeded"),
                description: Some(format!(
                    "Measured {} {unit} against a limit of {} {unit} ({}% of the limit).",
                    d["measured"], d["limit"], d["usage_percent"]
                )),
                reason_kind: "tolerance".to_string(),
                tolerance_dimension: Some(token.to_string()),
                level: None,
                escalated_to: None,
                owner_ref: None,
                respond_by: None,
                risk_pid: None,
            },
        )
        .await?;
        raised.push(super::escalations::view(
            &row,
            crate::tz::deployment_today(),
        ));
    }
    format::json(
        json!({ "raised": raised, "tolerances": picture(&ctx, &caller, &plan, &allocs).await? }),
    )
}

/// The identity the scheduled task raises escalations as: an administrator by attribute, so it reads every plan
/// that is not hidden from everyone by a handling mark, and recognisable in the register and the audit log.
pub(crate) const SYSTEM_ACTOR: &str = "system:tolerance-escalations";

/// Build the synthetic admin caller the scheduled escalation task acts as, so its reads and audit entries are attributed to [`SYSTEM_ACTOR`].
pub(crate) fn system_caller() -> MaybeAuthUser {
    MaybeAuthUser(Some(authentication_verifier::Claims {
        sub: SYSTEM_ACTOR.to_string(),
        email: String::new(),
        name: "Tolerance escalations task".to_string(),
        iss: String::new(),
        aud: String::new(),
        exp: i64::MAX,
        iat: 0,
        nbf: None,
        sid: String::new(),
        scope: Vec::new(),
        roles: Vec::new(),
        attrs: [("access".to_string(), vec!["admin".to_string()])]
            .into_iter()
            .collect(),
    }))
}

/// Raise an escalation for every red tolerance on every live plan that has none open or acknowledged and none
/// raised for that dimension in the last `quiet_days` days (so a resolved escalation on a plan that stays red is
/// not raised again the next minute). Returns how many were raised. Called by the `tolerance_escalations` task.
///
/// # Errors
///
/// When a database statement fails.
pub async fn raise_all_needed(ctx: &AppContext, quiet_days: i64) -> Result<usize> {
    let caller = system_caller();
    let today = crate::tz::deployment_today();
    let since = super::date_before(today, quiet_days, "quiet_days")?;
    let plans = live_plans(ctx).await?;
    let allocs = readable_allocations(ctx, &caller).await?;
    let mut raised = 0;
    for plan in &plans {
        let p = picture(ctx, &caller, plan, &allocs).await?;
        for d in p["dimensions"].as_array().into_iter().flatten() {
            if d["escalation_needed"] != true {
                continue;
            }
            let token = d["dimension"].as_str().unwrap_or_default();
            let recent: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM escalations
                 WHERE plan_pid = $1 AND reason_kind = 'tolerance' AND tolerance_dimension = $2
                   AND raised_on >= $3",
            )
            .bind(plan.pid)
            .bind(token)
            .bind(since)
            .fetch_one(crate::db::pool(ctx))
            .await?;
            if recent > 0 {
                continue;
            }
            let unit = d["unit"].as_str().unwrap_or_default();
            super::escalations::insert(
                ctx,
                &caller,
                plan.pid,
                super::escalations::New {
                    title: format!("{token} tolerance exceeded"),
                    description: Some(format!(
                        "Raised automatically. Measured {} {unit} against a limit of {} {unit} ({}% of the limit).",
                        d["measured"], d["limit"], d["usage_percent"]
                    )),
                    reason_kind: "tolerance".to_string(),
                    tolerance_dimension: Some(token.to_string()),
                    level: None,
                    escalated_to: None,
                    owner_ref: None,
                    respond_by: None,
                    risk_pid: None,
                },
            )
            .await?;
            raised += 1;
        }
    }
    Ok(raised)
}

/// The tolerance routes.
#[must_use]
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/tolerances", get(board))
        .add("/plans/{pid}/tolerances", get(get_plan))
        .add("/plans/{pid}/tolerances/escalate", post(escalate))
        .add("/plans/{pid}/tolerances/{dimension}", put(set_one))
        .add("/plans/{pid}/tolerances/{dimension}", delete(remove_one))
        .add(
            "/plans/{pid}/tolerances/{dimension}/delete",
            post(remove_one),
        )
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_target_is_read_in_every_form_a_plan_takes() {
        let day = |text| super::target_day(text).map(|d| d.to_string());
        for (text, last) in [
            ("2026-09-15", "2026-09-15"),
            ("2026-09", "2026-09-30"),
            ("2026", "2026-12-31"),
            ("2026-09-15T17:00:00Z", "2026-09-15"),
        ] {
            assert_eq!(day(text).as_deref(), Some(last), "{text}");
        }
        assert_eq!(day("2026-Q3"), None);
    }
}
