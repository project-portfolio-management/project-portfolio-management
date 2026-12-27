//! Jira and Asana CSV import into an **existing plan** (T-28n). The reader is
//! [`crate::tracker_import`].
//!
//! `POST /api/plans/{pid}/import/jira` and `…/import/asana` take the CSV export as the
//! body. `dry_run=true` (the default) reports without writing; `dry_run=false` applies it
//! in one transaction. **Idempotent:** an item's key is stored as `external_ref`
//! (`jira:PROJ-1`, `asana:<task id>`, unique per plan), so importing the file again updates
//! titles, deadlines, start dates and parents in place and never duplicates; a task's
//! *status* and description are left alone on re-import. **Nothing is silently dropped:**
//! every column, row, link, date and parent that did not come across is listed with the
//! reason. Assignees are names, not identities: they are kept in the description.

use std::collections::{HashMap, HashSet};

use crate::prelude::*;
use axa::middleware::body_limit;
use axum::body::Bytes;
use serde::Deserialize;
use uuid::Uuid;

use super::unprocessable_entity as unprocessable;
use crate::auth::MaybeAuthUser;
use crate::models::_entities::tasks;
use crate::models::audit_logs::Model as AuditModel;
use crate::tracker_import::{self as reader, Bucket, Item, Source};

/// Query for `POST /api/plans/{pid}/import/jira` and `/import/asana`.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct ImportParams {
    /// `true` (default) reports without writing.
    #[serde(default)]
    dry_run: Option<bool>,
}

/// The workflow states an item's bucket maps to.
struct States {
    /// Workflow state for items not yet started; always present.
    initial: String,
    /// Workflow state for items under way; absent when the workflow has none.
    active: Option<String>,
    /// Workflow state for finished items; absent when the workflow has none.
    done: Option<String>,
}

impl States {
    /// The state for an item bucket, falling back to the initial state when the workflow has no state of that kind.
    fn of(&self, b: Bucket) -> String {
        match b {
            Bucket::Done => self.done.clone().unwrap_or_else(|| self.initial.clone()),
            Bucket::Active => self.active.clone().unwrap_or_else(|| self.initial.clone()),
            Bucket::Initial => self.initial.clone(),
        }
    }
}

/// The item's title cut to the maximum text length.
fn title_of(item: &Item) -> String {
    item.title
        .chars()
        .take(crate::validation::MAX_TEXT_LEN)
        .collect()
}

/// An item's start date, if the scheduler accepts it.
fn start_of(item: &Item) -> Option<crate::datetime::Date> {
    item.start
        .filter(|s| crate::cpm::schedule_problems(Some(*s), None).is_empty())
}

/// An item's due date, if the scheduler accepts it.
fn deadline_of(item: &Item) -> Option<crate::datetime::Date> {
    item.due
        .filter(|d| crate::cpm::constraint_problems(None, None, Some(*d)).is_empty())
}

/// Whether a re-import must leave an item's deadline as it is: the file gives one that is not imported (AU-78).
fn keeps_deadline(item: &Item) -> bool {
    item.due_unread || (item.due.is_some() && deadline_of(item).is_none())
}

/// Shared body of both import routes: parse the export, map statuses onto the plan's workflow, and report what would be created, updated or left unmapped. Nothing is written unless `dry_run` is explicitly false; every skipped or altered value is reported in `unmapped`.
#[expect(clippy::too_many_lines)]
async fn run(
    ctx: AppContext,
    caller: MaybeAuthUser,
    pid: String,
    params: ImportParams,
    body: Bytes,
    source: Source,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let dry_run = params.dry_run.unwrap_or(true);
    let text = std::str::from_utf8(&body)
        .map_err(|_| unprocessable("the file is not UTF-8 text; export the CSV as UTF-8"))?;
    let parsed = reader::parse(source, text).map_err(|e| unprocessable(&e.to_string()))?;
    let mut unmapped: Vec<serde_json::Value> = parsed
        .unmapped
        .iter()
        .map(|u| serde_json::json!({ "what": u.what, "key": u.key, "reason": u.reason }))
        .collect();
    let mut note = |what: &str, key: Option<&str>, reason: String| {
        unmapped.push(serde_json::json!({ "what": what, "key": key, "reason": reason }));
    };

    let workflow = super::workflow::in_force(&ctx, plan.pid, "task").await?;
    let pick = |pred: &dyn Fn(&crate::workflow::StateDef) -> bool| {
        workflow
            .states
            .iter()
            .find(|s| pred(s))
            .map(|s| s.key.clone())
    };
    let mapping = States {
        initial: pick(&|s| s.is_initial).unwrap_or_else(|| "todo".to_string()),
        active: pick(&|s| s.category == crate::workflow::Category::Active),
        done: pick(&|s| s.category == crate::workflow::Category::Done),
    };
    // A file cannot place a task past a gate, so under restricted moves everything starts at the start.
    let restricted = !workflow.transitions.is_empty();
    let mapping = if restricted {
        note(
            "status",
            None,
            "the plan's workflow restricts moves: every task starts in the initial state".into(),
        );
        States {
            active: None,
            done: None,
            ..mapping
        }
    } else {
        mapping
    };
    if mapping.active.is_none() && !restricted {
        note(
            "status",
            None,
            "the plan's workflow has no active state: tasks under way start in the initial state"
                .into(),
        );
    }
    if mapping.done.is_none() && !restricted {
        note(
            "status",
            None,
            "the plan's workflow has no done state: finished tasks start in the initial state"
                .into(),
        );
    }
    for it in &parsed.items {
        if it.start.is_some() && start_of(it).is_none() {
            note(
                "date",
                Some(&it.key),
                "the start date is out of range; not imported".into(),
            );
        }
        if it.due.is_some() && deadline_of(it).is_none() {
            note(
                "date",
                Some(&it.key),
                "the due date is out of range; not imported".into(),
            );
        }
    }

    let prefix = source.prefix();
    let ext = |key: &str| format!("{prefix}:{key}");
    let refs: Vec<String> = parsed.items.iter().map(|i| ext(&i.key)).collect();
    // What is written is decided on the tasks as they are then, one change of the tree at a time (AU-174).
    let mut tx = if dry_run {
        None
    } else {
        Some(crate::db::begin(&ctx).await?)
    };
    let existing: HashMap<String, tasks::Model> =
        super::task_tree::imported_tasks(&ctx, tx.as_mut(), plan.pid, &refs).await?;
    let to_create = parsed
        .items
        .iter()
        .filter(|i| !existing.contains_key(&ext(&i.key)))
        .count();
    let to_update = parsed.items.len() - to_create;
    let links_in_file: usize = parsed.items.iter().map(|i| i.blocks.len()).sum();

    let (mut created, mut updated, mut links_created, mut links_existing) = (0, 0, 0, 0);
    if let Some(mut tx) = tx {
        let now = crate::datetime::Timestamp::now();
        let at = crate::datetime::OffsetDateTime::from(now);
        let mut pid_of: HashMap<String, Uuid> = HashMap::new();
        for it in &parsed.items {
            let status = mapping.of(it.bucket);
            if let Some(row) = existing.get(&ext(&it.key)) {
                // By id, as the update of the row read above was before SQ-1; no row back is an error, as it was. The
                // start date is named only when the file gives one, as before.
                let update = if let Some(start) = start_of(it) {
                    sqlx::query_scalar::<_, i32>(
                        "UPDATE tasks SET title = $1, deadline = CASE WHEN $5 THEN deadline ELSE $2 END, start_date = $3
                         WHERE id = $4 RETURNING id",
                    )
                    .bind(title_of(it))
                    .bind(deadline_of(it))
                    .bind(start)
                    .bind(row.id)
                    .bind(keeps_deadline(it))
                } else {
                    sqlx::query_scalar::<_, i32>(
                        "UPDATE tasks SET title = $1, deadline = CASE WHEN $4 THEN deadline ELSE $2 END WHERE id = $3
                         RETURNING id",
                    )
                    .bind(title_of(it))
                    .bind(deadline_of(it))
                    .bind(row.id)
                    .bind(keeps_deadline(it))
                };
                update.fetch_one(tx.conn()).await?;
                pid_of.insert(it.key.clone(), row.pid);
                updated += 1;
            } else {
                let task_pid = Uuid::new_v4();
                // The columns the insert set before SQ-1, no more.
                sqlx::query(
                    "INSERT INTO tasks
                         (pid, plan_pid, title, description, status, start_date, deadline, external_ref,
                          status_changed_at, done_at, deleted_at)
                     VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, NULL)",
                )
                .bind(task_pid)
                .bind(plan.pid)
                .bind(title_of(it))
                .bind(&it.description)
                .bind(&status)
                .bind(start_of(it))
                .bind(deadline_of(it))
                .bind(ext(&it.key))
                .bind(at)
                .bind(crate::workflow::is_done(&workflow, &status).then_some(at))
                .execute(tx.conn())
                .await?;
                crate::tba::insert_transition_on(
                    &mut tx,
                    crate::tba::NewTransition {
                        task_pid,
                        plan_pid: plan.pid,
                        from_status: None,
                        to_status: &status,
                        at: now,
                        actor_ref: caller.actor(),
                        assignee_ref: None,
                        blocked_reason: None,
                    },
                )
                .await?;
                pid_of.insert(it.key.clone(), task_pid);
                created += 1;
            }
        }
        // Parents, now that every task has an id (a parent may come later in the file).
        let parents: Vec<(&str, Uuid, Uuid)> = parsed
            .items
            .iter()
            .filter_map(|it| {
                let parent = it.parent.as_ref().and_then(|p| pid_of.get(p))?;
                Some((it.key.as_str(), *pid_of.get(&it.key)?, *parent))
            })
            .collect();
        let refused = if parents.is_empty() {
            std::collections::BTreeSet::new()
        } else {
            crate::task_rollup::refused_parents(
                &super::task_tree::parent_links(&mut tx, plan.pid).await?,
                &parents
                    .iter()
                    .map(|(_, me, parent)| (*me, *parent))
                    .collect::<Vec<_>>(),
            )
        };
        for (key, me, parent) in parents {
            if refused.contains(&me) {
                note(
                    "parent",
                    Some(key),
                    "with the parents set in the plan it would put the task under itself; its parent was left as it is".into(),
                );
                continue;
            }
            sqlx::query("UPDATE tasks SET parent_task_pid = $1 WHERE pid = $2")
                .bind(parent)
                .bind(me)
                .execute(tx.conn())
                .await?;
        }
        // Follow dependencies and `precedes` relations across plans (AU-134, AU-173).
        let mut links = if parsed.items.iter().all(|it| it.blocks.is_empty()) {
            super::cpm::ScheduleLinks::default()
        } else {
            let ends: Vec<Uuid> = parsed
                .items
                .iter()
                .flat_map(|item| {
                    item.blocks
                        .iter()
                        .filter_map(|blocked| {
                            Some([*pid_of.get(&item.key)?, *pid_of.get(blocked)?])
                        })
                        .flatten()
                })
                .collect();
            super::cpm::hold_schedule_links(&mut tx, &ends).await?
        };
        let mut made: HashSet<(Uuid, Uuid)> = HashSet::new();
        for it in &parsed.items {
            for blocked in &it.blocks {
                let (Some(&pred), Some(&succ)) = (pid_of.get(&it.key), pid_of.get(blocked)) else {
                    continue;
                };
                // Named twice in the file.
                if made.contains(&(pred, succ)) {
                    continue;
                }
                if links.contains(pred, succ) {
                    links_existing += 1;
                    continue;
                }
                if links.closes_loop(&mut tx, pred, succ).await? {
                    note(
                        "link",
                        Some(&it.key),
                        format!("the link to {blocked} would close a cycle; skipped"),
                    );
                    continue;
                }
                sqlx::query(
                    "INSERT INTO plan_dependencies (pid, predecessor_pid, successor_pid, lag_days, kind)
                     VALUES ($1, $2, $3, 0, 'fs')",
                )
                .bind(Uuid::new_v4())
                .bind(pred)
                .bind(succ)
                .execute(tx.conn())
                .await?;
                links.insert(pred, succ);
                made.insert((pred, succ));
                links_created += 1;
            }
        }
        AuditModel::record_on(
            tx.conn(),
            plan.pid,
            &format!("{prefix}_import"),
            caller.actor(),
            Some(
                serde_json::json!({ "tasks_created": created, "tasks_updated": updated,
                "links_created": links_created, "unmapped": unmapped.len() }),
            ),
        )
        .await?;
        tx.commit().await?;
    }
    format::json(serde_json::json!({
        "dry_run": dry_run,
        "source": prefix,
        "items_in_file": parsed.items.len(),
        "tasks_created": if dry_run { to_create } else { created },
        "tasks_updated": if dry_run { to_update } else { updated },
        "links_in_file": links_in_file,
        "links_created": links_created,
        "links_already_present": links_existing,
        "unmapped": unmapped,
        "note": "Due dates come across as deadlines; no durations are guessed, so imported tasks have no schedule until you give them one. A re-import updates titles, deadlines, start dates and parents, and never changes status or description; a date that is not imported leaves the stored one. Assignees are names, not identities, and stay in the description.",
    }))
}

/// `POST /api/plans/{pid}/import/jira`.
#[debug_handler]
async fn import_jira(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
    Query(params): Query<ImportParams>,
    body: Bytes,
) -> Result<Response> {
    run(ctx, caller, pid, params, body, Source::Jira).await
}

/// `POST /api/plans/{pid}/import/asana`.
#[debug_handler]
async fn import_asana(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
    Query(params): Query<ImportParams>,
    body: Bytes,
) -> Result<Response> {
    run(ctx, caller, pid, params, body, Source::Asana).await
}

/// The tracker import routes (body limit raised to the reader's cap).
pub fn routes() -> Routes {
    let ceiling = reader::MAX_BYTES + 64 * 1024;
    Routes::new()
        .prefix("/api")
        .add(
            "/plans/{pid}/import/jira",
            body_limit(post(import_jira), ceiling),
        )
        .add(
            "/plans/{pid}/import/asana",
            body_limit(post(import_asana), ceiling),
        )
}
