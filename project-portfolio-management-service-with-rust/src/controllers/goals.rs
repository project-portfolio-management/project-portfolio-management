//! Goals under a plan (FR-12). A goal lives in the plan's `data.goals[]`
//! (the matchable payload), so each write rewrites the plan through the
//! same path as `PUT /api/plans/{pid}`: a locked transaction with the
//! same validation, audit row and event. A `Goal` has no identifier, so a
//! goal is addressed by its zero-based position; a delete shifts the ones
//! after it down.
//!
//! Because a position moves when another goal is removed, every answer carries
//! an `ETag` of the goal list, and a replace or delete that sends `If-Match` is
//! refused with `412` when the list has changed since (CF-2): the caller re-reads
//! instead of editing the wrong goal. Without `If-Match` the write goes ahead as
//! before.

use crate::prelude::*;
use axa::error::ErrorDetail;
use axum::http::{HeaderMap, StatusCode, header};
use project_portfolio_management_matcher::Goal;
use serde::Serialize;

use super::plans::validate;
use crate::auth::MaybeAuthUser;
use crate::metrics::Metrics;
use crate::models::plans::Model as PlanModel;
use crate::streaming;

/// A goal and its position.
#[derive(Debug, Serialize)]
struct Indexed {
    /// Zero-based position of the goal in the plan's goal list; goals are addressed by position.
    index: usize,
    /// The goal itself, flattened into the same JSON object.
    #[serde(flatten)]
    goal: Goal,
}

/// Attach each goal's list position so clients can address it in later requests.
fn indexed(goals: Vec<Goal>) -> Vec<Indexed> {
    goals
        .into_iter()
        .enumerate()
        .map(|(index, goal)| Indexed { index, goal })
        .collect()
}

/// Load a plan by public id and its parsed form, mapping a missing plan to 404.
async fn load(
    ctx: &AppContext,
    pid: &str,
) -> Result<(PlanModel, project_portfolio_management_matcher::Plan)> {
    let model = PlanModel::find_by_pid(ctx, pid).await?;
    let plan = model.to_plan().map_err(Error::Model)?;
    Ok((model, plan))
}

/// The goal list's entity tag: a digest of the goals as stored, so it changes
/// whenever a goal is added, edited, moved or removed.
fn goals_etag(goals: &[Goal]) -> String {
    let hex = crate::artifacts::sha256_hex(&serde_json::to_vec(goals).unwrap_or_default());
    format!("W/\"{}\"", &hex[..16])
}

/// The goals as JSON with their `ETag`.
fn with_etag(goals: Vec<Goal>) -> Result<Response> {
    let tag = goals_etag(&goals);
    let mut res = format::json(indexed(goals))?;
    if let Ok(v) = header::HeaderValue::from_str(&tag) {
        res.headers_mut().insert(header::ETAG, v);
    }
    Ok(res)
}

/// Whether an `If-Match` value (a list of entity tags, or `*`) names `current`; a weak tag compares by its value.
pub(crate) fn if_match_names(sent: &str, current: &str) -> bool {
    sent.split(',')
        .map(str::trim)
        .any(|t| t == "*" || t.trim_start_matches("W/") == current.trim_start_matches("W/"))
}

/// Refuse with `412` when the caller sent `If-Match` for a goal list that has changed.
fn check_if_match(headers: &HeaderMap, goals: &[Goal]) -> Result<()> {
    let Some(sent) = headers.get(header::IF_MATCH).and_then(|v| v.to_str().ok()) else {
        return Ok(());
    };
    if if_match_names(sent, &goals_etag(goals)) {
        Ok(())
    } else {
        Err(Error::CustomError(
            StatusCode::PRECONDITION_FAILED,
            ErrorDetail::new(
                "precondition_failed",
                "the plan's goals changed since you read them; read them again, then retry",
            ),
        ))
    }
}

/// One goal-list mutation applied after locking the plan row.
enum GoalOp {
    /// Append a goal to the end of the list.
    Add(Goal),
    /// Replace the goal at the given zero-based index.
    Replace(usize, Goal),
    /// Remove the goal at the given zero-based index.
    Remove(usize),
}

/// Lock the plan `FOR UPDATE`, verify record ABAC and optional `If-Match`, apply `op`, and write inside one transaction.
async fn mutate_locked(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
    pid: &str,
    headers: Option<&HeaderMap>,
    op: GoalOp,
) -> Result<Response> {
    let plan_pid = PlanModel::find_by_pid(ctx, pid).await?.pid;
    let mut tx = crate::db::begin(ctx).await?;
    let locked: PlanModel =
        sqlx::query_as("SELECT * FROM plans WHERE pid = $1 AND deleted_at IS NULL FOR UPDATE")
            .bind(plan_pid)
            .fetch_optional(tx.conn())
            .await?
            .ok_or(Error::NotFound)?;
    crate::auth::authorize_record(
        caller,
        authentication_verifier::Action::Write,
        &crate::auth::plan_resource_attrs(locked.stage.as_deref()),
    )
    .map_err(super::record_rejection)?;
    let mut current = locked.to_plan().map_err(Error::Model)?;
    if let Some(h) = headers {
        check_if_match(h, &current.goals)?;
    }
    match op {
        GoalOp::Add(goal) => current.goals.push(goal),
        GoalOp::Replace(index, goal) => {
            *current.goals.get_mut(index).ok_or_else(no_such_goal)? = goal;
        }
        GoalOp::Remove(index) => {
            if index >= current.goals.len() {
                return Err(no_such_goal());
            }
            current.goals.remove(index);
        }
    }
    validate(&current)?;
    let updated = streaming::update_in_tx(&mut tx, locked, &current, caller.actor()).await?;
    tx.commit().await?;
    streaming::after_update_commit(&updated, &current, caller.actor()).await;
    Metrics::with(|m| m.plan_updated_total.inc());
    with_etag(updated.to_plan().map_err(Error::Model)?.goals)
}

/// 404 for a goal position that does not exist in the plan.
fn no_such_goal() -> Error {
    Error::CustomError(
        StatusCode::NOT_FOUND,
        ErrorDetail::new("not_found", "the plan has no goal at that position"),
    )
}

/// `GET /api/plans/{pid}/goals`.
#[debug_handler]
async fn list(State(ctx): State<AppContext>, Path(pid): Path<String>) -> Result<Response> {
    let (_, plan) = load(&ctx, &pid).await?;
    with_etag(plan.goals)
}

/// `POST /api/plans/{pid}/goals`: append a goal.
#[debug_handler]
async fn add(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
    Json(goal): Json<Goal>,
) -> Result<Response> {
    mutate_locked(&ctx, &caller, &pid, None, GoalOp::Add(goal)).await
}

/// `PUT /api/plans/{pid}/goals/{index}`: replace the goal at a position.
#[debug_handler]
async fn replace(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    headers: HeaderMap,
    Path((pid, index)): Path<(String, usize)>,
    Json(goal): Json<Goal>,
) -> Result<Response> {
    mutate_locked(
        &ctx,
        &caller,
        &pid,
        Some(&headers),
        GoalOp::Replace(index, goal),
    )
    .await
}

/// `DELETE /api/plans/{pid}/goals/{index}` and its POST twin.
#[debug_handler]
async fn remove(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    headers: HeaderMap,
    Path((pid, index)): Path<(String, usize)>,
) -> Result<Response> {
    mutate_locked(&ctx, &caller, &pid, Some(&headers), GoalOp::Remove(index)).await
}

/// The goal routes.
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/plans/{pid}/goals", get(list))
        .add("/plans/{pid}/goals", post(add))
        .add("/plans/{pid}/goals/{index}", put(replace))
        .add("/plans/{pid}/goals/{index}", delete(remove))
        .add("/plans/{pid}/goals/{index}/delete", post(remove))
}
