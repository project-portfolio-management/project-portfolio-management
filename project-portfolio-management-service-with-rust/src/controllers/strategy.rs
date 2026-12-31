//! PPM Phase-C strategy controllers (spec/15-roadmap PPM-2/4/5/11):
//! the idea funnel, what-if scenarios, OKR objectives + weighted
//! plan mappings, and value-realization benefits. Pure rules
//! live in [`crate::strategy`]; every mutation audits; nothing here
//! feeds the matcher (§8 partition rule).

use std::collections::{HashMap, HashSet};

use super::conflict;
use super::unprocessable;
use crate::prelude::*;
use serde::Deserialize;
use uuid::Uuid;

use super::governance::valid_ref;
use super::plans::parse_kind_label;
use super::prioritization;
use crate::auth::MaybeAuthUser;
use crate::governance as gov_rules;
use crate::models::_entities::{
    benefits, budget_lines, ideas, objective_links, objectives, plans, proposals, risks, scenarios,
};
use crate::models::audit_logs::Model as AuditModel;
use crate::strategy as rules;
use crate::validation::MAX_TEXT_LEN;

/// Generic active-row-by-pid finder over a strategy entity.
macro_rules! find_active {
    ($fn_name:ident, $module:ident) => {
        async fn $fn_name(ctx: &AppContext, pid: &str) -> Result<$module::Model> {
            let pid = super::parse_pid(pid)?;
            sqlx::query_as(concat!(
                "SELECT * FROM ",
                stringify!($module),
                " WHERE pid = $1 AND deleted_at IS NULL LIMIT 1"
            ))
            .bind(pid)
            .fetch_optional(crate::db::pool(ctx))
            .await?
            .ok_or(Error::NotFound)
        }
    };
}

/// An idea that was open when it was read, and is not when the write comes (AU-134).
fn decided_meanwhile() -> Error {
    unprocessable("the idea is no longer open")
}

find_active!(find_idea, ideas);
find_active!(find_scenario, scenarios);
find_active!(find_objective, objectives);

/// `POST /api/ideas` body.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct IdeaPayload {
    /// Idea headline; required, shown in lists and copied to the proposal on conversion.
    title: String,
    /// Optional longer pitch text; `None` when the author gave none.
    #[serde(default)]
    pitch: Option<String>,
    /// Free-form tags; empty when none were supplied.
    #[serde(default)]
    tags: Vec<String>,
}

/// `POST /api/ideas` — capture an idea (status `open`, zero votes).
#[debug_handler]
async fn create_idea(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Json(payload): Json<IdeaPayload>,
) -> Result<Response> {
    if payload.title.trim().is_empty() || crate::validation::too_long(&payload.title, MAX_TEXT_LEN)
    {
        return Err(unprocessable("title is required (and capped)"));
    }
    if payload.tags.len() > 32
        || payload
            .tags
            .iter()
            .any(|t| t.trim().is_empty() || crate::validation::too_long(t, 64))
    {
        return Err(unprocessable(
            "tags: at most 32, non-blank, each ≤ 64 chars",
        ));
    }
    let row_pid = Uuid::new_v4();
    let mut tx = crate::db::begin(&ctx).await?;
    // The columns the insert set before SQ-1, no more.
    sqlx::query(
        "INSERT INTO ideas (pid, title, pitch, tags, votes, status, converted_proposal_pid, deleted_at)
         VALUES ($1, $2, $3, $4, 0, 'open', NULL, NULL)",
    )
    .bind(row_pid)
    .bind(&payload.title)
    .bind(&payload.pitch)
    .bind(serde_json::json!(payload.tags))
    .execute(tx.conn())
    .await?;
    AuditModel::record_on(tx.conn(), row_pid, "idea_captured", caller.actor(), None)
        .await
        .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(serde_json::json!({ "pid": row_pid.to_string() }))
}

/// `GET /api/ideas?status=` — most-voted first (default: open).
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct IdeaParams {
    /// Status filter (`open`, `converted`, `dismissed`); absent means `open`.
    #[serde(default)]
    status: Option<String>,
}

/// The most ideas one answer lists.
const IDEAS_LISTED: usize = 200;

/// `GET /api/ideas` — list ideas of one status, most-voted first, at most 200; the header `x-list-truncated: true` says that there are more. Read-only and not audited.
#[debug_handler]
async fn list_ideas(
    State(ctx): State<AppContext>,
    Query(params): Query<IdeaParams>,
) -> Result<Response> {
    // Bounded to the most-voted 200 so an unbounded table cannot produce an unbounded response.
    let status = params.status.unwrap_or_else(|| "open".to_string());
    // In the database's order before the stable sort, as before (no `ORDER BY`).
    let mut rows: Vec<ideas::Model> =
        sqlx::query_as("SELECT * FROM ideas WHERE deleted_at IS NULL AND status = $1")
            .bind(status)
            .fetch_all(crate::db::pool(&ctx))
            .await?;
    rows.sort_by_key(|i| -i.votes);
    let truncated = super::cut(&mut rows, IDEAS_LISTED);
    Ok(super::say_cut(format::json(rows)?, truncated))
}

/// `POST /api/ideas/{pid}/vote` — +1.
#[debug_handler]
async fn vote_idea(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
) -> Result<Response> {
    let idea = find_idea(&ctx, &pid).await?;
    if idea.status != "open" {
        return Err(unprocessable("only open ideas take votes"));
    }
    let row_pid = idea.pid;
    if idea.votes == i32::MAX {
        return Err(unprocessable(
            "the idea already has the largest number of votes",
        ));
    }
    let mut tx = crate::db::begin(&ctx).await?;
    // Counted by the database, so that no vote cast at the same moment is lost (AU-134).
    let row: ideas::Model = sqlx::query_as(
        "UPDATE ideas SET votes = votes + 1 WHERE id = $1 AND status = 'open' AND deleted_at IS NULL RETURNING *",
    )
    .bind(idea.id)
    .fetch_optional(tx.conn())
    .await?
    .ok_or_else(decided_meanwhile)?;
    AuditModel::record_on(tx.conn(), row_pid, "idea_voted", caller.actor(), None)
        .await
        .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(row)
}

/// `POST /api/ideas/{pid}/dismiss`.
#[debug_handler]
async fn dismiss_idea(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
) -> Result<Response> {
    let idea = find_idea(&ctx, &pid).await?;
    if idea.status != "open" {
        return Err(unprocessable(&format!("idea is {}", idea.status)));
    }
    let row_pid = idea.pid;
    let mut tx = crate::db::begin(&ctx).await?;
    let row: ideas::Model = sqlx::query_as(
        "UPDATE ideas SET status = 'dismissed' WHERE id = $1 AND status = 'open' AND deleted_at IS NULL RETURNING *",
    )
    .bind(idea.id)
    .fetch_optional(tx.conn())
    .await?
    .ok_or_else(decided_meanwhile)?;
    AuditModel::record_on(tx.conn(), row_pid, "idea_dismissed", caller.actor(), None)
        .await
        .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(row)
}

/// `POST /api/ideas/{pid}/convert` — mint a **draft proposal** from
/// an open idea (the funnel's next stage: idea → proposal → work
/// item; PPM-2).
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct ConvertPayload {
    /// Optional descriptive kind label for the eventual plan. Blank means
    /// "no kind"; a non-blank value must be a recognized kind label.
    kind_target: String,
    /// Optional sponsor reference (a `person:`, `worker:` or `organization:` URN, never a free-text name); `None` leaves the proposal without a sponsor.
    #[serde(default)]
    sponsor_ref: Option<String>,
}

/// `POST /api/ideas/{pid}/convert` — turn an open idea into a draft proposal and mark the idea `converted`, in one transaction with an `idea_converted` audit record. Rejects ideas that are not open.
#[debug_handler]
async fn convert_idea(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
    Json(payload): Json<ConvertPayload>,
) -> Result<Response> {
    if !payload.kind_target.trim().is_empty() && parse_kind_label(&payload.kind_target).is_none() {
        return Err(unprocessable(
            "kind_target, when set, must be one of portfolio/project/product/program/practice/process/purpose/pathway/proposal",
        ));
    }
    if let Some(sponsor) = payload.sponsor_ref.as_deref()
        && !valid_ref(sponsor, &["person", "worker", "organization"])
    {
        return Err(unprocessable(
            "sponsor_ref must be a person:/worker:/organization: URN",
        ));
    }
    let idea = find_idea(&ctx, &pid).await?;
    if idea.status != "open" {
        return Err(unprocessable(&format!("idea is {}", idea.status)));
    }
    // Create the proposal and flip the idea in one transaction so a half-converted idea cannot exist.
    let proposal_pid = Uuid::new_v4();
    let mut tx = crate::db::begin(&ctx).await?;
    // The columns the insert set before SQ-1, no more (`external_ask` and `tradeoff` are the table's defaults).
    sqlx::query(
        "INSERT INTO proposals (pid, title, summary, kind_target, sponsor_ref, strategic_rationale, requested_minor,
             currency, status, promoted_plan_pid, deleted_at)
         VALUES ($1, $2, $3, $4, $5, NULL, NULL, NULL, 'draft', NULL, NULL)",
    )
    .bind(proposal_pid)
    .bind(&idea.title)
    .bind(&idea.pitch)
    .bind(&payload.kind_target)
    .bind(&payload.sponsor_ref)
    .execute(tx.conn())
    .await?;
    let idea_pid = idea.pid;
    // Only an idea that is still open: with no row back, the proposal goes too (AU-134).
    let (row_pid, row_status): (Uuid, String) = sqlx::query_as(
        "UPDATE ideas SET status = 'converted', converted_proposal_pid = $1
         WHERE id = $2 AND status = 'open' AND deleted_at IS NULL
         RETURNING pid, status",
    )
    .bind(proposal_pid)
    .bind(idea.id)
    .fetch_optional(tx.conn())
    .await?
    .ok_or_else(decided_meanwhile)?;
    let snapshot = serde_json::json!({
        "proposal_pid": proposal_pid.to_string(),
        "kind_target": payload.kind_target,
        "provenance": "idea",
    });
    AuditModel::record_on(
        tx.conn(),
        idea_pid,
        "idea_converted",
        caller.actor(),
        Some(snapshot),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(serde_json::json!({
        "pid": row_pid.to_string(),
        "status": row_status,
        "proposal_pid": proposal_pid.to_string(),
    }))
}

/// `POST /api/scenarios` body.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct ScenarioPayload {
    /// Scenario name; required and length-capped.
    name: String,
    /// Optional description of what the scenario explores.
    #[serde(default)]
    description: Option<String>,
    /// Plans (existing, live, visible to the caller) included as members, each named once.
    #[serde(default)]
    plan_pids: Vec<Uuid>,
    /// Proposals (existing, live, visible to the caller) included as members, each named once.
    #[serde(default)]
    proposal_pids: Vec<Uuid>,
    /// Optional budget ceiling in minor currency units; `None` means no cap. Requires `currency`.
    #[serde(default)]
    budget_cap_minor: Option<i64>,
    /// ISO 4217 code the cap is expressed in; required whenever `budget_cap_minor` is set.
    #[serde(default)]
    currency: Option<String>,
    /// Members that a generated or edited scenario must keep, each named once; informational input to feasibility checks.
    #[serde(default)]
    must_include: Vec<Uuid>,
}

/// `POST /api/scenarios` — a named candidate portfolio (draft).
#[debug_handler]
async fn create_scenario(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Json(payload): Json<ScenarioPayload>,
) -> Result<Response> {
    let mut problems = Vec::new();
    if payload.name.trim().is_empty() || crate::validation::too_long(&payload.name, MAX_TEXT_LEN) {
        problems.push("name is required (and capped)".to_string());
    }
    if payload.plan_pids.len() + payload.proposal_pids.len() > 256 {
        problems.push("at most 256 members".to_string());
    }
    // A member counts once: named twice, its cost and exposure would be doubled (AU-202).
    for (list, pids) in [
        ("plan_pids", &payload.plan_pids),
        ("proposal_pids", &payload.proposal_pids),
        ("must_include", &payload.must_include),
    ] {
        for pid in rules::named_twice(pids) {
            problems.push(format!("{list} names {pid} more than once"));
        }
    }
    if payload.budget_cap_minor.is_some() {
        match payload.currency.as_deref() {
            Some(code) if gov_rules::valid_currency(code) => {}
            _ => problems.push("currency (ISO 4217) is required with budget_cap_minor".to_string()),
        }
    }
    let fence = super::plan_access::HiddenScope::of(&ctx, &caller).await?;
    // Every named member must exist (unknown pids listed at once). One the caller may
    // not see is unknown to them too.
    // One query per kind, not one per named member (CQ-11).
    // Only the pids are read; the named pids bound as one array.
    let live_plans: HashSet<Uuid> = sqlx::query_scalar::<_, Uuid>(
        "SELECT pid FROM plans WHERE pid = ANY($1) AND deleted_at IS NULL",
    )
    .bind(&payload.plan_pids)
    .fetch_all(crate::db::pool(&ctx))
    .await?
    .into_iter()
    .collect();
    for pid in &rules::each_once(payload.plan_pids.clone()) {
        if fence.plan(pid) || !live_plans.contains(pid) {
            problems.push(format!("unknown plan {pid}"));
        }
    }
    // Only the pid and the plan it was promoted to are read.
    let visible_proposals: HashSet<Uuid> = sqlx::query_as::<_, (Uuid, Option<Uuid>)>(
        "SELECT pid, promoted_plan_pid FROM proposals WHERE pid = ANY($1) AND deleted_at IS NULL",
    )
    .bind(&payload.proposal_pids)
    .fetch_all(crate::db::pool(&ctx))
    .await?
    .into_iter()
    .filter(|(_, promoted)| !promoted.is_some_and(|plan| fence.plan(&plan)))
    .map(|(pid, _)| pid)
    .collect();
    for pid in &rules::each_once(payload.proposal_pids.clone()) {
        if !visible_proposals.contains(pid) {
            problems.push(format!("unknown proposal {pid}"));
        }
    }
    if !problems.is_empty() {
        return Err(unprocessable(&problems.join("; ")));
    }
    let row_pid = Uuid::new_v4();
    let mut tx = crate::db::begin(&ctx).await?;
    insert_scenario(
        &mut tx,
        row_pid,
        &payload.name,
        payload.description.as_deref(),
        &serde_json::json!({
            "plan_pids": payload.plan_pids,
            "proposal_pids": payload.proposal_pids,
        }),
        payload.budget_cap_minor,
        payload.currency.as_deref(),
        &serde_json::json!(payload.must_include),
    )
    .await?;
    AuditModel::record_on(tx.conn(), row_pid, "scenario_created", caller.actor(), None)
        .await
        .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(serde_json::json!({ "pid": row_pid.to_string() }))
}

/// Insert a `draft` scenario: the columns the insert set before SQ-1, no more.
#[expect(clippy::too_many_arguments)] // one per column written
async fn insert_scenario(
    tx: &mut crate::db::Tx,
    pid: Uuid,
    name: &str,
    description: Option<&str>,
    members: &serde_json::Value,
    budget_cap_minor: Option<i64>,
    currency: Option<&str>,
    must_include: &serde_json::Value,
) -> std::result::Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO scenarios (pid, name, description, members, budget_cap_minor, currency, must_include, status,
             committed_at, deleted_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, 'draft', NULL, NULL)",
    )
    .bind(pid)
    .bind(name)
    .bind(description)
    .bind(members)
    .bind(budget_cap_minor)
    .bind(currency)
    .bind(must_include)
    .execute(tx.conn())
    .await?;
    Ok(())
}

/// `GET /api/scenarios`.
#[debug_handler]
async fn list_scenarios(State(ctx): State<AppContext>, caller: MaybeAuthUser) -> Result<Response> {
    let fence = super::plan_access::HiddenScope::of(&ctx, &caller).await?;
    let rows: Vec<scenarios::Model> =
        sqlx::query_as("SELECT * FROM scenarios WHERE deleted_at IS NULL ORDER BY id")
            .fetch_all(crate::db::pool(&ctx))
            .await?;
    // A scenario's member list names plans: the ones the caller may not see are not in it.
    let hidden = hidden_members(&mut crate::db::pool(&ctx), &fence, &rows).await?;
    let out: Vec<scenarios::Model> = rows
        .into_iter()
        .map(|mut s| {
            s.members = without(&s.members, &hidden);
            s.must_include = without(&s.must_include, &hidden);
            s
        })
        .collect();
    format::json(out)
}

/// The plans and proposals named by `scenarios` that the caller may not see.
async fn hidden_members(
    db: &mut impl crate::db::Session,
    fence: &super::plan_access::HiddenScope,
    scenarios: &[scenarios::Model],
) -> Result<HashSet<Uuid>> {
    let mut hidden = HashSet::new();
    if fence.is_empty() {
        return Ok(hidden);
    }
    let mut proposals_named: Vec<Uuid> = Vec::new();
    for s in scenarios {
        for pid in uuids_in(&s.members, "plan_pids") {
            if fence.plan(&pid) {
                hidden.insert(pid);
            }
        }
        proposals_named.extend(uuids_in(&s.members, "proposal_pids"));
    }
    // Deleted ones included, as before; only the pid and the plan it was promoted to are read.
    for (pid, promoted) in sqlx::query_as::<_, (Uuid, Option<Uuid>)>(
        "SELECT pid, promoted_plan_pid FROM proposals WHERE pid = ANY($1)",
    )
    .bind(proposals_named)
    .fetch_all(db.ex())
    .await?
    {
        if promoted.is_some_and(|plan| fence.plan(&plan)) {
            hidden.insert(pid);
        }
    }
    Ok(hidden)
}

/// Reads a list of UUIDs stored under `key` in a JSON members document; a missing key or malformed value yields an empty list rather than an error.
fn uuids_in(v: &serde_json::Value, key: &str) -> Vec<Uuid> {
    v.get(key)
        .and_then(|x| serde_json::from_value(x.clone()).ok())
        .unwrap_or_default()
}

/// `v` with every pid in `hidden` removed from its lists (or from itself, if a list).
fn without(v: &serde_json::Value, hidden: &HashSet<Uuid>) -> serde_json::Value {
    match v {
        serde_json::Value::Array(a) => serde_json::Value::Array(
            a.iter()
                .filter(|x| {
                    !x.as_str()
                        .and_then(|s| Uuid::parse_str(s).ok())
                        .is_some_and(|u| hidden.contains(&u))
                })
                .cloned()
                .collect(),
        ),
        serde_json::Value::Object(m) => serde_json::Value::Object(
            m.iter()
                .map(|(k, x)| (k.clone(), without(x, hidden)))
                .collect(),
        ),
        other => other.clone(),
    }
}

/// An evaluation plus its provenance: when it ran and which live rows
/// it read, each with its own `updated_at` (T-28a) — so two
/// evaluations of the same scenario a week apart can say why they
/// disagree, instead of differing silently.
pub(crate) struct EvaluationResult {
    /// The rule-engine verdict for the scenario.
    pub evaluation: rules::Evaluation,
    /// When the evaluation ran (UTC), so repeated evaluations can be told apart.
    pub as_of: crate::datetime::Timestamp,
    /// Each live row the evaluation read, with its `updated_at`, as provenance.
    pub inputs_read: Vec<rules::InputRead>,
}

/// What the live members of a scenario bring to it, and the rows that say so.
struct MemberFacts {
    /// One for each live member: the plans in the order given, then the proposals.
    members: Vec<rules::MemberFact>,
    /// The members that were deleted, in the same order.
    deleted: Vec<Uuid>,
    /// The rows read: for each plan its budget lines, risks and links, then the proposals.
    inputs_read: Vec<rules::InputRead>,
}

/// `rows` by the plan each belongs to, in their order.
fn by_plan<T>(rows: Vec<T>, plan: impl Fn(&T) -> Uuid) -> HashMap<Uuid, Vec<T>> {
    let mut out: HashMap<Uuid, Vec<T>> = HashMap::new();
    for row in rows {
        out.entry(plan(&row)).or_default().push(row);
    }
    out
}

/// One plan's facts, from its own rows; the rows go to `inputs_read`.
fn plan_member_fact(
    pid: Uuid,
    budgets: &[budget_lines::Model],
    risk_rows: &[risks::Model],
    link_rows: &[objective_links::Model],
    inputs_read: &mut Vec<rules::InputRead>,
) -> Result<rules::MemberFact> {
    let mut read = |kind: &'static str, pid: Uuid, updated_at: crate::datetime::OffsetDateTime| {
        inputs_read.push(rules::InputRead {
            kind,
            pid,
            updated_at: updated_at.to_utc(),
        });
    };
    let mut planned: Vec<(String, i64)> = Vec::new();
    for line in budgets {
        match planned.iter_mut().find(|(c, _)| *c == line.currency) {
            Some((_, total)) => {
                *total =
                    super::or_overflow(total.checked_add(line.planned_minor), "planned amounts")?;
            }
            None => planned.push((line.currency.clone(), line.planned_minor)),
        }
        read("budget_line", line.pid, line.updated_at);
    }
    for risk in risk_rows {
        read("risk", risk.pid, risk.updated_at);
    }
    for link in link_rows {
        read("objective_link", link.pid, link.updated_at);
    }
    Ok(rules::MemberFact {
        pid,
        planned_by_currency: planned,
        open_exposure: risk_rows
            .iter()
            .filter(|r| matches!(r.status.as_str(), "open" | "mitigating"))
            .map(|r| r.probability * r.impact)
            .sum(),
        alignment_weight: link_rows.iter().map(|l| l.weight).sum(),
    })
}

/// Read what every live member brings, one statement for each kind of row, however many members there are (AU-206).
async fn member_facts(
    db: &mut impl crate::db::Session,
    commit: bool,
    plan_pids: &[Uuid],
    proposal_pids: &[Uuid],
) -> Result<MemberFacts> {
    // Keep the read-only paths lock-free. On commit, hold exactly the rows the calculation uses.
    macro_rules! input {
        ($sql:literal, $lock:literal) => {
            if commit { concat!($sql, $lock) } else { $sql }
        };
    }
    // The rows of a deleted plan are still there; they count for nothing (AU-139).
    let live: HashSet<Uuid> = sqlx::query_scalar(input!(
        "SELECT pid FROM plans WHERE pid = ANY($1) AND deleted_at IS NULL ORDER BY id",
        " FOR UPDATE"
    ))
    .bind(plan_pids)
    .fetch_all(db.ex())
    .await?
    .into_iter()
    .collect();
    let plans: Vec<Uuid> = live.iter().copied().collect();
    let budgets: Vec<budget_lines::Model> = sqlx::query_as(input!(
        "SELECT * FROM budget_lines WHERE plan_pid = ANY($1) AND deleted_at IS NULL ORDER BY id",
        " FOR SHARE"
    ))
    .bind(&plans)
    .fetch_all(db.ex())
    .await?;
    let risk_rows: Vec<risks::Model> = sqlx::query_as(input!(
        "SELECT * FROM risks WHERE plan_pid = ANY($1) AND deleted_at IS NULL ORDER BY id",
        " FOR SHARE"
    ))
    .bind(&plans)
    .fetch_all(db.ex())
    .await?;
    let link_rows: Vec<objective_links::Model> = sqlx::query_as(input!(
        "SELECT l.* FROM objective_links l JOIN objectives o ON o.pid = l.objective_pid
          WHERE l.plan_pid = ANY($1) AND o.deleted_at IS NULL ORDER BY l.id",
        " FOR SHARE"
    ))
    .bind(&plans)
    .fetch_all(db.ex())
    .await?;
    let proposal_rows: Vec<proposals::Model> = sqlx::query_as(input!(
        "SELECT * FROM proposals WHERE pid = ANY($1) AND deleted_at IS NULL ORDER BY id",
        " FOR SHARE"
    ))
    .bind(proposal_pids)
    .fetch_all(db.ex())
    .await?;
    let budgets = by_plan(budgets, |r| r.plan_pid);
    let risk_rows = by_plan(risk_rows, |r| r.plan_pid);
    let link_rows = by_plan(link_rows, |r| r.plan_pid);
    let mut asked: HashMap<Uuid, proposals::Model> =
        proposal_rows.into_iter().map(|p| (p.pid, p)).collect();

    let mut facts = MemberFacts {
        members: Vec::new(),
        deleted: Vec::new(),
        inputs_read: Vec::new(),
    };
    for pid in plan_pids {
        if !live.contains(pid) {
            facts.deleted.push(*pid);
            continue;
        }
        facts.members.push(plan_member_fact(
            *pid,
            budgets.get(pid).map_or(&[], Vec::as_slice),
            risk_rows.get(pid).map_or(&[], Vec::as_slice),
            link_rows.get(pid).map_or(&[], Vec::as_slice),
            &mut facts.inputs_read,
        )?);
    }
    for pid in proposal_pids {
        let Some(proposal) = asked.remove(pid) else {
            facts.deleted.push(*pid);
            continue;
        };
        facts.inputs_read.push(rules::InputRead {
            kind: "proposal",
            pid: proposal.pid,
            updated_at: proposal.updated_at.to_utc(),
        });
        facts.members.push(rules::MemberFact {
            pid: *pid,
            planned_by_currency: proposal
                .currency
                .zip(proposal.requested_minor)
                .map_or_default(|asked| vec![asked]),
            open_exposure: 0,
            alignment_weight: 0,
        });
    }
    Ok(facts)
}

/// Prepare a scenario's member facts, run the pure evaluation, and
/// record which live rows fed it.
pub(crate) async fn evaluate(
    ctx: &AppContext,
    scenario: &scenarios::Model,
    fence: &super::plan_access::HiddenScope,
) -> Result<EvaluationResult> {
    evaluate_on(&mut crate::db::pool(ctx), scenario, fence, false).await
}

async fn evaluate_on(
    db: &mut impl crate::db::Session,
    scenario: &scenarios::Model,
    fence: &super::plan_access::HiddenScope,
    commit: bool,
) -> Result<EvaluationResult> {
    let as_of = crate::datetime::Timestamp::now();
    let plan_pids: Vec<Uuid> = scenario
        .members
        .get("plan_pids")
        .and_then(|v| serde_json::from_value(v.clone()).ok())
        .unwrap_or_default();
    let proposal_pids: Vec<Uuid> = scenario
        .members
        .get("proposal_pids")
        .and_then(|v| serde_json::from_value(v.clone()).ok())
        .unwrap_or_default();
    // Members the caller may not see are not evaluated: as if they were not in the scenario.
    let hidden = hidden_members(db, fence, std::slice::from_ref(scenario)).await?;
    let plan_pids: Vec<Uuid> = rules::each_once(plan_pids)
        .into_iter()
        .filter(|p| !hidden.contains(p))
        .collect();
    let proposal_pids: Vec<Uuid> = rules::each_once(proposal_pids)
        .into_iter()
        .filter(|p| !hidden.contains(p))
        .collect();
    let MemberFacts {
        members,
        deleted,
        inputs_read,
    } = member_facts(db, commit, &plan_pids, &proposal_pids).await?;
    let must_include: Vec<Uuid> =
        rules::each_once(serde_json::from_value(scenario.must_include.clone()).unwrap_or_default())
            .into_iter()
            .filter(|p| !hidden.contains(p))
            .collect();
    let evaluation = super::or_overflow(
        rules::evaluate_scenario(
            &members,
            &rules::Constraints {
                budget_cap_minor: scenario.budget_cap_minor,
                currency: scenario.currency.clone(),
                must_include,
                deleted,
            },
        ),
        "scenario planned amounts",
    )?;
    Ok(EvaluationResult {
        evaluation,
        as_of,
        inputs_read,
    })
}

/// Query for `GET /api/scenarios/compare`: the two scenario pids.
#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub(crate) struct CompareQuery {
    /// Pid of the first scenario (the baseline side of every delta).
    a: String,
    /// Pid of the second scenario; deltas are reported as `b - a`.
    b: String,
}

/// `GET /api/scenarios/compare?a=&b=` — evaluate two scenarios live
/// (the same evaluation the single endpoint runs; nothing persisted)
/// and report them side by side with per-currency planned deltas
/// (`b - a`, same-currency only — currencies never merge), exposure
/// and alignment deltas, and both feasibility verdicts.
#[debug_handler]
async fn compare_scenarios(
    axa::extract::Query(query): axa::extract::Query<CompareQuery>,
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
) -> Result<Response> {
    let fence = super::plan_access::HiddenScope::of(&ctx, &caller).await?;
    let load = |pid: &str| -> Result<Uuid> { super::parse_pid(pid) };
    let (a_pid, b_pid) = (load(&query.a)?, load(&query.b)?);
    let mut pair = Vec::new();
    for pid in [a_pid, b_pid] {
        let scenario: scenarios::Model =
            sqlx::query_as("SELECT * FROM scenarios WHERE pid = $1 AND deleted_at IS NULL LIMIT 1")
                .bind(pid)
                .fetch_optional(crate::db::pool(&ctx))
                .await?
                .ok_or(Error::NotFound)?;
        let result = evaluate(&ctx, &scenario, &fence).await?;
        pair.push((scenario, result));
    }
    let mut loaded = pair.into_iter();
    let (Some((a_side, a_result)), Some((b_side, b_result))) = (loaded.next(), loaded.next())
    else {
        return Err(Error::NotFound);
    };
    let (a_eval, b_eval) = (&a_result.evaluation, &b_result.evaluation);
    // Per-currency planned delta (b - a); a currency present on only
    // one side still gets a row (the other side reads 0).
    let mut currencies: Vec<&str> = a_eval
        .planned_by_currency
        .iter()
        .chain(&b_eval.planned_by_currency)
        .map(|(c, _)| c.as_str())
        .collect();
    currencies.sort_unstable();
    currencies.dedup();
    let planned_delta: Vec<serde_json::Value> = currencies
        .into_iter()
        .map(|currency| -> Result<serde_json::Value> {
            let of = |eval: &rules::Evaluation| {
                eval.planned_by_currency
                    .iter()
                    .find(|(c, _)| c == currency)
                    .map_or(0, |(_, minor)| *minor)
            };
            let (a_minor, b_minor) = (of(a_eval), of(b_eval));
            Ok(serde_json::json!({
                "currency": currency,
                "a_minor": a_minor,
                "b_minor": b_minor,
                "delta_minor": super::or_overflow(b_minor.checked_sub(a_minor), "planned delta")?,
            }))
        })
        .collect::<Result<_>>()?;
    format::json(serde_json::json!({
        "a": { "pid": a_side.pid, "name": a_side.name, "status": a_side.status,
               "feasible": a_eval.is_feasible(), "evaluation": a_eval,
               "as_of": a_result.as_of, "inputs_read": a_result.inputs_read },
        "b": { "pid": b_side.pid, "name": b_side.name, "status": b_side.status,
               "feasible": b_eval.is_feasible(), "evaluation": b_eval,
               "as_of": b_result.as_of, "inputs_read": b_result.inputs_read },
        "deltas": {
            "planned_by_currency": planned_delta,
            "exposure": b_eval.total_exposure - a_eval.total_exposure,
            "alignment": b_eval.total_alignment - a_eval.total_alignment,
        },
        "note": "b minus a; per-currency deltas only — currencies never merge",
    }))
}

/// `GET /api/scenarios/{pid}/evaluate` — what-if arithmetic over live
/// data: spend per currency, the cap vs the spend in its own currency (`outside_cap`
/// names the others there is a cost in), summed risk exposure, summed
/// OKR alignment, and named constraint violations. Carries `as_of`
/// (when this read ran) and `inputs_read` (each live row it summed,
/// with that row's own `updated_at`) so two evaluations that disagree
/// a week apart say why (T-28a).
#[debug_handler]
async fn evaluate_scenario(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
) -> Result<Response> {
    let fence = super::plan_access::HiddenScope::of(&ctx, &caller).await?;
    let scenario = find_scenario(&ctx, &pid).await?;
    let result = evaluate(&ctx, &scenario, &fence).await?;
    format::json(serde_json::json!({
        "pid": scenario.pid.to_string(),
        "name": scenario.name,
        "status": scenario.status,
        "evaluation": result.evaluation,
        "feasible": result.evaluation.is_feasible(),
        "as_of": result.as_of,
        "inputs_read": result.inputs_read,
    }))
}

/// Coordinate new rows with scenario commits without blocking unrelated plans. Existing input
/// rows are locked directly, but an insert has no row to lock yet.
pub(super) async fn hold_input_plan(tx: &mut crate::db::Tx, plan: Uuid) -> Result<()> {
    sqlx::query("SELECT id FROM plans WHERE pid = $1 AND deleted_at IS NULL FOR KEY SHARE")
        .bind(plan)
        .fetch_optional(tx.conn())
        .await?
        .ok_or(Error::NotFound)?;
    Ok(())
}

/// `POST /api/scenarios/{pid}/commit` — freeze the choice: a feasible
/// draft becomes `committed` and the evaluation snapshot is audited
/// (the committed portfolio of record).
#[debug_handler]
async fn commit_scenario(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
) -> Result<Response> {
    let fence = super::plan_access::HiddenScope::of(&ctx, &caller).await?;
    let mut tx = crate::db::begin(&ctx).await?;
    let scenario: scenarios::Model =
        sqlx::query_as("SELECT * FROM scenarios WHERE pid = $1 AND deleted_at IS NULL FOR UPDATE")
            .bind(super::parse_pid(&pid)?)
            .fetch_optional(tx.conn())
            .await?
            .ok_or(Error::NotFound)?;
    if scenario.status != "draft" {
        return Err(unprocessable(&format!("scenario is {}", scenario.status)));
    }
    let result = evaluate_on(&mut tx, &scenario, &fence, true).await?;
    if !result.evaluation.is_feasible() {
        let mut reasons = result.evaluation.violations.clone();
        if !result.evaluation.outside_cap.is_empty() {
            reasons.push(format!(
                "cost in {} cannot be compared with the cap",
                result.evaluation.outside_cap.join(", ")
            ));
        }
        return Err(unprocessable(&format!(
            "cannot commit an infeasible scenario: {}",
            reasons.join("; ")
        )));
    }
    let row_pid = scenario.pid;
    let committed_at: crate::datetime::OffsetDateTime = crate::datetime::Timestamp::now().into();
    let row: scenarios::Model = sqlx::query_as(
        "UPDATE scenarios SET status = 'committed', committed_at = $1
         WHERE id = $2 AND status = 'draft' AND deleted_at IS NULL
         RETURNING *",
    )
    .bind(committed_at)
    .bind(scenario.id)
    .fetch_optional(tx.conn())
    .await?
    .ok_or_else(|| unprocessable("the scenario is no longer a draft"))?;
    let snapshot = serde_json::to_value(&result.evaluation).unwrap_or_default();
    AuditModel::record_on(
        tx.conn(),
        row_pid,
        "scenario_committed",
        caller.actor(),
        Some(snapshot),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(row)
}

/// `POST /api/scenarios/{pid}/rollback` — un-commit a committed
/// scenario (T-28a). **Scoped to what `commit` actually mutates**: the
/// scenario's own `status`/`committed_at`. The task's original text
/// described restoring "each member's funding state to what the
/// commit replaced" — but `commit_scenario` has never written to a
/// member's `budget_lines`/`allocations`/any other row, only to the
/// scenario's own two fields (confirmed by reading it, not assumed),
/// so there is no member funding state to restore and none is
/// invented here. This makes the acceptance criterion's "idempotent
/// on funding state" trivially true: funding state is never touched
/// by either commit or rollback, so there is nothing for repeated
/// commit → rollback → commit cycles to drift.
///
/// Refused (`409`) unless the scenario is currently `committed` —
/// mirroring `commit`'s own `draft`-only precondition. There is no
/// separate "changed since commit" conflict to detect in this fence:
/// with no member row ever mutated, no member row can have diverged
/// from what commit wrote.
#[debug_handler]
async fn rollback_scenario(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
) -> Result<Response> {
    let scenario = find_scenario(&ctx, &pid).await?;
    if scenario.status != "committed" {
        return Err(conflict(&format!(
            "scenario is {}; only a committed scenario can be rolled back",
            scenario.status
        )));
    }
    let row_pid = scenario.pid;
    let former_committed_at = scenario.committed_at;
    let mut tx = crate::db::begin(&ctx).await?;
    let row: scenarios::Model = sqlx::query_as(
        "UPDATE scenarios SET status = 'draft', committed_at = NULL
         WHERE id = $1 AND status = 'committed' AND deleted_at IS NULL
         RETURNING *",
    )
    .bind(scenario.id)
    .fetch_optional(tx.conn())
    .await?
    .ok_or_else(|| conflict("the scenario is no longer committed"))?;
    AuditModel::record_on(
        tx.conn(),
        row_pid,
        "scenario_rolled_back",
        caller.actor(),
        Some(serde_json::json!({ "former_committed_at": former_committed_at })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(row)
}

/// `POST /api/scenarios/generate` body (T-28h).
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct GeneratePayload {
    /// Optional name for the generated scenario; `None` lets the server choose a default.
    #[serde(default)]
    name: Option<String>,
    /// Optional budget ceiling in minor currency units; `None` means unconstrained. Requires `currency`.
    #[serde(default)]
    budget_cap_minor: Option<i64>,
    /// ISO 4217 code that `budget_cap_minor` and plan costs are compared in.
    #[serde(default)]
    currency: Option<String>,
    /// Plan pids the generated scenario must contain regardless of ranking.
    #[serde(default)]
    must_include: Vec<Uuid>,
}

/// A plan's cost in `currency`, from its budget lines: `None` when it
/// carries budget lines but none in `currency` (incomparable —
/// `foreign_currency`); `Some(0)` when it carries none at all (a free
/// candidate, ranked on score alone).
///
/// With it, whether the plan has lines in another currency, which that cost does not hold.
///
/// # Errors
///
/// `500` when its lines do not total (AU-205).
fn cost_of(
    estate: &prioritization::Estate,
    plan_pid: Uuid,
    currency: &str,
) -> Result<(Option<i64>, bool)> {
    let lines = estate.lines_of(plan_pid);
    if lines.is_empty() {
        return Ok((Some(0), false));
    }
    // A line of nothing leaves nothing out, whatever its currency.
    let elsewhere = lines
        .iter()
        .any(|b| b.currency != currency && b.planned_minor != 0);
    let cost = if lines.iter().any(|b| b.currency == currency) {
        let priced = lines.iter().filter(|b| b.currency == currency);
        Some(super::plan_total(
            plan_pid,
            priced.map(|b| b.planned_minor),
            "plan budget lines",
        )?)
    } else {
        None
    };
    Ok((cost, elsewhere))
}

/// Every plan of the estate as a candidate: scored, and priced in `currency`. Without a currency nothing is priced, so no
/// price is short of anything.
fn candidates_of(
    estate: &prioritization::Estate,
    currency: Option<&str>,
) -> Result<Vec<rules::GenerateCandidateFact>> {
    let weights = prioritization::weights();
    estate
        .plans
        .iter()
        .map(|plan| {
            let (cost_minor, cost_incomplete) = match currency {
                Some(currency) => cost_of(estate, plan.pid, currency)?,
                None => (None, false),
            };
            Ok(rules::GenerateCandidateFact {
                pid: plan.pid,
                score: crate::prioritization::smart_score(&estate.facts(plan)?, &weights).score,
                cost_minor,
                cost_incomplete,
            })
        })
        .collect()
}

/// `POST /api/scenarios/generate` — a deterministic, explainable
/// draft: every active plan is scored (Smart Score) and priced
/// (budget lines summed in the cap's currency), then greedily
/// selected by score per unit cost within the cap. Saved as an
/// ordinary `draft` scenario, so it goes through the same
/// evaluate/compare/commit path as one a planner wrote — including
/// this one's own rollback (T-28a). Candidates are **plans only**,
/// never proposals: Smart Score has no defined evidence trail for a
/// not-yet-promoted proposal (see `crate::strategy::generate_scenario`
/// and `spec/13-tasks.md` T-28h for the full "decided rather than
/// guessed" fence note).
#[debug_handler]
async fn generate_scenario(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Json(payload): Json<GeneratePayload>,
) -> Result<Response> {
    if payload.budget_cap_minor.is_some() {
        match payload.currency.as_deref() {
            Some(code) if gov_rules::valid_currency(code) => {}
            _ => {
                return Err(unprocessable(
                    "currency (ISO 4217) is required with budget_cap_minor",
                ));
            }
        }
    }

    let fence = super::plan_access::HiddenScope::of(&ctx, &caller).await?;
    let estate = prioritization::Estate::load(&ctx, &fence).await?;
    let candidates = candidates_of(&estate, payload.currency.as_deref())?;

    let rationale = super::or_overflow(
        rules::generate_scenario(candidates, payload.budget_cap_minor, &payload.must_include),
        "scenario candidate costs",
    )?;
    let member_pids: Vec<Uuid> = rationale
        .iter()
        .filter(|r| r.included)
        .map(|r| r.pid)
        .collect();

    let name = payload.name.unwrap_or_else(|| {
        format!(
            "Generated {}",
            crate::datetime::Timestamp::now().format("%Y-%m-%d %H:%M:%S UTC")
        )
    });
    let row_pid = Uuid::new_v4();
    let mut tx = crate::db::begin(&ctx).await?;
    insert_scenario(
        &mut tx,
        row_pid,
        &name,
        Some("Deterministically generated by Smart Score per unit cost (T-28h)"),
        &serde_json::json!({
            "plan_pids": member_pids,
            "proposal_pids": Vec::<Uuid>::new(),
        }),
        payload.budget_cap_minor,
        payload.currency.as_deref(),
        &serde_json::json!(rules::each_once(payload.must_include)),
    )
    .await?;
    AuditModel::record_on(
        tx.conn(),
        row_pid,
        "scenario_generated",
        caller.actor(),
        Some(serde_json::json!({ "rationale": rationale })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(serde_json::json!({
        "pid": row_pid.to_string(),
        "name": name,
        "status": "draft",
        "rationale": rationale,
    }))
}

/// `GET /api/scenarios/frontier` query.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct FrontierQuery {
    /// ISO 4217 code the costs are summed in.
    currency: String,
    /// Comma-separated budget caps, minor units (up to 50). Without it, `steps` caps are spread
    /// evenly from 0 to the cost of every priceable plan.
    #[serde(default)]
    caps: Option<String>,
    /// How many caps to spread when `caps` is absent: 2 to 50, default 10.
    #[serde(default)]
    steps: Option<u32>,
    /// Plans every point must include, comma-separated pids.
    #[serde(default)]
    must_include: Option<String>,
}

/// The most points a frontier request may ask for.
const MAX_FRONTIER_POINTS: usize = 50;

/// `GET /api/scenarios/frontier` — the generator re-run over a sweep of budget caps: value
/// (summed Smart Score) against cost, each point carrying the same explainable rows as a
/// single `POST /api/scenarios/generate` at that cap. Nothing is saved.
#[debug_handler]
async fn scenario_frontier(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Query(q): Query<FrontierQuery>,
) -> Result<Response> {
    if !gov_rules::valid_currency(&q.currency) {
        return Err(unprocessable("currency must be an ISO 4217 code"));
    }
    let parse_list = |text: &str, what: &str| -> Result<Vec<String>> {
        let items: Vec<String> = text
            .split(',')
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
            .collect();
        if items.len() > MAX_FRONTIER_POINTS {
            return Err(unprocessable(&format!(
                "{what}: at most {MAX_FRONTIER_POINTS}"
            )));
        }
        Ok(items)
    };
    let must_include: Vec<Uuid> =
        parse_list(q.must_include.as_deref().unwrap_or(""), "must_include")?
            .iter()
            .map(|t| {
                Uuid::parse_str(t).map_err(|_| unprocessable("must_include: pids, comma-separated"))
            })
            .collect::<Result<_>>()?;

    let fence = super::plan_access::HiddenScope::of(&ctx, &caller).await?;
    let estate = prioritization::Estate::load(&ctx, &fence).await?;
    let candidates = candidates_of(&estate, Some(&q.currency))?;

    let caps: Vec<i64> = if let Some(text) = q.caps.as_deref() {
        parse_list(text, "caps")?
            .iter()
            .map(|t| match t.parse::<i64>() {
                Ok(n) if n >= 0 => Ok(n),
                _ => Err(unprocessable("caps: non-negative whole minor units")),
            })
            .collect::<Result<_>>()?
    } else {
        let steps = q.steps.unwrap_or(10);
        if !(2..=50).contains(&steps) {
            return Err(unprocessable("steps: 2 to 50"));
        }
        let scored = candidates.iter().filter(|c| c.score.is_some());
        let total = super::total_of(scored.filter_map(|c| c.cost_minor), "frontier caps")?;
        super::or_overflow(rules::spread_caps(total, steps), "frontier caps")?
    };
    if caps.is_empty() {
        return Err(unprocessable("caps: at least one"));
    }
    let points = super::or_overflow(
        rules::frontier(&candidates, &caps, &must_include),
        "frontier candidate costs",
    )?;
    format::json(serde_json::json!({
        "currency": q.currency,
        "value": "sum of the Smart Scores of the included plans",
        "points": points,
    }))
}

/// `POST /api/objectives` body.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct ObjectivePayload {
    /// Objective title; required and length-capped.
    title: String,
    /// Optional longer description.
    #[serde(default)]
    description: Option<String>,
    /// Optional free-text period label (for example a quarter); not parsed.
    #[serde(default)]
    period: Option<String>,
    /// Optional priority rank within the period (1 or greater, unique without ties; OF-5).
    #[serde(default)]
    rank: Option<i32>,
    /// Optional statement of what this objective replaces or what gives way (OF-5).
    #[serde(default)]
    replaces: Option<String>,
    /// Reason (10–2000 characters) to override a configured open-objectives limit (OF-5, EX-8 shape).
    #[serde(default)]
    override_reason: Option<String>,
}

/// Map a unique-rank violation on `objectives_rank_per_period` to `409 Conflict` (OF-5: no ties,
/// never auto-reranks).
pub(crate) fn map_rank_conflict(err: sqlx::Error) -> Error {
    if let sqlx::Error::Database(ref db) = err
        && db.code().as_deref() == Some("23505")
        && db.constraint() == Some("objectives_rank_per_period")
    {
        return super::refuse(
            axum::http::StatusCode::CONFLICT,
            "objective_rank_taken",
            "another live objective in this period already holds that rank; choose another rank or move the existing objective first (no ties, no automatic re-ranking)",
        );
    }
    err.into()
}

/// `POST /api/objectives` — register an OKR-level objective. Checks any configured open-objectives
/// limit for the period (OF-5) and enforces unique non-tied `rank` per period.
#[debug_handler]
async fn create_objective(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Json(payload): Json<ObjectivePayload>,
) -> Result<Response> {
    if payload.title.trim().is_empty() || crate::validation::too_long(&payload.title, MAX_TEXT_LEN)
    {
        return Err(unprocessable("title is required (and capped)"));
    }
    let period = crate::work_limits::normalize_period(payload.period.as_deref(), MAX_TEXT_LEN)
        .map_err(|e| unprocessable(&e))?;
    let rank = crate::work_limits::validate_rank(payload.rank).map_err(|e| unprocessable(&e))?;
    let replaces = payload
        .replaces
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    if let Some(r) = replaces
        && crate::validation::too_long(r, MAX_TEXT_LEN)
    {
        return Err(unprocessable("replaces is too long"));
    }
    let row_pid = Uuid::new_v4();
    let mut tx = crate::db::begin(&ctx).await?;
    let pending = match super::work_limits::gate_objective_in_tx(
        &mut tx,
        period.as_deref(),
        payload.override_reason.as_deref(),
    )
    .await
    {
        Ok(p) => p,
        Err(resp) => return Ok(resp),
    };
    sqlx::query(
        "INSERT INTO objectives (pid, title, description, period, deleted_at, rank, replaces)
         VALUES ($1, $2, $3, $4, NULL, $5, $6)",
    )
    .bind(row_pid)
    .bind(&payload.title)
    .bind(&payload.description)
    .bind(period.as_deref())
    .bind(rank)
    .bind(replaces)
    .execute(tx.conn())
    .await
    .map_err(map_rank_conflict)?;
    if let Some(ovr) = pending {
        super::work_limits::record_override_in_tx(&mut tx, &caller, row_pid, ovr).await?;
    }
    AuditModel::record_on(
        tx.conn(),
        row_pid,
        "objective_created",
        caller.actor(),
        None,
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(serde_json::json!({ "pid": row_pid.to_string() }))
}

/// `GET /api/objectives` — live objectives, ranked ones first in rank order, unranked by id.
#[debug_handler]
async fn list_objectives(State(ctx): State<AppContext>) -> Result<Response> {
    let rows: Vec<objectives::Model> = sqlx::query_as(
        "SELECT * FROM objectives WHERE deleted_at IS NULL ORDER BY rank ASC NULLS LAST, id ASC",
    )
    .fetch_all(crate::db::pool(&ctx))
    .await?;
    format::json(rows)
}

/// `GET /api/objectives/{pid}/alignment` — which items serve the
/// objective, with weights and per-kind totals. A plan the caller cannot
/// read, or that was deleted, is left out of the items and of every total.
#[debug_handler]
async fn objective_alignment(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
) -> Result<Response> {
    let objective = find_objective(&ctx, &pid).await?;
    // In the database's order, as before (no `ORDER BY`).
    let links: Vec<objective_links::Model> =
        sqlx::query_as("SELECT * FROM objective_links WHERE objective_pid = $1")
            .bind(objective.pid)
            .fetch_all(crate::db::pool(&ctx))
            .await?;
    let links = super::plan_access::HiddenScope::of(&ctx, &caller)
        .await?
        .keep(links);
    let mut items = Vec::new();
    let mut per_collection: std::collections::BTreeMap<String, i32> =
        std::collections::BTreeMap::new();
    let mut total_weight = 0;
    for link in &links {
        let Some(item): Option<plans::Model> =
            sqlx::query_as("SELECT * FROM plans WHERE pid = $1 AND deleted_at IS NULL LIMIT 1")
                .bind(link.plan_pid)
                .fetch_optional(crate::db::pool(&ctx))
                .await?
        else {
            continue;
        };
        let kind_label = item
            .kind
            .clone()
            .unwrap_or_else(|| "unspecified".to_string());
        *per_collection.entry(kind_label.clone()).or_default() += link.weight;
        total_weight += link.weight;
        items.push(serde_json::json!({
            "pid": item.pid.to_string(), "kind": kind_label, "name": item.name,
            "weight": link.weight,
        }));
    }
    format::json(serde_json::json!({
        "objective_pid": objective.pid.to_string(),
        "title": objective.title,
        "period": objective.period,
        "items": items,
        "weight_by_collection": per_collection,
        "total_weight": total_weight,
    }))
}

/// `POST /api/plans/{pid}/objectives` body: a weighted mapping
/// (upserts on the pair — re-linking updates the weight).
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct LinkPayload {
    /// Pid of the objective being linked.
    objective_pid: Uuid,
    /// Alignment weight, 1 to 5 inclusive; re-linking replaces the stored weight.
    weight: i32,
}

/// `POST /api/plans/{pid}/objectives` — map a plan to an objective with a weight (upsert on the pair), audited as `objective_linked` in the same transaction.
#[debug_handler]
async fn link_objective(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
    Json(payload): Json<LinkPayload>,
) -> Result<Response> {
    if !rules::valid_weight(payload.weight) {
        return Err(unprocessable("weight must be 1–5"));
    }
    let item = super::governance::find_item(&ctx, &pid).await?;
    let objective = find_objective(&ctx, &payload.objective_pid.to_string()).await?;
    // Only the id is read.
    let existing: Option<i64> = sqlx::query_scalar(
        "SELECT id FROM objective_links WHERE objective_pid = $1 AND plan_pid = $2 LIMIT 1",
    )
    .bind(objective.pid)
    .bind(item.pid)
    .fetch_optional(crate::db::pool(&ctx))
    .await?;
    let mut tx = crate::db::begin(&ctx).await?;
    super::strategy::hold_input_plan(&mut tx, item.pid).await?;
    // The update names the one column it did before SQ-1, by id (no row back is an error, as before); the insert the
    // columns its insert set (`is_primary` is the table's default).
    let (row_pid, row_weight): (Uuid, i32) = if let Some(id) = existing {
        sqlx::query_as("UPDATE objective_links SET weight = $1 WHERE id = $2 RETURNING pid, weight")
            .bind(payload.weight)
            .bind(id)
            .fetch_one(tx.conn())
            .await?
    } else {
        sqlx::query_as(
            "INSERT INTO objective_links (pid, objective_pid, plan_pid, weight) VALUES ($1, $2, $3, $4)
             RETURNING pid, weight",
        )
        .bind(Uuid::new_v4())
        .bind(objective.pid)
        .bind(item.pid)
        .bind(payload.weight)
        .fetch_one(tx.conn())
        .await?
    };
    AuditModel::record_on(tx.conn(), row_pid, "objective_linked", caller.actor(), None)
        .await
        .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(serde_json::json!({ "pid": row_pid.to_string(), "weight": row_weight }))
}

/// `GET /api/plans/{pid}/objectives` — the item's mappings.
#[debug_handler]
async fn item_objectives(
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let item = super::governance::find_item(&ctx, &pid).await?;
    // In the database's order, as before (no `ORDER BY`).
    let links: Vec<objective_links::Model> =
        sqlx::query_as("SELECT * FROM objective_links WHERE plan_pid = $1")
            .bind(item.pid)
            .fetch_all(crate::db::pool(&ctx))
            .await?;
    let mut out = Vec::new();
    for link in &links {
        let Some(objective): Option<objectives::Model> = sqlx::query_as(
            "SELECT * FROM objectives WHERE pid = $1 AND deleted_at IS NULL LIMIT 1",
        )
        .bind(link.objective_pid)
        .fetch_optional(crate::db::pool(&ctx))
        .await?
        else {
            continue;
        };
        out.push(serde_json::json!({
            "objective_pid": objective.pid.to_string(),
            "title": objective.title,
            "period": objective.period,
            "weight": link.weight,
        }));
    }
    format::json(out)
}

/// `POST /api/plans/{pid}/benefits` body.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct BenefitPayload {
    /// Benefit title; required and length-capped.
    title: String,
    /// Benefit category; must be one of the recognized benefit categories.
    category: String,
    /// ISO 4217 code for `target_minor`; required whenever a financial target is given.
    #[serde(default)]
    currency: Option<String>,
    /// Financial target in minor units; `None` for a non-financial benefit (then `target_note` is needed).
    #[serde(default)]
    target_minor: Option<i64>,
    /// Qualitative target for non-financial benefits; `None` when only a financial target exists.
    #[serde(default)]
    target_note: Option<String>,
    /// Date the benefit is expected to be realized; `None` when unknown.
    #[serde(default)]
    expected_on: Option<crate::datetime::Date>,
}

/// `POST /api/plans/{pid}/benefits` — declare an expected
/// benefit (financial via minor units, or non-financial via note).
#[debug_handler]
async fn create_benefit(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
    Json(payload): Json<BenefitPayload>,
) -> Result<Response> {
    let mut problems = Vec::new();
    if payload.title.trim().is_empty() || crate::validation::too_long(&payload.title, MAX_TEXT_LEN)
    {
        problems.push("title is required (and capped)".to_string());
    }
    if !rules::BENEFIT_CATEGORIES.contains(&payload.category.as_str()) {
        problems.push(format!(
            "category must be one of {:?}",
            rules::BENEFIT_CATEGORIES
        ));
    }
    if payload.target_minor.is_some() {
        match payload.currency.as_deref() {
            Some(code) if gov_rules::valid_currency(code) => {}
            _ => problems.push("currency (ISO 4217) is required with target_minor".to_string()),
        }
    }
    if payload.target_minor.is_none() && payload.target_note.is_none() {
        problems.push("a benefit needs target_minor (financial) or target_note".to_string());
    }
    if !problems.is_empty() {
        return Err(unprocessable(&problems.join("; ")));
    }
    let item = super::governance::find_item(&ctx, &pid).await?;
    let row_pid = Uuid::new_v4();
    let mut tx = crate::db::begin(&ctx).await?;
    // The columns the insert set before SQ-1, no more (`recurrence`, `annualized_minor`, `classification` and `kpi_pid`
    // are the table's defaults).
    sqlx::query(
        "INSERT INTO benefits (pid, plan_pid, title, category, currency, target_minor, realized_minor, target_note,
             realized_note, expected_on, status, deleted_at)
         VALUES ($1, $2, $3, $4, $5, $6, 0, $7, NULL, $8, 'planned', NULL)",
    )
    .bind(row_pid)
    .bind(item.pid)
    .bind(&payload.title)
    .bind(&payload.category)
    .bind(&payload.currency)
    .bind(payload.target_minor)
    .bind(&payload.target_note)
    .bind(payload.expected_on)
    .execute(tx.conn())
    .await?;
    AuditModel::record_on(tx.conn(), row_pid, "benefit_declared", caller.actor(), None)
        .await
        .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(serde_json::json!({ "pid": row_pid.to_string() }))
}

/// `GET /api/plans/{pid}/benefits` — the benefits plus
/// per-currency target/realized totals and a simple ROI against the
/// item's recorded budget actuals (basis points; absent when spend
/// is zero or currencies differ).
#[debug_handler]
async fn list_benefits(State(ctx): State<AppContext>, Path(pid): Path<String>) -> Result<Response> {
    let item = super::governance::find_item(&ctx, &pid).await?;
    let rows: Vec<benefits::Model> = sqlx::query_as(
        "SELECT * FROM benefits WHERE plan_pid = $1 AND deleted_at IS NULL ORDER BY id",
    )
    .bind(item.pid)
    .fetch_all(crate::db::pool(&ctx))
    .await?;
    let budget_rows: Vec<budget_lines::Model> =
        sqlx::query_as("SELECT * FROM budget_lines WHERE plan_pid = $1 AND deleted_at IS NULL")
            .bind(item.pid)
            .fetch_all(crate::db::pool(&ctx))
            .await?;
    let mut currencies: Vec<&str> = rows.iter().filter_map(|b| b.currency.as_deref()).collect();
    currencies.sort_unstable();
    currencies.dedup();
    let totals = currencies
        .into_iter()
        .map(|currency| {
            let own = || {
                rows.iter()
                    .filter(|b| b.currency.as_deref() == Some(currency))
            };
            let target = super::plan_total(
                item.pid,
                own().filter_map(|b| b.target_minor),
                "benefit targets",
            )?;
            let realized =
                super::plan_total(item.pid, own().map(|b| b.realized_minor), "plan benefits")?;
            let spend = super::plan_total(
                item.pid,
                budget_rows
                    .iter()
                    .filter(|l| l.currency == currency)
                    .map(|l| l.actual_minor),
                "plan spending",
            )?;
            Ok(serde_json::json!({
                "currency": currency,
                "target_minor": target,
                "realized_minor": realized,
                "spend_minor": spend,
                "roi_basis_points": rules::roi_basis_points(realized, spend),
            }))
        })
        .collect::<Result<Vec<_>>>()?;
    format::json(serde_json::json!({ "benefits": rows, "totals": totals }))
}

/// `POST /api/plans/{pid}/benefits/{b_pid}/realize` — record
/// realized value (accumulates; overflow refused) and optionally move
/// the status.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct RealizePayload {
    /// Amount realized now, in minor units, added to the running total (overflow refused); `None` leaves the total unchanged.
    #[serde(default)]
    amount_minor: Option<i64>,
    /// Optional note replacing the stored realization note.
    #[serde(default)]
    note: Option<String>,
    /// Optional new benefit status; must be a recognized status.
    #[serde(default)]
    status: Option<String>,
}

/// `POST /api/plans/{pid}/benefits/{b_pid}/realize` — record realized value against a benefit of the plan and optionally move its status; audited as `benefit_realized`. A benefit belonging to another plan is reported as not found.
#[debug_handler]
async fn realize_benefit(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path((pid, b_pid)): Path<(String, String)>,
    Json(payload): Json<RealizePayload>,
) -> Result<Response> {
    if let Some(status) = payload.status.as_deref()
        && !rules::BENEFIT_STATUSES.contains(&status)
    {
        return Err(unprocessable(&format!(
            "status must be one of {:?}",
            rules::BENEFIT_STATUSES
        )));
    }
    // Look the benefit up only after the plan so the plan-ownership check below cannot leak other plans' benefits.
    let item = super::governance::find_item(&ctx, &pid).await?;
    let b_pid = super::parse_pid(&b_pid)?;
    let mut tx = crate::db::begin(&ctx).await?;
    // Locked while the total is raised, so two amounts at the same moment both count (AU-129).
    let benefit: benefits::Model = sqlx::query_as(
        "SELECT * FROM benefits WHERE pid = $1 AND plan_pid = $2 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(b_pid)
    .bind(item.pid)
    .fetch_optional(tx.conn())
    .await?
    .ok_or(Error::NotFound)?;
    let next = match payload.amount_minor {
        Some(amount) => gov_rules::accumulate_actual(benefit.realized_minor, amount)
            .map_err(|e| unprocessable(&e))?,
        None => benefit.realized_minor,
    };
    let row_pid = benefit.pid;
    // The columns the update set before SQ-1: the total always, the note and the status only when sent; by id, and no
    // row back is an error, as before.
    let mut update =
        sqlx::QueryBuilder::<sqlx::Postgres>::new("UPDATE benefits SET realized_minor = ");
    update.push_bind(next);
    if let Some(note) = payload.note.clone() {
        update.push(", realized_note = ").push_bind(note);
    }
    if let Some(status) = payload.status.clone() {
        update.push(", status = ").push_bind(status);
    }
    update
        .push(" WHERE id = ")
        .push_bind(benefit.id)
        .push(" RETURNING *");
    let row: benefits::Model = update.build_query_as().fetch_one(tx.conn()).await?;
    let snapshot = serde_json::json!({
        "amount_minor": payload.amount_minor,
        "realized_minor": next,
        "note": payload.note,
        "status": payload.status,
    });
    AuditModel::record_on(
        tx.conn(),
        row_pid,
        "benefit_realized",
        caller.actor(),
        Some(snapshot),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(row)
}

/// The strategy routes.
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/ideas", post(create_idea))
        .add("/ideas", get(list_ideas))
        .add("/ideas/{pid}/vote", post(vote_idea))
        .add("/ideas/{pid}/dismiss", post(dismiss_idea))
        .add("/ideas/{pid}/convert", post(convert_idea))
        .add("/scenarios", post(create_scenario))
        .add("/scenarios", get(list_scenarios))
        .add("/scenarios/generate", post(generate_scenario))
        .add("/scenarios/frontier", get(scenario_frontier))
        .add("/scenarios/compare", get(compare_scenarios))
        .add("/scenarios/{pid}/evaluate", get(evaluate_scenario))
        .add("/scenarios/{pid}/commit", post(commit_scenario))
        .add("/scenarios/{pid}/rollback", post(rollback_scenario))
        .add("/objectives", post(create_objective))
        .add("/objectives", get(list_objectives))
        .add("/objectives/{pid}/alignment", get(objective_alignment))
        .add("/plans/{pid}/objectives", post(link_objective))
        .add("/plans/{pid}/objectives", get(item_objectives))
        .add("/plans/{pid}/benefits", post(create_benefit))
        .add("/plans/{pid}/benefits", get(list_benefits))
        .add(
            "/plans/{pid}/benefits/{b_pid}/realize",
            post(realize_benefit),
        )
}
