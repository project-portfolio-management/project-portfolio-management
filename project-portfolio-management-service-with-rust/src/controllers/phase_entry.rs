//! Phase entry criteria and post-transition follow-up reviews (OF-10).
//!
//! Pure rules live in [`crate::phase_entry`] and [`crate::cutover`].
//!
//! Extends EX-6's frozen, co-signed criteria from cutovers to entry into any project phase
//! (`initiating`, `planning`, `executing`, `controlling`, `closing`), and automatically schedules
//! a follow-up review whenever `PUT /api/plans/{pid}/phase` transitions into a phase with a
//! published entry assessment.
//!
//! **Finding only (OF-10 / FR-30).** Phase never gates an operational write and never refuses a
//! phase transition: unmet criteria, missing or stale co-signatures, and overdue follow-up
//! reviews appear as readiness findings on `GET /api/plans/{pid}/phase-entry` and
//! `GET /api/phase-entry/readiness`.

use crate::prelude::*;
use axa::error::ErrorDetail;
use axum::http::StatusCode;
use project_portfolio_management_matcher::PlanPhase;
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::HashMap;
use uuid::Uuid;

use super::{conflict, unprocessable};
use crate::auth::MaybeAuthUser;
use crate::cutover as cutover_rules;
use crate::models::_entities::{
    phase_entry_assessments as assessments, phase_entry_cosignatures as cosigs,
    phase_entry_criteria as criteria, phase_entry_reviews as reviews, plans,
};
use crate::models::audit_logs::Model as AuditModel;
use crate::phase_entry as rules;

/// Maximum rows returned by per-plan and portfolio phase-entry reads.
const CAP: usize = 500;

/// Mount the OF-10 phase-entry routes.
#[must_use]
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/plans/{pid}/phase-entry", post(create))
        .add("/plans/{pid}/phase-entry", get(list))
        .add(
            "/plans/{pid}/phase-entry/{aid}/criteria",
            put(replace_criteria),
        )
        .add("/plans/{pid}/phase-entry/{aid}/publish", post(publish))
        .add(
            "/plans/{pid}/phase-entry/{aid}/criteria/{n}/mark",
            put(mark),
        )
        .add("/plans/{pid}/phase-entry/{aid}/cosign", post(cosign))
        .add(
            "/plans/{pid}/phase-entry/{aid}/new-version",
            post(new_version),
        )
        .add(
            "/plans/{pid}/phase-entry/{aid}/reviews/{rid}",
            put(complete_review),
        )
        .add("/phase-entry/readiness", get(portfolio_readiness))
}

/// Load a plan and one of its phase-entry assessments; a different plan's assessment is `404`.
async fn load(
    ctx: &AppContext,
    pid: &str,
    aid: &str,
) -> Result<(plans::Model, assessments::Model)> {
    let plan = super::governance::find_item(ctx, pid).await?;
    let aid = super::parse_pid(aid)?;
    let row: assessments::Model = sqlx::query_as(
        "SELECT * FROM phase_entry_assessments WHERE pid = $1 AND plan_pid = $2 LIMIT 1",
    )
    .bind(aid)
    .bind(plan.pid)
    .fetch_optional(crate::db::pool(ctx))
    .await?
    .ok_or(Error::NotFound)?;
    Ok((plan, row))
}

/// Load criteria, co-signatures, and follow-up reviews for one assessment using any DB session.
async fn load_parts_on(
    db: &mut impl crate::db::Session,
    assessment_pid: Uuid,
) -> Result<(
    Vec<criteria::Model>,
    Vec<cosigs::Model>,
    Vec<reviews::Model>,
)> {
    let c: Vec<criteria::Model> = sqlx::query_as(
        "SELECT * FROM phase_entry_criteria WHERE assessment_pid = $1 ORDER BY position",
    )
    .bind(assessment_pid)
    .fetch_all(db.ex())
    .await?;
    let s: Vec<cosigs::Model> = sqlx::query_as(
        "SELECT * FROM phase_entry_cosignatures WHERE assessment_pid = $1 ORDER BY id",
    )
    .bind(assessment_pid)
    .fetch_all(db.ex())
    .await?;
    let r: Vec<reviews::Model> =
        sqlx::query_as("SELECT * FROM phase_entry_reviews WHERE assessment_pid = $1 ORDER BY id")
            .bind(assessment_pid)
            .fetch_all(db.ex())
            .await?;
    Ok((c, s, r))
}

/// Batch-load criteria and co-signatures (and optionally reviews) for a slice of assessment pids.
async fn batch_load_parts(
    ctx: &AppContext,
    assessment_pids: &[Uuid],
    include_reviews: bool,
) -> Result<(
    HashMap<Uuid, Vec<criteria::Model>>,
    HashMap<Uuid, Vec<cosigs::Model>>,
    HashMap<Uuid, Vec<reviews::Model>>,
)> {
    let mut crit_map: HashMap<Uuid, Vec<criteria::Model>> = HashMap::new();
    let mut sig_map: HashMap<Uuid, Vec<cosigs::Model>> = HashMap::new();
    let mut rev_map: HashMap<Uuid, Vec<reviews::Model>> = HashMap::new();
    if assessment_pids.is_empty() {
        return Ok((crit_map, sig_map, rev_map));
    }
    let all_c: Vec<criteria::Model> = sqlx::query_as(
        "SELECT * FROM phase_entry_criteria WHERE assessment_pid = ANY($1) ORDER BY assessment_pid, position",
    )
    .bind(assessment_pids)
    .fetch_all(crate::db::pool(ctx))
    .await?;
    for c in all_c {
        crit_map.entry(c.assessment_pid).or_default().push(c);
    }
    let all_s: Vec<cosigs::Model> = sqlx::query_as(
        "SELECT * FROM phase_entry_cosignatures WHERE assessment_pid = ANY($1) ORDER BY assessment_pid, id",
    )
    .bind(assessment_pids)
    .fetch_all(crate::db::pool(ctx))
    .await?;
    for s in all_s {
        sig_map.entry(s.assessment_pid).or_default().push(s);
    }
    if include_reviews {
        let all_r: Vec<reviews::Model> = sqlx::query_as(
            "SELECT * FROM phase_entry_reviews WHERE assessment_pid = ANY($1) ORDER BY assessment_pid, id",
        )
        .bind(assessment_pids)
        .fetch_all(crate::db::pool(ctx))
        .await?;
        for r in all_r {
            rev_map.entry(r.assessment_pid).or_default().push(r);
        }
    }
    Ok((crit_map, sig_map, rev_map))
}

/// Build the criteria tuples expected by [`crate::cutover::evidence_digest`] and [`rules::readiness_findings`].
fn criteria_tuples(c: &[criteria::Model]) -> Vec<(i32, Option<bool>, Option<&str>)> {
    c.iter()
        .map(|x| (x.position, x.met, x.evidence.as_deref()))
        .collect()
}

/// Map unique index violations on `phase_entry_assessments` to `409 Conflict`.
fn assessment_conflict(err: sqlx::Error) -> Error {
    let msg = err.to_string();
    if msg.contains("pea_active_uniq") || msg.contains("pea_version_uniq") {
        conflict(
            "an active phase entry assessment already exists or changed concurrently for this phase; reload or create a new version",
        )
    } else {
        err.into()
    }
}

/// Build the JSON representation of one phase-entry assessment with its readiness findings and reviews.
fn render_assessment(
    a: &assessments::Model,
    current_phase: Option<&str>,
    c: &[criteria::Model],
    s: &[cosigs::Model],
    r: &[reviews::Model],
) -> Value {
    let tuples = criteria_tuples(c);
    let digest = cutover_rules::evidence_digest(&tuples);
    let sig_pairs: Vec<(String, Option<String>)> = s
        .iter()
        .map(|x| (x.role.clone(), Some(x.evidence_digest.clone())))
        .collect();
    let (problems, current_signers, stale_signers) =
        rules::readiness_findings(&a.status, &tuples, a.required_roles.as_deref(), &sig_pairs);
    let required = match a.required_roles.as_deref() {
        Some(stored) => cutover_rules::frozen_roles(Some(stored)),
        None => rules::required_roles(),
    };
    let ready = a.status == "published" && problems.is_empty();
    let entered = rules::has_entered_phase(current_phase, &a.target_phase);
    let today = crate::tz::deployment_today();

    let criteria_json: Vec<Value> = c
        .iter()
        .map(|x| {
            json!({
                "pid": x.pid,
                "position": x.position,
                "criterion": x.criterion,
                "met": x.met,
                "evidence": x.evidence,
                "marked_on": x.marked_on,
            })
        })
        .collect();
    let cosigs_json: Vec<Value> = s
        .iter()
        .map(|x| {
            json!({
                "pid": x.pid,
                "role": x.role,
                "signed_on": x.signed_on,
                "evidence_digest": x.evidence_digest,
                "current": x.evidence_digest == digest,
            })
        })
        .collect();
    let reviews_json: Vec<Value> = r
        .iter()
        .map(|x| {
            json!({
                "pid": x.pid,
                "target_phase": x.target_phase,
                "transitioned_on": x.transitioned_on,
                "due_on": x.due_on,
                "entered_ready": x.entered_ready,
                "reviewed_on": x.reviewed_on,
                "findings": x.findings,
                "overdue": x.reviewed_on.is_none() && x.due_on < today,
            })
        })
        .collect();

    json!({
        "pid": a.pid,
        "plan_pid": a.plan_pid,
        "target_phase": a.target_phase,
        "version": a.version,
        "supersedes_pid": a.supersedes_pid,
        "status": a.status,
        "follow_up_days": a.follow_up_days,
        "follow_up_unit": "calendar_days",
        "published_on": a.published_on,
        "required_roles": required,
        "evidence_digest": digest,
        "current_signers": current_signers,
        "stale_signers": stale_signers,
        "ready": ready,
        "entered_without_readiness": entered && !ready && a.status != "superseded",
        "readiness_problems": problems,
        "phase_gates_writes": false,
        "criteria": criteria_json,
        "cosignatures": cosigs_json,
        "follow_up_reviews": reviews_json,
    })
}

/// `POST /api/plans/{pid}/phase-entry` body (OF-10).
#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct CreateBody {
    /// Target phase (`initiating`, `planning`, `executing`, `controlling`, `closing`).
    target_phase: String,
    /// Entry criteria (1 to 50 non-empty items); frozen once published.
    criteria: Vec<String>,
    /// Calendar days after entering `target_phase` until the follow-up review is due (1–365; default 30).
    #[serde(default)]
    follow_up_days: Option<i32>,
}

/// `POST /api/plans/{pid}/phase-entry` — create a draft phase-entry criteria set for a phase (OF-10).
#[debug_handler]
async fn create(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
    Json(b): Json<CreateBody>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let Some(target) = PlanPhase::parse(&b.target_phase) else {
        return Err(unprocessable(
            "target_phase must be one of initiating, planning, executing, controlling, closing",
        ));
    };
    let items = rules::validate_criteria(&b.criteria).map_err(|e| unprocessable(&e))?;
    let follow_up_days =
        rules::validate_follow_up_days(b.follow_up_days).map_err(|e| unprocessable(&e))?;
    let target_token = target.token();

    let mut tx = crate::db::begin(&ctx).await?;
    let max_version: i32 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(version), 0) FROM phase_entry_assessments WHERE plan_pid = $1 AND target_phase = $2",
    )
    .bind(plan.pid)
    .bind(target_token)
    .fetch_one(tx.conn())
    .await?;

    let next_version = max_version
        .checked_add(1)
        .ok_or_else(|| Error::BadRequest("version limit reached".into()))?;
    let row: assessments::Model = sqlx::query_as(
        "INSERT INTO phase_entry_assessments
             (pid, plan_pid, target_phase, version, status, follow_up_days, created_by)
         VALUES ($1, $2, $3, $4, 'draft', $5, $6)
         RETURNING *",
    )
    .bind(Uuid::new_v4())
    .bind(plan.pid)
    .bind(target_token)
    .bind(next_version)
    .bind(follow_up_days)
    .bind(caller.actor())
    .fetch_one(tx.conn())
    .await
    .map_err(assessment_conflict)?;

    for (idx, text) in items.iter().enumerate() {
        let pos = i32::try_from(idx + 1).unwrap_or(i32::MAX);
        sqlx::query(
            "INSERT INTO phase_entry_criteria (pid, assessment_pid, position, criterion)
             VALUES ($1, $2, $3, $4)",
        )
        .bind(Uuid::new_v4())
        .bind(row.pid)
        .bind(pos)
        .bind(text)
        .execute(tx.conn())
        .await?;
    }

    AuditModel::record_on(
        tx.conn(),
        plan.pid,
        "phase_entry_created",
        caller.actor(),
        Some(json!({
            "assessment_pid": row.pid,
            "target_phase": target_token,
            "version": row.version,
            "criteria_count": items.len(),
            "follow_up_days": follow_up_days,
        })),
    )
    .await
    .map_err(super::audit_failed)?;
    let (c, s, r) = load_parts_on(&mut tx, row.pid).await?;
    tx.commit().await?;
    format::json(render_assessment(&row, plan.phase.as_deref(), &c, &s, &r))
}

/// `GET /api/plans/{pid}/phase-entry` — list phase-entry assessments, criteria, co-signatures,
/// readiness findings and scheduled follow-up reviews for a plan (OF-10).
#[debug_handler]
async fn list(State(ctx): State<AppContext>, Path(pid): Path<String>) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let mut rows: Vec<assessments::Model> = sqlx::query_as(
        "SELECT * FROM phase_entry_assessments WHERE plan_pid = $1 ORDER BY target_phase, version DESC",
    )
    .bind(plan.pid)
    .fetch_all(crate::db::pool(&ctx))
    .await?;
    let total = rows.len();
    let truncated = super::cut(&mut rows, CAP);
    let apids: Vec<Uuid> = rows.iter().map(|a| a.pid).collect();
    let (crit_map, sig_map, rev_map) = batch_load_parts(&ctx, &apids, true).await?;
    let out: Vec<Value> = rows
        .iter()
        .map(|a| {
            let crit = crit_map.get(&a.pid).map_or_default(Vec::as_slice);
            let sigs = sig_map.get(&a.pid).map_or_default(Vec::as_slice);
            let revs = rev_map.get(&a.pid).map_or_default(Vec::as_slice);
            render_assessment(a, plan.phase.as_deref(), crit, sigs, revs)
        })
        .collect();
    format::json(json!({
        "plan_pid": plan.pid,
        "current_phase": plan.phase,
        "phase_gates_writes": false,
        "total": total,
        "truncated": truncated,
        "assessments": out,
    }))
}

/// `PUT /api/plans/{pid}/phase-entry/{aid}/criteria` body (OF-10).
#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReplaceCriteriaBody {
    /// Replacement criteria list (1 to 50 non-empty items); permitted only while `draft`.
    criteria: Vec<String>,
}

/// `PUT /api/plans/{pid}/phase-entry/{aid}/criteria` — replace criteria while `draft` (`409` once published).
#[debug_handler]
async fn replace_criteria(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path((pid, aid)): Path<(String, String)>,
    Json(body): Json<ReplaceCriteriaBody>,
) -> Result<Response> {
    let (plan, assessment) = load(&ctx, &pid, &aid).await?;
    let items = rules::validate_criteria(&body.criteria).map_err(|e| unprocessable(&e))?;
    let mut tx = crate::db::begin(&ctx).await?;
    let locked: assessments::Model =
        sqlx::query_as("SELECT * FROM phase_entry_assessments WHERE id = $1 FOR UPDATE")
            .bind(assessment.id)
            .fetch_one(tx.conn())
            .await?;
    if locked.status != "draft" {
        return Err(conflict(
            "published phase entry criteria are frozen; create a new version to change them",
        ));
    }
    sqlx::query("DELETE FROM phase_entry_criteria WHERE assessment_pid = $1")
        .bind(locked.pid)
        .execute(tx.conn())
        .await?;
    for (idx, text) in items.iter().enumerate() {
        let pos = i32::try_from(idx + 1).unwrap_or(i32::MAX);
        sqlx::query(
            "INSERT INTO phase_entry_criteria (pid, assessment_pid, position, criterion)
             VALUES ($1, $2, $3, $4)",
        )
        .bind(Uuid::new_v4())
        .bind(locked.pid)
        .bind(pos)
        .bind(text)
        .execute(tx.conn())
        .await?;
    }
    AuditModel::record_on(
        tx.conn(),
        plan.pid,
        "phase_entry_criteria_replaced",
        caller.actor(),
        Some(json!({
            "assessment_pid": locked.pid,
            "criteria_count": items.len(),
        })),
    )
    .await
    .map_err(super::audit_failed)?;
    let (crit, sigs, revs) = load_parts_on(&mut tx, locked.pid).await?;
    tx.commit().await?;
    format::json(render_assessment(
        &locked,
        plan.phase.as_deref(),
        &crit,
        &sigs,
        &revs,
    ))
}

/// `POST /api/plans/{pid}/phase-entry/{aid}/publish` — freeze criteria and required co-signing roles (OF-10).
#[debug_handler]
async fn publish(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path((pid, aid)): Path<(String, String)>,
) -> Result<Response> {
    let (plan, a) = load(&ctx, &pid, &aid).await?;
    let mut tx = crate::db::begin(&ctx).await?;
    let locked: assessments::Model =
        sqlx::query_as("SELECT * FROM phase_entry_assessments WHERE id = $1 FOR UPDATE")
            .bind(a.id)
            .fetch_one(tx.conn())
            .await?;
    if locked.status != "draft" {
        return Err(conflict(
            "only a draft phase entry assessment can be published",
        ));
    }
    let count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM phase_entry_criteria WHERE assessment_pid = $1")
            .bind(locked.pid)
            .fetch_one(tx.conn())
            .await?;
    if count == 0 {
        return Err(unprocessable(
            "cannot publish a phase entry assessment with no criteria",
        ));
    }
    let frozen_roles = rules::required_roles().join(",");
    let today = crate::tz::deployment_today();
    let updated: assessments::Model = sqlx::query_as(
        "UPDATE phase_entry_assessments
         SET status = 'published', required_roles = $1, published_on = $2, published_by = $3, updated_at = now()
         WHERE id = $4
         RETURNING *",
    )
    .bind(&frozen_roles)
    .bind(today)
    .bind(caller.actor())
    .bind(locked.id)
    .fetch_one(tx.conn())
    .await?;
    AuditModel::record_on(
        tx.conn(),
        plan.pid,
        "phase_entry_published",
        caller.actor(),
        Some(json!({
            "assessment_pid": updated.pid,
            "target_phase": updated.target_phase,
            "version": updated.version,
            "required_roles": frozen_roles,
        })),
    )
    .await
    .map_err(super::audit_failed)?;
    let (c, s, r) = load_parts_on(&mut tx, updated.pid).await?;
    tx.commit().await?;
    format::json(render_assessment(
        &updated,
        plan.phase.as_deref(),
        &c,
        &s,
        &r,
    ))
}

/// `PUT /api/plans/{pid}/phase-entry/{aid}/criteria/{n}/mark` body (OF-10).
#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct MarkBody {
    /// Whether the criterion is met (`true` or `false`).
    met: bool,
    /// Supporting evidence text (optional; up to 2000 characters).
    #[serde(default)]
    evidence: Option<String>,
}

/// `PUT /api/plans/{pid}/phase-entry/{aid}/criteria/{n}/mark` — mark a frozen criterion met or unmet (OF-10).
#[debug_handler]
async fn mark(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path((pid, aid, position)): Path<(String, String, i32)>,
    Json(body): Json<MarkBody>,
) -> Result<Response> {
    let (plan, assessment) = load(&ctx, &pid, &aid).await?;
    let evidence =
        rules::validate_evidence(body.evidence.as_deref()).map_err(|e| unprocessable(&e))?;
    let mut tx = crate::db::begin(&ctx).await?;
    let locked: assessments::Model =
        sqlx::query_as("SELECT * FROM phase_entry_assessments WHERE id = $1 FOR UPDATE")
            .bind(assessment.id)
            .fetch_one(tx.conn())
            .await?;
    if locked.status != "published" {
        return Err(conflict(
            "criteria can only be marked while the phase entry assessment is published",
        ));
    }
    let crit: criteria::Model = sqlx::query_as(
        "SELECT * FROM phase_entry_criteria WHERE assessment_pid = $1 AND position = $2 LIMIT 1",
    )
    .bind(locked.pid)
    .bind(position)
    .fetch_optional(tx.conn())
    .await?
    .ok_or(Error::NotFound)?;

    sqlx::query(
        "UPDATE phase_entry_criteria
         SET met = $1, evidence = $2, marked_by = $3, marked_on = $4, updated_at = now()
         WHERE id = $5",
    )
    .bind(body.met)
    .bind(evidence.as_deref())
    .bind(caller.actor())
    .bind(crate::tz::deployment_today())
    .bind(crit.id)
    .execute(tx.conn())
    .await?;

    AuditModel::record_on(
        tx.conn(),
        plan.pid,
        "phase_entry_criterion_marked",
        caller.actor(),
        Some(json!({
            "assessment_pid": locked.pid,
            "position": position,
            "met": body.met,
        })),
    )
    .await
    .map_err(super::audit_failed)?;
    let (crit_rows, sigs, revs) = load_parts_on(&mut tx, locked.pid).await?;
    tx.commit().await?;
    format::json(render_assessment(
        &locked,
        plan.phase.as_deref(),
        &crit_rows,
        &sigs,
        &revs,
    ))
}

/// `POST /api/plans/{pid}/phase-entry/{aid}/cosign` body (OF-10).
#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct CosignBody {
    /// Co-signing role; caller's token must carry it in `phase_entry_role` or `cutover_role`.
    role: String,
}

/// `POST /api/plans/{pid}/phase-entry/{aid}/cosign` — co-sign the current evidence digest for a required role (OF-10).
#[debug_handler]
async fn cosign(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path((pid, aid)): Path<(String, String)>,
    Json(body): Json<CosignBody>,
) -> Result<Response> {
    let (plan, assessment) = load(&ctx, &pid, &aid).await?;
    let role = body.role.trim().to_lowercase();
    let mut tx = crate::db::begin(&ctx).await?;
    let locked: assessments::Model =
        sqlx::query_as("SELECT * FROM phase_entry_assessments WHERE id = $1 FOR UPDATE")
            .bind(assessment.id)
            .fetch_one(tx.conn())
            .await?;
    if locked.status != "published" {
        return Err(conflict(
            "co-signatures are given only while the phase entry assessment is published",
        ));
    }
    let required = match locked.required_roles.as_deref() {
        Some(stored) => cutover_rules::frozen_roles(Some(stored)),
        None => rules::required_roles(),
    };
    if !required.contains(&role) {
        return Err(unprocessable(&format!("role must be one of {required:?}")));
    }
    let holds = caller.holds_or_open(|c| {
        ["phase_entry_role", "cutover_role"].iter().any(|attr| {
            c.attrs
                .get(*attr)
                .is_some_and(|v| v.iter().any(|r| r.eq_ignore_ascii_case(&role)))
        })
    });
    if !holds {
        return Err(Error::CustomError(
            StatusCode::FORBIDDEN,
            ErrorDetail::new(
                "forbidden",
                "only a person holding that role (phase_entry_role or cutover_role attribute) co-signs for it",
            ),
        ));
    }
    let (crit_before, _, _) = load_parts_on(&mut tx, locked.pid).await?;
    let digest = cutover_rules::evidence_digest(&criteria_tuples(&crit_before));
    sqlx::query(
        "INSERT INTO phase_entry_cosignatures
             (pid, assessment_pid, role, evidence_digest, signed_by, signed_on)
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(Uuid::new_v4())
    .bind(locked.pid)
    .bind(&role)
    .bind(&digest)
    .bind(caller.actor())
    .bind(crate::tz::deployment_today())
    .execute(tx.conn())
    .await
    .map_err(|e| {
        if e.to_string().contains("pecs_once_uniq") {
            conflict("that role has already co-signed for the evidence as it stands")
        } else {
            e.into()
        }
    })?;
    AuditModel::record_on(
        tx.conn(),
        plan.pid,
        "phase_entry_cosigned",
        caller.actor(),
        Some(json!({
            "assessment_pid": locked.pid,
            "role": role,
            "evidence_digest": digest,
        })),
    )
    .await
    .map_err(super::audit_failed)?;
    let (crit, sigs, revs) = load_parts_on(&mut tx, locked.pid).await?;
    tx.commit().await?;
    format::json(render_assessment(
        &locked,
        plan.phase.as_deref(),
        &crit,
        &sigs,
        &revs,
    ))
}

/// `POST /api/plans/{pid}/phase-entry/{aid}/new-version` — supersede a published assessment and
/// create version+1 as a draft carrying its criteria (OF-10).
#[debug_handler]
async fn new_version(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path((pid, aid)): Path<(String, String)>,
) -> Result<Response> {
    let (plan, a) = load(&ctx, &pid, &aid).await?;
    let mut tx = crate::db::begin(&ctx).await?;
    let locked: assessments::Model =
        sqlx::query_as("SELECT * FROM phase_entry_assessments WHERE id = $1 FOR UPDATE")
            .bind(a.id)
            .fetch_one(tx.conn())
            .await?;
    if locked.status != "published" {
        return Err(conflict(
            "only a published phase entry assessment can be superseded by a new version",
        ));
    }
    let (old_criteria, _, _) = load_parts_on(&mut tx, locked.pid).await?;
    sqlx::query(
        "UPDATE phase_entry_assessments SET status = 'superseded', updated_at = now() WHERE id = $1",
    )
    .bind(locked.id)
    .execute(tx.conn())
    .await?;

    let next_version = locked
        .version
        .checked_add(1)
        .ok_or_else(|| Error::BadRequest("version limit reached".into()))?;
    let next: assessments::Model = sqlx::query_as(
        "INSERT INTO phase_entry_assessments
             (pid, plan_pid, target_phase, version, supersedes_pid, status, follow_up_days, created_by)
         VALUES ($1, $2, $3, $4, $5, 'draft', $6, $7)
         RETURNING *",
    )
    .bind(Uuid::new_v4())
    .bind(locked.plan_pid)
    .bind(&locked.target_phase)
    .bind(next_version)
    .bind(locked.pid)
    .bind(locked.follow_up_days)
    .bind(caller.actor())
    .fetch_one(tx.conn())
    .await
    .map_err(assessment_conflict)?;

    for crit in &old_criteria {
        sqlx::query(
            "INSERT INTO phase_entry_criteria (pid, assessment_pid, position, criterion)
             VALUES ($1, $2, $3, $4)",
        )
        .bind(Uuid::new_v4())
        .bind(next.pid)
        .bind(crit.position)
        .bind(&crit.criterion)
        .execute(tx.conn())
        .await?;
    }

    AuditModel::record_on(
        tx.conn(),
        plan.pid,
        "phase_entry_versioned",
        caller.actor(),
        Some(json!({
            "assessment_pid": next.pid,
            "supersedes_pid": locked.pid,
            "target_phase": next.target_phase,
            "version": next.version,
        })),
    )
    .await
    .map_err(super::audit_failed)?;
    let (c, s, r) = load_parts_on(&mut tx, next.pid).await?;
    tx.commit().await?;
    format::json(render_assessment(&next, plan.phase.as_deref(), &c, &s, &r))
}

/// `PUT /api/plans/{pid}/phase-entry/{aid}/reviews/{rid}` body (OF-10).
#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct CompleteReviewBody {
    /// Post-transition follow-up review findings (required; 1–2000 characters).
    findings: String,
    /// Optional completion date (defaults to deployment today; must be on or after transition and not in the future).
    #[serde(default)]
    reviewed_on: Option<crate::datetime::Date>,
}

/// `PUT /api/plans/{pid}/phase-entry/{aid}/reviews/{rid}` — record findings for a scheduled follow-up review (once; final).
#[debug_handler]
async fn complete_review(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path((pid, aid, rid)): Path<(String, String, String)>,
    Json(b): Json<CompleteReviewBody>,
) -> Result<Response> {
    let (plan, a) = load(&ctx, &pid, &aid).await?;
    let rid = super::parse_pid(&rid)?;
    let findings = rules::validate_findings(&b.findings).map_err(|e| unprocessable(&e))?;
    let today = crate::tz::deployment_today();
    let reviewed_on = b.reviewed_on.unwrap_or(today);
    if reviewed_on > today {
        return Err(unprocessable("reviewed_on cannot be in the future"));
    }

    let mut tx = crate::db::begin(&ctx).await?;
    let review: reviews::Model = sqlx::query_as(
        "SELECT * FROM phase_entry_reviews
         WHERE pid = $1 AND assessment_pid = $2 AND plan_pid = $3
         FOR UPDATE",
    )
    .bind(rid)
    .bind(a.pid)
    .bind(plan.pid)
    .fetch_optional(tx.conn())
    .await?
    .ok_or(Error::NotFound)?;

    if review.reviewed_on.is_some() {
        return Err(conflict("this follow-up review is already completed"));
    }
    if reviewed_on < review.transitioned_on {
        return Err(unprocessable(
            "reviewed_on cannot be earlier than the phase transition date",
        ));
    }

    let updated: reviews::Model = sqlx::query_as(
        "UPDATE phase_entry_reviews
         SET reviewed_on = $1, reviewed_by = $2, findings = $3, updated_at = now()
         WHERE id = $4
         RETURNING *",
    )
    .bind(reviewed_on)
    .bind(caller.actor())
    .bind(&findings)
    .bind(review.id)
    .fetch_one(tx.conn())
    .await?;

    AuditModel::record_on(
        tx.conn(),
        plan.pid,
        "phase_entry_review_completed",
        caller.actor(),
        Some(json!({
            "assessment_pid": a.pid,
            "review_pid": updated.pid,
            "target_phase": updated.target_phase,
            "reviewed_on": updated.reviewed_on,
        })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;

    format::json(json!({
        "pid": updated.pid,
        "assessment_pid": updated.assessment_pid,
        "plan_pid": updated.plan_pid,
        "target_phase": updated.target_phase,
        "transitioned_on": updated.transitioned_on,
        "due_on": updated.due_on,
        "entered_ready": updated.entered_ready,
        "reviewed_on": updated.reviewed_on,
        "findings": updated.findings,
    }))
}

/// Schedule a post-transition follow-up review inside the `PUT /api/plans/{pid}/phase` transaction
/// whenever the plan has an active published phase-entry assessment for `to_phase` (OF-10).
///
/// **Never refuses the phase move:** whether criteria were met or unmet is captured in
/// `entered_ready` so readiness stays a finding, never a write gate.
///
/// # Errors
///
/// Only when a database query or audit write fails.
pub(crate) async fn schedule_follow_up_on(
    tx: &mut crate::db::Tx,
    caller: &MaybeAuthUser,
    plan_pid: Uuid,
    to_phase: &str,
) -> Result<Option<Value>> {
    let active: Option<assessments::Model> = sqlx::query_as(
        "SELECT * FROM phase_entry_assessments
         WHERE plan_pid = $1 AND target_phase = $2 AND status = 'published'
         LIMIT 1
         FOR SHARE",
    )
    .bind(plan_pid)
    .bind(to_phase)
    .fetch_optional(tx.conn())
    .await?;
    let Some(a) = active else {
        return Ok(None);
    };
    let (c, s, _) = load_parts_on(tx, a.pid).await?;
    let tuples = criteria_tuples(&c);
    let sig_pairs: Vec<(String, Option<String>)> = s
        .iter()
        .map(|x| (x.role.clone(), Some(x.evidence_digest.clone())))
        .collect();
    let (problems, _, _) =
        rules::readiness_findings(&a.status, &tuples, a.required_roles.as_deref(), &sig_pairs);
    let entered_ready = problems.is_empty();
    let today = crate::tz::deployment_today();
    let due_on = today
        .plus_days(i64::from(a.follow_up_days))
        .unwrap_or(today);

    let review: reviews::Model = sqlx::query_as(
        "INSERT INTO phase_entry_reviews
             (pid, plan_pid, assessment_pid, target_phase, transitioned_on, due_on, entered_ready)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING *",
    )
    .bind(Uuid::new_v4())
    .bind(plan_pid)
    .bind(a.pid)
    .bind(to_phase)
    .bind(today)
    .bind(due_on)
    .bind(entered_ready)
    .fetch_one(tx.conn())
    .await?;

    AuditModel::record_on(
        tx.conn(),
        plan_pid,
        "phase_entry_review_scheduled",
        caller.actor(),
        Some(json!({
            "assessment_pid": a.pid,
            "review_pid": review.pid,
            "target_phase": to_phase,
            "due_on": due_on,
            "entered_ready": entered_ready,
        })),
    )
    .await
    .map_err(super::audit_failed)?;

    Ok(Some(json!({
        "review_pid": review.pid,
        "assessment_pid": a.pid,
        "due_on": review.due_on,
        "entered_ready": entered_ready,
        "readiness_problems": problems,
    })))
}

/// Query parameters for `GET /api/phase-entry/readiness` (OF-10).
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct ReadinessQuery {
    /// Optional plan pid filter (404 if hidden or missing).
    #[serde(default)]
    plan: Option<String>,
    /// Optional target phase filter (`initiating`..`closing`).
    #[serde(default)]
    phase: Option<String>,
}

/// Evaluate active phase entry assessments into readiness findings and summary counters.
fn evaluate_readiness_findings(
    active: &[assessments::Model],
    plan_map: &HashMap<Uuid, (String, Option<String>)>,
    crit_map: &HashMap<Uuid, Vec<criteria::Model>>,
    sig_map: &HashMap<Uuid, Vec<cosigs::Model>>,
) -> (Vec<Value>, usize, usize, usize) {
    let mut findings = Vec::new();
    let mut ready_count: usize = 0;
    let mut not_ready_count: usize = 0;
    let mut entered_without_count: usize = 0;

    for assessment in active {
        let Some((plan_name, current_phase)) = plan_map.get(&assessment.plan_pid) else {
            continue;
        };
        let crit = crit_map.get(&assessment.pid).map_or_default(Vec::as_slice);
        let sigs = sig_map.get(&assessment.pid).map_or_default(Vec::as_slice);
        let tuples = criteria_tuples(crit);
        let sig_pairs: Vec<(String, Option<String>)> = sigs
            .iter()
            .map(|x| (x.role.clone(), Some(x.evidence_digest.clone())))
            .collect();
        let (problems, current_signers, stale_signers) = rules::readiness_findings(
            &assessment.status,
            &tuples,
            assessment.required_roles.as_deref(),
            &sig_pairs,
        );
        if assessment.status == "published" && problems.is_empty() {
            ready_count += 1;
            continue;
        }
        not_ready_count += 1;
        let entered_without =
            rules::has_entered_phase(current_phase.as_deref(), &assessment.target_phase);
        if entered_without {
            entered_without_count += 1;
        }
        findings.push(json!({
            "assessment_pid": assessment.pid,
            "plan_pid": assessment.plan_pid,
            "plan_name": plan_name,
            "current_phase": current_phase,
            "target_phase": assessment.target_phase,
            "version": assessment.version,
            "status": assessment.status,
            "entered_without_readiness": entered_without,
            "current_signers": current_signers,
            "stale_signers": stale_signers,
            "readiness_problems": problems,
        }));
    }
    (
        findings,
        ready_count,
        not_ready_count,
        entered_without_count,
    )
}

/// Render pending follow-up review rows into JSON entries and count overdue reviews.
fn render_pending_reviews(
    pending_rows: &[reviews::Model],
    plan_map: &HashMap<Uuid, (String, Option<String>)>,
    today: crate::datetime::Date,
) -> (Vec<Value>, usize) {
    let entries: Vec<Value> = pending_rows
        .iter()
        .filter_map(|r| {
            let (plan_name, _) = plan_map.get(&r.plan_pid)?;
            Some(json!({
                "review_pid": r.pid,
                "assessment_pid": r.assessment_pid,
                "plan_pid": r.plan_pid,
                "plan_name": plan_name,
                "target_phase": r.target_phase,
                "transitioned_on": r.transitioned_on,
                "due_on": r.due_on,
                "entered_ready": r.entered_ready,
                "overdue": r.due_on < today,
            }))
        })
        .collect();
    let overdue = pending_rows.iter().filter(|r| r.due_on < today).count();
    (entries, overdue)
}

/// Load non-deleted plans readable by `caller`, optionally filtered to one plan UUID.
async fn readable_plan_map(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
    plan_filter: Option<Uuid>,
) -> Result<HashMap<Uuid, (String, Option<String>)>> {
    let live_plans: Vec<(Uuid, String, Option<String>)> = sqlx::query_as(
        "SELECT pid, name, phase FROM plans
         WHERE deleted_at IS NULL AND ($1::uuid IS NULL OR pid = $1)",
    )
    .bind(plan_filter)
    .fetch_all(crate::db::pool(ctx))
    .await?;

    let all_pids: Vec<Uuid> = live_plans.iter().map(|(pid, _, _)| *pid).collect();
    let readable = super::plan_access::readable_plans(ctx, caller, &all_pids).await;
    if super::plan_access::lookup_failed() {
        return Err(super::refuse(
            StatusCode::SERVICE_UNAVAILABLE,
            "unavailable",
            "could not verify plan access; try again",
        ));
    }
    let mut plan_map: HashMap<Uuid, (String, Option<String>)> = HashMap::new();
    for (pid, name, phase) in live_plans {
        if readable.contains(&pid) {
            plan_map.insert(pid, (name, phase));
        }
    }
    if plan_filter.is_some() && plan_map.is_empty() {
        return Err(Error::NotFound);
    }
    Ok(plan_map)
}

/// `GET /api/phase-entry/readiness` — portfolio readiness findings and pending follow-up reviews
/// across readable non-deleted plans (OF-10). Finding only; phase never gates writes.
#[debug_handler]
async fn portfolio_readiness(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Query(q): Query<ReadinessQuery>,
) -> Result<Response> {
    let phase_filter = match q.phase.as_deref() {
        Some(raw) => {
            let Some(p) = PlanPhase::parse(raw) else {
                return Err(unprocessable(
                    "phase must be one of initiating, planning, executing, controlling, closing",
                ));
            };
            Some(p.token().to_string())
        }
        None => None,
    };
    let plan_filter = match q.plan.as_deref() {
        Some(raw) => Some(super::parse_pid(raw)?),
        None => None,
    };
    let plan_map = readable_plan_map(&ctx, &caller, plan_filter).await?;

    let rule = json!({
        "phase_gates_writes": false,
        "follow_up_days_unit": "calendar_days",
        "cap_per_section": CAP,
    });
    let pids: Vec<Uuid> = plan_map.keys().copied().collect();
    if pids.is_empty() {
        return format::json(json!({
            "phase_gates_writes": false,
            "rule": rule,
            "findings": [],
            "pending_reviews": [],
            "counts": {
                "assessments_checked": 0,
                "ready": 0,
                "not_ready": 0,
                "entered_without_readiness": 0,
                "pending_reviews": 0,
                "overdue_reviews": 0,
            },
            "truncated": false,
            "note": "Phase entry criteria produce readiness findings only; phase never gates an operational write (OF-10 / FR-30).",
        }));
    }

    let active: Vec<assessments::Model> = sqlx::query_as(
        "SELECT * FROM phase_entry_assessments
         WHERE plan_pid = ANY($1)
           AND status IN ('draft', 'published')
           AND ($2::text IS NULL OR target_phase = $2)
         ORDER BY target_phase, plan_pid, version DESC",
    )
    .bind(&pids)
    .bind(phase_filter.as_deref())
    .fetch_all(crate::db::pool(&ctx))
    .await?;

    let apids: Vec<Uuid> = active.iter().map(|a| a.pid).collect();
    let (crit_map, sig_map, _) = batch_load_parts(&ctx, &apids, false).await?;
    let (mut findings, ready_count, not_ready_count, entered_without_count) =
        evaluate_readiness_findings(&active, &plan_map, &crit_map, &sig_map);

    let pending_rows: Vec<reviews::Model> = sqlx::query_as(
        "SELECT * FROM phase_entry_reviews
         WHERE plan_pid = ANY($1)
           AND reviewed_on IS NULL
           AND ($2::text IS NULL OR target_phase = $2)
         ORDER BY due_on ASC, id ASC",
    )
    .bind(&pids)
    .bind(phase_filter.as_deref())
    .fetch_all(crate::db::pool(&ctx))
    .await?;

    let today = crate::tz::deployment_today();
    let (mut pending_reviews, overdue_total) =
        render_pending_reviews(&pending_rows, &plan_map, today);
    let pending_total = pending_reviews.len();

    let findings_cut = super::cut(&mut findings, CAP);
    let reviews_cut = super::cut(&mut pending_reviews, CAP);

    format::json(json!({
        "phase_gates_writes": false,
        "rule": rule,
        "findings": findings,
        "pending_reviews": pending_reviews,
        "counts": {
            "assessments_checked": active.len(),
            "ready": ready_count,
            "not_ready": not_ready_count,
            "entered_without_readiness": entered_without_count,
            "pending_reviews": pending_total,
            "overdue_reviews": overdue_total,
        },
        "truncated": findings_cut || reviews_cut,
        "note": "Phase entry criteria produce readiness findings only; phase never gates an operational write (OF-10 / FR-30). At most 500 findings and 500 pending reviews are returned.",
    }))
}
