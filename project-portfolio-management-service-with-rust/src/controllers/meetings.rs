//! Meetings (NC-14, OF-12): an agenda before, minutes and outcomes after, linked to the plan's items, printable as PDF,
//! optional governance forum, five-part decision papers, and follow-through reports.
//! Pure rules and printed text in [`crate::meetings`].
//!
//! * `POST /api/plans/{pid}/meetings`: plan a meeting (with optional `forum` and agenda);
//! * `GET /api/plans/{pid}/meetings`: the plan's meetings, newest first;
//! * `GET /api/plans/{pid}/meetings/{mid}`: one meeting with its forum, agenda, minutes, outcomes, and papers;
//! * `POST /api/plans/{pid}/meetings/{mid}/papers`: attach a five-part decision paper while planned (OF-12);
//! * `GET /api/plans/{pid}/meetings/{mid}/papers`: list attached decision papers (OF-12);
//! * `POST …/{mid}/held`: record that it was held, with minutes and outcomes (once; a record is not edited);
//! * `POST …/{mid}/cancel`: cancel a planned meeting;
//! * `GET …/{mid}/pdf`: the meeting as a PDF, from what the JSON shows and no more;
//! * `GET /api/plans/{pid}/meetings/follow-through`: plan-scoped follow-through report (OF-12);
//! * `GET /api/meetings/follow-through`: portfolio follow-through across readable plans (OF-12);
//! * `GET /api/plans/{pid}/references?kind=&pid=`: the meetings and lessons that point at one record of the plan (BR-4).

use crate::prelude::*;
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use super::unprocessable;
use crate::auth::MaybeAuthUser;
use crate::db::Tx;
use crate::meetings::{
    self as rules, AgendaIn, FollowThroughItem, FollowThroughMeeting, FollowThroughPaper, Line,
    Link, OutcomeIn, PaperIn, Printable, TaskCompletion,
};
use crate::models::_entities::{lessons, meeting_items, meeting_papers, meetings};
use crate::models::audit_logs::Model as AuditModel;
use axum::http::StatusCode;
use std::collections::HashMap;

/// Where each kind of link lives: kind, table, the column that names the record, and the condition for "still there".
const LINK_TABLES: &[(&str, &str, &str, &str)] = &[
    ("task", "tasks", "title", "deleted_at IS NULL"),
    ("risk", "risks", "title", "deleted_at IS NULL"),
    ("issue", "issues", "title", "deleted_at IS NULL"),
    ("milestone", "milestones", "name", "deleted_at IS NULL"),
    (
        "change_request",
        "change_requests",
        "title",
        "deleted_at IS NULL",
    ),
    ("cutover_decision", "cutover_decisions", "title", "TRUE"),
];

/// The name of the record a link points at, when it belongs to `plan_pid` and is still there.
pub(super) async fn describe(
    ctx: &AppContext,
    plan_pid: Uuid,
    link: &Link,
) -> Result<Option<String>> {
    let Some((_, table, label, live)) = LINK_TABLES.iter().find(|(k, ..)| *k == link.kind) else {
        return Ok(None);
    };
    // The table, column and condition come from the constant above, never from the request.
    let sql = format!(
        "SELECT {label}::text AS label FROM {table} WHERE pid = $1 AND plan_pid = $2 AND {live} LIMIT 1"
    );
    let label: Option<Option<String>> = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(link.pid)
        .bind(plan_pid)
        .fetch_optional(crate::db::pool(ctx))
        .await?;
    Ok(label.flatten())
}

/// Check every link belongs to the plan; the message names the first that does not.
async fn check_links(ctx: &AppContext, plan_pid: Uuid, links: &[&Link]) -> Result<()> {
    for link in links {
        if describe(ctx, plan_pid, link).await?.is_none() {
            return Err(unprocessable(&format!(
                "{} {} is not a record of this plan",
                link.kind, link.pid
            )));
        }
    }
    Ok(())
}

/// `POST /api/plans/{pid}/meetings` body.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct PlanBody {
    /// The meeting's title.
    title: String,
    /// The date it is scheduled for.
    scheduled_on: crate::datetime::Date,
    /// Optional governance forum that holds this meeting (OF-12, up to 120 characters).
    #[serde(default)]
    forum: Option<String>,
    /// The agenda, in order.
    #[serde(default)]
    agenda: Vec<AgendaIn>,
}

/// `POST /api/plans/{pid}/meetings`: plan a meeting with its agenda (audited).
#[debug_handler]
async fn plan(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
    Json(b): Json<PlanBody>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let forum = rules::validate_forum(b.forum.as_deref()).map_err(|e| unprocessable(&e))?;
    let found = rules::problems_planned(&b.title, &b.agenda);
    if !found.is_empty() {
        return Err(unprocessable(&found.join("; ")));
    }
    let links: Vec<&Link> = b.agenda.iter().filter_map(|a| a.link.as_ref()).collect();
    check_links(&ctx, plan.pid, &links).await?;
    let mut tx = crate::db::begin(&ctx).await?;
    let row: meetings::Model = sqlx::query_as(
        "INSERT INTO meetings
             (pid, plan_pid, title, scheduled_on, status, minutes, held_on, created_by, held_by,
              deleted_at, forum)
         VALUES ($1, $2, $3, $4, 'planned', NULL, NULL, $5, NULL, NULL, $6)
         RETURNING *",
    )
    .bind(Uuid::new_v4())
    .bind(plan.pid)
    .bind(b.title.trim())
    .bind(b.scheduled_on)
    .bind(caller.actor())
    .bind(forum.as_deref())
    .fetch_one(tx.conn())
    .await?;
    for a in &b.agenda {
        insert_item(&mut tx, row.pid, "agenda", None, &a.text, a.link.as_ref()).await?;
    }
    AuditModel::record_on(
        tx.conn(),
        plan.pid,
        "meeting_planned",
        caller.actor(),
        Some(json!({ "meeting": row.pid, "agenda_items": b.agenda.len(), "forum": row.forum })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(json!({ "pid": row.pid, "status": row.status, "forum": row.forum }))
}

/// Insert one agenda or outcome row for a meeting inside the caller's transaction. `part` is `agenda` or an outcome part; `kind` is the outcome kind (absent for agenda items); `link` optionally ties the row to another record.
async fn insert_item(
    tx: &mut Tx,
    meeting_pid: Uuid,
    part: &str,
    kind: Option<&str>,
    text: &str,
    link: Option<&Link>,
) -> Result<()> {
    sqlx::query(
        "INSERT INTO meeting_items (meeting_pid, part, outcome_kind, text, link_kind, link_pid)
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(meeting_pid)
    .bind(part)
    .bind(kind)
    .bind(text.trim())
    .bind(link.map(|l| l.kind.clone()))
    .bind(link.map(|l| l.pid))
    .execute(tx.conn())
    .await?;
    Ok(())
}

/// Load a live meeting by pid that belongs to `plan_pid`, or `NotFound`; a meeting of another plan is indistinguishable from a missing one.
pub(super) async fn find(ctx: &AppContext, plan_pid: Uuid, mid: &str) -> Result<meetings::Model> {
    sqlx::query_as(
        "SELECT * FROM meetings WHERE pid = $1 AND plan_pid = $2 AND deleted_at IS NULL LIMIT 1",
    )
    .bind(super::parse_pid(mid)?)
    .bind(plan_pid)
    .fetch_optional(crate::db::pool(ctx))
    .await?
    .ok_or(Error::NotFound)
}

/// `GET /api/plans/{pid}/meetings`: the plan's meetings, newest first, without their items.
#[debug_handler]
async fn list(State(ctx): State<AppContext>, Path(pid): Path<String>) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let rows: Vec<meetings::Model> = sqlx::query_as(
        "SELECT * FROM meetings WHERE plan_pid = $1 AND deleted_at IS NULL
         ORDER BY scheduled_on DESC, id DESC",
    )
    .bind(plan.pid)
    .fetch_all(crate::db::pool(&ctx))
    .await?;
    let items: Vec<serde_json::Value> = rows
        .iter()
        .map(|m| {
            json!({
                "pid": m.pid, "title": m.title, "forum": m.forum,
                "scheduled_on": m.scheduled_on,
                "status": m.status, "held_on": m.held_on,
            })
        })
        .collect();
    format::json(items)
}

/// A meeting's items: printable lines and JSON, each for the agenda and the outcomes, every link described.
struct Items {
    /// Printable agenda lines, in entry order.
    agenda: Vec<Line>,
    /// Printable outcome lines, in entry order.
    outcomes: Vec<Line>,
    /// The agenda as JSON values, in entry order.
    agenda_json: Vec<serde_json::Value>,
    /// The outcomes as JSON values, in entry order.
    outcomes_json: Vec<serde_json::Value>,
}

/// Load a meeting's agenda and outcome rows in entry order, describing each linked record as it is now. A link whose record is gone is kept and shown as no longer there.
async fn load_items(ctx: &AppContext, plan_pid: Uuid, meeting_pid: Uuid) -> Result<Items> {
    let rows: Vec<meeting_items::Model> =
        sqlx::query_as("SELECT * FROM meeting_items WHERE meeting_pid = $1 ORDER BY id")
            .bind(meeting_pid)
            .fetch_all(crate::db::pool(ctx))
            .await?;
    let mut items = Items {
        agenda: vec![],
        outcomes: vec![],
        agenda_json: vec![],
        outcomes_json: vec![],
    };
    for r in rows {
        let link = match (&r.link_kind, r.link_pid) {
            (Some(kind), Some(pid)) => {
                let name = describe(
                    ctx,
                    plan_pid,
                    &Link {
                        kind: kind.clone(),
                        pid,
                    },
                )
                .await?;
                Some((kind.clone(), pid, name))
            }
            _ => None,
        };
        let printed = Line {
            kind: r.outcome_kind.clone().unwrap_or_default(),
            text: r.text.clone(),
            link: link
                .as_ref()
                .map(|(k, _, n)| format!("{k}: {}", n.as_deref().unwrap_or("(no longer there)"))),
        };
        let value = json!({
            "kind": r.outcome_kind, "text": r.text,
            "link": link.as_ref().map(|(k, p, n)| json!({ "kind": k, "pid": p, "name": n })),
        });
        if r.part == "agenda" {
            items.agenda.push(printed);
            items.agenda_json.push(value);
        } else {
            items.outcomes.push(printed);
            items.outcomes_json.push(value);
        }
    }
    Ok(items)
}

/// `GET /api/plans/{pid}/meetings/{mid}`: one meeting with its agenda, minutes and outcomes, each linked record
/// named as it is now (or marked as no longer there).
#[debug_handler]
async fn get_one(
    State(ctx): State<AppContext>,
    Path((pid, mid)): Path<(String, String)>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let m = find(&ctx, plan.pid, &mid).await?;
    let items = load_items(&ctx, plan.pid, m.pid).await?;
    // Each outcome says which task was created from it (BR-3), by its position among the outcomes.
    let made: Vec<(Option<i32>, Option<Uuid>)> =
        sqlx::query_as("SELECT outcome_no, task_pid FROM meeting_tasks WHERE meeting_pid = $1")
            .bind(m.pid)
            .fetch_all(crate::db::pool(&ctx))
            .await?;
    let mut outcomes = items.outcomes_json;
    for (i, o) in outcomes.iter_mut().enumerate() {
        let task = made.iter().find_map(|(no, task)| {
            ((*no)? == i32::try_from(i).ok()?)
                .then_some(*task)
                .flatten()
        });
        o["index"] = json!(i);
        o["task_pid"] = json!(task);
    }
    let papers = load_papers_json(&ctx, plan.pid, m.pid).await?;
    format::json(json!({
        "pid": m.pid, "title": m.title, "forum": m.forum,
        "scheduled_on": m.scheduled_on, "status": m.status,
        "held_on": m.held_on, "minutes": m.minutes,
        "agenda": items.agenda_json, "outcomes": outcomes,
        "papers": papers,
    }))
}

/// `POST …/{mid}/held` body.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct HeldBody {
    /// What was said and agreed.
    minutes: String,
    /// The date it was held (default: the scheduled date).
    #[serde(default)]
    held_on: Option<crate::datetime::Date>,
    /// Decisions, actions and notes, in order.
    #[serde(default)]
    outcomes: Vec<OutcomeIn>,
}

/// `POST /api/plans/{pid}/meetings/{mid}/held`: record the minutes and outcomes of a planned meeting, once (audited).
/// A meeting that is held or cancelled is a record and answers `409`.
#[debug_handler]
async fn held(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path((pid, mid)): Path<(String, String)>,
    Json(b): Json<HeldBody>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let m = find(&ctx, plan.pid, &mid).await?;
    let found = rules::problems_held(&b.minutes, &b.outcomes);
    if !found.is_empty() {
        return Err(unprocessable(&found.join("; ")));
    }
    let links: Vec<&Link> = b.outcomes.iter().filter_map(|o| o.link.as_ref()).collect();
    check_links(&ctx, plan.pid, &links).await?;
    let mut tx = crate::db::begin(&ctx).await?;
    // Claimed by a conditional update, so two callers cannot both record the same meeting.
    let claimed = sqlx::query(
        "UPDATE meetings SET status = 'held', minutes = $1, held_on = $2, held_by = $3
         WHERE pid = $4 AND status = 'planned'",
    )
    .bind(b.minutes.trim())
    .bind(b.held_on.unwrap_or(m.scheduled_on))
    .bind(caller.actor())
    .bind(m.pid)
    .execute(tx.conn())
    .await?;
    if claimed.rows_affected() == 0 {
        return Err(super::conflict("this meeting is already held or cancelled"));
    }
    for o in &b.outcomes {
        insert_item(
            &mut tx,
            m.pid,
            "outcome",
            Some(&o.kind),
            &o.text,
            o.link.as_ref(),
        )
        .await?;
    }
    AuditModel::record_on(
        tx.conn(),
        plan.pid,
        "meeting_held",
        caller.actor(),
        Some(json!({ "meeting": m.pid, "outcomes": b.outcomes.len() })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(json!({ "pid": m.pid, "status": "held" }))
}

/// `POST /api/plans/{pid}/meetings/{mid}/cancel`: cancel a planned meeting (audited); `409` once held or cancelled.
#[debug_handler]
async fn cancel(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path((pid, mid)): Path<(String, String)>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let m = find(&ctx, plan.pid, &mid).await?;
    let mut tx = crate::db::begin(&ctx).await?;
    let claimed = sqlx::query(
        "UPDATE meetings SET status = 'cancelled' WHERE pid = $1 AND status = 'planned'",
    )
    .bind(m.pid)
    .execute(tx.conn())
    .await?;
    if claimed.rows_affected() == 0 {
        return Err(super::conflict("this meeting is already held or cancelled"));
    }
    AuditModel::record_on(
        tx.conn(),
        plan.pid,
        "meeting_cancelled",
        caller.actor(),
        Some(json!({ "meeting": m.pid })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(json!({ "pid": m.pid, "status": "cancelled" }))
}

/// `GET /api/plans/{pid}/meetings/{mid}/pdf`: the meeting as a PDF: agenda, and once held the minutes and outcomes.
/// It states the meeting's own dates and not the moment of rendering, so two renders are byte-identical.
#[debug_handler]
async fn pdf(
    State(ctx): State<AppContext>,
    Path((pid, mid)): Path<(String, String)>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let m = find(&ctx, plan.pid, &mid).await?;
    let items = load_items(&ctx, plan.pid, m.pid).await?;
    let printable = Printable {
        plan: plan.name.clone(),
        title: m.title.clone(),
        status: m.status.clone(),
        scheduled_on: m.scheduled_on.to_string(),
        held_on: m.held_on.map(|d| d.to_string()),
        agenda: items.agenda,
        minutes: m.minutes.clone(),
        outcomes: items.outcomes,
    };
    let bytes = crate::pdf::render(&format!("Meeting: {}", m.title), &rules::lines(&printable));
    Ok(super::pdf::respond(
        &format!("meeting-{}.pdf", m.pid),
        bytes,
    ))
}

/// One meeting item that points at the record, with its meeting.
#[derive(Debug, sqlx::FromRow)]
struct Reference {
    /// The meeting's pid.
    meeting_pid: Option<Uuid>,
    /// The meeting's title.
    meeting_title: Option<String>,
    /// The meeting's status.
    meeting_status: Option<String>,
    /// The date the meeting is scheduled for.
    scheduled_on: Option<crate::datetime::Date>,
    /// `agenda` or `outcome`.
    part: Option<String>,
    /// The outcome's kind; none on an agenda item.
    outcome_kind: Option<String>,
    /// The item's text.
    text: Option<String>,
}

/// The most meetings, and the most lessons, that one answer lists.
const REFERRERS_LISTED: usize = 100;

/// `GET /api/plans/{pid}/references` query.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct ReferencesQuery {
    /// `task`, `risk`, `issue`, `milestone`, `change_request` or `cutover_decision`.
    kind: String,
    /// The record's `pid`.
    pid: Uuid,
}

/// `GET /api/plans/{pid}/references?kind=&pid=`: the meetings and the lessons that point at one record of the plan.
/// The plan guard runs first (a plan the caller cannot read is a `404`), then the target must be a live record of
/// this plan, else it answers as one that does not exist; only then are references read, and `count` is the length
/// of what is listed (at most 100 meetings and 100 lessons; `truncated` says that there are more).
#[debug_handler]
async fn references(
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Query(q): Query<ReferencesQuery>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let link = Link {
        kind: q.kind.clone(),
        pid: q.pid,
    };
    let Some(title) = describe(&ctx, plan.pid, &link).await? else {
        return Err(Error::NotFound);
    };
    let mut rows: Vec<Reference> = sqlx::query_as(
        "SELECT m.pid AS meeting_pid, m.title AS meeting_title, m.status AS meeting_status, \
                m.scheduled_on AS scheduled_on, i.part AS part, i.outcome_kind AS outcome_kind, i.text AS text \
         FROM meeting_items i JOIN meetings m ON m.pid = i.meeting_pid \
         WHERE m.plan_pid = $1 AND m.deleted_at IS NULL AND i.link_kind = $2 AND i.link_pid = $3 \
         ORDER BY m.scheduled_on DESC, i.id LIMIT $4",
    )
    .bind(plan.pid)
    .bind(&q.kind)
    .bind(q.pid)
    .bind(super::one_more(REFERRERS_LISTED))
    .fetch_all(crate::db::pool(&ctx))
    .await?;
    let more_meetings = super::cut(&mut rows, REFERRERS_LISTED);
    let meetings: Vec<serde_json::Value> = rows
        .iter()
        .map(|r| {
            json!({
                "meeting_pid": r.meeting_pid,
                "meeting_title": r.meeting_title,
                "meeting_status": r.meeting_status,
                "scheduled_on": r.scheduled_on,
                "part": r.part,
                "outcome_kind": r.outcome_kind,
                "text": r.text,
            })
        })
        .collect();
    let mut lessons: Vec<lessons::Model> = sqlx::query_as(
        "SELECT * FROM lessons
         WHERE plan_pid = $1 AND deleted_at IS NULL AND link_kind = $2 AND link_pid = $3
         ORDER BY id LIMIT $4",
    )
    .bind(plan.pid)
    .bind(&q.kind)
    .bind(q.pid)
    .bind(super::one_more(REFERRERS_LISTED))
    .fetch_all(crate::db::pool(&ctx))
    .await?;
    let more_lessons = super::cut(&mut lessons, REFERRERS_LISTED);
    let lessons: Vec<serde_json::Value> = lessons
        .into_iter()
        .map(|l| json!({ "lesson_pid": l.pid, "occasion": l.occasion, "category": l.category, "summary": l.summary }))
        .collect();
    format::json(json!({
        "target": { "kind": q.kind, "pid": q.pid, "title": title },
        "meetings": meetings,
        "lessons": lessons,
        "count": meetings.len() + lessons.len(),
        "truncated": more_meetings || more_lessons,
    }))
}

/// Load five-part decision papers attached to one meeting in entry order (OF-12).
async fn load_papers_json(
    ctx: &AppContext,
    plan_pid: Uuid,
    meeting_pid: Uuid,
) -> Result<Vec<serde_json::Value>> {
    let rows: Vec<meeting_papers::Model> =
        sqlx::query_as("SELECT * FROM meeting_papers WHERE meeting_pid = $1 ORDER BY id")
            .bind(meeting_pid)
            .fetch_all(crate::db::pool(ctx))
            .await?;
    let mut out = Vec::with_capacity(rows.len());
    for p in rows {
        let link = match (&p.link_kind, p.link_pid) {
            (Some(kind), Some(lpid)) => {
                let name = describe(
                    ctx,
                    plan_pid,
                    &Link {
                        kind: kind.clone(),
                        pid: lpid,
                    },
                )
                .await?;
                Some(json!({ "kind": kind, "pid": lpid, "name": name }))
            }
            _ => None,
        };
        out.push(json!({
            "pid": p.pid,
            "meeting_pid": p.meeting_pid,
            "title": p.title,
            "decision_wanted": p.decision_wanted,
            "options": p.options,
            "exposure": p.exposure,
            "evidence_confidence": p.evidence_confidence,
            "if_nothing_decided": p.if_nothing_decided,
            "link": link,
            "created_at": p.created_at,
        }));
    }
    Ok(out)
}

/// `POST /api/plans/{pid}/meetings/{mid}/papers` — attach a five-part decision paper to a planned
/// meeting (OF-12; `409` once held or cancelled; bounded at 25 papers per meeting).
#[debug_handler]
async fn add_paper(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path((pid, mid)): Path<(String, String)>,
    Json(b): Json<PaperIn>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let m = find(&ctx, plan.pid, &mid).await?;
    let found = rules::problems_paper(&b);
    if !found.is_empty() {
        return Err(unprocessable(&found.join("; ")));
    }
    let described_link = match &b.link {
        Some(link) => {
            let Some(name) = describe(&ctx, plan.pid, link).await? else {
                return Err(unprocessable(&format!(
                    "{} {} is not a record of this plan",
                    link.kind, link.pid
                )));
            };
            Some(json!({ "kind": link.kind, "pid": link.pid, "name": name }))
        }
        None => None,
    };
    let mut tx = crate::db::begin(&ctx).await?;
    let locked: meetings::Model = sqlx::query_as(
        "SELECT * FROM meetings WHERE pid = $1 AND plan_pid = $2 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(m.pid)
    .bind(plan.pid)
    .fetch_optional(tx.conn())
    .await?
    .ok_or(Error::NotFound)?;
    if locked.status != "planned" {
        return Err(super::conflict(
            "papers can only be attached while the meeting is planned",
        ));
    }
    let existing: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM meeting_papers WHERE meeting_pid = $1")
            .bind(locked.pid)
            .fetch_one(tx.conn())
            .await?;
    if usize::try_from(existing).unwrap_or(usize::MAX) >= rules::MAX_PAPERS {
        return Err(unprocessable(&format!(
            "a meeting holds at most {} decision papers",
            rules::MAX_PAPERS
        )));
    }
    let row: meeting_papers::Model = sqlx::query_as(
        "INSERT INTO meeting_papers
             (pid, plan_pid, meeting_pid, title, decision_wanted, options, exposure,
              evidence_confidence, if_nothing_decided, link_kind, link_pid, submitted_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
         RETURNING *",
    )
    .bind(Uuid::new_v4())
    .bind(plan.pid)
    .bind(locked.pid)
    .bind(b.title.trim())
    .bind(b.decision_wanted.trim())
    .bind(b.options.trim())
    .bind(b.exposure.trim())
    .bind(&b.evidence_confidence)
    .bind(b.if_nothing_decided.trim())
    .bind(b.link.as_ref().map(|l| l.kind.as_str()))
    .bind(b.link.as_ref().map(|l| l.pid))
    .bind(caller.actor())
    .fetch_one(tx.conn())
    .await?;
    AuditModel::record_on(
        tx.conn(),
        plan.pid,
        "meeting_paper_added",
        caller.actor(),
        Some(json!({
            "meeting": locked.pid,
            "paper_pid": row.pid,
            "evidence_confidence": row.evidence_confidence,
        })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(json!({
        "pid": row.pid,
        "meeting_pid": row.meeting_pid,
        "title": row.title,
        "decision_wanted": row.decision_wanted,
        "options": row.options,
        "exposure": row.exposure,
        "evidence_confidence": row.evidence_confidence,
        "if_nothing_decided": row.if_nothing_decided,
        "link": described_link,
        "created_at": row.created_at,
    }))
}

/// `GET /api/plans/{pid}/meetings/{mid}/papers` — list five-part decision papers attached to a meeting (OF-12).
#[debug_handler]
async fn list_papers(
    State(ctx): State<AppContext>,
    Path((pid, mid)): Path<(String, String)>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let m = find(&ctx, plan.pid, &mid).await?;
    let papers = load_papers_json(&ctx, plan.pid, m.pid).await?;
    format::json(json!({
        "meeting_pid": m.pid,
        "forum": m.forum,
        "reads_paper_text": false,
        "papers": papers,
    }))
}

/// Cap per section on OF-12 follow-through reports.
const FOLLOW_THROUGH_CAP: usize = 500;

/// Explicit OF-P1 derivation rule metadata attached to follow-through answers.
fn follow_through_derivation() -> serde_json::Value {
    json!({
        "items_without_conclusion": "For each held meeting, linked agenda items and linked papers with no 'decision' outcome pointing at the same (kind, pid) in that meeting, plus unlinked five-part papers in held meetings with zero decision outcomes.",
        "open_actions": "For each held meeting, 'action' outcomes whose linked task (from meeting_tasks or a direct task link) is absent, not completed (neither done_at set nor terminal status), or soft-deleted (surfaced as task_deleted: true, never silently closed).",
        "items_in_multiple_forums": "Across all non-cancelled, non-deleted meetings declaring a forum, linked agenda items or papers raised in 2 or more distinct forums (case-insensitive match).",
        "cap_per_section": FOLLOW_THROUGH_CAP,
        "reads_paper_text": false,
    })
}

/// Slim meeting row for follow-through derivation (omits `minutes` prose).
#[derive(Debug, sqlx::FromRow)]
struct SlimMeeting {
    pid: Uuid,
    plan_pid: Uuid,
    title: String,
    forum: Option<String>,
    status: String,
    held_on: Option<crate::datetime::Date>,
}

/// Slim paper row for follow-through derivation (omits four prose columns).
#[derive(Debug, sqlx::FromRow)]
struct SlimPaper {
    pid: Uuid,
    meeting_pid: Uuid,
    title: String,
    link_kind: Option<String>,
    link_pid: Option<Uuid>,
}

/// Load task completion facts for both `meeting_tasks` rows and direct task links on action outcomes.
async fn load_follow_through_tasks(
    ctx: &AppContext,
    meeting_pids: &[Uuid],
    item_rows: &[meeting_items::Model],
) -> Result<(
    HashMap<(Uuid, i32), TaskCompletion>,
    HashMap<Uuid, TaskCompletion>,
)> {
    let mt_rows: Vec<(Uuid, i32, Uuid, Option<String>, bool, bool)> = sqlx::query_as(
        "SELECT mt.meeting_pid, mt.outcome_no, mt.task_pid, t.status,
                (t.done_at IS NOT NULL) AS done_at_set, (t.deleted_at IS NOT NULL) AS deleted
         FROM meeting_tasks mt
         LEFT JOIN tasks t ON t.pid = mt.task_pid
         WHERE mt.meeting_pid = ANY($1) AND mt.task_pid IS NOT NULL",
    )
    .bind(meeting_pids)
    .fetch_all(crate::db::pool(ctx))
    .await?;
    let mut mt_map: HashMap<(Uuid, i32), TaskCompletion> = HashMap::new();
    for (mpid, ono, tpid, status, done_at_set, deleted) in mt_rows {
        mt_map.insert(
            (mpid, ono),
            TaskCompletion {
                task_pid: tpid,
                status,
                done_at_set,
                deleted,
            },
        );
    }

    let direct_task_pids: Vec<Uuid> = item_rows
        .iter()
        .filter(|i| {
            i.part == "outcome"
                && i.outcome_kind.as_deref() == Some("action")
                && i.link_kind.as_deref() == Some("task")
        })
        .filter_map(|i| i.link_pid)
        .collect();
    let mut direct_map: HashMap<Uuid, TaskCompletion> = HashMap::new();
    if !direct_task_pids.is_empty() {
        let rows: Vec<(Uuid, Option<String>, bool, bool)> = sqlx::query_as(
            "SELECT pid, status, (done_at IS NOT NULL) AS done_at_set, (deleted_at IS NOT NULL) AS deleted
             FROM tasks WHERE pid = ANY($1)",
        )
        .bind(&direct_task_pids)
        .fetch_all(crate::db::pool(ctx))
        .await?;
        for (tpid, status, done_at_set, deleted) in rows {
            direct_map.insert(
                tpid,
                TaskCompletion {
                    task_pid: tpid,
                    status,
                    done_at_set,
                    deleted,
                },
            );
        }
    }
    Ok((mt_map, direct_map))
}

/// Cap and serialize a computed OF-12 follow-through report with OF-P1 derivation metadata.
fn render_follow_through_report(mut report: rules::FollowThroughReport) -> serde_json::Value {
    let total_no_conclusion = report.items_without_conclusion.len();
    let total_open_actions = report.open_actions.len();
    let total_multi_forum = report.items_in_multiple_forums.len();
    let c1 = super::cut(&mut report.items_without_conclusion, FOLLOW_THROUGH_CAP);
    let c2 = super::cut(&mut report.open_actions, FOLLOW_THROUGH_CAP);
    let c3 = super::cut(&mut report.items_in_multiple_forums, FOLLOW_THROUGH_CAP);
    json!({
        "reads_paper_text": false,
        "derivation": follow_through_derivation(),
        "items_without_conclusion": report.items_without_conclusion,
        "open_actions": report.open_actions,
        "items_in_multiple_forums": report.items_in_multiple_forums,
        "counts": {
            "items_without_conclusion": total_no_conclusion,
            "open_actions": total_open_actions,
            "items_in_multiple_forums": total_multi_forum,
        },
        "truncated": c1 || c2 || c3,
    })
}

/// Compute OF-12 follow-through reports across the supplied readable `plan_map` (with optional forum filter).
async fn build_follow_through(
    ctx: &AppContext,
    plan_map: &HashMap<Uuid, String>,
    forum_filter: Option<&str>,
) -> Result<serde_json::Value> {
    let pids: Vec<Uuid> = plan_map.keys().copied().collect();
    let meeting_rows: Vec<SlimMeeting> = if pids.is_empty() {
        Vec::new()
    } else {
        sqlx::query_as(
            "SELECT pid, plan_pid, title, forum, status, held_on
             FROM meetings
             WHERE plan_pid = ANY($1) AND deleted_at IS NULL AND status <> 'cancelled'
             ORDER BY COALESCE(held_on, scheduled_on) DESC, id DESC",
        )
        .bind(&pids)
        .fetch_all(crate::db::pool(ctx))
        .await?
    };

    let meeting_pids: Vec<Uuid> = meeting_rows.iter().map(|m| m.pid).collect();
    if meeting_pids.is_empty() {
        return Ok(render_follow_through_report(
            rules::FollowThroughReport::default(),
        ));
    }

    let item_rows: Vec<meeting_items::Model> = sqlx::query_as(
        "SELECT * FROM meeting_items WHERE meeting_pid = ANY($1) ORDER BY meeting_pid, id",
    )
    .bind(&meeting_pids)
    .fetch_all(crate::db::pool(ctx))
    .await?;
    let paper_rows: Vec<SlimPaper> = sqlx::query_as(
        "SELECT pid, meeting_pid, title, link_kind, link_pid
         FROM meeting_papers WHERE meeting_pid = ANY($1) ORDER BY meeting_pid, id",
    )
    .bind(&meeting_pids)
    .fetch_all(crate::db::pool(ctx))
    .await?;
    let (mt_map, direct_map) = load_follow_through_tasks(ctx, &meeting_pids, &item_rows).await?;

    let ft_meetings: Vec<FollowThroughMeeting> = meeting_rows
        .into_iter()
        .map(|m| FollowThroughMeeting {
            pid: m.pid,
            plan_name: plan_map.get(&m.plan_pid).cloned().unwrap_or_default(),
            plan_pid: m.plan_pid,
            title: m.title,
            forum: m.forum,
            status: m.status,
            held_on: m.held_on.map(|d| d.to_string()),
        })
        .collect();
    let ft_items: Vec<FollowThroughItem> = item_rows
        .into_iter()
        .map(|i| FollowThroughItem {
            meeting_pid: i.meeting_pid,
            part: i.part,
            outcome_kind: i.outcome_kind,
            text: i.text,
            link_kind: i.link_kind,
            link_pid: i.link_pid,
        })
        .collect();
    let ft_papers: Vec<FollowThroughPaper> = paper_rows
        .into_iter()
        .map(|p| FollowThroughPaper {
            pid: p.pid,
            meeting_pid: p.meeting_pid,
            title: p.title,
            link_kind: p.link_kind,
            link_pid: p.link_pid,
        })
        .collect();

    let report = rules::compute_follow_through(
        &ft_meetings,
        &ft_items,
        &ft_papers,
        &mt_map,
        &direct_map,
        forum_filter,
    );
    Ok(render_follow_through_report(report))
}

/// Optional filters on `GET /api/plans/{pid}/meetings/follow-through` (OF-12).
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct PlanFollowThroughQuery {
    /// Optional forum name filter (case-insensitive exact match).
    #[serde(default)]
    forum: Option<String>,
}

/// Optional filters on `GET /api/meetings/follow-through` (OF-12).
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct FollowThroughQuery {
    /// Optional plan pid filter (`404` when hidden or missing).
    #[serde(default)]
    plan: Option<String>,
    /// Optional forum name filter (case-insensitive exact match).
    #[serde(default)]
    forum: Option<String>,
}

/// `GET /api/plans/{pid}/meetings/follow-through` — items with no conclusion, open actions from
/// earlier meetings, and items considered in several forums for one plan (OF-12).
#[debug_handler]
async fn plan_follow_through(
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Query(q): Query<PlanFollowThroughQuery>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let forum_filter = rules::validate_forum(q.forum.as_deref()).map_err(|e| unprocessable(&e))?;
    let mut map = HashMap::new();
    map.insert(plan.pid, plan.name);
    format::json(build_follow_through(&ctx, &map, forum_filter.as_deref()).await?)
}

/// `GET /api/meetings/follow-through` — portfolio follow-through across readable non-deleted plans (OF-12).
#[debug_handler]
async fn portfolio_follow_through(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Query(q): Query<FollowThroughQuery>,
) -> Result<Response> {
    let forum_filter = rules::validate_forum(q.forum.as_deref()).map_err(|e| unprocessable(&e))?;
    let plan_filter = match q.plan.as_deref() {
        Some(raw) => Some(super::parse_pid(raw)?),
        None => None,
    };
    let live_plans: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT pid, name FROM plans WHERE deleted_at IS NULL AND ($1::uuid IS NULL OR pid = $1)",
    )
    .bind(plan_filter)
    .fetch_all(crate::db::pool(&ctx))
    .await?;
    let all_pids: Vec<Uuid> = live_plans.iter().map(|(pid, _)| *pid).collect();
    let readable = super::plan_access::readable_plans(&ctx, &caller, &all_pids).await;
    if super::plan_access::lookup_failed() {
        return Err(super::refuse(
            StatusCode::SERVICE_UNAVAILABLE,
            "unavailable",
            "could not verify plan access; try again",
        ));
    }
    let mut map = HashMap::new();
    for (pid, name) in live_plans {
        if readable.contains(&pid) {
            map.insert(pid, name);
        }
    }
    if plan_filter.is_some() && map.is_empty() {
        return Err(Error::NotFound);
    }
    format::json(build_follow_through(&ctx, &map, forum_filter.as_deref()).await?)
}

/// The meeting routes.
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/meetings/follow-through", get(portfolio_follow_through))
        .add("/plans/{pid}/meetings", post(plan))
        .add("/plans/{pid}/meetings", get(list))
        .add(
            "/plans/{pid}/meetings/follow-through",
            get(plan_follow_through),
        )
        .add("/plans/{pid}/meetings/{mid}", get(get_one))
        .add("/plans/{pid}/meetings/{mid}/papers", post(add_paper))
        .add("/plans/{pid}/meetings/{mid}/papers", get(list_papers))
        .add("/plans/{pid}/meetings/{mid}/held", post(held))
        .add("/plans/{pid}/meetings/{mid}/cancel", post(cancel))
        .add("/plans/{pid}/meetings/{mid}/pdf", get(pdf))
        .add("/plans/{pid}/references", get(references))
}
