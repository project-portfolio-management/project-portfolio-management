//! The lessons-learned register (NC-8). A plan records what it learned at a phase gate or at closure; at intake
//! the matcher compares a proposal with the plans that have lessons and shows theirs, with the match evidence.
//!
//! * `POST /api/plans/{pid}/lessons`: record a lesson (audited; append-only);
//! * `GET /api/plans/{pid}/lessons`: the plan's lessons, oldest first;
//! * `POST /api/plans/{pid}/lessons/{lpid}/withdraw`: withdraw one (kept in the audit trail, no longer shown);
//! * `GET /api/proposals/{pid}/lessons`: lessons from similar plans, best match first;
//! * `POST /api/plans/{pid}/lesson-adoptions`: record `adopted`, `adapted`, or `not_suitable_because` for another plan's lesson (OF-15);
//! * `GET /api/plans/{pid}/lesson-adoptions`: the plan's recorded lesson adoptions (OF-15);
//! * `GET /api/lessons/register`: portfolio register showing which lessons travelled across plans (OF-15).

use std::collections::HashMap;

use crate::prelude::*;
use project_portfolio_management_matcher::{MatchConfig, MatchingEngine, Plan};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use super::plans::parse_kind_label;
use super::unprocessable;
use crate::auth::MaybeAuthUser;
use crate::governance as rules;
use crate::models::_entities::{lesson_adoptions, lessons};
use crate::models::audit_logs::Model as AuditModel;
use crate::models::governance as gov;
use crate::models::plans::Model as PlanModel;
use crate::validation::MAX_TEXT_LEN;

/// What a lesson is about.
const CATEGORIES: &[&str] = &["went_well", "went_badly", "recommendation"];
/// Recorded outcomes when another plan responds to a lesson (OF-15).
const ADOPTION_OUTCOMES: &[&str] = &["adopted", "adapted", "not_suitable_because"];
/// The occasion that is not a gate.
const CLOSURE: &str = "closure";
/// The most plans an intake comparison considers (those with lessons, most recently written first).
const MAX_COMPARED: usize = 500;
/// The most lessons the register lists in one response.
const MAX_REGISTER: usize = 200;

/// `POST /api/plans/{pid}/lesson-adoptions` body (OF-15).
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct LessonAdoptionPayload {
    /// Public id of the lesson recorded on another plan.
    lesson_pid: Uuid,
    /// `adopted`, `adapted`, or `not_suitable_because`.
    outcome: String,
    /// Optional context; required and non-blank when `outcome` is `not_suitable_because`.
    #[serde(default)]
    note: Option<String>,
}

/// Validate a lesson-adoption payload, returning one message per problem (OF-15).
fn adoption_problems(p: &LessonAdoptionPayload) -> Vec<String> {
    let mut out = Vec::new();
    if !ADOPTION_OUTCOMES.contains(&p.outcome.as_str()) {
        out.push(format!(
            "outcome is one of {}",
            ADOPTION_OUTCOMES.join(", ")
        ));
    }
    let note = p.note.as_deref().map(str::trim).filter(|s| !s.is_empty());
    if p.outcome == "not_suitable_because" && note.is_none() {
        out.push("note is required when outcome is not_suitable_because".to_string());
    }
    if let Some(n) = p.note.as_deref()
        && crate::validation::too_long(n, MAX_TEXT_LEN)
    {
        out.push("note is too long".to_string());
    }
    out
}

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

/// `POST /api/plans/{pid}/lesson-adoptions` — record whether this plan `adopted`, `adapted`, or
/// found `not_suitable_because` a lesson recorded on another plan (OF-15). Updating the same
/// `(plan_pid, lesson_pid)` replaces the recorded outcome and note. A lesson on a hidden or
/// soft-deleted plan answers `404`; adopting a plan's own lesson answers `422`.
#[debug_handler]
async fn record_adoption(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
    Json(body): Json<LessonAdoptionPayload>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let found = adoption_problems(&body);
    if !found.is_empty() {
        return Err(unprocessable(&found.join("; ")));
    }
    let lesson: lessons::Model =
        sqlx::query_as("SELECT * FROM lessons WHERE pid = $1 AND deleted_at IS NULL LIMIT 1")
            .bind(body.lesson_pid)
            .fetch_optional(crate::db::pool(&ctx))
            .await?
            .ok_or(Error::NotFound)?;
    // A lesson belonging to a hidden or soft-deleted plan does not exist for this caller.
    super::plan_access::require_readable(&ctx, &caller, lesson.plan_pid).await?;
    if lesson.plan_pid == plan.pid {
        return Err(unprocessable("a plan cannot adopt its own lesson"));
    }
    let note = body
        .note
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let mut tx = crate::db::begin(&ctx).await?;
    let row: lesson_adoptions::Model = sqlx::query_as(
        "INSERT INTO lesson_adoptions (pid, plan_pid, lesson_pid, outcome, note, recorded_by)
         VALUES ($1, $2, $3, $4, $5, $6)
         ON CONFLICT (plan_pid, lesson_pid) DO UPDATE
         SET outcome = EXCLUDED.outcome,
             note = EXCLUDED.note,
             recorded_by = EXCLUDED.recorded_by,
             updated_at = now()
         RETURNING *",
    )
    .bind(Uuid::new_v4())
    .bind(plan.pid)
    .bind(lesson.pid)
    .bind(&body.outcome)
    .bind(&note)
    .bind(caller.actor())
    .fetch_one(tx.conn())
    .await?;
    AuditModel::record_on(
        tx.conn(),
        plan.pid,
        "lesson_adoption_recorded",
        caller.actor(),
        Some(json!({
            "adoption": row.pid,
            "lesson_pid": row.lesson_pid,
            "outcome": row.outcome,
        })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(row)
}

/// Row returned by the joined per-plan adoption read so source-plan visibility needs no second query.
#[derive(sqlx::FromRow)]
struct AdoptionWithSource {
    #[sqlx(flatten)]
    adoption: lesson_adoptions::Model,
    source_plan_pid: Uuid,
}

/// Pure tally and travel count for one lesson's adoption responses (OF-15).
fn tally_adoptions(responses: &[lesson_adoptions::Model]) -> (usize, usize, usize, usize) {
    let adopted = responses.iter().filter(|a| a.outcome == "adopted").count();
    let tailored = responses.iter().filter(|a| a.outcome == "adapted").count();
    let not_suitable = responses
        .iter()
        .filter(|a| a.outcome == "not_suitable_because")
        .count();
    (adopted, tailored, not_suitable, adopted + tailored)
}

/// `GET /api/plans/{pid}/lesson-adoptions` — the lesson adoption records made by this plan,
/// oldest first (OF-15). Adoptions referencing a withdrawn lesson or a plan the caller cannot read
/// are omitted so hidden plans do not leak.
#[debug_handler]
async fn list_adoptions(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let scope = super::plan_access::HiddenScope::of_totals(&ctx, &caller).await?;
    let rows: Vec<AdoptionWithSource> = sqlx::query_as(
        "SELECT a.*, l.plan_pid AS source_plan_pid
         FROM lesson_adoptions a
         JOIN lessons l ON l.pid = a.lesson_pid AND l.deleted_at IS NULL
         WHERE a.plan_pid = $1
         ORDER BY a.id",
    )
    .bind(plan.pid)
    .fetch_all(crate::db::pool(&ctx))
    .await?;
    if rows.is_empty() {
        return format::json(Vec::<lesson_adoptions::Model>::new());
    }
    let mut source_pids: Vec<Uuid> = rows
        .iter()
        .map(|r| r.source_plan_pid)
        .filter(|p| !scope.plan(p))
        .collect();
    source_pids.sort_unstable();
    source_pids.dedup();
    let readable = super::plan_access::readable_plans(&ctx, &caller, &source_pids).await;
    let visible: Vec<lesson_adoptions::Model> = rows
        .into_iter()
        .filter(|r| !scope.plan(&r.source_plan_pid) && readable.contains(&r.source_plan_pid))
        .map(|r| r.adoption)
        .collect();
    format::json(visible)
}

/// `GET /api/lessons/register` — portfolio lessons register showing which lessons travelled across
/// plans (OF-15). Lists live lessons from readable live plans ordered by travel count
/// (`adopted_count + adapted_count`, descending, then newest first), with each visible adoption
/// response (`adopted`, `adapted`, or `not_suitable_because`). Derived from `lessons` and
/// `lesson_adoptions`, excluding private, handling-marked, policy-denied, and soft-deleted plans
/// from every row and count. At most 200 lessons are returned (`truncated` and
/// `x-list-truncated: true` when more exist).
#[debug_handler]
async fn register(State(ctx): State<AppContext>, caller: MaybeAuthUser) -> Result<Response> {
    let scope = super::plan_access::HiddenScope::of_totals(&ctx, &caller).await?;
    let all_lessons: Vec<lessons::Model> =
        sqlx::query_as("SELECT * FROM lessons WHERE deleted_at IS NULL ORDER BY id DESC")
            .fetch_all(crate::db::pool(&ctx))
            .await?;
    let mut lesson_plan_pids: Vec<Uuid> = all_lessons
        .iter()
        .map(|l| l.plan_pid)
        .filter(|p| !scope.plan(p))
        .collect();
    lesson_plan_pids.sort_unstable();
    lesson_plan_pids.dedup();
    let readable_lesson_plans =
        super::plan_access::readable_plans(&ctx, &caller, &lesson_plan_pids).await;
    let visible_lessons: Vec<lessons::Model> = all_lessons
        .into_iter()
        .filter(|l| !scope.plan(&l.plan_pid) && readable_lesson_plans.contains(&l.plan_pid))
        .collect();
    let visible_lesson_pids: Vec<Uuid> = visible_lessons.iter().map(|l| l.pid).collect();
    let adoptions: Vec<lesson_adoptions::Model> = if visible_lesson_pids.is_empty() {
        Vec::new()
    } else {
        sqlx::query_as("SELECT * FROM lesson_adoptions WHERE lesson_pid = ANY($1) ORDER BY id")
            .bind(&visible_lesson_pids)
            .fetch_all(crate::db::pool(&ctx))
            .await?
    };
    let mut adopting_plan_pids: Vec<Uuid> = adoptions
        .iter()
        .map(|a| a.plan_pid)
        .filter(|p| !scope.plan(p))
        .collect();
    adopting_plan_pids.sort_unstable();
    adopting_plan_pids.dedup();
    let readable_adopting_plans =
        super::plan_access::readable_plans(&ctx, &caller, &adopting_plan_pids).await;
    let mut adoptions_by_lesson: HashMap<Uuid, Vec<lesson_adoptions::Model>> = HashMap::new();
    for adoption in adoptions {
        if scope.plan(&adoption.plan_pid) || !readable_adopting_plans.contains(&adoption.plan_pid) {
            continue;
        }
        adoptions_by_lesson
            .entry(adoption.lesson_pid)
            .or_default()
            .push(adoption);
    }
    let mut entries: Vec<(usize, i64, serde_json::Value)> = visible_lessons
        .into_iter()
        .map(|l| {
            let responses = adoptions_by_lesson.remove(&l.pid).unwrap_or_default();
            let (adopted_count, tailored_count, not_suitable_count, travelled) =
                tally_adoptions(&responses);
            let adoptions_json: Vec<serde_json::Value> = responses
                .into_iter()
                .map(|a| {
                    json!({
                        "pid": a.pid,
                        "plan_pid": a.plan_pid,
                        "outcome": a.outcome,
                        "note": a.note,
                        "updated_at": a.updated_at,
                    })
                })
                .collect();
            (
                travelled,
                l.id,
                json!({
                    "pid": l.pid,
                    "plan_pid": l.plan_pid,
                    "occasion": l.occasion,
                    "category": l.category,
                    "summary": l.summary,
                    "detail": l.detail,
                    "adopted_count": adopted_count,
                    "adapted_count": tailored_count,
                    "not_suitable_count": not_suitable_count,
                    "travelled": travelled > 0,
                    "adoptions": adoptions_json,
                }),
            )
        })
        .collect();
    entries.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.cmp(&a.1)));
    let truncated = super::cut(&mut entries, MAX_REGISTER);
    let items: Vec<serde_json::Value> = entries.into_iter().map(|(_, _, v)| v).collect();
    Ok(super::say_cut(
        format::json(json!({
            "lessons": items,
            "truncated": truncated,
            "rule": "Live lessons from readable live plans ordered by adopted + adapted count descending; hidden and soft-deleted plans are excluded from both lessons and adoptions.",
        }))?,
        truncated,
    ))
}

/// The routes.
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/plans/{pid}/lessons", post(record))
        .add("/plans/{pid}/lessons", get(list))
        .add("/plans/{pid}/lessons/{lpid}/withdraw", post(withdraw))
        .add("/plans/{pid}/lesson-adoptions", post(record_adoption))
        .add("/plans/{pid}/lesson-adoptions", get(list_adoptions))
        .add("/lessons/register", get(register))
        .add("/proposals/{pid}/lessons", get(for_proposal))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_adoption(outcome: &str) -> lesson_adoptions::Model {
        let now = crate::datetime::Timestamp::now().fixed_offset();
        lesson_adoptions::Model {
            id: 1,
            pid: Uuid::new_v4(),
            plan_pid: Uuid::new_v4(),
            lesson_pid: Uuid::new_v4(),
            outcome: outcome.to_string(),
            note: None,
            recorded_by: None,
            created_at: now,
            updated_at: now,
        }
    }

    #[test]
    fn adoption_problems_validates_outcomes_and_notes() {
        let ok_adopted = LessonAdoptionPayload {
            lesson_pid: Uuid::new_v4(),
            outcome: "adopted".to_string(),
            note: None,
        };
        assert!(adoption_problems(&ok_adopted).is_empty());

        let bad_outcome = LessonAdoptionPayload {
            lesson_pid: Uuid::new_v4(),
            outcome: "ignored".to_string(),
            note: None,
        };
        assert_eq!(adoption_problems(&bad_outcome).len(), 1);

        let missing_note = LessonAdoptionPayload {
            lesson_pid: Uuid::new_v4(),
            outcome: "not_suitable_because".to_string(),
            note: Some("  \t\n ".to_string()),
        };
        assert_eq!(adoption_problems(&missing_note).len(), 1);

        // Character-based boundary (multibyte characters counted by char, not byte).
        let exact_max = LessonAdoptionPayload {
            lesson_pid: Uuid::new_v4(),
            outcome: "not_suitable_because".to_string(),
            note: Some("é".repeat(MAX_TEXT_LEN)),
        };
        assert!(adoption_problems(&exact_max).is_empty());

        let over_max = LessonAdoptionPayload {
            lesson_pid: Uuid::new_v4(),
            outcome: "not_suitable_because".to_string(),
            note: Some("é".repeat(MAX_TEXT_LEN + 1)),
        };
        assert_eq!(adoption_problems(&over_max).len(), 1);
    }

    #[test]
    fn tally_adoptions_counts_each_outcome_and_travelled_total() {
        let rows = vec![
            mk_adoption("adopted"),
            mk_adoption("adopted"),
            mk_adoption("adapted"),
            mk_adoption("not_suitable_because"),
        ];
        assert_eq!(tally_adoptions(&rows), (2, 1, 1, 3));
        assert_eq!(tally_adoptions(&[]), (0, 0, 0, 0));
    }
}
