//! Subtasks and the derived roll-up (RM-5). A task may name a parent in its
//! own plan; a parent's due date, estimate, progress and spent time are
//! **derived on read** from its descendants ([`crate::task_rollup`]) and never
//! stored. Parent links are validated here (same plan, no cycle, bounded
//! depth) and on the task create/update path.

use super::unprocessable;
use std::collections::BTreeMap;

use crate::prelude::*;
use axa::error::ErrorDetail;
use axum::http::StatusCode;
use uuid::Uuid;

use super::governance::find_item;
use crate::models::_entities::tasks;
use crate::task_rollup::{self as rules, Fact};

/// The plan's live tasks.
async fn plan_tasks(db: &mut impl crate::db::Session, plan_pid: Uuid) -> Result<Vec<tasks::Model>> {
    Ok(
        sqlx::query_as("SELECT * FROM tasks WHERE plan_pid = $1 AND deleted_at IS NULL")
            .bind(plan_pid)
            .fetch_all(db.ex())
            .await?,
    )
}

/// Let one request at a time change which task of the plan is under which, or their order, until the transaction ends
/// (AU-174). Taken before the rows of the tasks.
pub(crate) async fn hold_tree(tx: &mut crate::db::Tx, plan: Uuid) -> Result<()> {
    super::advisory_lock_on(tx, "task-tree", plan).await
}

/// Lock the rows of the live tasks among `pids`, in the one order every writer of several tasks keeps, and read them.
/// A transaction that changes more than one task calls this before it changes the first.
pub(crate) async fn hold_tasks(tx: &mut crate::db::Tx, pids: &[Uuid]) -> Result<Vec<tasks::Model>> {
    Ok(sqlx::query_as(
        "SELECT * FROM tasks WHERE pid = ANY($1) AND deleted_at IS NULL ORDER BY id FOR UPDATE",
    )
    .bind(pids)
    .fetch_all(tx.conn())
    .await?)
}

/// The plan's live tasks that an earlier import made from `refs`, by that reference. An import that writes passes its
/// transaction, which then holds the tree and these rows until it ends; a dry run holds nothing.
pub(crate) async fn imported_tasks(
    ctx: &AppContext,
    tx: Option<&mut crate::db::Tx>,
    plan: Uuid,
    refs: &[String],
) -> Result<std::collections::HashMap<String, tasks::Model>> {
    let rows: Vec<tasks::Model> = if let Some(tx) = tx {
        hold_tree(tx, plan).await?;
        sqlx::query_as(
            "SELECT * FROM tasks WHERE plan_pid = $1 AND deleted_at IS NULL AND external_ref = ANY($2)
             ORDER BY id FOR UPDATE",
        )
        .bind(plan)
        .bind(refs)
        .fetch_all(tx.conn())
        .await?
    } else {
        sqlx::query_as(
            "SELECT * FROM tasks WHERE plan_pid = $1 AND deleted_at IS NULL AND external_ref = ANY($2)",
        )
        .bind(plan)
        .bind(refs)
        .fetch_all(crate::db::pool(ctx))
        .await?
    };
    Ok(rows
        .into_iter()
        .filter_map(|t| t.external_ref.clone().map(|e| (e, t)))
        .collect())
}

/// The parent of each live task of the plan that has one.
pub(crate) async fn parent_links(
    tx: &mut crate::db::Tx,
    plan: Uuid,
) -> Result<BTreeMap<Uuid, Uuid>> {
    Ok(sqlx::query_as::<_, (Uuid, Uuid)>(
        "SELECT pid, parent_task_pid FROM tasks
         WHERE plan_pid = $1 AND deleted_at IS NULL AND parent_task_pid IS NOT NULL",
    )
    .bind(plan)
    .fetch_all(tx.conn())
    .await?
    .into_iter()
    .collect())
}

/// Validate a requested parent for a task: it must be a live task of the
/// **same plan**, not the task itself, not one of its own descendants, and
/// within the depth cap. `child` is `None` on create. A change of a parent calls this under [`hold_tree`].
pub(crate) async fn check_parent(
    db: &mut impl crate::db::Session,
    plan_pid: Uuid,
    child: Option<Uuid>,
    parent: Option<Uuid>,
) -> Result<()> {
    let Some(parent) = parent else { return Ok(()) };
    let all = plan_tasks(db, plan_pid).await?;
    if !all.iter().any(|t| t.pid == parent) {
        return Err(unprocessable(
            "parent_task_pid must name a live task of this plan",
        ));
    }
    let links: BTreeMap<Uuid, Uuid> = all
        .iter()
        .filter_map(|t| t.parent_task_pid.map(|p| (t.pid, p)))
        .collect();
    // On create the child has no pid yet: use a fresh one (no descendants).
    rules::parent_allowed(&links, child.unwrap_or_else(Uuid::new_v4), parent)
        .map_err(|m| unprocessable(&m))
}

/// The most descendants one roll-up reads.
const DESCENDANTS: usize = 1_000;

/// The live descendants of `root` within the plan, at most [`DESCENDANTS`], and whether there are more.
fn descendants(all: &[tasks::Model], root: Uuid) -> (Vec<&tasks::Model>, bool) {
    let mut out: Vec<&tasks::Model> = Vec::new();
    let mut frontier = vec![root];
    while let Some(n) = frontier.pop() {
        for t in all.iter().filter(|t| t.parent_task_pid == Some(n)) {
            if out.iter().any(|o| o.pid == t.pid) {
                continue;
            }
            if out.len() == DESCENDANTS {
                return (out, true);
            }
            out.push(t);
            frontier.push(t.pid);
        }
    }
    (out, false)
}

/// `GET /api/plans/{pid}/tasks/{t_pid}/rollup` — the parent's derived view.
#[debug_handler]
async fn rollup(
    State(ctx): State<AppContext>,
    Path((pid, t_pid)): Path<(String, String)>,
) -> Result<Response> {
    let plan = find_item(&ctx, &pid).await?;
    let t_pid = super::parse_pid(&t_pid)?;
    let all = plan_tasks(&mut crate::db::pool(&ctx), plan.pid).await?;
    if !all.iter().any(|t| t.pid == t_pid) {
        return Err(Error::NotFound);
    }
    let (kids, truncated) = descendants(&all, t_pid);
    let mut pids: Vec<Uuid> = kids.iter().map(|t| t.pid).collect();
    pids.push(t_pid);
    let spent: Vec<(Option<Uuid>, i64)> = sqlx::query_as(
        "SELECT task_pid, minutes FROM time_entries WHERE task_pid = ANY($1) AND deleted_at IS NULL",
    )
    .bind(&pids)
    .fetch_all(crate::db::pool(&ctx))
    .await?;
    let minutes_of = |p: Uuid| -> i64 {
        spent
            .iter()
            .filter(|(t, _)| *t == Some(p))
            .map(|(_, m)| *m)
            .sum()
    };
    let facts: Vec<Fact> = kids
        .iter()
        .map(|t| Fact {
            pid: t.pid,
            due: t.due_date,
            points: t.points,
            done: t.done_at.is_some(),
            spent_minutes: minutes_of(t.pid),
        })
        .collect();
    format::json(serde_json::json!({
        "task_pid": t_pid,
        "rollup": rules::rollup(&facts, minutes_of(t_pid)),
        // The figures are of the subtasks that were read.
        "truncated": truncated,
    }))
}

/// `PUT /api/plans/{pid}/task-order` body.
#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub(crate) struct OrderBody {
    /// The parent whose children are ordered; absent or null for the top level.
    #[serde(default)]
    parent_task_pid: Option<Uuid>,
    /// Every live child of that parent, once each, in the new order.
    order: Vec<Uuid>,
}

/// `PUT /api/plans/{pid}/task-order`: set the order of one parent's children.
///
/// The body must name **exactly** the live children of the parent, so two people reordering at once cannot
/// silently drop or resurrect a task: whoever is second sees a `409` and reloads.
#[debug_handler]
async fn set_order(
    State(ctx): State<AppContext>,
    caller: crate::auth::MaybeAuthUser,
    Path(pid): Path<String>,
    Json(body): Json<OrderBody>,
) -> Result<Response> {
    let plan = find_item(&ctx, &pid).await?;
    let mut tx = crate::db::begin(&ctx).await?;
    hold_tree(&mut tx, plan.pid).await?;
    let all = plan_tasks(&mut tx, plan.pid).await?;
    if let Some(parent) = body.parent_task_pid
        && !all.iter().any(|t| t.pid == parent)
    {
        return Err(unprocessable(
            "parent_task_pid must name a live task of this plan",
        ));
    }
    let mut asked = body.order.clone();
    asked.sort();
    if asked.windows(2).any(|w| w[0] == w[1]) {
        return Err(unprocessable("order names a task more than once"));
    }
    let mut actual: Vec<Uuid> = all
        .iter()
        .filter(|t| t.parent_task_pid == body.parent_task_pid)
        .map(|t| t.pid)
        .collect();
    actual.sort();
    if asked != actual {
        return Err(Error::CustomError(
            StatusCode::CONFLICT,
            ErrorDetail::new(
                "conflict",
                "order must name exactly the current children of that parent, once each; reload and try again",
            ),
        ));
    }
    hold_tasks(&mut tx, &body.order).await?;
    for (index, task_pid) in body.order.iter().enumerate() {
        let position = i32::try_from(index).map_err(|_| unprocessable("too many tasks"))?;
        let row = all
            .iter()
            .find(|t| t.pid == *task_pid)
            .ok_or(Error::NotFound)?;
        if row.sibling_position != Some(position) {
            // `fetch_one`: an update that finds no row is an error, as before SQ-1.
            sqlx::query_scalar::<_, i32>(
                "UPDATE tasks SET sibling_position = $1 WHERE id = $2 RETURNING id",
            )
            .bind(position)
            .bind(row.id)
            .fetch_one(tx.conn())
            .await?;
        }
    }
    crate::models::audit_logs::Model::record_on(
        tx.conn(),
        plan.pid,
        "task_order_set",
        caller.actor(),
        Some(serde_json::json!({ "parent_task_pid": body.parent_task_pid, "order": body.order })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(serde_json::json!({
        "parent_task_pid": body.parent_task_pid,
        "order": body.order,
    }))
}

/// The subtask routes.
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/plans/{pid}/tasks/{t_pid}/rollup", get(rollup))
        .add("/plans/{pid}/task-order", put(set_order))
}
