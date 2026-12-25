//! Data-driven prioritization (**Smart Score**) and bird's-eye
//! **lifecycle visibility** — read-only derived views over rows the
//! service already stores. No new tables: a score that ranks somebody's
//! work must never be able to drift from the evidence behind it.
//!
//! - `GET /api/plans/{pid}/smart-score` — one plan's score **with its
//!   full breakdown**: every component's weight, normalized value, and
//!   points, plus the components that had no evidence and the
//!   `coverage` those gaps leave. A plan with no evidence scores
//!   `null`, never a confident-looking zero.
//! - `GET /api/prioritization` — the ranked list: what deserves
//!   attention first, highest score first.
//! - `GET /api/lifecycle` — the challenge funnel across every phase,
//!   with the stalled counts.
//! - `GET /api/plans/{pid}/lifecycle` — one plan's phase, its next
//!   gate, and the readiness checklist blocking it.
//!
//! **Currency honesty.** ROI is only computed when a plan's benefit and
//! budget lines are all in **one** currency: the family forbids FX
//! conversion ([`crate::insights`]), so mixed-currency money is
//! reported as *no ROI evidence* rather than silently added up.
//!
//! Every response carries `as_of` and is ETag-conditional, mirroring
//! `/api/at-a-glance`.

use std::collections::BTreeSet;

use crate::prelude::*;
use axum::http::HeaderMap;
use serde::Deserialize;
use uuid::Uuid;

use crate::auth::MaybeAuthUser;
use crate::engineering::parse_moscow_tag;
use crate::lifecycle as life_rules;
use crate::models::_entities::{
    benefits, budget_lines, ideas, objective_links, plans, proposals, reviews, risks, tasks,
};
use crate::prioritization as rules;
use crate::strategy::roi_basis_points;

/// Most rows the ranked list returns; every plan is scored.
pub const RANK_CAP: usize = 500;

/// Calendar days in a phase after which an item counts as stalled, unless
/// `PROJECT_PORTFOLIO_MANAGEMENT_STALL_DAYS` says otherwise.
pub const DEFAULT_STALL_DAYS: i64 = 30;

/// Risk exposure (probability × impact) at or above which an open risk
/// blocks phase readiness.
pub const SEVERE_RISK_EXPOSURE: i32 = 15;

/// Load all live rows of one entity (the table its entity module names), in the database's order, as before (no
/// `ORDER BY`).
macro_rules! live {
    ($module:ident, $ctx:expr, $fence:expr) => {
        $fence.keep(
            sqlx::query_as::<_, $module::Model>(concat!(
                "SELECT * FROM ",
                stringify!($module),
                " WHERE deleted_at IS NULL"
            ))
            .fetch_all(crate::db::pool($ctx))
            .await?,
        )
    };
}

/// The configured Smart Score weights, or the documented defaults when
/// the environment holds nothing usable. A malformed weight map is
/// warned about and ignored wholesale rather than half-applied (the
/// ABAC-policy posture).
pub(crate) fn weights() -> rules::Weights {
    let raw = std::env::var("PROJECT_PORTFOLIO_MANAGEMENT_SMART_SCORE_WEIGHTS").ok();
    match (raw.as_deref(), rules::parse_weights(raw.as_deref())) {
        (_, Some(parsed)) => parsed,
        (Some(raw), None) if !raw.trim().is_empty() => {
            tracing::warn!(
                "PROJECT_PORTFOLIO_MANAGEMENT_SMART_SCORE_WEIGHTS is not a complete, \
                 10000-basis-point weight map; using the default weights"
            );
            rules::Weights::default()
        }
        _ => rules::Weights::default(),
    }
}

/// The stall threshold in calendar days.
fn stall_days() -> i64 {
    std::env::var("PROJECT_PORTFOLIO_MANAGEMENT_STALL_DAYS")
        .ok()
        .and_then(|raw| raw.trim().parse::<i64>().ok())
        .filter(|days| *days > 0)
        .unwrap_or(DEFAULT_STALL_DAYS)
}

/// Whole calendar days between `then` and now, never negative.
fn days_since(then: crate::datetime::OffsetDateTime) -> i64 {
    (crate::datetime::Timestamp::now() - then.to_utc())
        .num_days()
        .max(0)
}

/// Everything the service knows, loaded once so a ranked list of N
/// plans costs a fixed number of queries rather than N × queries.
/// `pub(crate)` so the deterministic scenario generator (T-28h,
/// `controllers::strategy::generate_scenario`) can reuse the exact
/// same evidence-gathering the ranked list and single-plan score use,
/// rather than a second, drifting copy of it.
pub(crate) struct Estate {
    /// Live plans the caller may see.
    pub(crate) plans: Vec<plans::Model>,
    /// Live benefits of the visible plans; the ROI numerator.
    benefits: Vec<benefits::Model>,
    /// Live budget lines of the visible plans; the ROI denominator.
    budget_lines: Vec<budget_lines::Model>,
    /// Plan-to-objective links, filtered by the visibility fence; used for strategic alignment.
    objective_links: Vec<objective_links::Model>,
    /// Live risks of the visible plans.
    risks: Vec<risks::Model>,
    /// Live reviews of the visible plans.
    reviews: Vec<reviews::Model>,
}

/// The rows of one plan in `rows`, which are sorted by the plan `key` names.
fn of_plan<T>(rows: &[T], plan: Uuid, key: impl Fn(&T) -> Uuid) -> &[T] {
    let from = rows.partition_point(|r| key(r) < plan);
    let to = rows.partition_point(|r| key(r) <= plan);
    &rows[from..to]
}

impl Estate {
    /// Load every table the scores need once; each is filtered by the caller's visibility fence so hidden plans never leak into a score.
    pub(crate) async fn load(
        ctx: &AppContext,
        fence: &super::plan_access::HiddenScope,
    ) -> Result<Self> {
        let mut estate = Self {
            plans: live!(plans, ctx, fence),
            benefits: live!(benefits, ctx, fence),
            budget_lines: live!(budget_lines, ctx, fence),
            objective_links: fence.keep(
                sqlx::query_as::<_, objective_links::Model>(
                    "SELECT l.* FROM objective_links l JOIN objectives o ON o.pid = l.objective_pid
                      WHERE o.deleted_at IS NULL",
                )
                .fetch_all(crate::db::pool(ctx))
                .await?,
            ),
            risks: live!(risks, ctx, fence),
            reviews: live!(reviews, ctx, fence),
        };
        // Sorted once, so that scoring every plan does not read every row for each (AU-172).
        // The oldest plan first among equal scores, so that a cut list is the same each time.
        estate.plans.sort_by_key(|p| p.id);
        estate.benefits.sort_by_key(|r| r.plan_pid);
        estate.budget_lines.sort_by_key(|r| r.plan_pid);
        estate.objective_links.sort_by_key(|r| r.plan_pid);
        estate.risks.sort_by_key(|r| r.plan_pid);
        estate.reviews.sort_by_key(|r| r.subject_pid);
        Ok(estate)
    }

    /// One plan's live budget lines, found without reading those of the others (AU-206).
    pub(crate) fn lines_of(&self, plan: Uuid) -> &[budget_lines::Model] {
        of_plan(&self.budget_lines, plan, |b| b.plan_pid)
    }

    /// Assemble one plan's score evidence.
    ///
    /// # Errors
    ///
    /// `500` when its benefits or its spending do not total (AU-205).
    pub(crate) fn facts(&self, plan: &plans::Model) -> Result<rules::ScoreFacts> {
        // --- ROI, single-currency only (no FX conversion, ever) ------
        let plan_benefits = of_plan(&self.benefits, plan.pid, |b| b.plan_pid);
        let plan_budgets = self.lines_of(plan.pid);
        let currencies: BTreeSet<&str> = plan_benefits
            .iter()
            .filter_map(|b| b.currency.as_deref())
            .chain(plan_budgets.iter().map(|b| b.currency.as_str()))
            .collect();
        // No benefit in money, or one still waited for, gives no evidence of a return: not a return of zero (AU-165).
        // One recorded as missed or realized with no amount does: nothing came back.
        let measured = plan_benefits.iter().any(|b| {
            b.currency.is_some()
                && (b.realized_minor != 0 || matches!(b.status.as_str(), "realized" | "missed"))
        });
        let roi = if currencies.len() == 1 && measured && !plan_budgets.is_empty() {
            let realized = super::plan_total(
                plan.pid,
                plan_benefits.iter().map(|b| b.realized_minor),
                "plan benefits",
            )?;
            // Spend to date is the honest cost basis; a plan that has
            // not spent anything yet has no ROI evidence.
            let spent = super::plan_total(
                plan.pid,
                plan_budgets.iter().map(|b| b.actual_minor),
                "plan spending",
            )?;
            roi_basis_points(realized, spent)
        } else {
            None
        };

        // --- strategic alignment: strongest objective link ----------
        let objective_weight = of_plan(&self.objective_links, plan.pid, |l| l.plan_pid)
            .iter()
            .map(|l| i64::from(l.weight))
            .max();

        // --- expert review: mean submitted score --------------------
        let scores: Vec<i64> = of_plan(&self.reviews, plan.pid, |r| r.subject_pid)
            .iter()
            .filter(|r| r.subject_kind == "plan" && r.status == "submitted")
            .filter_map(|r| r.score.map(i64::from))
            .collect();
        let review_score = if scores.is_empty() {
            None
        } else {
            let len = i64::try_from(scores.len()).unwrap_or(1).max(1);
            Some(scores.iter().sum::<i64>() / len)
        };

        // --- risk: the worst open exposure --------------------------
        let risk_exposure = of_plan(&self.risks, plan.pid, |r| r.plan_pid)
            .iter()
            .filter(|r| matches!(r.status.as_str(), "open" | "mitigating"))
            .map(|r| i64::from(r.probability) * i64::from(r.impact))
            .max();

        // --- priority: the MoSCoW tag on the payload ----------------
        let moscow_band = plan
            .data
            .get("tags")
            .and_then(serde_json::Value::as_array)
            .and_then(|tags| {
                tags.iter()
                    .filter_map(serde_json::Value::as_str)
                    .find_map(parse_moscow_tag)
            })
            .map(std::string::ToString::to_string);

        Ok(rules::ScoreFacts {
            roi_basis_points: roi,
            objective_weight,
            review_score,
            risk_exposure,
            // Votes live on the originating idea, which the plan does
            // not link back to; left as no evidence rather than a guess.
            votes: None,
            moscow_band,
            days_since_update: Some(days_since(plan.updated_at)),
        })
    }
}

/// `GET /api/plans/{pid}/smart-score` — one plan's score and the full
/// derivation behind it.
#[debug_handler]
async fn plan_smart_score(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    headers: HeaderMap,
    Path(pid): Path<String>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let fence = super::plan_access::HiddenScope::of(&ctx, &caller).await?;
    let estate = Estate::load(&ctx, &fence).await?;
    let score = rules::smart_score(&estate.facts(&plan)?, &weights());
    let body = serde_json::json!({
        "pid": plan.pid.to_string(),
        "name": plan.name,
        "smart_score": score,
    });
    let etag = super::etag_of(&body);
    let mut with_as_of = body;
    with_as_of["as_of"] = serde_json::json!(crate::datetime::Timestamp::now().to_rfc3339());
    super::conditional_json(&headers, &etag, &with_as_of)
}

/// `GET /api/prioritization` filter.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct RankParams {
    /// How many rows to return (default 50, at most 500).
    #[serde(default)]
    limit: Option<usize>,
    /// Only rows in this band (`high` / `medium` / `low` / `unscored`); the Smart Score only.
    #[serde(default)]
    band: Option<String>,
    /// How to rank: `smart` (the default), `wsjf` or `rice`. The last two need the plan's
    /// `scoring-inputs`; a plan without them is unscored and sorts last, with the inputs it lacks named.
    #[serde(default)]
    model: Option<String>,
}

/// `GET /api/prioritization?limit=&band=` — the ranked queue: what
/// deserves attention first.
///
/// Unscored plans sort last and keep their `unscored` band, so "we have
/// no evidence about this" never reads as "this is low value".
#[debug_handler]
async fn prioritization(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    headers: HeaderMap,
    Query(params): Query<RankParams>,
) -> Result<Response> {
    let model = params.model.as_deref().unwrap_or("smart");
    if !matches!(model, "smart" | "wsjf" | "rice") {
        return Err(super::unprocessable("model is smart, wsjf or rice"));
    }
    if model != "smart" && params.band.is_some() {
        return Err(super::unprocessable(
            "band is a Smart Score band; wsjf and rice rank by their score alone",
        ));
    }
    let fence = super::plan_access::HiddenScope::of(&ctx, &caller).await?;
    let limit = params.limit.unwrap_or(50).min(RANK_CAP);
    let estate = Estate::load(&ctx, &fence).await?;
    if model != "smart" {
        return rank_by_inputs(&ctx, &headers, &estate, model, limit).await;
    }
    let mut rows: Vec<serde_json::Value> = Vec::new();
    let weights = weights();
    let mut scored: Vec<(Option<f64>, serde_json::Value)> = estate
        .plans
        .iter()
        .map(|plan| {
            let score = rules::smart_score(&estate.facts(plan)?, &weights);
            Ok((
                score.score,
                serde_json::json!({
                    "pid": plan.pid.to_string(),
                    "name": plan.name,
                    "kind": plan.kind,
                    "stage": plan.stage,
                    "score": score.score,
                    "band": score.band,
                    "coverage": score.coverage,
                    "missing_evidence": score.missing,
                }),
            ))
        })
        .collect::<Result<_>>()?;
    // Highest first; unscored last, never mixed in as zeros.
    scored.sort_by(|a, b| match (a.0, b.0) {
        (Some(x), Some(y)) => y.partial_cmp(&x).unwrap_or(std::cmp::Ordering::Equal),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => std::cmp::Ordering::Equal,
    });
    for (_, row) in scored {
        if let Some(want) = params.band.as_deref()
            && row["band"] != serde_json::json!(want)
        {
            continue;
        }
        rows.push(row);
        if rows.len() >= limit {
            break;
        }
    }
    let body = serde_json::json!({ "plans": rows, "scored_of": estate.plans.len() });
    let etag = super::etag_of(&body);
    let mut with_as_of = body;
    with_as_of["as_of"] = serde_json::json!(crate::datetime::Timestamp::now().to_rfc3339());
    super::conditional_json(&headers, &etag, &with_as_of)
}

/// The ranking by a model that scores from estimated inputs (WSJF or RICE, NC-6): the plans the caller may read
/// (the estate is already fenced), highest score first, unscored last with the inputs they lack.
async fn rank_by_inputs(
    ctx: &AppContext,
    headers: &HeaderMap,
    estate: &Estate,
    model: &str,
    limit: usize,
) -> Result<Response> {
    let pids: Vec<Uuid> = estate.plans.iter().map(|p| p.pid).collect();
    // The pids bound as one array.
    let by_plan: std::collections::HashMap<Uuid, crate::models::_entities::scoring_inputs::Model> =
        sqlx::query_as::<_, crate::models::_entities::scoring_inputs::Model>(
            "SELECT * FROM scoring_inputs WHERE plan_pid = ANY($1)",
        )
        .bind(pids)
        .fetch_all(crate::db::pool(ctx))
        .await?
        .into_iter()
        .map(|r| (r.plan_pid, r))
        .collect();
    let mut scored: Vec<(Option<f64>, serde_json::Value)> = estate
        .plans
        .iter()
        .map(|plan| {
            let inputs = by_plan
                .get(&plan.pid)
                .map_or_default(super::scoring::inputs_of);
            let s = super::scoring::score_by_name(model, &inputs)?;
            Some((
                s.score,
                serde_json::json!({
                    "pid": plan.pid.to_string(),
                    "name": plan.name,
                    "kind": plan.kind,
                    "stage": plan.stage,
                    "score": s.score,
                    "missing_inputs": s.missing,
                }),
            ))
        })
        .collect::<Option<_>>()
        .ok_or_else(|| super::unprocessable("model is smart, wsjf or rice"))?;
    scored.sort_by(|a, b| match (a.0, b.0) {
        (Some(x), Some(y)) => y.partial_cmp(&x).unwrap_or(std::cmp::Ordering::Equal),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => std::cmp::Ordering::Equal,
    });
    let rows: Vec<serde_json::Value> = scored.into_iter().map(|(_, r)| r).take(limit).collect();
    let body = serde_json::json!({
        "model": model,
        "plans": rows,
        "scored_of": estate.plans.len(),
    });
    let etag = super::etag_of(&body);
    let mut with_as_of = body;
    with_as_of["as_of"] = serde_json::json!(crate::datetime::Timestamp::now().to_rfc3339());
    super::conditional_json(headers, &etag, &with_as_of)
}

/// `GET /api/lifecycle` — the bird's-eye funnel: how much sits in each
/// phase of the challenge lifecycle and how much of it has stalled.
#[debug_handler]
async fn lifecycle(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    headers: HeaderMap,
) -> Result<Response> {
    let fence = &super::plan_access::HiddenScope::of(&ctx, &caller).await?;
    let stall = stall_days();
    let mut items: Vec<life_rules::PhaseItem> = Vec::new();

    for idea in live!(ideas, &ctx, fence) {
        if idea.status == "open" {
            items.push(life_rules::PhaseItem {
                phase: "idea".to_string(),
                days_in_phase: Some(days_since(idea.updated_at)),
            });
        }
    }
    for proposal in live!(proposals, &ctx, fence) {
        if matches!(
            proposal.status.as_str(),
            "draft" | "submitted" | "in_review"
        ) {
            items.push(life_rules::PhaseItem {
                phase: "proposal".to_string(),
                days_in_phase: Some(days_since(proposal.updated_at)),
            });
        }
    }
    let plan_rows = live!(plans, &ctx, fence);
    for plan in &plan_rows {
        items.push(life_rules::PhaseItem {
            phase: life_rules::phase_of_plan(plan.stage.as_deref(), plan.active).to_string(),
            days_in_phase: Some(days_since(plan.updated_at)),
        });
    }
    let (phases, unknown_phase) = life_rules::funnel(&items, stall);
    let body = serde_json::json!({
        "phases": phases,
        "unknown_phase": unknown_phase,
        "stall_days": stall,
    });
    let etag = super::etag_of(&body);
    let mut with_as_of = body;
    with_as_of["as_of"] = serde_json::json!(crate::datetime::Timestamp::now().to_rfc3339());
    super::conditional_json(&headers, &etag, &with_as_of)
}

/// `GET /api/plans/{pid}/lifecycle` — where one plan sits and what
/// stands between it and the next gate.
#[debug_handler]
async fn plan_lifecycle(
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Path(pid): Path<String>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let plan_risks: Vec<risks::Model> =
        sqlx::query_as("SELECT * FROM risks WHERE plan_pid = $1 AND deleted_at IS NULL")
            .bind(plan.pid)
            .fetch_all(crate::db::pool(&ctx))
            .await?;
    let plan_tasks: Vec<tasks::Model> =
        sqlx::query_as("SELECT * FROM tasks WHERE plan_pid = $1 AND deleted_at IS NULL")
            .bind(plan.pid)
            .fetch_all(crate::db::pool(&ctx))
            .await?;
    let plan_reviews =
        crate::models::capabilities::reviews_for_subject(&ctx, "plan", plan.pid).await?;
    let now: crate::datetime::OffsetDateTime = crate::datetime::Timestamp::now().into();
    // Only how many are overdue is read.
    let overdue: Vec<i32> = sqlx::query_scalar(
        "SELECT id FROM scheduled_actions WHERE subject_pid = $1 AND status = 'pending' AND due_at <= $2 \
         AND deleted_at IS NULL",
    )
    .bind(plan.pid)
    .bind(now)
    .fetch_all(crate::db::pool(&ctx))
    .await?;
    let workflow = super::workflow::in_force(&ctx, plan.pid, "task").await?;
    let facts = life_rules::ReadinessFacts {
        stage: plan.stage.clone(),
        severe_open_risks: plan_risks
            .iter()
            .filter(|r| {
                matches!(r.status.as_str(), "open" | "mitigating")
                    && r.probability * r.impact >= SEVERE_RISK_EXPOSURE
            })
            .count(),
        outstanding_reviews: plan_reviews
            .iter()
            .filter(|r| crate::collaboration::LIVE_REVIEW_STATUSES.contains(&r.status.as_str()))
            .count(),
        overdue_actions: overdue.len(),
        blocked_tasks: plan_tasks.iter().filter(|t| t.status == "blocked").count(),
        open_tasks: plan_tasks
            .iter()
            .filter(|t| !crate::workflow::is_done(&workflow, &t.status))
            .count(),
    };
    let body = serde_json::json!({
        "pid": plan.pid.to_string(),
        "name": plan.name,
        "phase": life_rules::phase_of_plan(plan.stage.as_deref(), plan.active),
        "readiness": life_rules::readiness(&facts),
        "review_consensus": super::collaboration::consensus_of(&plan_reviews),
    });
    let etag = super::etag_of(&body);
    let mut with_as_of = body;
    with_as_of["as_of"] = serde_json::json!(crate::datetime::Timestamp::now().to_rfc3339());
    super::conditional_json(&headers, &etag, &with_as_of)
}

/// The prioritization + lifecycle routes.
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/prioritization", get(prioritization))
        .add("/lifecycle", get(lifecycle))
        .add("/plans/{pid}/smart-score", get(plan_smart_score))
        .add("/plans/{pid}/lifecycle", get(plan_lifecycle))
}
