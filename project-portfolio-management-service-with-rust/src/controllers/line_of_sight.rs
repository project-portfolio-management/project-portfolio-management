//! Line of sight: benefit-to-objective links, plan `enables` links with parent version
//! tracking, and the end-to-end objective -> plan -> milestone -> benefit -> effect-check read
//! showing every gap as a gap (OF-7b). Rules in [`crate::line_of_sight`].

use std::collections::{BTreeSet, HashMap, HashSet};

use crate::prelude::*;
use project_portfolio_management_matcher::PlanPhase;
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use super::unprocessable_entity as unprocessable;
use crate::auth::MaybeAuthUser;
use crate::line_of_sight as rules;
use crate::models::_entities::{benefits, milestones, objectives, plan_enabling_links, plans};
use crate::models::audit_logs::Model as AuditModel;

/// Most objectives listed in one `GET /api/executive/line-of-sight` response; `counts` covers all,
/// and `truncated` says when there were more.
const MAX_LISTED: usize = 500;
/// Most outgoing `enables` links one plan may hold (matches `plan_links::MAX_PER_PLAN`).
const MAX_ENABLING_LINKS_PER_PLAN: i64 = 100;

/// The line-of-sight routes.
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/executive/line-of-sight", get(line_of_sight))
        .add(
            "/plans/{pid}/benefits/{b_pid}/objective",
            put(set_benefit_objective),
        )
        .add("/plans/{pid}/enables", get(list_enables))
        .add("/plans/{pid}/enables/{parent_pid}", put(set_enables))
        .add("/plans/{pid}/enables/{parent_pid}", delete(remove_enables))
}

/// `PUT /api/plans/{pid}/benefits/{b_pid}/objective` body.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct BenefitObjectiveBody {
    /// Live objective pid to link this benefit to, or `null` to clear the link.
    #[serde(default)]
    objective_pid: Option<Uuid>,
}

/// `PUT /api/plans/{pid}/benefits/{b_pid}/objective` — link or unlink a benefit to an objective (OF-7b).
#[debug_handler]
async fn set_benefit_objective(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path((pid, b_pid)): Path<(String, String)>,
    Json(b): Json<BenefitObjectiveBody>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let b_pid = super::parse_pid(&b_pid)?;

    let mut tx = crate::db::begin(&ctx).await?;
    let benefit: benefits::Model = sqlx::query_as(
        "SELECT * FROM benefits WHERE pid = $1 AND plan_pid = $2 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(b_pid)
    .bind(plan.pid)
    .fetch_optional(tx.conn())
    .await?
    .ok_or(Error::NotFound)?;

    if let Some(obj_pid) = b.objective_pid {
        let exists: Option<i64> = sqlx::query_scalar(
            "SELECT id FROM objectives WHERE pid = $1 AND deleted_at IS NULL FOR SHARE",
        )
        .bind(obj_pid)
        .fetch_optional(tx.conn())
        .await?;
        if exists.is_none() {
            return Err(unprocessable("objective_pid is not a live objective"));
        }
    }

    let action = if b.objective_pid.is_some() {
        "benefit_objective_linked"
    } else {
        "benefit_objective_unlinked"
    };
    let row: benefits::Model = sqlx::query_as(
        "UPDATE benefits SET objective_pid = $1, updated_at = now()
         WHERE id = $2 AND deleted_at IS NULL
         RETURNING *",
    )
    .bind(b.objective_pid)
    .bind(benefit.id)
    .fetch_one(tx.conn())
    .await?;
    AuditModel::record_on(
        tx.conn(),
        row.pid,
        action,
        caller.actor(),
        Some(json!({
            "plan_pid": plan.pid,
            "from": benefit.objective_pid,
            "to": row.objective_pid,
        })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;

    format::json(json!({
        "pid": row.pid,
        "plan_pid": row.plan_pid,
        "objective_pid": row.objective_pid,
    }))
}

/// `PUT /api/plans/{pid}/enables/{parent_pid}` body.
#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
pub(crate) struct EnablesBody {
    /// Optional brief explanation of how this plan enables the parent (up to 500 characters).
    #[serde(default)]
    note: Option<String>,
}

/// Which of `plan_pids` have at least one approved gate review.
async fn approved_gate_plans(ctx: &AppContext, plan_pids: &[Uuid]) -> Result<HashSet<Uuid>> {
    if plan_pids.is_empty() {
        return Ok(HashSet::new());
    }
    let rows: Vec<Uuid> = sqlx::query_scalar(
        "SELECT DISTINCT plan_pid FROM gate_reviews
         WHERE plan_pid = ANY($1) AND decision IN ('approved', 'approved_with_conditions')",
    )
    .bind(plan_pids)
    .fetch_all(crate::db::pool(ctx))
    .await?;
    Ok(rows.into_iter().collect())
}

/// `PUT /api/plans/{pid}/enables/{parent_pid}` — create or refresh an `enables` link from this plan
/// to a parent plan, recording the parent's current content version (OF-7b).
#[debug_handler]
async fn set_enables(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path((pid, parent_pid)): Path<(String, String)>,
    Json(b): Json<EnablesBody>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let parent_pid = super::parse_pid(&parent_pid)?;
    if parent_pid == plan.pid {
        return Err(unprocessable("a plan cannot enable itself"));
    }
    let note = rules::validate_note(b.note.as_deref()).map_err(|e| unprocessable(&e))?;

    let parent: plans::Model =
        sqlx::query_as("SELECT * FROM plans WHERE pid = $1 AND deleted_at IS NULL LIMIT 1")
            .bind(parent_pid)
            .fetch_optional(crate::db::pool(&ctx))
            .await?
            .ok_or(Error::NotFound)?;
    let readable = super::plan_access::readable_plans(&ctx, &caller, &[parent.pid]).await;
    if !readable.contains(&parent.pid) {
        return Err(Error::NotFound);
    }

    let current_version = rules::plan_version_token(
        parent.content_hash.as_deref(),
        parent.updated_at.timestamp_micros(),
    );
    let approved = parent.stage.is_some()
        || approved_gate_plans(&ctx, &[parent.pid])
            .await?
            .contains(&parent.pid);
    let check = rules::evaluate_parent_link(approved, &current_version, &current_version);

    let mut tx = crate::db::begin(&ctx).await?;
    super::advisory_lock_on(&mut tx, "plan-enables", plan.pid).await?;
    let already_linked: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM plan_enabling_links WHERE enabling_plan_pid = $1 AND parent_plan_pid = $2)",
    )
    .bind(plan.pid)
    .bind(parent.pid)
    .fetch_one(tx.conn())
    .await?;
    if !already_linked {
        let count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM plan_enabling_links WHERE enabling_plan_pid = $1",
        )
        .bind(plan.pid)
        .fetch_one(tx.conn())
        .await?;
        if count >= MAX_ENABLING_LINKS_PER_PLAN {
            return Err(unprocessable(&format!(
                "a plan may hold at most {MAX_ENABLING_LINKS_PER_PLAN} enabling links"
            )));
        }
    }
    let link: plan_enabling_links::Model = sqlx::query_as(
        "INSERT INTO plan_enabling_links
            (pid, enabling_plan_pid, parent_plan_pid, parent_version, note, created_by)
         VALUES ($1, $2, $3, $4, $5, $6)
         ON CONFLICT (enabling_plan_pid, parent_plan_pid)
         DO UPDATE SET
            parent_version = EXCLUDED.parent_version,
            note = EXCLUDED.note,
            updated_at = now()
         RETURNING *",
    )
    .bind(Uuid::new_v4())
    .bind(plan.pid)
    .bind(parent.pid)
    .bind(&current_version)
    .bind(note.as_deref())
    .bind(caller.actor())
    .fetch_one(tx.conn())
    .await?;
    AuditModel::record_on(
        tx.conn(),
        plan.pid,
        "plan_enabling_link_set",
        caller.actor(),
        Some(json!({
            "link_pid": link.pid,
            "parent_plan_pid": parent.pid,
            "parent_version": current_version,
            "note": link.note,
        })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;

    format::json(json!({
        "pid": link.pid,
        "enabling_plan_pid": link.enabling_plan_pid,
        "parent_plan_pid": link.parent_plan_pid,
        "parent_name": parent.name,
        "parent_stage": parent.stage,
        "recorded_version": link.parent_version,
        "current_version": current_version,
        "status": check.status,
        "flags": check.flags,
        "note": link.note,
    }))
}

/// `DELETE /api/plans/{pid}/enables/{parent_pid}` — remove an `enables` link (OF-7b).
#[debug_handler]
async fn remove_enables(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path((pid, parent_pid)): Path<(String, String)>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let parent_pid = super::parse_pid(&parent_pid)?;
    super::plan_access::require_readable_if_any(&ctx, &caller, Some(parent_pid)).await?;
    let mut tx = crate::db::begin(&ctx).await?;
    let removed: Option<Uuid> = sqlx::query_scalar(
        "DELETE FROM plan_enabling_links
         WHERE enabling_plan_pid = $1 AND parent_plan_pid = $2
         RETURNING pid",
    )
    .bind(plan.pid)
    .bind(parent_pid)
    .fetch_optional(tx.conn())
    .await?;
    let Some(link_pid) = removed else {
        return Err(Error::NotFound);
    };
    AuditModel::record_on(
        tx.conn(),
        plan.pid,
        "plan_enabling_link_removed",
        caller.actor(),
        Some(json!({ "link_pid": link_pid, "parent_plan_pid": parent_pid })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(json!({ "removed": true, "parent_plan_pid": parent_pid }))
}

/// `GET /api/plans/{pid}/enables` — list a plan's outgoing `enables` links with derived
/// `aligned`, `parent_not_approved`, or `parent_changed_since` status (OF-7b).
#[debug_handler]
async fn list_enables(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let links: Vec<plan_enabling_links::Model> = sqlx::query_as(
        "SELECT * FROM plan_enabling_links WHERE enabling_plan_pid = $1 ORDER BY id",
    )
    .bind(plan.pid)
    .fetch_all(crate::db::pool(&ctx))
    .await?;
    let parent_pids: Vec<Uuid> = links.iter().map(|l| l.parent_plan_pid).collect();
    let readable = super::plan_access::readable_plans(&ctx, &caller, &parent_pids).await;
    let parents: HashMap<Uuid, plans::Model> = if parent_pids.is_empty() {
        HashMap::new()
    } else {
        sqlx::query_as::<_, plans::Model>(
            "SELECT * FROM plans WHERE pid = ANY($1) AND deleted_at IS NULL",
        )
        .bind(&parent_pids)
        .fetch_all(crate::db::pool(&ctx))
        .await?
        .into_iter()
        .filter(|p| readable.contains(&p.pid))
        .map(|p| (p.pid, p))
        .collect()
    };
    let visible_parent_pids: Vec<Uuid> = parents.keys().copied().collect();
    let approved_gates = approved_gate_plans(&ctx, &visible_parent_pids).await?;

    let mut aligned = 0usize;
    let mut not_approved = 0usize;
    let mut changed_since = 0usize;
    let mut out = Vec::new();
    for link in &links {
        let Some(parent) = parents.get(&link.parent_plan_pid) else {
            continue;
        };
        let current_version = rules::plan_version_token(
            parent.content_hash.as_deref(),
            parent.updated_at.timestamp_micros(),
        );
        let parent_approved = parent.stage.is_some() || approved_gates.contains(&parent.pid);
        let check =
            rules::evaluate_parent_link(parent_approved, &link.parent_version, &current_version);
        match check.status {
            rules::ParentLinkStatus::Aligned => aligned += 1,
            rules::ParentLinkStatus::ParentNotApproved => not_approved += 1,
            rules::ParentLinkStatus::ParentChangedSince => changed_since += 1,
        }
        out.push(json!({
            "pid": link.pid,
            "parent_plan_pid": parent.pid,
            "parent_name": parent.name,
            "parent_stage": parent.stage,
            "recorded_version": link.parent_version,
            "current_version": current_version,
            "status": check.status,
            "flags": check.flags,
            "note": link.note,
        }));
    }
    format::json(json!({
        "plan_pid": plan.pid,
        "enables": out,
        "counts": {
            "total": out.len(),
            "aligned": aligned,
            "parent_not_approved": not_approved,
            "parent_changed_since": changed_since,
        },
        "derivation": "Each enabling link records the parent plan's content version when written or refreshed. A parent is approved once it has a stage or an approved gate review. status is parent_not_approved when the parent has never been approved, parent_changed_since when an approved parent's version changed after the link was written, or aligned otherwise; flags lists every condition that holds. Unreadable or deleted parent plans are omitted without a trace.",
    }))
}

/// Query parameters for `GET /api/executive/line-of-sight`.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct LineOfSightParams {
    /// Only objectives of this period (exact match).
    #[serde(default)]
    period: Option<String>,
    /// Only this objective.
    #[serde(default)]
    objective: Option<Uuid>,
}

/// Row loaded for one plan linked to an objective.
#[derive(sqlx::FromRow)]
struct LinkedPlanRow {
    objective_pid: Uuid,
    plan_pid: Uuid,
    name: String,
    stage: Option<String>,
    phase: Option<String>,
    closed_by: Option<String>,
}

/// `GET /api/executive/line-of-sight` — trace objective -> plan -> milestone -> benefit ->
/// effect check across readable plans, showing every gap as a gap (OF-7b).
#[expect(clippy::too_many_lines)] // one linear batch-loaded derivation pipeline
#[debug_handler]
async fn line_of_sight(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Query(q): Query<LineOfSightParams>,
) -> Result<Response> {
    let pool = crate::db::pool(&ctx);
    let today = crate::tz::deployment_today();
    let objective_rows: Vec<objectives::Model> = sqlx::query_as(
        "SELECT * FROM objectives
         WHERE deleted_at IS NULL
           AND ($1::text IS NULL OR period = $1)
           AND ($2::uuid IS NULL OR pid = $2)
         ORDER BY period NULLS LAST, id",
    )
    .bind(q.period.as_deref())
    .bind(q.objective)
    .fetch_all(pool)
    .await?;
    let obj_pids: Vec<Uuid> = objective_rows.iter().map(|o| o.pid).collect();

    let mut plan_links: Vec<LinkedPlanRow> = if obj_pids.is_empty() {
        Vec::new()
    } else {
        sqlx::query_as(
            "SELECT l.objective_pid, p.pid AS plan_pid, p.name, p.stage, p.phase,
                    CASE WHEN EXISTS (SELECT 1 FROM programme_status_decisions d WHERE d.plan_pid = p.pid AND d.status = 'stopped')
                              THEN 'stopped'
                         WHEN EXISTS (SELECT 1 FROM onboarding_cases c
                                       WHERE c.plan_pid = p.pid AND c.kind = 'plan_closeout' AND c.status = 'completed'
                                         AND NOT EXISTS (SELECT 1 FROM phase_transitions t
                                                          WHERE t.plan_pid = p.pid AND t.occurred_at > c.closed_at
                                                            AND array_position($2, t.to_phase::text) < array_position($2, t.from_phase::text)))
                              AND NOT EXISTS (SELECT 1 FROM onboarding_cases c
                                               WHERE c.plan_pid = p.pid AND c.kind = 'plan_closeout' AND c.status = 'open')
                              THEN 'closeout_completed'
                    END AS closed_by
             FROM objective_links l
             JOIN plans p ON p.pid = l.plan_pid
             WHERE l.objective_pid = ANY($1) AND p.deleted_at IS NULL
             ORDER BY p.name, p.id",
        )
        .bind(&obj_pids)
        .bind(PlanPhase::ALL.map(PlanPhase::token))
        .fetch_all(pool)
        .await?
    };

    let mut direct_benefits_rows: Vec<benefits::Model> = if obj_pids.is_empty() {
        Vec::new()
    } else {
        sqlx::query_as(
            "SELECT b.* FROM benefits b
             JOIN plans p ON p.pid = b.plan_pid
             WHERE b.deleted_at IS NULL AND p.deleted_at IS NULL AND b.objective_pid = ANY($1)
             ORDER BY b.id",
        )
        .bind(&obj_pids)
        .fetch_all(pool)
        .await?
    };

    let mut candidate_plans: Vec<Uuid> = plan_links
        .iter()
        .map(|l| l.plan_pid)
        .chain(direct_benefits_rows.iter().map(|b| b.plan_pid))
        .collect();
    candidate_plans.sort();
    candidate_plans.dedup();
    let readable = super::plan_access::readable_plans(&ctx, &caller, &candidate_plans).await;
    plan_links.retain(|l| readable.contains(&l.plan_pid));
    direct_benefits_rows.retain(|b| readable.contains(&b.plan_pid));

    let linked_plan_pids: Vec<Uuid> = {
        let mut v: Vec<Uuid> = plan_links.iter().map(|l| l.plan_pid).collect();
        v.sort();
        v.dedup();
        v
    };

    let milestone_rows: Vec<milestones::Model> = if linked_plan_pids.is_empty() {
        Vec::new()
    } else {
        sqlx::query_as(
            "SELECT * FROM milestones WHERE plan_pid = ANY($1) AND deleted_at IS NULL ORDER BY due, id",
        )
        .bind(&linked_plan_pids)
        .fetch_all(pool)
        .await?
    };
    let achieved_tasks = super::milestones::achieved_by_tasks(&ctx, &milestone_rows).await?;

    let plan_benefit_rows: Vec<benefits::Model> = if linked_plan_pids.is_empty() {
        Vec::new()
    } else {
        sqlx::query_as(
            "SELECT * FROM benefits WHERE plan_pid = ANY($1) AND deleted_at IS NULL ORDER BY id",
        )
        .bind(&linked_plan_pids)
        .fetch_all(pool)
        .await?
    };

    let mut all_benefit_pids: Vec<Uuid> = plan_benefit_rows
        .iter()
        .chain(direct_benefits_rows.iter())
        .map(|b| b.pid)
        .collect();
    all_benefit_pids.sort();
    all_benefit_pids.dedup();
    let validation_counts: HashMap<Uuid, i64> = if all_benefit_pids.is_empty() {
        HashMap::new()
    } else {
        sqlx::query_as::<_, (Uuid, i64)>(
            "SELECT benefit_pid, COUNT(*) FROM benefit_validations
             WHERE benefit_pid = ANY($1) GROUP BY benefit_pid",
        )
        .bind(&all_benefit_pids)
        .fetch_all(pool)
        .await?
        .into_iter()
        .collect()
    };

    let enabling_rows: Vec<plan_enabling_links::Model> = if linked_plan_pids.is_empty() {
        Vec::new()
    } else {
        sqlx::query_as(
            "SELECT * FROM plan_enabling_links WHERE enabling_plan_pid = ANY($1) ORDER BY id",
        )
        .bind(&linked_plan_pids)
        .fetch_all(pool)
        .await?
    };
    let mut parent_pids: Vec<Uuid> = enabling_rows.iter().map(|e| e.parent_plan_pid).collect();
    parent_pids.sort();
    parent_pids.dedup();
    let readable_parents = super::plan_access::readable_plans(&ctx, &caller, &parent_pids).await;
    let parent_plans: HashMap<Uuid, plans::Model> = if parent_pids.is_empty() {
        HashMap::new()
    } else {
        sqlx::query_as::<_, plans::Model>(
            "SELECT * FROM plans WHERE pid = ANY($1) AND deleted_at IS NULL",
        )
        .bind(&parent_pids)
        .fetch_all(pool)
        .await?
        .into_iter()
        .filter(|p| readable_parents.contains(&p.pid))
        .map(|p| (p.pid, p))
        .collect()
    };
    let visible_parent_pids: Vec<Uuid> = parent_plans.keys().copied().collect();
    let approved_parents = approved_gate_plans(&ctx, &visible_parent_pids).await?;

    let mut milestones_by_plan: HashMap<Uuid, Vec<&milestones::Model>> = HashMap::new();
    for m in &milestone_rows {
        milestones_by_plan.entry(m.plan_pid).or_default().push(m);
    }
    let mut benefits_by_plan: HashMap<Uuid, Vec<&benefits::Model>> = HashMap::new();
    for b in &plan_benefit_rows {
        benefits_by_plan.entry(b.plan_pid).or_default().push(b);
    }
    let mut direct_by_objective: HashMap<Uuid, Vec<&benefits::Model>> = HashMap::new();
    for b in &direct_benefits_rows {
        if let Some(obj) = b.objective_pid {
            direct_by_objective.entry(obj).or_default().push(b);
        }
    }
    let mut enables_by_plan: HashMap<Uuid, Vec<&plan_enabling_links::Model>> = HashMap::new();
    for e in &enabling_rows {
        enables_by_plan
            .entry(e.enabling_plan_pid)
            .or_default()
            .push(e);
    }
    let mut plans_by_objective: HashMap<Uuid, Vec<&LinkedPlanRow>> = HashMap::new();
    for l in &plan_links {
        plans_by_objective
            .entry(l.objective_pid)
            .or_default()
            .push(l);
    }

    let mut with_gaps = 0usize;
    let mut without_plan = 0usize;
    let mut only_closed_plans = 0usize;
    let mut without_milestones = 0usize;
    let mut without_benefits = 0usize;
    let mut without_effect_check = 0usize;
    let mut enabling_parent_not_approved = 0usize;
    let mut enabling_parent_changed_since = 0usize;
    let mut listed = Vec::new();

    for o in &objective_rows {
        let linked = plans_by_objective
            .get(&o.pid)
            .map_or(&[][..], Vec::as_slice);
        let direct = direct_by_objective
            .get(&o.pid)
            .map_or(&[][..], Vec::as_slice);

        let mut obj_gaps: BTreeSet<&'static str> = BTreeSet::new();
        if linked.is_empty() {
            obj_gaps.insert("no_plan");
            without_plan += 1;
        } else if linked.iter().all(|p| p.closed_by.is_some()) {
            obj_gaps.insert("only_closed_plans");
            only_closed_plans += 1;
        }

        let mut plan_views = Vec::with_capacity(linked.len());
        let mut any_milestone = false;
        let mut any_benefit = !direct.is_empty();
        let mut obj_has_unapproved_parent = false;
        let mut obj_has_changed_parent = false;

        for p in linked {
            let ms = milestones_by_plan
                .get(&p.plan_pid)
                .map_or(&[][..], Vec::as_slice);
            let bs = benefits_by_plan
                .get(&p.plan_pid)
                .map_or(&[][..], Vec::as_slice);
            if !ms.is_empty() {
                any_milestone = true;
            }
            if !bs.is_empty() {
                any_benefit = true;
            }
            let achieved_count = ms
                .iter()
                .filter(|m| m.done || achieved_tasks.contains(&m.pid))
                .count();
            let validated_benefits = bs
                .iter()
                .filter(|b| validation_counts.get(&b.pid).copied().unwrap_or(0) > 0)
                .count();

            let mut plan_enables = Vec::new();
            let mut has_unapproved_parent = false;
            let mut has_changed_parent = false;
            for link in enables_by_plan
                .get(&p.plan_pid)
                .map_or(&[][..], Vec::as_slice)
            {
                let Some(parent) = parent_plans.get(&link.parent_plan_pid) else {
                    continue;
                };
                let current_version = rules::plan_version_token(
                    parent.content_hash.as_deref(),
                    parent.updated_at.timestamp_micros(),
                );
                let parent_approved =
                    parent.stage.is_some() || approved_parents.contains(&parent.pid);
                let check = rules::evaluate_parent_link(
                    parent_approved,
                    &link.parent_version,
                    &current_version,
                );
                if check.flags.contains(&"parent_not_approved") {
                    has_unapproved_parent = true;
                    obj_has_unapproved_parent = true;
                }
                if check.flags.contains(&"parent_changed_since") {
                    has_changed_parent = true;
                    obj_has_changed_parent = true;
                }
                plan_enables.push(json!({
                    "parent_plan_pid": parent.pid,
                    "parent_name": parent.name,
                    "recorded_version": link.parent_version,
                    "current_version": current_version,
                    "status": check.status,
                    "flags": check.flags,
                }));
            }

            let p_gaps = rules::plan_chain_gaps(
                ms.len(),
                bs.len(),
                validated_benefits,
                has_unapproved_parent,
                has_changed_parent,
                false,
            );

            let benefit_views: Vec<Value> = bs
                .iter()
                .map(|b| {
                    let v_count = validation_counts.get(&b.pid).copied().unwrap_or(0);
                    json!({
                        "pid": b.pid,
                        "title": b.title,
                        "status": b.status,
                        "objective_pid": b.objective_pid,
                        "validations": v_count,
                        "effect_check_status": "not_built",
                    })
                })
                .collect();
            let milestone_views: Vec<Value> = ms
                .iter()
                .map(|m| {
                    let is_achieved = m.done || achieved_tasks.contains(&m.pid);
                    json!({
                        "pid": m.pid,
                        "name": m.name,
                        "due": m.due,
                        "achieved": is_achieved,
                    })
                })
                .collect();

            plan_views.push(json!({
                "plan_pid": p.plan_pid,
                "name": p.name,
                "stage": p.stage,
                "phase": p.phase,
                "closed_by": p.closed_by,
                "milestones_count": ms.len(),
                "achieved_milestones_count": achieved_count,
                "milestones": milestone_views,
                "benefits_count": bs.len(),
                "benefits": benefit_views,
                "enables": plan_enables,
                "gaps": p_gaps,
            }));
        }

        if !any_milestone {
            without_milestones += 1;
            obj_gaps.insert("no_milestones");
        }
        if any_benefit {
            obj_gaps.insert("no_effect_check");
            without_effect_check += 1;
        } else {
            without_benefits += 1;
            obj_gaps.insert("no_benefits");
        }
        if obj_has_unapproved_parent {
            obj_gaps.insert("parent_not_approved");
            enabling_parent_not_approved += 1;
        }
        if obj_has_changed_parent {
            obj_gaps.insert("parent_changed_since");
            enabling_parent_changed_since += 1;
        }
        if !obj_gaps.is_empty() {
            with_gaps += 1;
        }

        let direct_views: Vec<Value> = direct
            .iter()
            .map(|b| {
                json!({
                    "pid": b.pid,
                    "plan_pid": b.plan_pid,
                    "title": b.title,
                    "status": b.status,
                    "validations": validation_counts.get(&b.pid).copied().unwrap_or(0),
                    "effect_check_status": "not_built",
                })
            })
            .collect();

        listed.push(json!({
            "objective": {
                "pid": o.pid,
                "title": o.title,
                "period": o.period,
            },
            "plans": plan_views,
            "direct_benefits": direct_views,
            "gaps": obj_gaps.into_iter().collect::<Vec<_>>(),
        }));
    }

    let truncated = super::cut(&mut listed, MAX_LISTED);
    format::json(json!({
        "as_of": today,
        "period": q.period,
        "objective": q.objective,
        "effect_checks_built": false,
        "counts": {
            "objectives": objective_rows.len(),
            "with_complete_chain": objective_rows.len() - with_gaps,
            "with_gaps": with_gaps,
            "without_plan": without_plan,
            "only_closed_plans": only_closed_plans,
            "without_milestones": without_milestones,
            "without_benefits": without_benefits,
            "without_effect_check": without_effect_check,
            "enabling_parent_not_approved": enabling_parent_not_approved,
            "enabling_parent_changed_since": enabling_parent_changed_since,
        },
        "objectives": listed,
        "truncated": truncated,
        "derivation": "Traces every live objective to the readable live plans linked to it, their milestones, their benefits (and any benefit linked directly via objective_pid), their enabling links to parent plans, and benefit validations. Every missing step is shown explicitly in gaps (no_plan, only_closed_plans, no_milestones, no_benefits, no_effect_check, parent_not_approved, parent_changed_since). OF-2 effect checks are not yet built, so effect_check_status is always not_built and no_effect_check stays visible rather than zero (OF-P2). Plans the caller cannot read are omitted without a trace. At most 500 objectives are listed (truncated says when there were more); counts cover all.",
    }))
}
