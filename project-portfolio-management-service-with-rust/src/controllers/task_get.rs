//! `GET /api/plans/{pid}/tasks/{t_pid}` with `?include=` (RM-12b): one task, and,
//! when asked, the sub-resources that belong to it in the same response instead of
//! one request each. Without `include` the answer is the bare task, as the list
//! shows it.
//!
//! Each included set is the same live rows its own route would return (capped), and
//! the same gates apply: a sub-resource whose **module is off** for the plan is
//! omitted (reason `module_disabled`), and one that names **people** (time entries,
//! RACI rows, who moved the task) is omitted for a caller who may not manage people
//! (reason `masked`). An omitted name is *listed*, never silently missing; an unknown
//! name is a `422` that lists the allowed ones.

use crate::prelude::*;
use axa::error::ErrorDetail;
use axum::http::StatusCode;
use serde::Deserialize;
use uuid::Uuid;

use super::portfolio_resources::may_manage_people;
use crate::auth::MaybeAuthUser;
use crate::models::_entities::{
    raci_assignments, task_relations, task_transitions, tasks, time_entries,
};

/// Rows embedded per sub-resource.
const CAP: usize = 200;

/// One task's rows of one kind. `sql` takes the task as `$1` and the cap as `$2`.
async fn of_task<T>(
    ctx: &AppContext,
    sql: &'static str,
    task_pid: uuid::Uuid,
    more: &mut bool,
) -> Result<Vec<T>>
where
    T: for<'r> sqlx::FromRow<'r, sqlx::postgres::PgRow> + Send + Unpin,
{
    let mut rows: Vec<T> = sqlx::query_as(sql)
        .bind(task_pid)
        .bind(super::one_more(CAP))
        .fetch_all(crate::db::pool(ctx))
        .await?;
    *more = super::cut(&mut rows, CAP);
    Ok(rows)
}

/// Includable names, the module each belongs to, and whether it names people.
pub const INCLUDABLE: &[(&str, &str, bool)] = &[
    ("children", "tasks", false),
    ("relations", "tasks", false),
    ("transitions", "tasks", true),
    ("raci", "tasks", true),
    ("time_entries", "time", true),
];

/// Parse `include=a,b` into known names; an unknown one lists what is allowed.
///
/// # Errors
///
/// A message naming each unknown name and the allowed ones.
pub fn parse(raw: &str) -> std::result::Result<Vec<&'static str>, String> {
    let mut out: Vec<&'static str> = Vec::new();
    let mut bad: Vec<String> = Vec::new();
    for part in raw.split(',').map(str::trim).filter(|p| !p.is_empty()) {
        match INCLUDABLE.iter().find(|(n, _, _)| *n == part) {
            Some((n, _, _)) => {
                if !out.contains(n) {
                    out.push(n);
                }
            }
            None => bad.push(part.to_string()),
        }
    }
    if bad.is_empty() {
        Ok(out)
    } else {
        let allowed: Vec<&str> = INCLUDABLE.iter().map(|(n, _, _)| *n).collect();
        Err(format!("unknown include {bad:?} (allowed: {allowed:?})"))
    }
}

/// Query parameters for the single-task read.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct Params {
    /// Comma-separated extras to embed (children, relations, transitions, raci, `time_entries`); an unknown name is a 422.
    #[serde(default)]
    include: Option<String>,
}

/// `GET /api/plans/{pid}/tasks/{t_pid}[?include=children,relations,transitions,raci,time_entries]`.
#[debug_handler]
#[expect(clippy::too_many_lines)]
async fn get_task(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path((pid, t_pid)): Path<(String, String)>,
    Query(q): Query<Params>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let task = super::engineering::find_task(&ctx, plan.pid, &t_pid).await?;
    let view = super::engineering::task_view(&task);
    let Some(raw) = q.include.as_deref().filter(|r| !r.trim().is_empty()) else {
        return format::json(view);
    };
    let names = parse(raw).map_err(|m| {
        Error::CustomError(
            StatusCode::UNPROCESSABLE_ENTITY,
            ErrorDetail::new("unprocessable", m),
        )
    })?;
    let people = may_manage_people(&caller);
    let (modules, _) = super::modules::modules_in_force(&ctx, plan.pid).await?;
    let mut included = serde_json::Map::new();
    let mut omitted = Vec::new();
    let mut truncated = Vec::new();
    for name in names {
        let mut more = false;
        let (_, module, names_people) = INCLUDABLE
            .iter()
            .find(|(n, _, _)| *n == name)
            .copied()
            .unwrap_or((name, "tasks", false));
        if names_people && !people {
            omitted.push(serde_json::json!({ "name": name, "reason": "masked" }));
            continue;
        }
        if !modules.iter().any(|m| m == module) {
            omitted.push(serde_json::json!({ "name": name, "reason": "module_disabled" }));
            continue;
        }
        let rows: serde_json::Value = match name {
            "children" => serde_json::to_value(
                of_task::<tasks::Model>(
                    &ctx,
                    "SELECT * FROM tasks WHERE parent_task_pid = $1 AND deleted_at IS NULL
                     ORDER BY id LIMIT $2",
                    task.pid,
                    &mut more,
                )
                .await?
                .iter()
                .map(super::engineering::task_view)
                .collect::<Vec<_>>(),
            ),
            "relations" => {
                // All of them, as the limit is of those the caller may see.
                let mut found: Vec<task_relations::Model> = sqlx::query_as(
                    "SELECT * FROM task_relations
                     WHERE deleted_at IS NULL AND (from_task_pid = $1 OR to_task_pid = $1)
                     ORDER BY id",
                )
                .bind(task.pid)
                .fetch_all(crate::db::pool(&ctx))
                .await?;
                // A relation to a task in a plan the caller cannot read is not shown, not even as a pid.
                let ends: Vec<Uuid> = found.iter().flat_map(|r| [r.from_task_pid, r.to_task_pid]).collect();
                let ok = super::cpm::readable_endpoints(&ctx, &caller, &ends).await?;
                found.retain(|r| ok.contains(&r.from_task_pid) && ok.contains(&r.to_task_pid));
                more = super::cut(&mut found, CAP);
                serde_json::to_value(
                    found
                        .iter()
                        .map(|r| serde_json::json!({ "pid": r.pid, "from": r.from_task_pid, "to": r.to_task_pid, "kind": r.kind }))
                        .collect::<Vec<_>>(),
                )
            }
            "transitions" => serde_json::to_value(
                of_task::<task_transitions::Model>(
                    &ctx,
                    r#"SELECT * FROM task_transitions WHERE task_pid = $1 ORDER BY "at" LIMIT $2"#,
                    task.pid,
                    &mut more,
                )
                .await?
                .iter()
                .map(|t| serde_json::json!({ "from": t.from_status, "to": t.to_status, "at": t.at, "actor_ref": t.actor_ref }))
                .collect::<Vec<_>>(),
            ),
            "raci" => serde_json::to_value(
                of_task::<raci_assignments::Model>(
                    &ctx,
                    "SELECT * FROM raci_assignments WHERE task_pid = $1 AND deleted_at IS NULL
                     ORDER BY id LIMIT $2",
                    task.pid,
                    &mut more,
                )
                .await?
                .iter()
                .map(|r| serde_json::json!({ "person_ref": r.person_ref, "role": r.role }))
                .collect::<Vec<_>>(),
            ),
            _ => serde_json::to_value(
                of_task::<time_entries::Model>(
                    &ctx,
                    "SELECT * FROM time_entries WHERE task_pid = $1 AND deleted_at IS NULL
                     ORDER BY id LIMIT $2",
                    task.pid,
                    &mut more,
                )
                .await?,
            ),
        }
        .unwrap_or_default();
        if more {
            truncated.push(name);
        }
        included.insert(name.to_string(), rows);
    }
    format::json(
        serde_json::json!({ "task": view, "included": included, "omitted": omitted, "truncated": truncated }),
    )
}

/// The task read route.
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/plans/{pid}/tasks/{t_pid}", get(get_task))
}
