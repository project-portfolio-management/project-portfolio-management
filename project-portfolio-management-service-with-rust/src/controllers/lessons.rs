//! The lessons-learned register (NC-8). A plan records what it learned at a phase gate or at closure; at intake
//! the matcher compares a proposal with the plans that have lessons and shows theirs, with the match evidence.
//!
//! * `POST /api/plans/{pid}/lessons`: record a lesson (audited; append-only);
//! * `GET /api/plans/{pid}/lessons`: the plan's lessons, oldest first;
//! * `POST /api/plans/{pid}/lessons/{lpid}/withdraw`: withdraw one (kept in the audit trail, no longer shown);
//! * `GET /api/proposals/{pid}/lessons`: lessons from similar plans, best match first.

use crate::prelude::*;
use project_portfolio_management_matcher::{MatchConfig, MatchingEngine, Plan};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use super::plans::parse_kind_label;
use super::unprocessable;
use crate::auth::MaybeAuthUser;
use crate::governance as rules;
use crate::models::_entities::lessons;
use crate::models::audit_logs::Model as AuditModel;
use crate::models::governance as gov;
use crate::models::plans::Model as PlanModel;
use crate::validation::MAX_TEXT_LEN;

/// What a lesson is about.
const CATEGORIES: &[&str] = &["went_well", "went_badly", "recommendation"];
/// The occasion that is not a gate.
const CLOSURE: &str = "closure";
/// The most plans an intake comparison considers (those with lessons, most recently written first).
const MAX_COMPARED: usize = 500;

/// `POST /api/plans/{pid}/lessons` body.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct LessonPayload {
    /// A gate (`g0_concept` … `g5_benefits`) or `closure`.
    occasion: String,
    /// `went_well`, `went_badly` or `recommendation`.
    category: String,
    /// The lesson in a sentence.
    summary: String,
    /// More, when a sentence is not enough.
    #[serde(default)]
    detail: Option<String>,
    /// A task, risk, issue, milestone, change request or cutover decision of this plan the lesson is about.
    #[serde(default)]
    link: Option<crate::meetings::Link>,
}

/// Validate a lesson payload, returning one message per problem (empty when valid). The occasion must be closure or a gate token.
fn problems(p: &LessonPayload) -> Vec<String> {
    let mut out = Vec::new();
    if p.occasion != CLOSURE && !rules::is_token(rules::GATES, &p.occasion) {
        out.push(format!(
            "occasion is closure or one of {}",
            rules::GATES.join(", ")
        ));
    }
    if !CATEGORIES.contains(&p.category.as_str()) {
        out.push(format!("category is one of {}", CATEGORIES.join(", ")));
    }
    if p.summary.trim().is_empty() || p.summary.chars().count() > 300 {
        out.push("summary is required (up to 300 characters)".to_string());
    }
    if p.detail
        .as_deref()
        .is_some_and(|d| crate::validation::too_long(d, MAX_TEXT_LEN))
    {
        out.push("detail is too long".to_string());
    }
    out
}

/// `POST /api/plans/{pid}/lessons`.
#[debug_handler]
async fn record(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
    Json(body): Json<LessonPayload>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let found = problems(&body);
    if !found.is_empty() {
        return Err(unprocessable(&found.join("; ")));
    }
    if let Some(l) = &body.link
        && super::meetings::describe(&ctx, plan.pid, l)
            .await?
            .is_none()
    {
        return Err(unprocessable(&format!(
            "{} {} is not a record of this plan",
            l.kind, l.pid
        )));
    }
    let mut tx = crate::db::begin(&ctx).await?;
    let row: lessons::Model = sqlx::query_as(
        "INSERT INTO lessons
             (pid, plan_pid, occasion, category, summary, detail, recorded_by, link_kind, link_pid,
              deleted_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, NULL)
         RETURNING *",
    )
    .bind(Uuid::new_v4())
    .bind(plan.pid)
    .bind(&body.occasion)
    .bind(&body.category)
    .bind(body.summary.trim())
    .bind(&body.detail)
    .bind(caller.actor())
    .bind(body.link.as_ref().map(|l| l.kind.clone()))
    .bind(body.link.as_ref().map(|l| l.pid))
    .fetch_one(tx.conn())
    .await?;
    AuditModel::record_on(
        tx.conn(),
        plan.pid,
        "lesson_recorded",
        caller.actor(),
        Some(json!({ "lesson": row.pid, "occasion": row.occasion, "category": row.category })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(row)
}

/// `GET /api/plans/{pid}/lessons`.
#[debug_handler]
async fn list(State(ctx): State<AppContext>, Path(pid): Path<String>) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let rows: Vec<lessons::Model> = sqlx::query_as(
        "SELECT * FROM lessons WHERE plan_pid = $1 AND deleted_at IS NULL ORDER BY id",
    )
    .bind(plan.pid)
    .fetch_all(crate::db::pool(&ctx))
    .await?;
    format::json(rows)
}

/// `POST /api/plans/{pid}/lessons/{lpid}/withdraw`.
#[debug_handler]
async fn withdraw(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path((pid, lpid)): Path<(String, String)>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let lesson_pid = gov::parse_pid(&lpid)?;
    let mut tx = crate::db::begin(&ctx).await?;
    let row: lessons::Model = sqlx::query_as(
        "SELECT * FROM lessons WHERE pid = $1 AND plan_pid = $2 AND deleted_at IS NULL LIMIT 1",
    )
    .bind(lesson_pid)
    .bind(plan.pid)
    .fetch_optional(tx.conn())
    .await?
    .ok_or_else(|| Error::NotFound)?;
    sqlx::query("UPDATE lessons SET deleted_at = $1 WHERE id = $2 RETURNING id")
        .bind(crate::datetime::Timestamp::now().fixed_offset())
        .bind(row.id)
        .fetch_one(tx.conn())
        .await?;
    AuditModel::record_on(
        tx.conn(),
        plan.pid,
        "lesson_withdrawn",
        caller.actor(),
        Some(json!({ "lesson": row.pid, "summary": row.summary })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(json!({ "withdrawn": row.pid }))
}

/// `GET /api/proposals/{pid}/lessons` — the proposal's title is matched, by the same engine as the duplicate
/// check, against the plans that have lessons; each probable match is returned with its score, confidence and
/// per-component breakdown (the evidence) and that plan's lessons. Plans the caller may not read are not
/// compared. Only plans with lessons are compared, whether or not they are closed: the 500 with the latest ones, and the
/// header `x-list-truncated: true` says that there are more.
#[debug_handler]
async fn for_proposal(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
) -> Result<Response> {
    let proposal = super::governance::readable_proposal(&ctx, &caller, &pid).await?;
    let fence = super::plan_access::HiddenScope::of(&ctx, &caller).await?;
    let all: Vec<lessons::Model> =
        sqlx::query_as("SELECT * FROM lessons WHERE deleted_at IS NULL ORDER BY id DESC")
            .fetch_all(crate::db::pool(&ctx))
            .await?;
    let mut by_plan: Vec<(Uuid, Vec<lessons::Model>)> = Vec::new();
    for l in all {
        if fence.plan(&l.plan_pid) {
            continue;
        }
        match by_plan.iter_mut().find(|(p, _)| *p == l.plan_pid) {
            Some((_, v)) => v.push(l),
            None => by_plan.push((l.plan_pid, vec![l])),
        }
    }
    let truncated = super::cut(&mut by_plan, MAX_COMPARED);

    let engine = MatchingEngine::new(MatchConfig::default());
    let query = Plan {
        kind: parse_kind_label(&proposal.kind_target),
        name: proposal.title.clone(),
        ..Plan::default()
    };
    let mut hits = Vec::new();
    for (plan_pid, mut rows) in by_plan {
        let Ok(plan) = PlanModel::find_by_pid(&ctx, &plan_pid.to_string()).await else {
            continue;
        };
        let result = engine.match_plans(&query, &plan.to_plan()?);
        if result.is_match {
            rows.sort_by_key(|l| l.id);
            hits.push((result.score, plan, result, rows));
        }
    }
    hits.sort_by(|a, b| b.0.total_cmp(&a.0));
    let found = format::json(
        hits.into_iter()
            .map(|(score, plan, result, rows)| {
                json!({
                    "plan_pid": plan.pid,
                    "plan_name": plan.name,
                    "match": {
                        "score": score,
                        "confidence": result.confidence,
                        "breakdown": result.breakdown,
                    },
                    "lessons": rows,
                })
            })
            .collect::<Vec<_>>(),
    )?;
    Ok(super::say_cut(found, truncated))
}

/// The routes.
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/plans/{pid}/lessons", post(record))
        .add("/plans/{pid}/lessons", get(list))
        .add("/plans/{pid}/lessons/{lpid}/withdraw", post(withdraw))
        .add("/proposals/{pid}/lessons", get(for_proposal))
}
