//! Consultation records on a plan: "what we heard, what we decided" (OF-11).
//! Rules in [`crate::consultations`].
//!
//! Each consultation records the question, who was asked by group (masked under FR-36
//! `MIN_GROUP_PEOPLE` on read so small groups cannot be identified directly or by subtraction),
//! the themes raised, and an explicit answer for each theme (`changed`, `not_changed_because`,
//! `still_open`). Closing a consultation while any theme is unanswered is refused (`409`).

use std::collections::HashMap;

use crate::prelude::*;
use axum::http::StatusCode;
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use super::{refuse, unprocessable_entity as unprocessable};
use crate::auth::MaybeAuthUser;
use crate::consultations::{self as rules, GroupCountInput};
use crate::models::_entities::{consultation_themes, consultations};
use crate::models::audit_logs::Model as AuditModel;

/// Most consultations listed in one `GET /api/plans/{pid}/consultations` response (`truncated`
/// says when there were more).
const MAX_LISTED: usize = 500;

/// Most consultations allowed on one plan.
const MAX_PER_PLAN: i64 = 500;

/// The consultation routes.
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/plans/{pid}/consultations", post(create_consultation))
        .add("/plans/{pid}/consultations", get(list_consultations))
        .add("/plans/{pid}/consultations/{c_pid}", get(get_consultation))
        .add("/plans/{pid}/consultations/{c_pid}/themes", post(add_theme))
        .add(
            "/plans/{pid}/consultations/{c_pid}/themes/{t_pid}",
            put(answer_theme),
        )
        .add(
            "/plans/{pid}/consultations/{c_pid}/close",
            post(close_consultation),
        )
}

/// Render one consultation row and its themes with FR-36 small-group suppression applied.
fn render_consultation(
    c: &consultations::Model,
    themes: &[consultation_themes::Model],
    min_group_people: usize,
) -> Value {
    let raw_groups: Vec<GroupCountInput> = match serde_json::from_value(c.groups.clone()) {
        Ok(v) => v,
        Err(error) => {
            tracing::error!(consultation_pid = %c.pid, %error, "corrupt consultation groups JSON");
            Vec::new()
        }
    };
    let masked = rules::mask_groups(&raw_groups, min_group_people);
    let unanswered = themes.iter().filter(|t| t.answer.is_none()).count();
    let theme_views: Vec<Value> = themes
        .iter()
        .map(|t| {
            json!({
                "pid": t.pid,
                "theme": t.theme,
                "answer": t.answer,
                "answer_detail": t.answer_detail,
                "answered_by": t.answered_by,
                "answered_at": t.answered_at,
            })
        })
        .collect();
    json!({
        "pid": c.pid,
        "plan_pid": c.plan_pid,
        "question": c.question,
        "status": c.status,
        "groups_summary": masked,
        "themes": theme_views,
        "counts": {
            "themes_total": themes.len(),
            "themes_answered": themes.len() - unanswered,
            "themes_unanswered": unanswered,
        },
        "ready_to_close": c.status == "open" && unanswered == 0,
        "opened_by": c.opened_by,
        "closed_by": c.closed_by,
        "closed_at": c.closed_at,
        "created_at": c.created_at,
    })
}

/// `POST /api/plans/{pid}/consultations` body.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct CreateConsultationBody {
    /// The question consulted on (required, up to 1000 characters).
    question: String,
    /// Who was asked, by group and headcount (masked under FR-36 on read).
    #[serde(default)]
    groups: Vec<GroupCountInput>,
    /// Optional initial themes raised (each up to 500 characters; at most 200).
    #[serde(default)]
    themes: Vec<String>,
}

/// `POST /api/plans/{pid}/consultations` — open a consultation record on a plan (OF-11).
#[debug_handler]
async fn create_consultation(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
    Json(b): Json<CreateConsultationBody>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let question = rules::validate_required_text("question", &b.question, rules::MAX_QUESTION_LEN)
        .map_err(|e| unprocessable(&e))?;
    let groups = rules::validate_groups(&b.groups).map_err(|e| unprocessable(&e))?;
    if b.themes.len() > rules::MAX_THEMES {
        return Err(unprocessable(&format!(
            "at most {} themes per consultation",
            rules::MAX_THEMES
        )));
    }
    let mut clean_themes = Vec::with_capacity(b.themes.len());
    for raw in &b.themes {
        clean_themes.push(
            rules::validate_required_text("theme", raw, rules::MAX_THEME_LEN)
                .map_err(|e| unprocessable(&e))?,
        );
    }

    let groups_json = serde_json::to_value(&groups)
        .map_err(|e| Error::string(&format!("serialize consultation groups: {e}")))?;
    let mut tx = crate::db::begin(&ctx).await?;
    super::advisory_lock_on(&mut tx, "plan-consultations", plan.pid).await?;
    let existing_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM consultations WHERE plan_pid = $1")
            .bind(plan.pid)
            .fetch_one(tx.conn())
            .await?;
    if existing_count >= MAX_PER_PLAN {
        return Err(unprocessable(&format!(
            "a plan may hold at most {MAX_PER_PLAN} consultations"
        )));
    }

    let c_pid = Uuid::new_v4();
    let row: consultations::Model = sqlx::query_as(
        "INSERT INTO consultations (pid, plan_pid, question, groups, status, opened_by)
         VALUES ($1, $2, $3, $4, 'open', $5)
         RETURNING *",
    )
    .bind(c_pid)
    .bind(plan.pid)
    .bind(&question)
    .bind(groups_json)
    .bind(caller.actor())
    .fetch_one(tx.conn())
    .await?;

    let mut theme_rows = Vec::with_capacity(clean_themes.len());
    for theme in clean_themes {
        let t: consultation_themes::Model = sqlx::query_as(
            "INSERT INTO consultation_themes (pid, consultation_pid, plan_pid, theme)
             VALUES ($1, $2, $3, $4)
             RETURNING *",
        )
        .bind(Uuid::new_v4())
        .bind(row.pid)
        .bind(plan.pid)
        .bind(&theme)
        .fetch_one(tx.conn())
        .await?;
        theme_rows.push(t);
    }

    AuditModel::record_on(
        tx.conn(),
        plan.pid,
        "consultation_opened",
        caller.actor(),
        Some(json!({
            "consultation_pid": row.pid,
            "themes_count": theme_rows.len(),
            "groups_count": groups.len(),
        })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;

    let min_people = crate::effort::min_group_people();
    format::json(render_consultation(&row, &theme_rows, min_people))
}

/// `GET /api/plans/{pid}/consultations` — list consultation records on a plan with FR-36
/// small-group masking applied to group counts (OF-11).
#[debug_handler]
async fn list_consultations(
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let pool = crate::db::pool(&ctx);
    let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM consultations WHERE plan_pid = $1")
        .bind(plan.pid)
        .fetch_one(pool)
        .await?;
    let mut rows: Vec<consultations::Model> =
        sqlx::query_as("SELECT * FROM consultations WHERE plan_pid = $1 ORDER BY id LIMIT $2")
            .bind(plan.pid)
            .bind(super::one_more(MAX_LISTED))
            .fetch_all(pool)
            .await?;
    let truncated = super::cut(&mut rows, MAX_LISTED);
    let c_pids: Vec<Uuid> = rows.iter().map(|c| c.pid).collect();
    let themes: Vec<consultation_themes::Model> = if c_pids.is_empty() {
        Vec::new()
    } else {
        sqlx::query_as(
            "SELECT * FROM consultation_themes WHERE consultation_pid = ANY($1) ORDER BY id",
        )
        .bind(&c_pids)
        .fetch_all(pool)
        .await?
    };
    let mut by_c: HashMap<Uuid, Vec<consultation_themes::Model>> = HashMap::new();
    for t in themes {
        by_c.entry(t.consultation_pid).or_default().push(t);
    }
    let min_people = crate::effort::min_group_people();
    let views: Vec<Value> = rows
        .iter()
        .map(|c| {
            let ts = by_c.get(&c.pid).map_or(&[][..], Vec::as_slice);
            render_consultation(c, ts, min_people)
        })
        .collect();
    format::json(json!({
        "plan_pid": plan.pid,
        "min_group_people": min_people,
        "total": total,
        "truncated": truncated,
        "consultations": views,
        "note": "Group counts below min_group_people (FR-36) are withheld, and total_asked is withheld whenever any group is suppressed so subtraction cannot reconstruct a small cell. Closing a consultation with an unanswered theme is refused.",
    }))
}

/// `GET /api/plans/{pid}/consultations/{c_pid}` — read one consultation record with FR-36
/// small-group masking applied (OF-11).
#[debug_handler]
async fn get_consultation(
    State(ctx): State<AppContext>,
    Path((pid, c_pid)): Path<(String, String)>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let c_pid = super::parse_pid(&c_pid)?;
    let pool = crate::db::pool(&ctx);
    let row: consultations::Model =
        sqlx::query_as("SELECT * FROM consultations WHERE pid = $1 AND plan_pid = $2 LIMIT 1")
            .bind(c_pid)
            .bind(plan.pid)
            .fetch_optional(pool)
            .await?
            .ok_or(Error::NotFound)?;
    let themes: Vec<consultation_themes::Model> =
        sqlx::query_as("SELECT * FROM consultation_themes WHERE consultation_pid = $1 ORDER BY id")
            .bind(row.pid)
            .fetch_all(pool)
            .await?;
    let min_people = crate::effort::min_group_people();
    format::json(render_consultation(&row, &themes, min_people))
}

/// `POST /api/plans/{pid}/consultations/{c_pid}/themes` body.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct AddThemeBody {
    /// Theme raised in consultation (required, up to 500 characters).
    theme: String,
}

/// `POST /api/plans/{pid}/consultations/{c_pid}/themes` — add a theme to an open consultation (OF-11).
#[debug_handler]
async fn add_theme(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path((pid, c_pid)): Path<(String, String)>,
    Json(b): Json<AddThemeBody>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let c_pid = super::parse_pid(&c_pid)?;
    let theme = rules::validate_required_text("theme", &b.theme, rules::MAX_THEME_LEN)
        .map_err(|e| unprocessable(&e))?;

    let mut tx = crate::db::begin(&ctx).await?;
    let c: consultations::Model =
        sqlx::query_as("SELECT * FROM consultations WHERE pid = $1 AND plan_pid = $2 FOR UPDATE")
            .bind(c_pid)
            .bind(plan.pid)
            .fetch_optional(tx.conn())
            .await?
            .ok_or(Error::NotFound)?;
    if c.status != "open" {
        return Err(refuse(
            StatusCode::CONFLICT,
            "conflict",
            "cannot add themes to a closed consultation",
        ));
    }
    let existing: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM consultation_themes WHERE consultation_pid = $1")
            .bind(c.pid)
            .fetch_one(tx.conn())
            .await?;
    if usize::try_from(existing).unwrap_or(usize::MAX) >= rules::MAX_THEMES {
        return Err(unprocessable(&format!(
            "at most {} themes per consultation",
            rules::MAX_THEMES
        )));
    }

    let row: consultation_themes::Model = sqlx::query_as(
        "INSERT INTO consultation_themes (pid, consultation_pid, plan_pid, theme)
         VALUES ($1, $2, $3, $4)
         RETURNING *",
    )
    .bind(Uuid::new_v4())
    .bind(c.pid)
    .bind(plan.pid)
    .bind(&theme)
    .fetch_one(tx.conn())
    .await?;
    AuditModel::record_on(
        tx.conn(),
        plan.pid,
        "consultation_theme_added",
        caller.actor(),
        Some(json!({ "consultation_pid": c.pid, "theme_pid": row.pid })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;

    format::json(json!({
        "pid": row.pid,
        "consultation_pid": row.consultation_pid,
        "theme": row.theme,
        "answer": row.answer,
        "answer_detail": row.answer_detail,
    }))
}

/// `PUT /api/plans/{pid}/consultations/{c_pid}/themes/{t_pid}` body.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct AnswerThemeBody {
    /// Answer: `changed`, `not_changed_because`, or `still_open`.
    answer: String,
    /// Explanation (required when `answer` is `not_changed_because`; optional otherwise, up to 2000 chars).
    #[serde(default)]
    detail: Option<String>,
}

/// `PUT /api/plans/{pid}/consultations/{c_pid}/themes/{t_pid}` — answer one theme on an open
/// consultation (OF-11).
#[debug_handler]
async fn answer_theme(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path((pid, c_pid, t_pid)): Path<(String, String, String)>,
    Json(b): Json<AnswerThemeBody>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let c_pid = super::parse_pid(&c_pid)?;
    let t_pid = super::parse_pid(&t_pid)?;
    let (answer, detail) = rules::validate_theme_answer(&b.answer, b.detail.as_deref())
        .map_err(|e| unprocessable(&e))?;

    let mut tx = crate::db::begin(&ctx).await?;
    let c: consultations::Model =
        sqlx::query_as("SELECT * FROM consultations WHERE pid = $1 AND plan_pid = $2 FOR UPDATE")
            .bind(c_pid)
            .bind(plan.pid)
            .fetch_optional(tx.conn())
            .await?
            .ok_or(Error::NotFound)?;
    if c.status != "open" {
        return Err(refuse(
            StatusCode::CONFLICT,
            "conflict",
            "cannot answer themes on a closed consultation",
        ));
    }

    let updated: Option<consultation_themes::Model> = sqlx::query_as(
        "UPDATE consultation_themes
         SET answer = $1,
             answer_detail = $2,
             answered_by = $3,
             answered_at = now(),
             updated_at = now()
         WHERE pid = $4 AND consultation_pid = $5 AND plan_pid = $6
         RETURNING *",
    )
    .bind(answer)
    .bind(detail.as_deref())
    .bind(caller.actor())
    .bind(t_pid)
    .bind(c.pid)
    .bind(plan.pid)
    .fetch_optional(tx.conn())
    .await?;
    let Some(row) = updated else {
        return Err(Error::NotFound);
    };
    AuditModel::record_on(
        tx.conn(),
        plan.pid,
        "consultation_theme_answered",
        caller.actor(),
        Some(json!({
            "consultation_pid": c.pid,
            "theme_pid": row.pid,
            "answer": row.answer,
        })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;

    format::json(json!({
        "pid": row.pid,
        "consultation_pid": row.consultation_pid,
        "theme": row.theme,
        "answer": row.answer,
        "answer_detail": row.answer_detail,
        "answered_by": row.answered_by,
        "answered_at": row.answered_at,
    }))
}

/// `POST /api/plans/{pid}/consultations/{c_pid}/close` — close an open consultation once every
/// theme has an answer (OF-11). Refuses `409` if any theme is unanswered.
#[debug_handler]
async fn close_consultation(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path((pid, c_pid)): Path<(String, String)>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let c_pid = super::parse_pid(&c_pid)?;
    let mut tx = crate::db::begin(&ctx).await?;
    let c: consultations::Model =
        sqlx::query_as("SELECT * FROM consultations WHERE pid = $1 AND plan_pid = $2 FOR UPDATE")
            .bind(c_pid)
            .bind(plan.pid)
            .fetch_optional(tx.conn())
            .await?
            .ok_or(Error::NotFound)?;
    if c.status != "open" {
        return Err(refuse(
            StatusCode::CONFLICT,
            "conflict",
            "consultation is already closed",
        ));
    }

    let unanswered: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM consultation_themes
         WHERE consultation_pid = $1 AND answer IS NULL",
    )
    .bind(c.pid)
    .fetch_one(tx.conn())
    .await?;
    if let Err(msg) = rules::check_can_close(usize::try_from(unanswered).unwrap_or(usize::MAX)) {
        return Err(refuse(StatusCode::CONFLICT, "unanswered_themes", &msg));
    }

    let row: consultations::Model = sqlx::query_as(
        "UPDATE consultations
         SET status = 'closed',
             closed_by = $1,
             closed_at = now(),
             updated_at = now()
         WHERE id = $2
         RETURNING *",
    )
    .bind(caller.actor())
    .bind(c.id)
    .fetch_one(tx.conn())
    .await?;
    let themes: Vec<consultation_themes::Model> =
        sqlx::query_as("SELECT * FROM consultation_themes WHERE consultation_pid = $1 ORDER BY id")
            .bind(row.pid)
            .fetch_all(tx.conn())
            .await?;
    AuditModel::record_on(
        tx.conn(),
        plan.pid,
        "consultation_closed",
        caller.actor(),
        Some(json!({ "consultation_pid": row.pid, "themes_count": themes.len() })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;

    let min_people = crate::effort::min_group_people();
    format::json(render_consultation(&row, &themes, min_people))
}
