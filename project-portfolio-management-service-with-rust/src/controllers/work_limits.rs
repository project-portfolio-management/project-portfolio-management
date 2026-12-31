//! Optional limits on open objectives per period and open milestones per plan (OF-5, EX-8 shape).
//!
//! Unset means no limit. When a configured limit is reached, adding another open item is either
//! refused (`409 Conflict`, RFC 9457 `problem+json`) or allowed with a recorded override carrying
//! a reason of at least [`rules::MIN_OVERRIDE_REASON`] characters. Setting or lowering a limit
//! never hides any existing objective or milestone.

use axum::http::StatusCode;
use serde::Deserialize;
use uuid::Uuid;

use crate::auth::MaybeAuthUser;
use crate::models::_entities::{limit_overrides, work_limits};
use crate::models::audit_logs::Model as AuditModel;
use crate::prelude::*;
use crate::work_limits as rules;

/// The most override rows returned by one `GET /api/limit-overrides` answer.
const OVERRIDES_CAP: usize = 500;
/// The most objective-limit rows returned by one `GET /api/objectives/limits` answer.
const LIMITS_CAP: usize = 500;

/// An override authorized by [`gate_objective_in_tx`] or [`gate_milestone_in_tx`] and awaiting
/// persistence once the subject row has been inserted in the same transaction.
pub(crate) struct PendingOverride {
    limit_kind: &'static str,
    scope_key: String,
    plan_pid: Option<Uuid>,
    open_count: i32,
    max_open: i32,
    reason: String,
    audit_action: &'static str,
}

/// Resolve the effective `max_open` limit for `(scope_kind, scope_key)` inside a transaction:
/// a specific scope entry takes precedence over the portfolio-wide [`rules::DEFAULT_SCOPE_KEY`].
async fn effective_limit_on(
    tx: &mut crate::db::Tx,
    scope_kind: &str,
    scope_key: &str,
) -> Result<Option<i32>> {
    let specific: Option<i32> = sqlx::query_scalar(
        "SELECT max_open FROM work_limits WHERE scope_kind = $1 AND scope_key = $2 LIMIT 1",
    )
    .bind(scope_kind)
    .bind(scope_key)
    .fetch_optional(tx.conn())
    .await?;
    if specific.is_some() || scope_key == rules::DEFAULT_SCOPE_KEY {
        return Ok(specific);
    }
    Ok(sqlx::query_scalar(
        "SELECT max_open FROM work_limits WHERE scope_kind = $1 AND scope_key = $2 LIMIT 1",
    )
    .bind(scope_kind)
    .bind(rules::DEFAULT_SCOPE_KEY)
    .fetch_optional(tx.conn())
    .await?)
}

/// Check the optional open-objectives limit for `period` inside the creation transaction (OF-5).
///
/// Takes a transaction-scoped advisory lock on `(objective-limit, scope_key)` so concurrent
/// creates cannot slip past the cap. Returns `Ok(None)` when allowed normally, `Ok(Some(_))`
/// when overridden with a valid reason, or `Err` with a `422` / `409` problem response.
///
/// # Errors
///
/// - `422` when `override_reason` is supplied but outside the valid length bounds.
/// - `409` (`objective_limit_reached`) when the limit is reached and no override reason was sent.
/// - Database error.
pub(crate) async fn gate_objective_in_tx(
    tx: &mut crate::db::Tx,
    period: Option<&str>,
    override_reason: Option<&str>,
) -> std::result::Result<Option<PendingOverride>, Response> {
    let scope_key = period
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(rules::DEFAULT_SCOPE_KEY);
    if let Err(err) = super::advisory_lock_on(tx, "objective-limit", scope_key).await {
        return Err(err.into_response());
    }
    let limit = match effective_limit_on(tx, "objectives_per_period", scope_key).await {
        Ok(v) => v,
        Err(err) => return Err(err.into_response()),
    };
    let open_count: i64 = match period.map(str::trim).filter(|s| !s.is_empty()) {
        Some(p) => {
            sqlx::query_scalar(
                "SELECT COUNT(*) FROM objectives WHERE deleted_at IS NULL AND btrim(period, E' \t\r\n') = $1",
            )
            .bind(p)
            .fetch_one(tx.conn())
            .await
        }
        None => {
            sqlx::query_scalar(
                "SELECT COUNT(*) FROM objectives WHERE deleted_at IS NULL AND (period IS NULL OR btrim(period, E' \t\r\n') = '')",
            )
            .fetch_one(tx.conn())
            .await
        }
    }
    .map_err(|e| Error::from(e).into_response())?;
    let open_i32 = i32::try_from(open_count).unwrap_or(i32::MAX);
    match rules::check_limit(open_i32, limit, override_reason) {
        Err(msg) => Err(super::unprocessable(&msg).into_response()),
        Ok(rules::LimitDecision::Allowed) => Ok(None),
        Ok(rules::LimitDecision::Refused {
            open_count,
            max_open,
        }) => Err(super::problem(
            StatusCode::CONFLICT,
            "objective_limit_reached",
            format!(
                "open objectives limit reached ({open_count}/{max_open} for scope '{scope_key}'); close or delete an objective, or resend with override_reason ({} or more characters) to record an override",
                rules::MIN_OVERRIDE_REASON
            ),
        )
        .with_extension("open_count", serde_json::Value::from(open_count))
        .with_extension("max_open", serde_json::Value::from(max_open))
        .with_extension("scope_key", serde_json::Value::from(scope_key))
        .into_response()),
        Ok(rules::LimitDecision::Overridden {
            open_count,
            max_open,
            reason,
        }) => Ok(Some(PendingOverride {
            limit_kind: "objectives_per_period",
            scope_key: scope_key.to_string(),
            plan_pid: None,
            open_count,
            max_open,
            reason,
            audit_action: "objective_limit_override",
        })),
    }
}

/// Count open (non-deleted, not manually done, and not achieved via linked tasks) milestones
/// on `plan_pid` using the open transaction only (never acquires a second pool connection).
async fn count_open_milestones_in_tx(tx: &mut crate::db::Tx, plan_pid: Uuid) -> Result<i64> {
    let rows: Vec<crate::models::_entities::milestones::Model> = sqlx::query_as(
        "SELECT * FROM milestones WHERE plan_pid = $1 AND deleted_at IS NULL AND done = FALSE",
    )
    .bind(plan_pid)
    .fetch_all(tx.conn())
    .await?;
    let achieved = super::milestones::achieved_by_tasks_on(tx, &rows).await?;
    let open = rows.iter().filter(|m| !achieved.contains(&m.pid)).count();
    Ok(i64::try_from(open).unwrap_or(i64::MAX))
}

/// Check the optional open-milestones limit for `plan_pid` inside the creation or reopen transaction (OF-5).
///
/// # Errors
///
/// - `422` when `override_reason` is supplied but outside the valid length bounds.
/// - `409` (`milestone_limit_reached`) when the limit is reached and no override reason was sent.
/// - Database error.
pub(crate) async fn gate_milestone_in_tx(
    tx: &mut crate::db::Tx,
    plan_pid: Uuid,
    override_reason: Option<&str>,
) -> std::result::Result<Option<PendingOverride>, Response> {
    let scope_key = plan_pid.to_string();
    if let Err(err) = super::advisory_lock_on(tx, "milestone-limit", &scope_key).await {
        return Err(err.into_response());
    }
    let limit = match effective_limit_on(tx, "milestones_per_plan", &scope_key).await {
        Ok(v) => v,
        Err(err) => return Err(err.into_response()),
    };
    let open_count = match count_open_milestones_in_tx(tx, plan_pid).await {
        Ok(n) => n,
        Err(err) => return Err(err.into_response()),
    };
    let open_i32 = i32::try_from(open_count).unwrap_or(i32::MAX);
    match rules::check_limit(open_i32, limit, override_reason) {
        Err(msg) => Err(super::unprocessable(&msg).into_response()),
        Ok(rules::LimitDecision::Allowed) => Ok(None),
        Ok(rules::LimitDecision::Refused {
            open_count,
            max_open,
        }) => Err(super::problem(
            StatusCode::CONFLICT,
            "milestone_limit_reached",
            format!(
                "open milestones limit reached ({open_count}/{max_open} on this plan); complete or remove a milestone, or resend with override_reason ({} or more characters) to record an override",
                rules::MIN_OVERRIDE_REASON
            ),
        )
        .with_extension("open_count", serde_json::Value::from(open_count))
        .with_extension("max_open", serde_json::Value::from(max_open))
        .with_extension("plan_pid", serde_json::Value::from(scope_key))
        .into_response()),
        Ok(rules::LimitDecision::Overridden {
            open_count,
            max_open,
            reason,
        }) => Ok(Some(PendingOverride {
            limit_kind: "milestones_per_plan",
            scope_key,
            plan_pid: Some(plan_pid),
            open_count,
            max_open,
            reason,
            audit_action: "milestone_limit_override",
        })),
    }
}

/// Persist a [`PendingOverride`] and write its audit entry inside the same transaction.
///
/// # Errors
///
/// When the insert or audit write fails.
pub(crate) async fn record_override_in_tx(
    tx: &mut crate::db::Tx,
    caller: &MaybeAuthUser,
    subject_pid: Uuid,
    pending: PendingOverride,
) -> Result<()> {
    let today = crate::tz::deployment_today();
    let override_pid = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO limit_overrides
             (pid, limit_kind, scope_key, subject_pid, plan_pid, open_count, max_open, reason, decided_by, decided_on)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
    )
    .bind(override_pid)
    .bind(pending.limit_kind)
    .bind(&pending.scope_key)
    .bind(subject_pid)
    .bind(pending.plan_pid)
    .bind(pending.open_count)
    .bind(pending.max_open)
    .bind(&pending.reason)
    .bind(caller.actor())
    .bind(today)
    .execute(tx.conn())
    .await?;
    AuditModel::record_on(
        tx.conn(),
        subject_pid,
        pending.audit_action,
        caller.actor(),
        Some(serde_json::json!({
            "override_pid": override_pid.to_string(),
            "limit_kind": pending.limit_kind,
            "scope_key": pending.scope_key,
            "open_count": pending.open_count,
            "max_open": pending.max_open,
            "reason": pending.reason,
        })),
    )
    .await
    .map_err(super::audit_failed)?;
    Ok(())
}

/// `PUT /api/objectives/limits` body (OF-5).
#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct ObjectiveLimitPayload {
    /// Period label to configure; absent sets the portfolio-wide default limit.
    #[serde(default)]
    period: Option<String>,
    /// Maximum open objectives (1–10000); `null` removes the limit (unset = no limit).
    #[serde(default)]
    max_open: Option<i32>,
}

/// `PUT /api/plans/{pid}/milestone-limit` body (OF-5).
#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct MilestoneLimitPayload {
    /// Maximum open milestones on this plan (1–10000); `null` removes the limit (unset = no limit).
    #[serde(default)]
    max_open: Option<i32>,
}

/// `GET /api/limit-overrides` query parameters (OF-5).
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct OverridesQuery {
    /// Filter to `objectives_per_period` or `milestones_per_plan`.
    #[serde(default)]
    kind: Option<String>,
}

/// Scope and audit identifiers for upserting or removing a `work_limits` row.
struct LimitTarget<'a> {
    scope_kind: &'a str,
    scope_key: &'a str,
    audit_entity: Uuid,
    audit_set: &'a str,
    audit_removed: &'a str,
}

/// Upsert or remove a `work_limits` row and audit the change atomically.
async fn write_limit(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
    target: &LimitTarget<'_>,
    max_open: Option<i32>,
) -> Result<serde_json::Value> {
    let validated = rules::validate_max_open(max_open).map_err(|e| super::unprocessable(&e))?;
    let mut tx = crate::db::begin(ctx).await?;
    let stamp = crate::datetime::Timestamp::now().fixed_offset();
    if let Some(limit) = validated {
        sqlx::query(
            "INSERT INTO work_limits (scope_kind, scope_key, max_open, updated_by, updated_at)
             VALUES ($1, $2, $3, $4, $5)
             ON CONFLICT (scope_kind, scope_key)
             DO UPDATE SET max_open = EXCLUDED.max_open,
                           updated_by = EXCLUDED.updated_by,
                           updated_at = EXCLUDED.updated_at",
        )
        .bind(target.scope_kind)
        .bind(target.scope_key)
        .bind(limit)
        .bind(caller.actor())
        .bind(stamp)
        .execute(tx.conn())
        .await?;
        AuditModel::record_on(
            tx.conn(),
            target.audit_entity,
            target.audit_set,
            caller.actor(),
            Some(serde_json::json!({
                "scope_kind": target.scope_kind,
                "scope_key": target.scope_key,
                "max_open": limit,
            })),
        )
        .await
        .map_err(super::audit_failed)?;
    } else {
        sqlx::query("DELETE FROM work_limits WHERE scope_kind = $1 AND scope_key = $2")
            .bind(target.scope_kind)
            .bind(target.scope_key)
            .execute(tx.conn())
            .await?;
        AuditModel::record_on(
            tx.conn(),
            target.audit_entity,
            target.audit_removed,
            caller.actor(),
            Some(serde_json::json!({
                "scope_kind": target.scope_kind,
                "scope_key": target.scope_key,
            })),
        )
        .await
        .map_err(super::audit_failed)?;
    }
    tx.commit().await?;
    Ok(serde_json::json!({
        "scope_kind": target.scope_kind,
        "scope_key": target.scope_key,
        "max_open": validated,
    }))
}

/// `GET /api/objectives/limits` — configured optional limits on open objectives per period (OF-5).
/// Absence of a row means no limit; setting a limit never hides existing objectives.
#[debug_handler]
async fn list_objective_limits(State(ctx): State<AppContext>) -> Result<Response> {
    let mut rows: Vec<work_limits::Model> = sqlx::query_as(
        "SELECT * FROM work_limits WHERE scope_kind = 'objectives_per_period' ORDER BY scope_key",
    )
    .fetch_all(crate::db::pool(&ctx))
    .await?;
    let total = rows.len();
    let truncated = super::cut(&mut rows, LIMITS_CAP);
    format::json(serde_json::json!({
        "limits": rows,
        "total": total,
        "truncated": truncated,
        "note": "Unset means no limit. Limits never hide existing objectives; adding beyond a limit requires either closing one or recording an override with a reason. At most 500 period limits are returned (truncated says when there were more).",
    }))
}

/// `PUT /api/objectives/limits` — set or unset (`max_open: null`) the optional limit on open
/// objectives per period (OF-5).
#[debug_handler]
async fn set_objective_limit(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Json(payload): Json<ObjectiveLimitPayload>,
) -> Result<Response> {
    let period =
        rules::normalize_period(payload.period.as_deref(), crate::validation::MAX_TEXT_LEN)
            .map_err(|e| super::unprocessable(&e))?;
    let scope_key = period.as_deref().unwrap_or(rules::DEFAULT_SCOPE_KEY);
    let body = write_limit(
        &ctx,
        &caller,
        &LimitTarget {
            scope_kind: "objectives_per_period",
            scope_key,
            audit_entity: Uuid::nil(),
            audit_set: "objective_limit_set",
            audit_removed: "objective_limit_removed",
        },
        payload.max_open,
    )
    .await?;
    format::json(body)
}

/// `GET /api/plans/{pid}/milestone-limit` — read the optional open-milestones limit for a plan
/// alongside its current open milestone count (OF-5).
#[debug_handler]
async fn get_milestone_limit(
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let item = super::governance::find_item(&ctx, &pid).await?;
    let scope_key = item.pid.to_string();
    let plan_limit: Option<i32> = sqlx::query_scalar(
        "SELECT max_open FROM work_limits WHERE scope_kind = 'milestones_per_plan' AND scope_key = $1 LIMIT 1",
    )
    .bind(&scope_key)
    .fetch_optional(crate::db::pool(&ctx))
    .await?;
    let default_limit: Option<i32> = sqlx::query_scalar(
        "SELECT max_open FROM work_limits WHERE scope_kind = 'milestones_per_plan' AND scope_key = $1 LIMIT 1",
    )
    .bind(rules::DEFAULT_SCOPE_KEY)
    .fetch_optional(crate::db::pool(&ctx))
    .await?;
    let open_rows: Vec<crate::models::_entities::milestones::Model> = sqlx::query_as(
        "SELECT * FROM milestones WHERE plan_pid = $1 AND deleted_at IS NULL AND done = FALSE",
    )
    .bind(item.pid)
    .fetch_all(crate::db::pool(&ctx))
    .await?;
    let achieved = super::milestones::achieved_by_tasks(&ctx, &open_rows).await?;
    let open_milestones = open_rows
        .iter()
        .filter(|m| !achieved.contains(&m.pid))
        .count();
    format::json(serde_json::json!({
        "plan_pid": scope_key,
        "max_open": plan_limit,
        "default_max_open": default_limit,
        "effective_max_open": plan_limit.or(default_limit),
        "open_milestones": open_milestones,
        "note": "Unset means no limit. Limits never hide existing milestones. Linked milestones whose tasks are all done are not counted as open. default_max_open is reserved for a future portfolio-wide default milestone limit.",
    }))
}

/// `PUT /api/plans/{pid}/milestone-limit` — set or unset (`max_open: null`) the optional limit
/// on open milestones for a plan (OF-5).
#[debug_handler]
async fn set_milestone_limit(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
    Json(payload): Json<MilestoneLimitPayload>,
) -> Result<Response> {
    let item = super::governance::find_item(&ctx, &pid).await?;
    let scope_key = item.pid.to_string();
    let body = write_limit(
        &ctx,
        &caller,
        &LimitTarget {
            scope_kind: "milestones_per_plan",
            scope_key: &scope_key,
            audit_entity: item.pid,
            audit_set: "milestone_limit_set",
            audit_removed: "milestone_limit_removed",
        },
        payload.max_open,
    )
    .await?;
    format::json(body)
}

/// `GET /api/limit-overrides` — list recorded priority and deliverable limit overrides with
/// their reasons, newest first (OF-5). Milestone overrides belonging to private, policy-denied,
/// or soft-deleted plans are omitted so hidden plans never leak.
#[debug_handler]
async fn list_overrides(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    axa::extract::Query(q): axa::extract::Query<OverridesQuery>,
) -> Result<Response> {
    if let Some(kind) = q.kind.as_deref()
        && !rules::LIMIT_KINDS.contains(&kind)
    {
        return Err(super::unprocessable(&format!(
            "kind must be one of {:?}",
            rules::LIMIT_KINDS
        )));
    }
    let rows: Vec<limit_overrides::Model> = sqlx::query_as(
        "SELECT o.* FROM limit_overrides o
         LEFT JOIN plans p ON p.pid = o.plan_pid
         WHERE ($1::text IS NULL OR o.limit_kind = $1)
           AND (o.plan_pid IS NULL OR (p.pid IS NOT NULL AND p.deleted_at IS NULL))
         ORDER BY o.decided_on DESC, o.id DESC",
    )
    .bind(q.kind.as_deref())
    .fetch_all(crate::db::pool(&ctx))
    .await?;
    let scope = super::plan_access::HiddenScope::of_totals(&ctx, &caller).await?;
    let scoped = scope.keep(rows);
    let mut plan_pids: Vec<Uuid> = scoped.iter().filter_map(|r| r.plan_pid).collect();
    plan_pids.sort_unstable();
    plan_pids.dedup();
    let readable = if plan_pids.is_empty() {
        std::collections::HashSet::new()
    } else {
        super::plan_access::readable_plans(&ctx, &caller, &plan_pids).await
    };
    let mut visible: Vec<limit_overrides::Model> = scoped
        .into_iter()
        .filter(|r| r.plan_pid.is_none_or(|p| readable.contains(&p)))
        .collect();
    let total = visible.len();
    let truncated = super::cut(&mut visible, OVERRIDES_CAP);
    let body = serde_json::json!({
        "total": total,
        "truncated": truncated,
        "overrides": visible,
    });
    Ok(super::say_cut(format::json(body)?, truncated))
}

/// The OF-5 priority and deliverable limit routes.
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/objectives/limits", get(list_objective_limits))
        .add("/objectives/limits", put(set_objective_limit))
        .add("/plans/{pid}/milestone-limit", get(get_milestone_limit))
        .add("/plans/{pid}/milestone-limit", put(set_milestone_limit))
        .add("/limit-overrides", get(list_overrides))
}
