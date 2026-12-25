//! Planned gate dates, gate decisions in a period, and programme status (DP-5). Rules in
//! [`crate::gate_decisions`].
//!
//! A programme is active until a **recorded decision** pauses or stops it: the decision names who made
//! it, why, when, and the gate review or exception it follows from. `stopped` is terminal and keeps the
//! record. A pause flags the programme's allocations in the pack and the status read; it deletes none.

use super::refuse;
use std::collections::{BTreeMap, HashMap, HashSet};

use crate::datetime::{Date, Timestamp};
use crate::prelude::*;
use axum::http::StatusCode;
use serde::Deserialize;
use uuid::Uuid;

use super::unprocessable_entity as unprocessable;
use crate::auth::{MaybeAuthUser, require_auth};
use crate::gate_decisions::{self as rules, Decision, Planned, Review};
use crate::governance as gov_rules;
use crate::models::_entities::{
    gate_reviews, planned_gates, plans, programme_status_decisions as decisions,
};
use crate::models::audit_logs::Model as AuditModel;

/// Map a database error to an HTTP error. The database enforces the status
/// transition rules too, so a race between two decisions surfaces as `409`.
fn db_err(e: &sqlx::Error) -> Error {
    let text = e.to_string();
    // The database enforces the transition rules too; a race lands here.
    if text.contains("already has that status") || text.contains("stays stopped") {
        return refuse(
            StatusCode::CONFLICT,
            "conflict",
            "the programme's status changed meanwhile",
        );
    }
    Error::string(&text)
}

/// Pausing or stopping a programme is a decision of its own: `access=admin` or `programme=decider`.
/// With login off everyone is trusted, as for every other write.
fn may_decide(caller: &MaybeAuthUser) -> bool {
    if !require_auth() {
        return true;
    }
    super::plan_access::is_admin(caller.claims())
        || caller
            .claims()
            .and_then(|c| c.attrs.get("programme"))
            .is_some_and(|v| v.iter().any(|x| x == "decider"))
}

/// The routes.
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/plans/{pid}/planned-gates", get(list_planned))
        .add("/plans/{pid}/planned-gates/{gate}", put(set_planned))
        .add("/plans/{pid}/programme-status", get(get_status))
        .add("/plans/{pid}/programme-status", post(decide_status))
}

/// A plan's status decisions, oldest first (insertion order).
async fn history_of<'c>(
    db: impl sqlx::PgExecutor<'c>,
    plan: Uuid,
) -> Result<Vec<decisions::Model>> {
    sqlx::query_as("SELECT * FROM programme_status_decisions WHERE plan_pid = $1 ORDER BY id")
        .bind(plan)
        .fetch_all(db)
        .await
        .map_err(Error::from)
}

/// Every plan that is not deleted, in no particular order.
async fn live_plans(ctx: &AppContext) -> Result<Vec<plans::Model>> {
    sqlx::query_as("SELECT * FROM plans WHERE deleted_at IS NULL")
        .fetch_all(crate::db::pool(ctx))
        .await
        .map_err(Error::from)
}

/// A live budget line's money, for [`kept`].
#[derive(sqlx::FromRow)]
struct Money {
    /// The plan the line is on.
    plan_pid: Uuid,
    /// Its currency.
    currency: String,
    /// Planned, in minor units.
    planned_minor: i64,
    /// Actual, in minor units.
    actual_minor: i64,
}

/// Project stored decisions down to the pure rules' input type.
fn as_rules(h: &[decisions::Model]) -> Vec<Decision> {
    h.iter()
        .map(|d| Decision {
            status: d.status.clone(),
            decided_on: d.decided_on,
        })
        .collect()
}

/// A plan and every plan beneath it.
fn subtree(all: &[plans::Model], root: Uuid) -> HashSet<Uuid> {
    let mut by_parent: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    for p in all {
        if let Some(parent) = p.parent_pid {
            by_parent.entry(parent).or_default().push(p.pid);
        }
    }
    let mut out = HashSet::from([root]);
    let mut stack = vec![root];
    while let Some(n) = stack.pop() {
        for c in by_parent.get(&n).into_iter().flatten() {
            if out.insert(*c) {
                stack.push(*c);
            }
        }
    }
    out
}

/// What a paused or stopped programme still has: allocations flagged (counted, never deleted), money per
/// currency and benefits, all reportable.
async fn kept(ctx: &AppContext, tree: &HashSet<Uuid>) -> Result<serde_json::Value> {
    let db = crate::db::pool(ctx);
    let allocs =
        sqlx::query_scalar::<_, Uuid>("SELECT plan_pid FROM allocations WHERE deleted_at IS NULL")
            .fetch_all(db)
            .await?
            .into_iter()
            .filter(|p| tree.contains(p))
            .count();
    let mut money: BTreeMap<String, (i64, i64)> = BTreeMap::new();
    for b in sqlx::query_as::<_, Money>(
        "SELECT plan_pid, currency, planned_minor, actual_minor FROM budget_lines WHERE deleted_at IS NULL",
    )
    .fetch_all(db)
    .await?
    .into_iter()
    .filter(|b| tree.contains(&b.plan_pid))
    {
        let e = money.entry(b.currency).or_default();
        super::add_to(&mut e.0, b.planned_minor, "planned beneath a programme")?;
        super::add_to(&mut e.1, b.actual_minor, "spent beneath a programme")?;
    }
    let benefit_rows: Vec<Uuid> =
        sqlx::query_scalar::<_, Uuid>("SELECT plan_pid FROM benefits WHERE deleted_at IS NULL")
            .fetch_all(db)
            .await?
            .into_iter()
            .filter(|p| tree.contains(p))
            .collect();
    Ok(serde_json::json!({
        "allocations_flagged": allocs,
        "money_by_currency": money.iter().map(|(c, (p, a))| serde_json::json!({
            "currency": c, "planned_minor": p, "actual_minor": a })).collect::<Vec<_>>(),
        "benefits": benefit_rows.len(),
    }))
}

// ---- planned gate dates ----------------------------------------------------------------------

#[derive(Debug, Deserialize, schemars::JsonSchema)]
/// `PUT /api/plans/{pid}/planned-gates/{gate}` body.
pub(crate) struct PlannedBody {
    /// The date the plan expects its review at the gate.
    planned_on: Date,
}

/// `PUT /api/plans/{pid}/planned-gates/{gate}` — the date the plan expects its review at a gate.
#[debug_handler]
async fn set_planned(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path((pid, gate)): Path<(String, String)>,
    Json(b): Json<PlannedBody>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    if !gov_rules::is_token(gov_rules::GATES, &gate) {
        return Err(unprocessable(&format!(
            "gate must be one of {:?}",
            gov_rules::GATES
        )));
    }
    let existing: Option<planned_gates::Model> =
        sqlx::query_as("SELECT * FROM planned_gates WHERE plan_pid = $1 AND gate = $2 LIMIT 1")
            .bind(plan.pid)
            .bind(&gate)
            .fetch_optional(crate::db::pool(&ctx))
            .await?;
    // The date and its audit row in one transaction (before SQ-1 batch 5 they were two statements on the pool).
    let mut tx = crate::db::begin(&ctx).await?;
    let row: planned_gates::Model = if let Some(e) = existing {
        sqlx::query_as(
            "UPDATE planned_gates SET planned_on = $1, set_by = $2 WHERE id = $3 RETURNING *",
        )
        .bind(b.planned_on)
        .bind(caller.actor())
        .bind(e.id)
        .fetch_one(tx.conn())
        .await?
    } else {
        sqlx::query_as(
            "INSERT INTO planned_gates (pid, plan_pid, gate, planned_on, set_by)
             VALUES ($1, $2, $3, $4, $5)
             RETURNING *",
        )
        .bind(Uuid::new_v4())
        .bind(plan.pid)
        .bind(&gate)
        .bind(b.planned_on)
        .bind(caller.actor())
        .fetch_one(tx.conn())
        .await?
    };
    AuditModel::record_on(
        tx.conn(),
        plan.pid,
        "gate_planned",
        caller.actor(),
        Some(serde_json::json!({ "gate": gate, "planned_on": b.planned_on })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(
        serde_json::json!({ "plan_pid": plan.pid, "gate": row.gate, "planned_on": row.planned_on }),
    )
}

/// `GET /api/plans/{pid}/planned-gates`.
#[debug_handler]
async fn list_planned(State(ctx): State<AppContext>, Path(pid): Path<String>) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let rows: Vec<planned_gates::Model> =
        sqlx::query_as("SELECT * FROM planned_gates WHERE plan_pid = $1")
            .bind(plan.pid)
            .fetch_all(crate::db::pool(&ctx))
            .await?;
    let mut out: Vec<serde_json::Value> = rows
        .iter()
        .map(|r| serde_json::json!({ "gate": r.gate, "planned_on": r.planned_on }))
        .collect();
    out.sort_by(|a, b| a["gate"].as_str().cmp(&b["gate"].as_str()));
    format::json(serde_json::json!({ "plan_pid": plan.pid, "planned_gates": out }))
}

// ---- programme status ------------------------------------------------------------------------

#[derive(Debug, Deserialize, schemars::JsonSchema)]
/// `POST /api/plans/{pid}/programme-status` body.
pub(crate) struct StatusBody {
    /// Requested status token (pause, resume or stop).
    status: String,
    /// Why the decision was made; required and at least the rules' minimum length.
    reason: String,
    #[serde(default)]
    /// Gate review of this programme the decision follows from, if any.
    gate_review_pid: Option<Uuid>,
    #[serde(default)]
    /// Delivery exception of this programme the decision follows from, if any.
    exception_pid: Option<Uuid>,
}

/// Render the decision history, oldest first, including who decided and
/// the gate review or exception it cites.
fn history_json(h: &[decisions::Model]) -> Vec<serde_json::Value> {
    h.iter()
        .map(|d| {
            serde_json::json!({
                "status": d.status, "reason": d.reason, "decided_by": d.decided_by,
                "decided_on": d.decided_on, "gate_review_pid": d.gate_review_pid,
                "exception_pid": d.exception_pid,
            })
        })
        .collect()
}

/// `POST /api/plans/{pid}/programme-status` — pause, resume or stop a programme by a recorded decision.
#[debug_handler]
async fn decide_status(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
    Json(b): Json<StatusBody>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    if !may_decide(&caller) {
        return Err(refuse(
            StatusCode::FORBIDDEN,
            "forbidden",
            "pausing, resuming or stopping a programme needs access=admin or programme=decider",
        ));
    }
    if plan.kind.as_deref() != Some("Program") {
        return Err(unprocessable(
            "only a plan of kind Program has a programme status",
        ));
    }
    if b.reason.trim().chars().count() < rules::MIN_REASON {
        return Err(unprocessable("the reason must be at least 10 characters"));
    }
    if let Some(g) = b.gate_review_pid {
        let ok = sqlx::query("SELECT 1 FROM gate_reviews WHERE pid = $1 AND plan_pid = $2 LIMIT 1")
            .bind(g)
            .bind(plan.pid)
            .fetch_optional(crate::db::pool(&ctx))
            .await?
            .is_some();
        if !ok {
            return Err(unprocessable(
                "gate_review_pid is not a gate review of this programme",
            ));
        }
    }
    if let Some(x) = b.exception_pid {
        let ok = sqlx::query(
            "SELECT 1 FROM delivery_exceptions WHERE pid = $1 AND plan_pid = $2 LIMIT 1",
        )
        .bind(x)
        .bind(plan.pid)
        .fetch_optional(crate::db::pool(&ctx))
        .await?
        .is_some();
        if !ok {
            return Err(unprocessable(
                "exception_pid is not an exception of this programme",
            ));
        }
    }
    let actor = caller.actor().unwrap_or("system").to_string();
    // The decision and its audit row in one transaction (before SQ-1 batch 5 they were two statements on the pool).
    let mut tx = crate::db::begin(&ctx).await?;
    // The status is read under a lock on the programme's decisions, so a stop recorded meanwhile is seen (AU-174).
    super::advisory_lock_on(&mut tx, "programme-status", plan.pid).await?;
    let history = history_of(tx.conn(), plan.pid).await?;
    let today = crate::tz::deployment_today();
    let current = rules::status_at(&as_rules(&history), today);
    // The database's last row is the truth even if its date is in the future; the date is today's.
    let current = history.last().map_or(current, |d| match d.status.as_str() {
        "paused" => "paused",
        "stopped" => "stopped",
        _ => "active",
    });
    if let Err(why) = rules::check_transition(current, &b.status) {
        return Err(refuse(StatusCode::CONFLICT, "conflict", why));
    }
    let row: decisions::Model = sqlx::query_as(
        "INSERT INTO programme_status_decisions
             (pid, plan_pid, status, reason, decided_by, decided_on, gate_review_pid, exception_pid)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         RETURNING *",
    )
    .bind(Uuid::new_v4())
    .bind(plan.pid)
    .bind(&b.status)
    .bind(b.reason.trim())
    .bind(actor)
    .bind(today)
    .bind(b.gate_review_pid)
    .bind(b.exception_pid)
    .fetch_one(tx.conn())
    .await
    .map_err(|e| db_err(&e))?;
    let action = match (current, b.status.as_str()) {
        (_, "stopped") => "programme_stopped",
        (_, "paused") => "programme_paused",
        _ => "programme_resumed",
    };
    AuditModel::record_on(
        tx.conn(),
        plan.pid,
        action,
        caller.actor(),
        Some(serde_json::json!({ "from": current, "to": b.status, "reason": row.reason })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(
        serde_json::json!({ "plan_pid": plan.pid, "status": row.status, "decision": row.pid }),
    )
}

/// `GET /api/plans/{pid}/programme-status` — the status, the decisions behind it, and what a paused or
/// stopped programme still has.
#[debug_handler]
async fn get_status(State(ctx): State<AppContext>, Path(pid): Path<String>) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let history = history_of(crate::db::pool(&ctx), plan.pid).await?;
    let status = rules::status_at(&as_rules(&history), crate::tz::deployment_today());
    let kept_now = if status == "active" {
        serde_json::Value::Null
    } else {
        let all = live_plans(&ctx).await?;
        kept(&ctx, &subtree(&all, plan.pid)).await?
    };
    format::json(serde_json::json!({
        "plan_pid": plan.pid, "status": status, "history": history_json(&history),
        "still_held": kept_now,
        "note": "A programme is active until a recorded decision pauses or stops it. Stopped is terminal and keeps the record. A pause flags the programme's allocations; it deletes none.",
    }))
}

// ---- the same, for the pack and the map ------------------------------------------------------

/// Every status decision, oldest first (insertion order).
async fn all_decisions(db: &mut impl crate::db::Session) -> Result<Vec<decisions::Model>> {
    sqlx::query_as("SELECT * FROM programme_status_decisions ORDER BY id")
        .fetch_all(db.ex())
        .await
        .map_err(Error::from)
}

/// Each programme's status at `at`, for the programmes with any decision.
pub(crate) async fn status_map(ctx: &AppContext, at: Date) -> Result<HashMap<Uuid, &'static str>> {
    status_map_on(&mut crate::db::pool(ctx), at).await
}

/// [`status_map`] on the pool or a transaction.
pub(crate) async fn status_map_on(
    db: &mut impl crate::db::Session,
    at: Date,
) -> Result<HashMap<Uuid, &'static str>> {
    let rows = all_decisions(db).await?;
    let mut by: HashMap<Uuid, Vec<decisions::Model>> = HashMap::new();
    for r in rows {
        by.entry(r.plan_pid).or_default().push(r);
    }
    Ok(by
        .into_iter()
        .map(|(k, v)| (k, rules::status_at(&as_rules(&v), at)))
        .collect())
}

/// The pack's gate view: gates passed, failed and deferred, and the programmes paused and stopped.
#[expect(clippy::similar_names)]
pub(crate) async fn gates_section(
    ctx: &AppContext,
    include: &HashSet<Uuid>,
    period: &str,
    cut_off: Timestamp,
) -> Result<serde_json::Value> {
    let at = crate::tz::deployment_date(cut_off);
    let all = live_plans(ctx).await?;
    let programmes: Vec<&plans::Model> = all
        .iter()
        .filter(|p| p.kind.as_deref() == Some("Program") && include.contains(&p.pid))
        .collect();
    let reviews: Vec<gate_reviews::Model> =
        sqlx::query_as("SELECT * FROM gate_reviews ORDER BY id")
            .fetch_all(crate::db::pool(ctx))
            .await?;
    let plans_planned: Vec<planned_gates::Model> = sqlx::query_as("SELECT * FROM planned_gates")
        .fetch_all(crate::db::pool(ctx))
        .await?;
    let history = all_decisions(&mut crate::db::pool(ctx)).await?;
    let start = crate::delivery_confidence::period_start(period);
    let (mut passed, mut failed, mut deferred) = (Vec::new(), Vec::new(), Vec::new());
    let (mut paused, mut stopped, mut changes) = (Vec::new(), Vec::new(), Vec::new());
    for p in &programmes {
        let mine: Vec<Review> = reviews
            .iter()
            .filter(|r| r.plan_pid == p.pid)
            .map(|r| Review {
                gate: r.gate.clone(),
                decision: r.decision.clone(),
                decided_on: crate::tz::deployment_date(r.decided_at.into()),
            })
            .collect();
        let planned: Vec<Planned> = plans_planned
            .iter()
            .filter(|g| g.plan_pid == p.pid)
            .map(|g| Planned {
                gate: g.gate.clone(),
                planned_on: g.planned_on,
            })
            .collect();
        let view = rules::classify(&mine, &planned, period, at);
        let line = |l: &rules::Line| {
            serde_json::json!({
                "plan_pid": p.pid, "plan": p.name, "gate": l.gate, "outcome": l.outcome,
                "decided_on": l.decided_on, "planned_on": l.planned_on,
                "reason": l.reason, "days_late": l.days_late,
            })
        };
        passed.extend(view.passed.iter().map(line));
        failed.extend(view.failed.iter().map(line));
        deferred.extend(view.deferred.iter().map(line));
        let h: Vec<&decisions::Model> = history.iter().filter(|d| d.plan_pid == p.pid).collect();
        let decided: Vec<Decision> = h
            .iter()
            .map(|d| Decision {
                status: d.status.clone(),
                decided_on: d.decided_on,
            })
            .collect();
        for d in &h {
            if d.decided_on <= at
                && start.is_some_and(|s| d.decided_on >= s)
                && d.decided_on.format("%Y-%m").to_string() == period
            {
                changes.push(serde_json::json!({
                    "plan_pid": p.pid, "plan": p.name, "to": d.status, "reason": d.reason,
                    "decided_on": d.decided_on,
                    "follows_from": if d.gate_review_pid.is_some() { Some("a gate review") }
                        else if d.exception_pid.is_some() { Some("a delivery exception") } else { None },
                }));
            }
        }
        let status = rules::status_at(&decided, at);
        if status != "active" {
            let since = h.iter().rfind(|d| d.decided_on <= at);
            let held = kept(ctx, &subtree(&all, p.pid)).await?;
            let item = serde_json::json!({
                "plan_pid": p.pid, "plan": p.name,
                "since": since.map(|d| d.decided_on), "reason": since.map(|d| d.reason.clone()),
                "still_held": held,
            });
            if status == "paused" {
                paused.push(item);
            } else {
                stopped.push(item);
            }
        }
    }
    Ok(serde_json::json!({
        "period": period,
        "passed": passed, "failed": failed, "deferred": deferred,
        "paused": paused, "stopped": stopped, "status_changes_in_period": changes,
        "note": "Passed and failed are the gate reviews decided in the period (approved and approved with conditions are passed; rejected is failed). Deferred is what is outstanding at the cut-off: the latest review is a hold, or the planned date passed with no passing or failing review. Paused and stopped programmes come only from recorded decisions; a stopped programme stays stopped and its money and benefits remain reportable, and a paused programme's allocations are counted, not deleted. Only programmes (plans of kind Program) you may read are included.",
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::response::IntoResponse;

    #[test]
    fn db_err_maps_status_transition_races_to_conflict() {
        for needle in ["already has that status", "stays stopped"] {
            let err = db_err(&sqlx::Error::Protocol(needle.into()));
            assert_eq!(err.into_response().status(), StatusCode::CONFLICT);
        }
        let other = db_err(&sqlx::Error::Protocol("boom".into()));
        assert_eq!(
            other.into_response().status(),
            StatusCode::INTERNAL_SERVER_ERROR
        );
    }
}
