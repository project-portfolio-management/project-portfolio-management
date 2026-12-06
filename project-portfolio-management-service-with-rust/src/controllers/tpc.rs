//! **Total Project Control** (TPC) — the read/write surface over
//! [`crate::tpc`]. Entity spec §5.9.7 / FR-37; field set from
//! `spec/total-project-control/index.md`.
//!
//! DIPP asks the question earned value does not: *is the value still to
//! come worth the money still to spend?* Sunk cost appears nowhere in
//! it, which is the whole point — SPI and CPI measure conformance to a
//! baseline, DIPP measures whether continuing is rational.
//!
//! Three conventions, shared with the rest of this crate:
//!
//! - **Money is minor units, ratios are basis points, no float.**
//! - **Every ratio ships its own inputs**, so a reader can check the
//!   arithmetic rather than trust it (§9.2c response conventions).
//! - **Undefined is not zero.** `CEC = 0` reports `null` with a reason;
//!   a plan whose DIPP cannot be computed is set aside from the triage
//!   ranking rather than sorted last as though measured and bad.

use super::unprocessable;
use crate::prelude::*;
use axum::http::HeaderMap;
use serde::Deserialize;
use uuid::Uuid;

use super::find_live_plan as find_plan;
use crate::auth::MaybeAuthUser;
use crate::models::_entities::total_project_control as tpc_rows;
use crate::models::audit_logs::Model as AuditModel;
use crate::tpc as rules;

/// Plans scanned for the portfolio triage read.
const MAX_PLANS_SCANNED: u64 = 1000;

/// A stored `NUMERIC` as `i64` minor units / basis points.
///
/// Out-of-range reads as absent rather than saturating: a silently
/// clamped money figure is worse than a missing one, because it still
/// looks like an answer.
fn to_i64(value: Option<sqlx::types::Decimal>) -> Option<i64> {
    use std::str::FromStr;
    value.and_then(|d| i64::from_str(&d.trunc().to_string()).ok())
}

/// Turn a stored row into the pure layer's facts.
fn facts_of(row: &tpc_rows::Model) -> rules::TpcFacts {
    rules::TpcFacts {
        currency: row.currency.clone(),
        dipp: to_i64(row.total_project_control_dipp),
        expected_monetary_value: to_i64(Some(row.total_project_control_expected_monetary_value))
            .unwrap_or(0),
        cost_estimate_to_complete: to_i64(Some(
            row.total_project_control_cost_estimate_to_complete,
        ))
        .unwrap_or(0),
        dipp_progress_index_numerator: to_i64(
            row.total_project_control_dipp_progress_index_numerator,
        ),
        dipp_progress_index_denominator: to_i64(
            row.total_project_control_dipp_progress_index_denominator,
        ),
    }
}

/// `POST /api/plans/{pid}/tpc` body. Money in minor units of
/// `currency`; ratios in basis points.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct TpcPayload {
    /// Three-letter ISO 4217 code; normalised, and refused when not recognised.
    currency: String,
    /// Expected monetary value in minor units of `currency`; may be negative on purpose.
    expected_monetary_value: i64,
    /// Cost estimate to complete in minor units of `currency`; must not be negative.
    cost_estimate_to_complete: i64,
    /// DIPP in basis points; absent means it is undefined for this observation, not zero.
    #[serde(default)]
    dipp: Option<i64>,
    /// Numerator of the DIPP progress index; absent when not measured.
    #[serde(default)]
    dipp_progress_index_numerator: Option<i64>,
    /// Denominator of the DIPP progress index; absent when not measured.
    #[serde(default)]
    dipp_progress_index_denominator: Option<i64>,
}

/// `POST /api/plans/{pid}/tpc` — record one TPC observation.
///
/// A **negative expected monetary value is accepted deliberately**: a
/// project can be worth less than nothing to finish, and refusing to
/// record that would hide the one case the metric exists to expose. A
/// negative cost-estimate-to-complete is refused, because no such
/// estimate exists.
#[debug_handler]
async fn record(
    Path(pid): Path<String>,
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Json(payload): Json<TpcPayload>,
) -> Result<Response> {
    let plan = find_plan(&ctx, &pid).await?;

    let Some(currency) = crate::currency::normalize(&payload.currency) else {
        return Err(unprocessable(
            "currency must be a three-letter ISO 4217 code, for example EUR, JPY or GBP",
        ));
    };
    if payload.cost_estimate_to_complete < 0 {
        return Err(unprocessable(
            "cost_estimate_to_complete must not be negative",
        ));
    }

    let mut tx = crate::db::begin(&ctx).await?;
    // `..._ratio` is GENERATED ALWAYS in Postgres and is never written
    // here — that is what stops it disagreeing with the two numbers
    // beside it.
    let row: Uuid = sqlx::query_scalar(
        "INSERT INTO total_project_control
             (pid, plan_pid, currency, total_project_control_dipp,
              total_project_control_dipp_progress_index_numerator,
              total_project_control_dipp_progress_index_denominator,
              total_project_control_expected_monetary_value,
              total_project_control_cost_estimate_to_complete, deleted_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, NULL)
         RETURNING pid",
    )
    .bind(Uuid::new_v4())
    .bind(plan.pid)
    .bind(currency)
    .bind(payload.dipp.map(sqlx::types::Decimal::from))
    .bind(
        payload
            .dipp_progress_index_numerator
            .map(sqlx::types::Decimal::from),
    )
    .bind(
        payload
            .dipp_progress_index_denominator
            .map(sqlx::types::Decimal::from),
    )
    .bind(sqlx::types::Decimal::from(payload.expected_monetary_value))
    .bind(sqlx::types::Decimal::from(
        payload.cost_estimate_to_complete,
    ))
    .fetch_one(tx.conn())
    .await?;

    AuditModel::record_on(tx.conn(), plan.pid, "tpc_recorded", caller.actor(), None)
        .await
        .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(serde_json::json!({ "pid": row.to_string() }))
}

/// Newest-first observations for one plan.
async fn observations(ctx: &AppContext, plan_pid: Uuid) -> Result<Vec<tpc_rows::Model>> {
    Ok(sqlx::query_as(
        "SELECT * FROM total_project_control
         WHERE plan_pid = $1 AND deleted_at IS NULL
         ORDER BY observed_at DESC",
    )
    .bind(plan_pid)
    .fetch_all(crate::db::pool(ctx))
    .await?)
}

/// `GET /api/plans/{pid}/tpc` — the observation history, newest first.
#[debug_handler]
async fn list(Path(pid): Path<String>, State(ctx): State<AppContext>) -> Result<Response> {
    let plan = find_plan(&ctx, &pid).await?;
    let rows = observations(&ctx, plan.pid).await?;
    format::json(serde_json::json!(rows))
}

/// `GET /api/plans/{pid}/tpc/report` — the derived view over the newest
/// observation: DIPP, the progress index, the band, and the
/// stored-versus-computed divergence.
///
/// A plan with no observation is **not** an error and **not** a zero:
/// it reports `unmeasured`, the same posture the OKR and Smart Score
/// views take for absent evidence.
#[debug_handler]
async fn report(
    Path(pid): Path<String>,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
) -> Result<Response> {
    let plan = find_plan(&ctx, &pid).await?;
    let newest = observations(&ctx, plan.pid).await?.into_iter().next();

    let body = match newest {
        Some(row) => serde_json::json!({
            "plan_pid": plan.pid.to_string(),
            "observed_at": row.observed_at,
            "measured": true,
            "report": rules::report(&facts_of(&row)),
        }),
        None => serde_json::json!({
            "plan_pid": plan.pid.to_string(),
            "measured": false,
            "reason": "no TPC observation recorded for this plan",
        }),
    };
    let etag = super::etag_of(&body);
    super::conditional_json(&headers, &etag, &body)
}

/// `GET /api/tpc?currency=EUR` — portfolio triage, highest DIPP first. The currency is required: no
/// currency is built in (spec `02-scope` §2.0).
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct TriageParams {
    /// Currency to rank within; required in practice, since no currency is built in and none is converted.
    #[serde(default)]
    currency: Option<String>,
}

/// `GET /api/tpc` — rank plans by DIPP descending within one currency.
///
/// Two exclusions are **reported rather than hidden**: a plan recorded
/// in another currency (this service never converts) and a plan whose
/// DIPP is undefined. Both would otherwise sort as if measured and bad.
#[debug_handler]
async fn triage(
    State(ctx): State<AppContext>,
    caller: crate::auth::MaybeAuthUser,
    Query(params): Query<TriageParams>,
    headers: HeaderMap,
) -> Result<Response> {
    let Some(currency) = params
        .currency
        .as_deref()
        .and_then(crate::currency::normalize)
    else {
        return Err(unprocessable(
            "currency is required: a three-letter ISO 4217 code, for example EUR, JPY or GBP",
        ));
    };

    let hidden = super::plan_access::HiddenScope::of(&ctx, &caller)
        .await?
        .plan_pids();
    // The hidden plans as one bound array, so no number of them can pass the bind-parameter limit.
    // Each plan's newest observation, then the limit: the limit counts plans, so a plan observed often crowds out no
    // other. One row past the limit shows whether any plan was left out.
    let mut rows: Vec<tpc_rows::Model> = sqlx::query_as(
        "SELECT * FROM (
             SELECT DISTINCT ON (plan_pid) * FROM total_project_control AS observation
             WHERE deleted_at IS NULL AND plan_pid <> ALL($1)
               AND NOT EXISTS (SELECT 1 FROM plans
                               WHERE plans.pid = observation.plan_pid AND plans.deleted_at IS NOT NULL)
             ORDER BY plan_pid, observed_at DESC, id DESC
         ) AS latest
         ORDER BY observed_at DESC, id DESC
         LIMIT $2",
    )
    .bind(hidden)
    .bind(i64::try_from(MAX_PLANS_SCANNED + 1).unwrap_or(i64::MAX))
    .fetch_all(crate::db::pool(&ctx))
    .await?;
    let limit = usize::try_from(MAX_PLANS_SCANNED).unwrap_or(usize::MAX);
    let truncated = rows.len() > limit;
    rows.truncate(limit);
    let entries: Vec<(Uuid, rules::TpcFacts)> = rows
        .iter()
        .map(|row| (row.plan_pid, facts_of(row)))
        .collect();

    let (ranked, wrong_currency, undefined) = rules::triage(&entries, &currency);
    let body = serde_json::json!({
        "currency": currency,
        "ranked": ranked
            .iter()
            .map(|(plan_pid, dipp)| serde_json::json!({
                "plan_pid": plan_pid.to_string(),
                "dipp_basis_points": dipp,
            }))
            .collect::<Vec<_>>(),
        "excluded_other_currency": wrong_currency
            .iter().map(ToString::to_string).collect::<Vec<_>>(),
        "excluded_undefined_dipp": undefined
            .iter().map(ToString::to_string).collect::<Vec<_>>(),
        "scanned_cap": MAX_PLANS_SCANNED,
        "truncated": truncated,
        "asserted": true,
    });
    let etag = super::etag_of(&body);
    super::conditional_json(&headers, &etag, &body)
}

/// The TPC routes (entity spec §9.2c).
#[must_use]
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/plans/{pid}/tpc", post(record))
        .add("/plans/{pid}/tpc", get(list))
        .add("/plans/{pid}/tpc/report", get(report))
        .add("/tpc", get(triage))
}
