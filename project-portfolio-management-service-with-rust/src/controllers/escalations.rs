//! Project escalations: a project referring something upward at a level of its governance escalation path. Rules
//! in [`crate::escalations`]; the path comes from the governance framework in force for the plan
//! (`super::frameworks::escalation_path`).
//!
//! * `POST/GET /api/plans/{pid}/escalations`: raise one, list a plan's;
//! * `GET /api/plans/{pid}/escalations/{epid}`: one, with its history;
//! * `POST …/{epid}/acknowledge`, `…/raise-level`, `…/resolve`, `…/withdraw`: move it on;
//! * `GET/PUT …/{epid}/acknowledgement` and `…/resolution` (CF-4): the acknowledgement and the resolution as
//!   resources of their own. `PUT` records one (the same act as the `POST` above, with the same rights and the
//!   same audit entry) and repeating it answers the existing one; a resolution is never overwritten;
//! * `GET /api/escalations`: the register across the plans the caller can read.
//!
//! The history (`escalation_events`) is append-only, enforced by a database trigger. Each step is told to the person who
//! raised it and the person it names, in their inbox only.
//!
//! An escalation may name a risk of its plan, and keeps the risk as it stood at each level (OF-3b). Where the plan's
//! `risks` module is off, a risk cannot be named and what was kept is not shown; it is still kept, as it cannot be
//! made up later.

use crate::datetime::Date;
use crate::prelude::*;
use axa::error::ErrorDetail;
use axum::http::StatusCode;
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use super::governance::find_item;
use super::{conflict, unprocessable};
use crate::auth::MaybeAuthUser;
use crate::escalations::{self as rules, Action};
use crate::models::_entities::{escalation_events, escalations};
use crate::models::audit_logs::Model as AuditModel;

/// The deployment's local calendar date, used for `raised_on`, ages and overdue tests so they agree with the configured time zone.
fn today() -> Date {
    crate::tz::deployment_today()
}

/// JSON view of one escalation, with derived `age_days` (to the resolution date, else `now`) and `overdue` (open or acknowledged and past `respond_by`).
pub(crate) fn view(e: &escalations::Model, now: Date) -> Value {
    json!({
        "pid": e.pid, "plan_pid": e.plan_pid, "title": e.title, "description": e.description, "risk_pid": e.risk_pid,
        "reason_kind": e.reason_kind, "tolerance_dimension": e.tolerance_dimension,
        "level": e.level, "escalated_to": e.escalated_to, "owner_ref": e.owner_ref,
        "status": e.status, "raised_by": e.raised_by, "raised_on": e.raised_on,
        "respond_by": e.respond_by, "outcome": e.outcome, "response": e.response, "resolved_on": e.resolved_on,
        "age_days": rules::age_days(e.raised_on, e.resolved_on.unwrap_or(now)),
        "overdue": rules::is_overdue(&e.status, e.respond_by, now),
    })
}

/// The plan's governance escalation path as `(level, body)` pairs, taken from the framework in force; empty when none defines one.
async fn path_of(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
    plan: Uuid,
) -> Result<Vec<(u32, String)>> {
    Ok(super::frameworks::escalation_path(ctx, caller, plan)
        .await?
        .into_iter()
        .map(|e| (e.level, e.body))
        .collect())
}

/// Load a live (not soft-deleted) escalation of the given plan by its pid string. A wrong plan or a deleted row is `404`, so a pid from another plan never leaks.
async fn find_escalation(ctx: &AppContext, plan: Uuid, epid: &str) -> Result<escalations::Model> {
    let pid = super::parse_pid(epid)?;
    sqlx::query_as(
        "SELECT * FROM escalations WHERE pid = $1 AND plan_pid = $2 AND deleted_at IS NULL LIMIT 1",
    )
    .bind(pid)
    .bind(plan)
    .fetch_optional(crate::db::pool(ctx))
    .await?
    .ok_or(Error::NotFound)
}

/// Whether the plan's `risks` module is on.
async fn risks_on(ctx: &AppContext, plan: Uuid) -> Result<bool> {
    let (modules, _) = super::modules::modules_in_force(ctx, plan).await?;
    Ok(modules.contains("risks"))
}

/// Append one row to the append-only `escalation_events` history, in the caller's transaction so it is written with
/// the change it records. Where the escalation names a risk, `raised` and `level_raised` keep the risk as it stands
/// (OF-3b), so that a wording softened on the way up can be seen.
async fn event(
    tx: &mut crate::db::Tx,
    esc: Uuid,
    event: &str,
    level: i32,
    actor: Option<&str>,
    note: Option<String>,
) -> Result<()> {
    sqlx::query(
        "INSERT INTO escalation_events (pid, escalation_pid, event, level, actor, note, risk)
         VALUES ($1, $2, $3, $4, $5, $6,
                 (SELECT jsonb_build_object('title', r.title, 'description', r.description, 'mitigation', r.mitigation,
                             'status', r.status, 'probability', r.probability, 'impact', r.impact)
                  FROM escalations e JOIN risks r ON r.pid = e.risk_pid AND r.deleted_at IS NULL
                  WHERE e.pid = $2 AND $3 IN ('raised', 'level_raised')))
         RETURNING id",
    )
    .bind(Uuid::new_v4())
    .bind(esc)
    .bind(event)
    .bind(level)
    .bind(actor)
    .bind(note)
    .fetch_one(tx.conn())
    .await?;
    Ok(())
}

/// `POST /api/plans/{pid}/escalations` body.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct Input {
    /// Short title of the escalation; validated by the rules module.
    title: String,
    /// Longer explanation; absent means none was given.
    #[serde(default)]
    description: Option<String>,
    /// Why it is being escalated (a kind from the rules module); defaults to `other`.
    #[serde(default = "other")]
    reason_kind: String,
    /// Tolerance dimension breached, when the reason is a tolerance; absent otherwise.
    #[serde(default)]
    tolerance_dimension: Option<String>,
    /// The level of the escalation path; the first level of the path (else 1) when absent.
    #[serde(default)]
    level: Option<i32>,
    /// Who it is referred to; defaults to the body named at the chosen path level.
    #[serde(default)]
    escalated_to: Option<String>,
    /// Person or worker reference responsible for answering; absent means unassigned.
    #[serde(default)]
    owner_ref: Option<String>,
    /// Date by which a response is expected; absent means no deadline, so it is never overdue.
    #[serde(default)]
    respond_by: Option<Date>,
    /// A risk of this plan that the escalation is about; its wording is kept at each level. Absent means none.
    #[serde(default)]
    risk_pid: Option<Uuid>,
}

/// Serde default for `reason_kind`.
fn other() -> String {
    "other".to_string()
}

/// Trim an optional string and turn blank into `None`, so empty input is stored as absent rather than as an empty string.
fn trimmed(s: Option<&String>) -> Option<String> {
    s.map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
}

/// Tell the people an escalation concerns, in their inbox: the person who raised it and the person it names as
/// responsible, but never the person who just acted. `tell_raiser` is false when the escalation has only just been
/// raised. Best effort: a failure to notify never fails the step, and a recipient who has switched the `escalation`
/// kind off is skipped. In-app only; this service sends no email.
async fn tell(
    ctx: &AppContext,
    e: &escalations::Model,
    actor: Option<&str>,
    tell_raiser: bool,
    what: &str,
) {
    let mut people: Vec<String> = Vec::new();
    if tell_raiser && let Some(sub) = e.raised_by.as_deref() {
        people.push(format!("person:{sub}"));
    }
    people.extend(e.owner_ref.clone());
    people.sort();
    people.dedup();
    for who in people {
        let is_actor = actor.is_some_and(|a| {
            who.strip_prefix("person:") == Some(a) || who.strip_prefix("worker:") == Some(a)
        });
        if is_actor {
            continue;
        }
        crate::models::capabilities::notify_on(
            &mut crate::db::pool(ctx),
            &who,
            "plan",
            e.plan_pid,
            "escalation",
            &format!("Escalation \"{}\" {what}", e.title),
        )
        .await
        .ok();
    }
}

/// The fields of a new escalation, already validated and trimmed.
pub(crate) struct New {
    /// Short title, already trimmed.
    pub title: String,
    /// Optional description, already trimmed.
    pub description: Option<String>,
    /// Reason kind, already validated.
    pub reason_kind: String,
    /// Tolerance dimension, when the reason is a tolerance breach.
    pub tolerance_dimension: Option<String>,
    /// The level of the escalation path; the first level (else 1) when absent.
    pub level: Option<i32>,
    /// Body the escalation is referred to; falls back to the path level's body when absent.
    pub escalated_to: Option<String>,
    /// Owner reference (person or worker); absent means unassigned.
    pub owner_ref: Option<String>,
    /// Response deadline; absent means none.
    pub respond_by: Option<Date>,
    /// The risk it is about, already checked to be a live one of the plan.
    pub risk_pid: Option<Uuid>,
}

/// Insert an escalation at a level of the plan's governance path, with its first history entry and an audit record.
async fn insert(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
    plan: Uuid,
    n: New,
) -> Result<escalations::Model> {
    insert_unless(ctx, caller, plan, n, false)
        .await?
        .ok_or_else(|| super::conflict("the escalation was not raised"))
}

/// [`insert`], unless the plan has a live escalation of the same tolerance dimension: `None` then. Looked for under a
/// lock, so two requests at the same moment raise one.
pub(crate) async fn insert_once(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
    plan: Uuid,
    n: New,
) -> Result<Option<escalations::Model>> {
    insert_unless(ctx, caller, plan, n, true).await
}

/// The insert behind both; `once` looks for a live escalation of the dimension first.
async fn insert_unless(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
    plan: Uuid,
    n: New,
    once: bool,
) -> Result<Option<escalations::Model>> {
    let path = path_of(ctx, caller, plan).await?;
    let level = n.level.unwrap_or_else(|| {
        path.first()
            .and_then(|(l, _)| i32::try_from(*l).ok())
            .unwrap_or(1)
    });
    let default_to = rules::check_level(level, &path).map_err(|m| unprocessable(&m))?;
    // Row, first history event and audit entry commit together or not at all.
    let mut tx = crate::db::begin(ctx).await?;
    if once {
        super::advisory_lock_on(&mut tx, "tolerance-escalation", plan).await?;
        let live: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM escalations
             WHERE plan_pid = $1 AND deleted_at IS NULL AND reason_kind = $2 AND tolerance_dimension = $3
               AND status IN ('open', 'acknowledged'))",
        )
        .bind(plan)
        .bind(&n.reason_kind)
        .bind(&n.tolerance_dimension)
        .fetch_one(tx.conn())
        .await?;
        if live {
            return Ok(None);
        }
    }
    let row: escalations::Model = sqlx::query_as(
        "INSERT INTO escalations
             (pid, plan_pid, title, description, reason_kind, tolerance_dimension, level, escalated_to,
              owner_ref, status, raised_by, raised_on, respond_by, deleted_at, risk_pid)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, 'open', $10, $11, $12, NULL, $13)
         RETURNING *",
    )
    .bind(Uuid::new_v4())
    .bind(plan)
    .bind(n.title)
    .bind(n.description)
    .bind(n.reason_kind)
    .bind(n.tolerance_dimension)
    .bind(level)
    .bind(n.escalated_to.or(default_to))
    .bind(n.owner_ref)
    .bind(caller.actor())
    .bind(today())
    .bind(n.respond_by)
    .bind(n.risk_pid)
    .fetch_one(tx.conn())
    .await?;
    event(&mut tx, row.pid, "raised", level, caller.actor(), None).await?;
    AuditModel::record_on(
        tx.conn(),
        row.pid,
        "escalation_raised",
        caller.actor(),
        Some(json!({ "plan_pid": plan, "level": level, "reason_kind": row.reason_kind })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    tell(ctx, &row, caller.actor(), false, "has been raised with you").await;
    Ok(Some(row))
}

/// `POST /api/plans/{pid}/escalations`: raise an escalation. Validates the draft, then inserts it (audited, with its first history entry). Reaches the plan only if it is readable; the `Draft` problems come back as one `422`.
#[debug_handler]
async fn raise(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
    Json(b): Json<Input>,
) -> Result<Response> {
    let plan = find_item(&ctx, &pid).await?;
    let now = today();
    let problems = rules::problems(&rules::Draft {
        title: &b.title,
        description: b.description.as_deref(),
        reason_kind: &b.reason_kind,
        tolerance_dimension: b.tolerance_dimension.as_deref(),
        escalated_to: b.escalated_to.as_deref(),
        owner_ref: b.owner_ref.as_deref(),
        respond_by: b.respond_by,
        today: now,
    });
    if !problems.is_empty() {
        return Err(unprocessable(&problems.join("; ")));
    }
    if let Some(risk) = b.risk_pid {
        if !risks_on(&ctx, plan.pid).await? {
            return Err(unprocessable(
                "risk_pid cannot be given: risks are switched off for this plan",
            ));
        }
        let here = sqlx::query(
            "SELECT 1 FROM risks WHERE pid = $1 AND plan_pid = $2 AND deleted_at IS NULL",
        )
        .bind(risk)
        .bind(plan.pid)
        .fetch_optional(crate::db::pool(&ctx))
        .await?;
        if here.is_none() {
            return Err(unprocessable("risk_pid must be a risk of this plan"));
        }
    }
    let row = insert(
        &ctx,
        &caller,
        plan.pid,
        New {
            title: b.title.trim().to_string(),
            description: trimmed(b.description.as_ref()),
            reason_kind: b.reason_kind.clone(),
            tolerance_dimension: b.tolerance_dimension.clone(),
            level: b.level,
            escalated_to: trimmed(b.escalated_to.as_ref()),
            owner_ref: trimmed(b.owner_ref.as_ref()),
            respond_by: b.respond_by,
            risk_pid: b.risk_pid,
        },
    )
    .await?;
    format::json(view(&row, now))
}

/// `GET /api/plans/{pid}/escalations?status=` query.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct StatusQuery {
    /// Status to filter by: one of the escalation statuses, or `live` for open plus acknowledged. Absent means every status.
    #[serde(default)]
    status: Option<String>,
}

/// Turn a `status` query value into the list of statuses to match; `None` means no filter and an unknown value is `422`.
fn status_filter(raw: Option<&str>) -> Result<Option<Vec<&'static str>>> {
    Ok(match raw {
        None => None,
        Some("live") => Some(vec!["open", "acknowledged"]),
        Some(s) => Some(vec![
            rules::STATUSES
                .iter()
                .find(|x| **x == s)
                .copied()
                .ok_or_else(|| {
                    unprocessable("status must be open, acknowledged, resolved, withdrawn or live")
                })?,
        ]),
    })
}

/// `GET /api/plans/{pid}/escalations`: the plan's escalations, newest first, optionally filtered by `?status=`.
#[debug_handler]
async fn list_plan(
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
    Query(q): Query<StatusQuery>,
) -> Result<Response> {
    let plan = find_item(&ctx, &pid).await?;
    let wanted = status_filter(q.status.as_deref())?;
    let mut query = sqlx::QueryBuilder::<sqlx::Postgres>::new(
        "SELECT * FROM escalations WHERE deleted_at IS NULL AND plan_pid = ",
    );
    query.push_bind(plan.pid);
    if let Some(w) = wanted {
        query.push(" AND status = ANY(").push_bind(w).push(")");
    }
    query.push(" ORDER BY id DESC");
    let now = today();
    let rows: Vec<escalations::Model> = query
        .build_query_as()
        .fetch_all(crate::db::pool(&ctx))
        .await?;
    format::json(json!({
        "plan_pid": plan.pid,
        "escalations": rows.iter().map(|e| view(e, now)).collect::<Vec<_>>(),
    }))
}

/// `GET /api/plans/{pid}/escalations/{epid}`: one escalation with its full history (`events`, oldest first).
#[debug_handler]
async fn get_one(
    State(ctx): State<AppContext>,
    Path((pid, epid)): Path<(String, String)>,
) -> Result<Response> {
    let plan = find_item(&ctx, &pid).await?;
    let e = find_escalation(&ctx, plan.pid, &epid).await?;
    let events = events_of(&ctx, e.pid).await?;
    let shown = risks_on(&ctx, plan.pid).await?;
    let mut out = view(&e, today());
    out["events"] = json!(events
        .iter()
        .map(|x| {
            let risk = x.risk.as_ref().filter(|_| shown);
            json!({ "event": x.event, "level": x.level, "actor": x.actor, "note": x.note, "risk": risk, "at": x.created_at })
        })
        .collect::<Vec<_>>());
    if e.risk_pid.is_some() && !shown {
        out["omitted"] = json!([{ "name": "risk", "reason": "module_disabled" }]);
    }
    format::json(out)
}

/// A note on an action.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct NoteBody {
    /// Optional free-text note recorded in the history; blank is treated as absent.
    #[serde(default)]
    note: Option<String>,
}

/// `POST …/resolve` body.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct ResolveBody {
    /// Outcome, one of the rules module's accepted outcomes.
    outcome: String,
    /// The written response to the escalation; trimmed and length-checked on use.
    response: String,
}

/// Apply `action` and record the event in one transaction.
async fn step(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
    e: escalations::Model,
    action: Action,
    event_name: &str,
    note: Option<String>,
    change: Change,
) -> Result<Response> {
    let row = advance(ctx, caller, e, action, event_name, note, change).await?;
    format::json(view(&row, today()))
}

/// What a step changes besides the status.
enum Change {
    /// Nothing else.
    Nothing,
    /// Up a level; the body there, when the path names one.
    Level(i32, Option<String>),
    /// Resolved: the outcome, the response and the day.
    Resolution(String, String, Date),
}

/// [`step`], answering the changed row.
async fn advance(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
    e: escalations::Model,
    action: Action,
    event_name: &str,
    note: Option<String>,
    change: Change,
) -> Result<escalations::Model> {
    let mut tx = crate::db::begin(ctx).await?;
    let e: escalations::Model =
        sqlx::query_as("SELECT * FROM escalations WHERE id = $1 FOR UPDATE")
            .bind(e.id)
            .fetch_one(tx.conn())
            .await?;
    // The rules module owns the state machine; an illegal move is a 409, not a silent no-op.
    let status = rules::apply(&e.status, action).map_err(|m| conflict(&m))?;
    let pid = e.pid;
    // Only the status and the columns this step changes are written.
    let mut q = sqlx::QueryBuilder::<sqlx::Postgres>::new("UPDATE escalations SET status = ");
    q.push_bind(status.to_string());
    match change {
        Change::Nothing => {}
        Change::Level(level, body) => {
            q.push(", level = ").push_bind(level);
            if let Some(body) = body {
                q.push(", escalated_to = ").push_bind(body);
            }
        }
        Change::Resolution(outcome, response, on) => {
            q.push(", outcome = ")
                .push_bind(outcome)
                .push(", response = ")
                .push_bind(response)
                .push(", resolved_on = ")
                .push_bind(on);
        }
    }
    q.push(" WHERE id = ").push_bind(e.id).push(" RETURNING *");
    let row: escalations::Model = q.build_query_as().fetch_one(tx.conn()).await?;
    event(
        &mut tx,
        pid,
        event_name,
        row.level,
        caller.actor(),
        note.clone(),
    )
    .await?;
    // Only acknowledgement and resolution carry a payload worth keeping in the audit entry.
    let snapshot = match event_name {
        "acknowledged" => Some(json!({ "level": row.level, "note": note })),
        "resolved" => Some(json!({ "outcome": row.outcome, "response": row.response })),
        _ => None,
    };
    AuditModel::record_on(
        tx.conn(),
        pid,
        &format!("escalation_{event_name}"),
        caller.actor(),
        snapshot,
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    let what = match event_name {
        "acknowledged" => "has been acknowledged",
        "level_raised" => "has been taken up a level",
        "resolved" => "has been resolved",
        _ => "has been withdrawn",
    };
    tell(ctx, &row, caller.actor(), true, what).await;
    Ok(row)
}

/// `403` unless the caller holds the escalation right for `area` (CF-4).
fn require_right(caller: &MaybeAuthUser, area: &str, what: &str, attribute: &str) -> Result<()> {
    if crate::auth::area_allows(caller, area, authentication_verifier::Action::Write) {
        return Ok(());
    }
    Err(Error::CustomError(
        StatusCode::FORBIDDEN,
        ErrorDetail::new(
            "forbidden",
            format!("{what} an escalation needs access=admin or escalation={attribute}"),
        ),
    ))
}

/// `POST …/{epid}/acknowledge`: acknowledge at the current level. Needs the acknowledgement right; audited as `escalation_acknowledged`.
#[debug_handler]
async fn acknowledge(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path((pid, epid)): Path<(String, String)>,
    Json(b): Json<NoteBody>,
) -> Result<Response> {
    require_right(
        &caller,
        crate::auth::ESCALATION_ACKNOWLEDGEMENT,
        "acknowledging",
        "acknowledge",
    )?;
    let plan = find_item(&ctx, &pid).await?;
    let e = find_escalation(&ctx, plan.pid, &epid).await?;
    step(
        &ctx,
        &caller,
        e,
        Action::Acknowledge,
        "acknowledged",
        trimmed(b.note.as_ref()),
        Change::Nothing,
    )
    .await
}

/// `POST …/{epid}/raise-level`: take the escalation up the next level of the governance path. A note of at least the minimum response length is required, because going up needs a stated reason. Audited as `escalation_level_raised`.
#[debug_handler]
async fn raise_level(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path((pid, epid)): Path<(String, String)>,
    Json(b): Json<NoteBody>,
) -> Result<Response> {
    let plan = find_item(&ctx, &pid).await?;
    let e = find_escalation(&ctx, plan.pid, &epid).await?;
    let note = trimmed(b.note.as_ref()).filter(|n| n.chars().count() >= rules::RESPONSE_MIN);
    let Some(note) = note else {
        return Err(unprocessable(&format!(
            "say why it is going up a level (a note of at least {} characters)",
            rules::RESPONSE_MIN
        )));
    };
    let path = path_of(&ctx, &caller, plan.pid).await?;
    let (level, body) = rules::next_level(e.level, &path).map_err(|m| conflict(&m))?;
    step(
        &ctx,
        &caller,
        e,
        Action::RaiseLevel,
        "level_raised",
        Some(note),
        Change::Level(level, body),
    )
    .await
}

/// `POST …/{epid}/resolve`: resolve with an outcome and response. Needs the resolution right; audited as `escalation_resolved`.
#[debug_handler]
async fn resolve(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path((pid, epid)): Path<(String, String)>,
    Json(b): Json<ResolveBody>,
) -> Result<Response> {
    require_right(
        &caller,
        crate::auth::ESCALATION_RESOLUTION,
        "resolving",
        "resolve",
    )?;
    let plan = find_item(&ctx, &pid).await?;
    let e = find_escalation(&ctx, plan.pid, &epid).await?;
    let row = resolve_row(&ctx, &caller, e, &b).await?;
    format::json(view(&row, today()))
}

/// Check a resolution and record it.
async fn resolve_row(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
    e: escalations::Model,
    b: &ResolveBody,
) -> Result<escalations::Model> {
    let mut problems = Vec::new();
    if !rules::OUTCOMES.contains(&b.outcome.as_str()) {
        problems.push(format!("outcome must be one of {:?}", rules::OUTCOMES));
    }
    let response = b.response.trim().to_string();
    if response.chars().count() < rules::RESPONSE_MIN || response.chars().count() > 10_000 {
        problems.push(format!(
            "response is {} to 10000 characters",
            rules::RESPONSE_MIN
        ));
    }
    if !problems.is_empty() {
        return Err(unprocessable(&problems.join("; ")));
    }
    let outcome = b.outcome.clone();
    let on = today();
    advance(
        ctx,
        caller,
        e,
        Action::Resolve,
        "resolved",
        Some(response.clone()),
        Change::Resolution(outcome, response, on),
    )
    .await
}

/// The history of one escalation, oldest first.
async fn events_of(ctx: &AppContext, esc: Uuid) -> Result<Vec<escalation_events::Model>> {
    Ok(
        sqlx::query_as("SELECT * FROM escalation_events WHERE escalation_pid = $1 ORDER BY id")
            .bind(esc)
            .fetch_all(crate::db::pool(ctx))
            .await?,
    )
}

/// The acknowledgement the escalation has now: the last `acknowledged` event after the last
/// `level_raised` (taking it up a level sends it back to `open`, so the new level has not seen it).
fn current_acknowledgement(
    e: &escalations::Model,
    events: &[escalation_events::Model],
) -> Option<Value> {
    // Taking it up a level resets it to open, so only acknowledgements after the last level change count.
    let since = events
        .iter()
        .rposition(|x| x.event == "level_raised")
        .map_or(0, |i| i + 1);
    events[since..]
        .iter()
        .rfind(|x| x.event == "acknowledged")
        .map(|x| {
            json!({ "escalation_pid": e.pid, "plan_pid": e.plan_pid, "level": x.level,
                "acknowledged_by": x.actor, "acknowledged_at": x.created_at, "note": x.note })
        })
}

/// The resolution of a resolved escalation.
fn current_resolution(
    e: &escalations::Model,
    events: &[escalation_events::Model],
) -> Option<Value> {
    if e.status != "resolved" {
        return None;
    }
    let by = events.iter().rfind(|x| x.event == "resolved");
    Some(
        json!({ "escalation_pid": e.pid, "plan_pid": e.plan_pid, "outcome": e.outcome,
        "response": e.response, "resolved_on": e.resolved_on,
        "resolved_by": by.and_then(|x| x.actor.clone()), "resolved_at": by.map(|x| x.created_at) }),
    )
}

/// The `404` answered when an escalation has no acknowledgement or resolution yet, naming which.
fn no_such(what: &str) -> Error {
    Error::CustomError(
        StatusCode::NOT_FOUND,
        ErrorDetail::new("not_found", format!("this escalation has no {what} (yet)")),
    )
}

/// `GET …/{epid}/acknowledgement`: who acknowledged it at its current level, when, and what they said.
#[debug_handler]
async fn get_acknowledgement(
    State(ctx): State<AppContext>,
    Path((pid, epid)): Path<(String, String)>,
) -> Result<Response> {
    let plan = find_item(&ctx, &pid).await?;
    let e = find_escalation(&ctx, plan.pid, &epid).await?;
    let events = events_of(&ctx, e.pid).await?;
    let ack = current_acknowledgement(&e, &events).ok_or_else(|| no_such("acknowledgement"))?;
    format::json(ack)
}

/// `PUT …/{epid}/acknowledgement` body `{note?}`: acknowledge it. Repeating it changes nothing and
/// answers the acknowledgement already there.
#[debug_handler]
async fn put_acknowledgement(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path((pid, epid)): Path<(String, String)>,
    Json(b): Json<NoteBody>,
) -> Result<Response> {
    require_right(
        &caller,
        crate::auth::ESCALATION_ACKNOWLEDGEMENT,
        "acknowledging",
        "acknowledge",
    )?;
    let plan = find_item(&ctx, &pid).await?;
    let e = find_escalation(&ctx, plan.pid, &epid).await?;
    let events = events_of(&ctx, e.pid).await?;
    if let Some(existing) = current_acknowledgement(&e, &events) {
        return format::json(existing);
    }
    let row = advance(
        &ctx,
        &caller,
        e,
        Action::Acknowledge,
        "acknowledged",
        trimmed(b.note.as_ref()),
        Change::Nothing,
    )
    .await?;
    let events = events_of(&ctx, row.pid).await?;
    format::json(current_acknowledgement(&row, &events).ok_or_else(|| no_such("acknowledgement"))?)
}

/// `GET …/{epid}/resolution`: the outcome and response, who resolved it and when.
#[debug_handler]
async fn get_resolution(
    State(ctx): State<AppContext>,
    Path((pid, epid)): Path<(String, String)>,
) -> Result<Response> {
    let plan = find_item(&ctx, &pid).await?;
    let e = find_escalation(&ctx, plan.pid, &epid).await?;
    let events = events_of(&ctx, e.pid).await?;
    format::json(current_resolution(&e, &events).ok_or_else(|| no_such("resolution"))?)
}

/// `PUT …/{epid}/resolution` body `{outcome, response}`: resolve it. Repeating the same resolution
/// answers the one already there; a different one is `409`, because a resolution is a record and is not
/// overwritten (the history keeps it, and so does the audit trail).
#[debug_handler]
async fn put_resolution(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path((pid, epid)): Path<(String, String)>,
    Json(b): Json<ResolveBody>,
) -> Result<Response> {
    require_right(
        &caller,
        crate::auth::ESCALATION_RESOLUTION,
        "resolving",
        "resolve",
    )?;
    let plan = find_item(&ctx, &pid).await?;
    let e = find_escalation(&ctx, plan.pid, &epid).await?;
    let row = if e.status == "resolved" {
        let same = e.outcome.as_deref() == Some(b.outcome.as_str())
            && e.response.as_deref() == Some(b.response.trim());
        if !same {
            return Err(conflict(
                "this escalation is already resolved with a different outcome or response; a resolution is not overwritten",
            ));
        }
        e
    } else {
        resolve_row(&ctx, &caller, e, &b).await?
    };
    let events = events_of(&ctx, row.pid).await?;
    format::json(current_resolution(&row, &events).ok_or_else(|| no_such("resolution"))?)
}

/// `POST …/{epid}/withdraw`: the raiser withdraws it. Audited as `escalation_withdrawn`; no extra right is required beyond reaching the plan.
#[debug_handler]
async fn withdraw(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path((pid, epid)): Path<(String, String)>,
    Json(b): Json<NoteBody>,
) -> Result<Response> {
    let plan = find_item(&ctx, &pid).await?;
    let e = find_escalation(&ctx, plan.pid, &epid).await?;
    step(
        &ctx,
        &caller,
        e,
        Action::Withdraw,
        "withdrawn",
        trimmed(b.note.as_ref()),
        Change::Nothing,
    )
    .await
}

/// `GET /api/escalations?status=&plan=&overdue=` query.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct RegisterQuery {
    /// Status filter, as for the per-plan list.
    #[serde(default)]
    status: Option<String>,
    /// Restrict to one plan pid.
    #[serde(default)]
    plan: Option<String>,
    /// When true, only escalations past `respond_by` that are still live.
    #[serde(default)]
    overdue: Option<bool>,
}

/// `GET /api/escalations`: the register across the plans the caller can read, newest first.
#[debug_handler]
async fn register(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Query(q): Query<RegisterQuery>,
) -> Result<Response> {
    let wanted = status_filter(q.status.as_deref())?;
    let mut query = sqlx::QueryBuilder::<sqlx::Postgres>::new(
        "SELECT * FROM escalations WHERE deleted_at IS NULL",
    );
    if let Some(w) = wanted {
        query.push(" AND status = ANY(").push_bind(w).push(")");
    }
    if let Some(p) = q.plan.as_deref() {
        let plan = Uuid::parse_str(p).map_err(|_| unprocessable("plan must be a plan pid"))?;
        query.push(" AND plan_pid = ").push_bind(plan);
    }
    query.push(" ORDER BY id DESC");
    let rows: Vec<escalations::Model> = query
        .build_query_as()
        .fetch_all(crate::db::pool(&ctx))
        .await?;
    let mut plan_pids: Vec<Uuid> = rows.iter().map(|e| e.plan_pid).collect();
    plan_pids.sort();
    plan_pids.dedup();
    // Rows of plans the caller cannot read are dropped before counting, so they add to no total.
    let readable = super::plan_access::readable_plans(&ctx, &caller, &plan_pids).await;
    let names: std::collections::HashMap<Uuid, String> =
        sqlx::query_as::<_, PlanName>("SELECT pid, name FROM plans WHERE pid = ANY($1)")
            .bind(plan_pids)
            .fetch_all(crate::db::pool(&ctx))
            .await?
            .into_iter()
            .map(|p| (p.pid, p.name))
            .collect();
    let now = today();
    let mut counts = std::collections::BTreeMap::new();
    let mut overdue = 0_u64;
    let mut out = Vec::new();
    for e in rows.iter().filter(|e| readable.contains(&e.plan_pid)) {
        let late = rules::is_overdue(&e.status, e.respond_by, now);
        if q.overdue == Some(true) && !late {
            continue;
        }
        *counts.entry(e.status.clone()).or_insert(0_u64) += 1;
        overdue += u64::from(late);
        let mut v = view(e, now);
        v["plan_name"] = json!(names.get(&e.plan_pid));
        out.push(v);
    }
    format::json(json!({ "escalations": out, "counts": counts, "overdue": overdue }))
}

/// A plan's pid and name.
#[derive(sqlx::FromRow)]
struct PlanName {
    /// The plan's pid.
    pid: Uuid,
    /// The plan's name.
    name: String,
}

/// The escalation routes.
#[must_use]
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/escalations", get(register))
        .add("/plans/{pid}/escalations", post(raise))
        .add("/plans/{pid}/escalations", get(list_plan))
        .add("/plans/{pid}/escalations/{epid}", get(get_one))
        .add(
            "/plans/{pid}/escalations/{epid}/acknowledge",
            post(acknowledge),
        )
        .add(
            "/plans/{pid}/escalations/{epid}/raise-level",
            post(raise_level),
        )
        .add("/plans/{pid}/escalations/{epid}/resolve", post(resolve))
        .add(
            "/plans/{pid}/escalations/{epid}/acknowledgement",
            get(get_acknowledgement).put(put_acknowledgement),
        )
        .add(
            "/plans/{pid}/escalations/{epid}/resolution",
            get(get_resolution).put(put_resolution),
        )
        .add("/plans/{pid}/escalations/{epid}/withdraw", post(withdraw))
}
