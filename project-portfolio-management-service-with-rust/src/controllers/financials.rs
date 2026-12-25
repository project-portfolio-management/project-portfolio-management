//! The phased budget baseline and the EAC/ETC forecast (T-28b, spec
//! `13-tasks.md`). Pure logic in [`crate::financials`].
//!
//! **Frozen at approval, append-only.** A baseline is never edited; a
//! re-baseline is a new row at `version + 1`, so a forecast that named
//! a version stays reproducible from that version forever, and a
//! version `> 1` requires a `reason` — the same distinction
//! `phase_transitions` draws between a plan's first phase and a later
//! regression.
//!
//! **This task does not build a finance connector.** Actuals still
//! arrive by hand (`POST /plans/{pid}/budget-lines`, PPM-10) or by a
//! future bulk import (T-8); this module only reads what is already
//! there.

use super::unprocessable;
use crate::prelude::*;
use axum::http::HeaderMap;
use serde::Deserialize;
use uuid::Uuid;

use super::find_live_plan as find_plan;
use crate::auth::MaybeAuthUser;
use crate::financials as rules;
use crate::models::_entities::{budget_baseline_periods, budget_baselines, total_project_control};
use crate::models::audit_logs::Model as AuditModel;
use crate::validation::{MAX_ARRAY_LEN, MAX_TEXT_LEN};

/// Normalise a currency code to its canonical upper-case form; `None`
/// means it is not a recognised three-letter code.
fn valid_currency(raw: &str) -> Option<String> {
    crate::currency::normalize(raw)
}

/// `POST /api/plans/{pid}/budget-baselines` body.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct BaselinePayload {
    /// Currency of every period amount in this baseline (three-letter code).
    currency: String,
    /// The budget broken into periods; must be non-empty and capped in length.
    periods: Vec<PeriodPayload>,
    #[serde(default)]
    /// Why the baseline is being replaced; required for every version after
    /// the first.
    reason: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
/// One planned-spend period inside a baseline.
pub(crate) struct PeriodPayload {
    /// First day of the period.
    period_start: crate::datetime::Date,
    /// Last day of the period; must not precede `period_start`.
    period_end: crate::datetime::Date,
    /// Planned spend for the period in minor currency units; never negative.
    planned_minor: i64,
}

/// The next version number for a plan's baseline sequence: `1` for the
/// first, else one past the highest existing version.
async fn next_version(ctx: &AppContext, plan_pid: Uuid) -> Result<i32> {
    let newest: Option<budget_baselines::Model> = sqlx::query_as(
        "SELECT * FROM budget_baselines WHERE plan_pid = $1 ORDER BY version DESC LIMIT 1",
    )
    .bind(plan_pid)
    .fetch_optional(crate::db::pool(ctx))
    .await?;
    match newest {
        None => Ok(1),
        Some(row) => row.version.checked_add(1).ok_or_else(|| {
            super::unprocessable_entity("the baseline sequence has no further version number")
        }),
    }
}

/// `POST /api/plans/{pid}/budget-baselines` — approve a new baseline
/// version.
///
/// The **first** baseline needs no reason; every one after it does —
/// re-baselining without saying why is indistinguishable from a
/// mistake, the same rule a backward phase move already carries.
#[debug_handler]
async fn create(
    Path(pid): Path<String>,
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Json(payload): Json<BaselinePayload>,
) -> Result<Response> {
    let plan = find_plan(&ctx, &pid).await?;

    let Some(currency) = valid_currency(&payload.currency) else {
        return Err(unprocessable(
            "currency must be a three-letter ISO 4217 code, for example EUR, JPY or GBP",
        ));
    };
    if payload.periods.is_empty() {
        return Err(unprocessable("at least one period is required"));
    }
    if payload.periods.len() > MAX_ARRAY_LEN {
        return Err(unprocessable("too many periods"));
    }
    for period in &payload.periods {
        if period.period_end < period.period_start {
            return Err(unprocessable("a period's end must not precede its start"));
        }
        if period.planned_minor < 0 {
            return Err(unprocessable("planned_minor must not be negative"));
        }
    }

    // The budget at completion is their sum; one no figure can hold would leave the currency out of every reading.
    if payload
        .periods
        .iter()
        .try_fold(0_i64, |a, p| a.checked_add(p.planned_minor))
        .is_none()
    {
        return Err(unprocessable(
            "the periods' total planned_minor is too large",
        ));
    }

    let version = next_version(&ctx, plan.pid).await?;
    let reason = payload
        .reason
        .as_deref()
        .map(str::trim)
        .filter(|r| !r.is_empty());
    if version > 1 && reason.is_none() {
        return Err(unprocessable(
            "a re-baseline (version > 1) requires a reason",
        ));
    }
    if reason.is_some_and(|r| crate::validation::too_long(r, MAX_TEXT_LEN)) {
        return Err(unprocessable("reason is too long"));
    }

    let mut tx = crate::db::begin(&ctx).await?;
    let row_pid: Uuid = sqlx::query_scalar(
        "INSERT INTO budget_baselines (pid, plan_pid, version, currency, approved_at, reason)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING pid",
    )
    .bind(Uuid::new_v4())
    .bind(plan.pid)
    .bind(version)
    .bind(&currency)
    .bind(crate::datetime::Timestamp::now().fixed_offset())
    .bind(reason)
    .fetch_one(tx.conn())
    .await?;
    for period in &payload.periods {
        sqlx::query(
            "INSERT INTO budget_baseline_periods (pid, baseline_pid, period_start, period_end, planned_minor)
             VALUES ($1, $2, $3, $4, $5)
             RETURNING id",
        )
        .bind(Uuid::new_v4())
        .bind(row_pid)
        .bind(period.period_start)
        .bind(period.period_end)
        .bind(period.planned_minor)
        .fetch_one(tx.conn())
        .await?;
    }

    AuditModel::record_on(
        tx.conn(),
        plan.pid,
        "budget_baseline_approved",
        caller.actor(),
        Some(serde_json::json!({ "version": version })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;

    format::json(serde_json::json!({ "pid": row_pid.to_string(), "version": version }))
}

/// `GET /api/plans/{pid}/budget-baselines` — every version, newest
/// first, with its periods — so an older figure stays reproducible
/// from the version it named.
#[debug_handler]
async fn list(Path(pid): Path<String>, State(ctx): State<AppContext>) -> Result<Response> {
    let plan = find_plan(&ctx, &pid).await?;
    let baselines: Vec<budget_baselines::Model> =
        sqlx::query_as("SELECT * FROM budget_baselines WHERE plan_pid = $1 ORDER BY version DESC")
            .bind(plan.pid)
            .fetch_all(crate::db::pool(&ctx))
            .await?;

    // Every baseline's periods in one query, grouped here, not one query per baseline (CQ-11).
    let mut periods_of: std::collections::HashMap<Uuid, Vec<budget_baseline_periods::Model>> =
        std::collections::HashMap::new();
    let periods: Vec<budget_baseline_periods::Model> = sqlx::query_as(
        "SELECT * FROM budget_baseline_periods WHERE baseline_pid = ANY($1) ORDER BY period_start",
    )
    .bind(baselines.iter().map(|b| b.pid).collect::<Vec<_>>())
    .fetch_all(crate::db::pool(&ctx))
    .await?;
    for p in periods {
        periods_of.entry(p.baseline_pid).or_default().push(p);
    }
    let mut out = Vec::with_capacity(baselines.len());
    for baseline in baselines {
        let periods = periods_of.remove(&baseline.pid).unwrap_or_default();
        out.push(serde_json::json!({
            "pid": baseline.pid.to_string(),
            "version": baseline.version,
            "currency": baseline.currency,
            "approved_at": baseline.approved_at,
            "reason": baseline.reason,
            "periods": periods.into_iter().map(|p| serde_json::json!({
                "period_start": p.period_start,
                "period_end": p.period_end,
                "planned_minor": p.planned_minor,
            })).collect::<Vec<_>>(),
        }));
    }
    format::json(out)
}

/// Load the plan's latest baseline (with periods), if any.
pub(crate) async fn latest_baseline(
    ctx: &AppContext,
    plan_pid: Uuid,
) -> Result<Option<rules::Baseline>> {
    let Some(row): Option<budget_baselines::Model> = sqlx::query_as(
        "SELECT * FROM budget_baselines WHERE plan_pid = $1 ORDER BY version DESC LIMIT 1",
    )
    .bind(plan_pid)
    .fetch_optional(crate::db::pool(ctx))
    .await?
    else {
        return Ok(None);
    };
    let rows: Vec<budget_baseline_periods::Model> =
        sqlx::query_as("SELECT * FROM budget_baseline_periods WHERE baseline_pid = $1")
            .bind(row.pid)
            .fetch_all(crate::db::pool(ctx))
            .await?;
    let periods = rows
        .into_iter()
        .map(|p| rules::BaselinePeriod {
            period_start: p.period_start,
            period_end: p.period_end,
            planned_minor: p.planned_minor,
        })
        .collect();
    Ok(Some(rules::Baseline {
        version: row.version,
        currency: row.currency,
        periods,
    }))
}

/// A stored `NUMERIC` as `i64` minor units, matching `controllers::tpc`.
fn to_i64(value: Option<sqlx::types::Decimal>) -> Option<i64> {
    use std::str::FromStr;
    value.and_then(|d| i64::from_str(&d.trunc().to_string()).ok())
}

/// The plan's own estimate at completion in `currency`: what its budget lines have spent and its latest
/// cost-estimate-to-complete. `None` without one, or when that one is in another currency. In 128 bits: the sum need
/// not fit an amount.
///
/// # Errors
///
/// When a database read fails.
pub(crate) async fn own_estimate_at_completion(
    ctx: &AppContext,
    plan_pid: Uuid,
    currency: &str,
) -> Result<Option<i128>> {
    let latest: Option<total_project_control::Model> = sqlx::query_as(
        "SELECT * FROM total_project_control WHERE plan_pid = $1 AND deleted_at IS NULL
         ORDER BY observed_at DESC LIMIT 1",
    )
    .bind(plan_pid)
    .fetch_optional(crate::db::pool(ctx))
    .await?;
    let to_complete = latest
        .filter(|t| t.currency == currency)
        .and_then(|t| to_i64(Some(t.total_project_control_cost_estimate_to_complete)));
    let Some(to_complete) = to_complete else {
        return Ok(None);
    };
    let spent: Vec<i64> = sqlx::query_scalar(
        "SELECT actual_minor FROM budget_lines WHERE plan_pid = $1 AND currency = $2 AND deleted_at IS NULL",
    )
    .bind(plan_pid)
    .bind(currency)
    .fetch_all(crate::db::pool(ctx))
    .await?;
    let spent: i128 = spent.into_iter().map(i128::from).sum();
    Ok(Some(spent + i128::from(to_complete)))
}

/// Build one plan's forecast from its live inputs.
pub(crate) async fn forecast_of(ctx: &AppContext, plan_pid: Uuid) -> Result<rules::Forecast> {
    let mut all = forecasts_of(ctx, &[plan_pid]).await?;
    match all.remove(&plan_pid) {
        Some(forecast) => Ok(forecast),
        None => super::or_overflow(
            rules::forecast(&[], None, None, crate::tz::deployment_today()),
            "plan forecast",
        ),
    }
}

/// Every plan's forecast in `plan_pids` from its live inputs, in four statements however many plans there are
/// (RG-18): each plan's latest baseline and its periods, its latest TPC observation, and its budget lines. Each is
/// what [`forecast_of`] would give for that plan alone, which is built on this.
///
/// # Errors
///
/// When a database read fails.
pub(crate) async fn forecasts_of(
    ctx: &AppContext,
    plan_pids: &[Uuid],
) -> Result<std::collections::HashMap<Uuid, rules::Forecast>> {
    use std::collections::HashMap;
    if plan_pids.is_empty() {
        return Ok(HashMap::new());
    }
    let baselines: Vec<budget_baselines::Model> = sqlx::query_as(
        "SELECT DISTINCT ON (plan_pid) * FROM budget_baselines WHERE plan_pid = ANY($1)
         ORDER BY plan_pid, version DESC",
    )
    .bind(plan_pids)
    .fetch_all(crate::db::pool(ctx))
    .await?;
    let baseline_pids: Vec<Uuid> = baselines.iter().map(|b| b.pid).collect();
    let periods: Vec<budget_baseline_periods::Model> =
        sqlx::query_as("SELECT * FROM budget_baseline_periods WHERE baseline_pid = ANY($1)")
            .bind(&baseline_pids)
            .fetch_all(crate::db::pool(ctx))
            .await?;
    let mut periods_of: HashMap<Uuid, Vec<rules::BaselinePeriod>> = HashMap::new();
    for p in periods {
        periods_of
            .entry(p.baseline_pid)
            .or_default()
            .push(rules::BaselinePeriod {
                period_start: p.period_start,
                period_end: p.period_end,
                planned_minor: p.planned_minor,
            });
    }
    let baseline_of: HashMap<Uuid, rules::Baseline> = baselines
        .into_iter()
        .map(|row| {
            let periods = periods_of.remove(&row.pid).unwrap_or_default();
            (
                row.plan_pid,
                rules::Baseline {
                    version: row.version,
                    currency: row.currency,
                    periods,
                },
            )
        })
        .collect();
    let tpcs: Vec<total_project_control::Model> = sqlx::query_as(
        "SELECT DISTINCT ON (plan_pid) * FROM total_project_control
         WHERE plan_pid = ANY($1) AND deleted_at IS NULL
         ORDER BY plan_pid, observed_at DESC",
    )
    .bind(plan_pids)
    .fetch_all(crate::db::pool(ctx))
    .await?;
    let tpc_of: HashMap<Uuid, (String, i64)> = tpcs
        .into_iter()
        .filter_map(|row| {
            to_i64(Some(row.total_project_control_cost_estimate_to_complete))
                .map(|cec| (row.plan_pid, (row.currency, cec)))
        })
        .collect();
    let lines: Vec<(Uuid, String, i64)> = sqlx::query_as(
        "SELECT plan_pid, currency, actual_minor FROM budget_lines WHERE plan_pid = ANY($1) AND deleted_at IS NULL",
    )
    .bind(plan_pids)
    .fetch_all(crate::db::pool(ctx))
    .await?;
    let mut lines_of: HashMap<Uuid, Vec<(String, i64)>> = HashMap::new();
    for (plan, currency, actual) in lines {
        lines_of.entry(plan).or_default().push((currency, actual));
    }
    let today = crate::tz::deployment_today();
    plan_pids
        .iter()
        .map(|pid| {
            let lines = lines_of.get(pid).map_or_default(Vec::as_slice);
            let tpc = tpc_of.get(pid).map(|(c, v)| (c.as_str(), *v));
            let forecast = super::or_overflow(
                rules::forecast(lines, tpc, baseline_of.get(pid), today),
                "plan forecast",
            )?;
            Ok((*pid, forecast))
        })
        .collect()
}

/// `GET /api/plans/{pid}/financials/forecast` — one plan's EAC/ETC.
///
/// **A plan without a baseline reports `null` with a reason,
/// unchanged** by this endpoint existing — the acceptance wording,
/// unless a TPC observation alone can still resolve a currency and an
/// ETC (see `crate::financials::forecast`'s own precedence).
#[debug_handler]
async fn forecast(
    Path(pid): Path<String>,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
) -> Result<Response> {
    let plan = find_plan(&ctx, &pid).await?;
    let forecast = forecast_of(&ctx, plan.pid).await?;
    let body = serde_json::json!({
        "plan_pid": plan.pid.to_string(),
        "forecast": forecast,
        "as_of": crate::datetime::Timestamp::now(),
    });
    let etag = super::etag_of(&body);
    super::conditional_json(&headers, &etag, &body)
}

/// `GET /api/financials/forecast?plan=&depth=` query.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct RollupQuery {
    /// Public id of the plan to roll up from.
    plan: String,
    #[serde(default)]
    /// How many levels of children to walk, 1 to 32 (the default); outside that, `422`.
    depth: Option<usize>,
}

/// `GET /api/financials/forecast?plan=<pid>` — the EAC/ETC forecast
/// rolled over `parent_ref` from `plan`, one row **per currency**.
///
/// Reuses `tba::walk_descendants` — the same bounded, cycle-safe
/// containment walk `GET /plans/{pid}/rollup` already uses — so a
/// depth/node cap or a revisit is disclosed exactly the same way.
#[debug_handler]
async fn rollup(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Query(query): Query<RollupQuery>,
    headers: HeaderMap,
) -> Result<Response> {
    let scope = super::plan_access::HiddenScope::of(&ctx, &caller).await?;
    let depth = query.depth.unwrap_or(crate::tba::MAX_ROLLUP_DEPTH);
    if depth == 0 || depth > crate::tba::MAX_ROLLUP_DEPTH {
        return Err(unprocessable(&format!(
            "depth must be between 1 and {}",
            crate::tba::MAX_ROLLUP_DEPTH
        )));
    }
    let root = find_plan(&ctx, &query.plan).await?;
    // This route names its plan in the query, so the plan guard does not see it: a plan
    // the caller may not read is 404 here too, and hidden children are not walked.
    if scope.plan(&root.pid) {
        return Err(Error::NotFound);
    }

    let tree =
        super::tba::load_subtree(&ctx, &scope, root.pid, crate::tba::MAX_ROLLUP_NODES, depth)
            .await?;

    let walk = crate::tba::walk_descendants(
        &tree.children,
        root.pid,
        crate::tba::MAX_ROLLUP_NODES,
        depth,
    );
    let pids: Vec<Uuid> = walk.nodes.iter().map(|n| n.pid).collect();
    let mut by_pid = forecasts_of(&ctx, &pids).await?;
    let forecasts: Vec<rules::Forecast> = pids.iter().filter_map(|p| by_pid.remove(p)).collect();
    let rollup = super::or_overflow(rules::rollup_forecast(&forecasts), "forecast roll-up")?;

    let body = serde_json::json!({
        "as_of": crate::datetime::Timestamp::now(),
        "root": { "pid": root.pid.to_string(), "name": root.name },
        "note": "one row per currency; currencies are never merged into one sum",
        "tree": {
            "plans": walk.nodes.len(),
            "depth_limit": depth,
            "truncated": walk.truncated,
            "revisits": walk.revisits,
        },
        "rollup": rollup,
    });
    let etag = super::etag_of(&body);
    super::conditional_json(&headers, &etag, &body)
}

/// The financials routes.
#[must_use]
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/plans/{pid}/budget-baselines", post(create))
        .add("/plans/{pid}/budget-baselines", get(list))
        .add("/plans/{pid}/financials/forecast", get(forecast))
        .add("/financials/forecast", get(rollup))
}
