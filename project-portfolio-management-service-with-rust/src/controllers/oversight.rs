//! Oversight areas — read-only derived views for the governance
//! personas, composed from data the service already stores:
//!
//! - **Board** `/api/board/*` — the period-scoped board pack, the
//!   investment-decisions view, explicit estate snapshots, and the
//!   stored trend series (never re-derived history).
//! - **Auditor** `/api/auditor/*` — the estate-wide audit-trail
//!   explorer, segregation-of-duties findings, and the period-scoped
//!   evidence pack (JSON or CSV).
//! - **Compliance** `/api/compliance/*` — the compliance risk register
//!   and derived conformance findings (each with its rule disclosed).
//! - **CRO** `/api/risk/heatmap` — probability×impact matrix, posture
//!   per portfolio, concentration, review hygiene, and the declared
//!   risk appetite (absent ⇒ said so, never invented).
//! - **CISO** `/api/security/register` — security risks plus the
//!   disclosed no-security-risk-at-late-stage heuristic.
//! - **Regulator** `/api/regulator/extract` — deliberately coarse
//!   aggregates; honours the ABAC `mask` obligation by dropping
//!   portfolio names.
//!
//! Every GET is ETag-conditional with `as_of`, like the insight areas.
//! Persona gating is deployment configuration on the existing ABAC
//! guard (e.g. `dept=board` allow rules) — not new code here.

use std::fmt::Write as _;

use crate::prelude::*;
use axum::http::HeaderMap;
use serde::Deserialize;
use uuid::Uuid;

use super::insights::{category_risks, decision_entries, item_ref, rag_by_pid};
use authentication_verifier::Action;

use crate::auth::{MaybeAuthUser, authorize_record};
use crate::insights;
use crate::models::_entities::{
    audit_logs, benefits, budget_lines, gate_reviews, insight_snapshots, merge_records, milestones,
    plans, proposals, risks, scenarios,
};
use crate::models::audit_logs::Model as AuditModel;
use crate::models::visibility as vis_models;

/// Load all live rows of one entity (soft-deleted excluded), in the database's order as before (no `ORDER BY`). The
/// table is the entity module's name, a literal in the code.
macro_rules! live {
    ($module:ident, $ctx:expr, $scope:expr) => {
        $scope.keep(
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

/// The scope of a **privileged** bulk read ([`authorize_oversight_read`]: an admin or a
/// machine peer): everything, by design. Everyone else's reads are scoped by
/// [`HiddenScope::of`](super::plan_access::HiddenScope::of).
fn privileged_scope() -> super::plan_access::HiddenScope {
    super::plan_access::HiddenScope::default()
}

/// Authorize one of the oversight bulk-read endpoints (SEC-PPM-3) as a
/// privileged read: [`Action::Destructive`], which the built-in default
/// policy grants only to a machine peer (`svc=true`) or an `admin`
/// caller — mirroring case-service's `authorize_bulk` for its analogous
/// `subject_of` bulk dump (SEC-G1). These four endpoints (`board_pack`,
/// `board_investments`, `auditor_trail`, `evidence_pack`) each expose
/// the full audit trail or board investment register with no
/// per-record scope to key a finer check on, so — unlike the
/// per-`{pid}` reads elsewhere in this crate — the coarse blanket-guard
/// `read` tier is not enough: under the built-in default ABAC policy
/// every authenticated caller can read, which would let any signed-in
/// caller pull the whole estate. A no-op when
/// `PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH` is off, matching every
/// other authorization in this service.
fn authorize_oversight_read(caller: &MaybeAuthUser) -> Result<()> {
    authorize_record(
        caller,
        Action::Destructive,
        &std::collections::BTreeMap::new(),
    )
    .map_err(|(status, reason)| {
        Error::CustomError(status, axa::error::ErrorDetail::new("forbidden", reason))
    })?;
    Ok(())
}

/// A `?from=&to=` window (dates or RFC 3339 instants); defaults to the
/// trailing 90 calendar days.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct WindowQuery {
    /// Start of the window; a date (midnight UTC) or RFC 3339 instant. Absent or unparsable means 90 days before the end.
    from: Option<String>,
    /// End of the window; a bare date means the last second of that day. Absent or unparsable means now.
    to: Option<String>,
}

/// Parse one boundary: `YYYY-MM-DD` (midnight UTC) or RFC 3339.
fn parse_instant(raw: &str, end_of_day: bool) -> Option<crate::datetime::Timestamp> {
    if let Ok(instant) = raw.parse::<crate::datetime::Timestamp>() {
        return Some(instant);
    }
    let date = raw.parse::<crate::datetime::Date>().ok()?;
    let time = if end_of_day {
        crate::datetime::NaiveTime::from_hms_opt(23, 59, 59)?
    } else {
        crate::datetime::NaiveTime::MIN
    };
    Some(date.and_time(time).and_utc())
}

/// Resolve the window (default: trailing 90 calendar days ending now).
fn window(query: &WindowQuery) -> (crate::datetime::Timestamp, crate::datetime::Timestamp) {
    let now = crate::datetime::Timestamp::now();
    let to = query
        .to
        .as_deref()
        .and_then(|raw| parse_instant(raw, true))
        .unwrap_or(now);
    let from = query
        .from
        .as_deref()
        .and_then(|raw| parse_instant(raw, false))
        .unwrap_or_else(|| {
            // Ninety days back, or `to` itself when that is before the first instant a `Timestamp` holds.
            to.checked_sub_days(crate::datetime::Days::new(90))
                .unwrap_or(to)
        });
    (from, to)
}

/// Money lines for one set of budget rows.
fn money_lines(rows: &[&budget_lines::Model]) -> Vec<insights::MoneyLine> {
    rows.iter()
        .map(|b| insights::MoneyLine {
            currency: b.currency.clone(),
            planned_minor: b.planned_minor,
            actual_minor: b.actual_minor,
        })
        .collect()
}

// ─── Board ──────────────────────────────────────────────────────────────────

/// `GET /api/board/pack?from=&to=` — the period board pack: decisions
/// taken, benefits realized, milestones completed, and tranches
/// released **in the window**, plus the current portfolio health
/// summary (as-of-now; trends come from the stored snapshots).
#[debug_handler]
async fn board_pack(
    axa::extract::Query(query): axa::extract::Query<WindowQuery>,
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    headers: HeaderMap,
) -> Result<Response> {
    authorize_oversight_read(&caller)?;
    let body = board_pack_body(&ctx, &query, &privileged_scope()).await?;
    conditional(&headers, &body)
}

/// The board pack's data for the PDF route, **after the same oversight
/// authorization as the JSON route** — a caller denied one is denied the other.
///
/// # Errors
///
/// `403`-class when the oversight read is denied; database errors.
pub(crate) async fn authorized_board_pack(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
    from: Option<String>,
    to: Option<String>,
) -> Result<serde_json::Value> {
    authorize_oversight_read(caller)?;
    board_pack_body(ctx, &WindowQuery { from, to }, &privileged_scope()).await
}

/// The board pack's data, shared by the JSON route and the PDF (PL-10) so the
/// two can never disagree.
///
/// # Errors
///
/// Propagates database errors.
#[expect(clippy::too_many_lines)] // one linear pipeline: load, derive, shape
async fn board_pack_body(
    ctx: &AppContext,
    query: &WindowQuery,
    scope: &super::plan_access::HiddenScope,
) -> Result<serde_json::Value> {
    let (from, to) = window(query);
    let items = live!(plans, ctx, scope);
    let live_plans: std::collections::HashSet<Uuid> = items.iter().map(|i| i.pid).collect();
    // Soft-deleted plans' sub-resources do not enter active portfolio health, completed
    // milestones, or released tranches (AU-66, spec §10.3). Decisions and historical
    // benefit-realized audit rows stay on record pending the owner decision in AU-66.
    let risk_rows: Vec<_> = live!(risks, ctx, scope)
        .into_iter()
        .filter(|r| live_plans.contains(&r.plan_pid))
        .collect();
    let budget_rows: Vec<_> = live!(budget_lines, ctx, scope)
        .into_iter()
        .filter(|b| live_plans.contains(&b.plan_pid))
        .collect();
    let milestone_rows: Vec<_> = live!(milestones, ctx, scope)
        .into_iter()
        .filter(|m| live_plans.contains(&m.plan_pid))
        .collect();
    let benefit_rows = live!(benefits, ctx, &scope);
    let dependency_rows = scope.keep_edges(vis_models::all_dependencies(ctx).await?, |e| {
        (e.predecessor_pid, e.successor_pid)
    });
    let today = crate::tz::deployment_today();
    let rag = rag_by_pid(&items, &risk_rows, &budget_rows, &dependency_rows, today)?;

    // Current portfolio health summary (worst member colour per bucket).
    let mut status_counts =
        std::collections::BTreeMap::from([("red", 0usize), ("amber", 0), ("green", 0)]);
    for portfolio in items
        .iter()
        .filter(|i| i.kind.as_deref() == Some("Portfolio"))
    {
        let mut worst = "green";
        for member in items
            .iter()
            .filter(|i| i.pid == portfolio.pid || i.parent_pid == Some(portfolio.pid))
        {
            let colour = rag[&member.pid];
            if colour == "red" || (colour == "amber" && worst == "green") {
                worst = colour;
            }
        }
        status_counts.entry(worst).and_modify(|n| *n += 1);
    }

    // Decisions in the window (shared builder, filtered).
    let decisions: Vec<serde_json::Value> = decision_entries(ctx, scope)
        .await?
        .into_iter()
        .filter(|(at, _)| *at >= from && *at <= to)
        .map(|(_, entry)| entry)
        .collect();

    // Benefits realized in the window: `benefit_realized` audit rows,
    // amounts from their snapshots, currency joined from the benefit.
    let currency_of: std::collections::BTreeMap<Uuid, Option<String>> = benefit_rows
        .iter()
        .map(|b| (b.pid, b.currency.clone()))
        .collect();
    // In the database's order, as before (no `ORDER BY`).
    let realized_rows: Vec<audit_logs::Model> = sqlx::query_as(
        "SELECT * FROM audit_logs WHERE action = 'benefit_realized' AND created_at >= $1 AND created_at <= $2",
    )
    .bind(from)
    .bind(to)
    .fetch_all(crate::db::pool(ctx))
    .await?;
    let mut realized_per_currency: std::collections::BTreeMap<String, i64> =
        std::collections::BTreeMap::new();
    let mut realized_unattributed = 0usize;
    for row in &realized_rows {
        let amount = row
            .snapshot
            .as_ref()
            .and_then(|snapshot| snapshot.get("amount_minor"))
            .and_then(serde_json::Value::as_i64);
        match (amount, currency_of.get(&row.entity_pid).cloned().flatten()) {
            (Some(amount), Some(currency)) => {
                let entry = realized_per_currency.entry(currency).or_default();
                *entry = super::or_overflow(entry.checked_add(amount), "realized benefit amounts")?;
            }
            _ => realized_unattributed += 1,
        }
    }

    let milestones_completed = milestone_rows
        .iter()
        .filter(|m| {
            m.done_at
                .is_some_and(|done| done.to_utc() >= from && done.to_utc() <= to)
        })
        .count();
    let released: Vec<&budget_lines::Model> = budget_rows
        .iter()
        .filter(|b| {
            b.released_at
                .is_some_and(|at| at.to_utc() >= from && at.to_utc() <= to)
        })
        .collect();
    let released_money = super::or_overflow(
        insights::variance_by_currency(&money_lines(&released)),
        "released benefit money",
    )?;

    let body = serde_json::json!({
        "as_of": crate::datetime::Timestamp::now(),
        "window": { "from": from, "to": to },
        "health_now": {
            "portfolios": status_counts,
            "note": "as-of-now; historic trends come from /api/board/trends (stored snapshots)",
        },
        "decisions": decisions,
        "benefits_realized": {
            "events": realized_rows.len(),
            "per_currency_minor": realized_per_currency,
            "unattributed_events": realized_unattributed,
        },
        "milestones_completed": milestones_completed,
        "tranches_released": {
            "count": released.len(),
            "per_currency": released_money,
        },
    });
    Ok(body)
}

/// The most decisions one answer lists.
const INVESTMENTS_LISTED: usize = 100;

/// `GET /api/board/investments` — money-moving decisions, newest
/// first: scenario commits (with their caps), tranche releases (with
/// the passed gate), and approved / promoted proposals (with the
/// requested amount). Cap 100.
#[debug_handler]
async fn board_investments(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    headers: HeaderMap,
) -> Result<Response> {
    authorize_oversight_read(&caller)?;
    let scope = privileged_scope();
    let items = live!(plans, &ctx, &scope);
    let by_pid: std::collections::BTreeMap<Uuid, &plans::Model> =
        items.iter().map(|i| (i.pid, i)).collect();
    let mut entries: Vec<(crate::datetime::Timestamp, serde_json::Value)> = Vec::new();
    for scenario in live!(scenarios, &ctx, &scope) {
        if let Some(at) = scenario.committed_at {
            let at = at.to_utc();
            entries.push((
                at,
                serde_json::json!({
                    "kind": "scenario_commit", "at": at,
                    "name": scenario.name,
                    "budget_cap_minor": scenario.budget_cap_minor,
                    "currency": scenario.currency,
                }),
            ));
        }
    }
    for line in live!(budget_lines, &ctx, &scope) {
        if let Some(at) = line.released_at {
            let at = at.to_utc();
            entries.push((
                at,
                serde_json::json!({
                    "kind": "tranche_release", "at": at,
                    "description": line.description,
                    "gate": line.gate,
                    "planned_minor": line.planned_minor,
                    "currency": line.currency,
                    "item": by_pid.get(&line.plan_pid).map(|i| item_ref(i)),
                }),
            ));
        }
    }
    for proposal in live!(proposals, &ctx, &scope) {
        if matches!(proposal.status.as_str(), "approved" | "promoted") {
            let at = proposal.updated_at.to_utc();
            entries.push((
                at,
                serde_json::json!({
                    "kind": "proposal", "at": at,
                    "title": proposal.title,
                    "decision": proposal.status,
                    "requested_minor": proposal.requested_minor,
                    "currency": proposal.currency,
                }),
            ));
        }
    }
    entries.sort_by_key(|entry| std::cmp::Reverse(entry.0));
    let truncated = super::cut(&mut entries, INVESTMENTS_LISTED);
    let investments: Vec<serde_json::Value> = entries.into_iter().map(|(_, v)| v).collect();
    let body = serde_json::json!({
        "as_of": crate::datetime::Timestamp::now(),
        "investments": investments,
        "truncated": truncated,
    });
    conditional(&headers, &body)
}

/// `POST /api/board/snapshots` — capture one estate snapshot now
/// (portfolio counts, open exposure, per-currency money). The trend
/// series only ever contains what was actually captured. The answer says
/// only that it was taken: the figures cover private plans, so they are
/// read through the administrators' `GET /api/board/trends`.
#[debug_handler]
async fn take_snapshot(State(ctx): State<AppContext>, caller: MaybeAuthUser) -> Result<Response> {
    let mut tx = crate::db::begin(&ctx).await?;
    let row = crate::snapshots::capture_on(&mut tx).await?;
    AuditModel::record_on(
        tx.conn(),
        Uuid::new_v4(),
        "snapshot_taken",
        caller.actor(),
        Some(serde_json::json!({ "snapshot_id": row.id })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(serde_json::json!({ "id": row.id, "taken_at": row.taken_at }))
}

/// Query for the trend series: optional result cap.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct TrendsQuery {
    /// How many of the latest snapshots are returned (default 100, cap 500), oldest first.
    limit: Option<u64>,
}

/// `GET /api/board/trends` — the latest stored estate snapshots, oldest
/// first. No interpolation, no re-derived history. `truncated` says older ones are left out.
#[debug_handler]
async fn board_trends(
    axa::extract::Query(query): axa::extract::Query<TrendsQuery>,
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    headers: HeaderMap,
) -> Result<Response> {
    // The snapshots are totals recorded over **every** plan, private ones included, so
    // they cannot be filtered for someone who may not see them: a privileged read.
    authorize_oversight_read(&caller)?;
    let kept = usize::try_from(query.limit.unwrap_or(100).min(500)).unwrap_or(500);
    // The newest ones (AU-130), and one more to know whether older ones are left out.
    let mut rows: Vec<insight_snapshots::Model> = sqlx::query_as(
        "SELECT * FROM insight_snapshots WHERE kind = 'estate' ORDER BY taken_at DESC, id DESC LIMIT $1",
    )
    .bind(i64::try_from(kept + 1).unwrap_or(i64::MAX))
    .fetch_all(crate::db::pool(&ctx))
    .await?;
    let truncated = rows.len() > kept;
    rows.truncate(kept);
    rows.reverse();
    let series: Vec<serde_json::Value> = rows
        .iter()
        .map(|row| {
            serde_json::json!({
                "taken_at": row.taken_at.to_utc(),
                "body": row.body,
            })
        })
        .collect();
    let body = serde_json::json!({
        "as_of": crate::datetime::Timestamp::now(),
        "note": "stored snapshots only (POST /api/board/snapshots or the env-gated ticker); no interpolated history",
        "truncated": truncated,
        "series": series,
    });
    conditional(&headers, &body)
}

// ─── Auditor ────────────────────────────────────────────────────────────────

/// Query for the audit-trail explorer.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct TrailQuery {
    /// Only audit rows by this actor.
    actor: Option<String>,
    /// Only audit rows with this action name.
    action: Option<String>,
    /// Entity pid filter.
    entity: Option<String>,
    /// Earliest timestamp to include (date or RFC 3339).
    from: Option<String>,
    /// Latest timestamp to include (date or RFC 3339).
    to: Option<String>,
    /// Maximum rows (default 100, cap 500), newest first.
    limit: Option<u64>,
}

/// `GET /api/auditor/trail` — the estate-wide audit explorer: filter
/// by actor / action / entity pid / window; rows newest first plus
/// integrity stats over the filtered set (per-day counts, actorless
/// count, distinct actors). A row about a rate or a cost stays, with what it holds withheld, unless the caller has
/// finance access (SA-5).
///
/// Itself a bulk read of governance/audit content, so the act of
/// reading it is audited (SEC-PPM-2) — the same posture
/// `agents/share/bulk-import-export.md` §8 requires of a bulk export,
/// and delivery is gated on that write succeeding (never disclose, then
/// find out the disclosure went unrecorded).
#[debug_handler]
async fn auditor_trail(
    axa::extract::Query(query): axa::extract::Query<TrailQuery>,
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    headers: HeaderMap,
) -> Result<Response> {
    authorize_oversight_read(&caller)?;
    // On the pool, before the read: an export whose audit row cannot be written is not served (NFR-6); the error is
    // passed on (an outage stays `503`), as before SQ-1.
    AuditModel::record_on(
        crate::db::pool(&ctx),
        Uuid::nil(),
        "oversight_auditor_trail_read",
        caller.actor(),
        Some(serde_json::json!({
            "from": query.from.clone(),
            "to": query.to.clone(),
            "actor_filter": query.actor.clone(),
            "action_filter": query.action.clone(),
            "entity_filter": query.entity.clone(),
            "limit": query.limit,
        })),
    )
    .await?;
    let limit = query.limit.unwrap_or(100).min(500);
    let mut find = sqlx::QueryBuilder::new("SELECT * FROM audit_logs WHERE TRUE");
    if let Some(actor) = query.actor.as_deref() {
        find.push(" AND actor = ").push_bind(actor);
    }
    if let Some(action) = query.action.as_deref() {
        find.push(" AND action = ").push_bind(action);
    }
    if let Some(entity) = query.entity.as_deref() {
        let pid = super::parse_pid(entity)?;
        find.push(" AND entity_pid = ").push_bind(pid);
    }
    if let Some(from) = query
        .from
        .as_deref()
        .and_then(|raw| parse_instant(raw, false))
    {
        find.push(" AND created_at >= ").push_bind(from);
    }
    if let Some(to) = query.to.as_deref().and_then(|raw| parse_instant(raw, true)) {
        find.push(" AND created_at <= ").push_bind(to);
    }
    // In the order written (`id`), newest first. `created_at` is the clock of the instance that recorded the row; two
    // instances' clocks differ, and two rows can share a microsecond, so it is shown and filtered on but not sorted by
    // (RE-33).
    find.push(" ORDER BY id DESC LIMIT ")
        .push_bind(i64::try_from(limit).unwrap_or(i64::MAX));
    let mut rows: Vec<audit_logs::Model> = find
        .build_query_as()
        .fetch_all(crate::db::pool(&ctx))
        .await?;
    super::cost_rates::withhold_costs(&caller, &mut rows);

    let mut per_day: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    let mut actors: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
    let mut actorless = 0usize;
    for row in &rows {
        *per_day
            .entry(row.created_at.to_utc().format("%Y-%m-%d").to_string())
            .or_default() += 1;
        match row.actor.as_deref() {
            Some(actor) => {
                actors.insert(actor);
            }
            None => actorless += 1,
        }
    }
    let body = serde_json::json!({
        "as_of": crate::datetime::Timestamp::now(),
        "returned": rows.len(),
        "stats": {
            "per_day": per_day,
            "distinct_actors": actors.len(),
            "actorless": actorless,
        },
        "rows": rows,
    });
    conditional(&headers, &body)
}

/// The audited decisions that [`auditor_findings`] compares by who took them.
const COMPARED_ACTIONS: &[&str] = &[
    "gate_reviewed",
    "budget_line_released",
    "proposal_created",
    "proposal_approved",
    "proposal_rejected",
    "proposal_promoted",
];

/// What [`auditor_findings`] reads of an audit row: not its snapshot.
#[derive(sqlx::FromRow)]
struct ComparedRow {
    entity_pid: Uuid,
    action: String,
    actor: String,
    /// The snapshot as text, read only when something is hidden from the caller.
    snapshot: Option<String>,
}

/// How many snapshots [`count_actorless`] holds at a time.
const SNAPSHOTS_AT_A_TIME: i64 = 5_000;

/// The audited changes with no actor that `caller` may see. Counted in the database; when something is hidden from them, the
/// snapshots are read a page at a time instead, to leave out those that name it.
async fn count_actorless(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
    scope: &super::plan_access::HiddenScope,
    owned: &std::collections::HashSet<Uuid>,
) -> Result<i64> {
    if scope.is_empty() {
        let mut all =
            sqlx::QueryBuilder::new("SELECT COUNT(*) FROM audit_logs WHERE actor IS NULL");
        scope.audit_visible(caller, owned, &mut all);
        return Ok(all
            .build_query_scalar()
            .fetch_one(crate::db::pool(ctx))
            .await?);
    }
    let (mut count, mut after) = (0, 0_i64);
    loop {
        let mut page = sqlx::QueryBuilder::new(
            "SELECT id, snapshot::text FROM audit_logs WHERE actor IS NULL AND id > ",
        );
        page.push_bind(after);
        scope.audit_visible(caller, owned, &mut page);
        page.push(" ORDER BY id LIMIT ")
            .push_bind(SNAPSHOTS_AT_A_TIME);
        let rows: Vec<(i64, Option<String>)> = page
            .build_query_as()
            .fetch_all(crate::db::pool(ctx))
            .await?;
        let Some((last, _)) = rows.last() else {
            return Ok(count);
        };
        after = *last;
        for (_, snapshot) in &rows {
            if !snapshot.as_deref().is_some_and(|s| scope.mentions(s)) {
                count += 1;
            }
        }
    }
}

/// `GET /api/auditor/findings` — segregation-of-duties and hygiene
/// findings, each carrying its rule. All derived from recorded audit
/// actors (one identifier space — bearer subjects), never from
/// cross-space comparisons.
#[debug_handler]
async fn auditor_findings(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    headers: HeaderMap,
) -> Result<Response> {
    let scope = super::plan_access::HiddenScope::of(&ctx, &caller).await?;
    let items = live!(plans, &ctx, &scope);
    let by_pid: std::collections::BTreeMap<Uuid, &plans::Model> =
        items.iter().map(|i| (i.pid, i)).collect();
    // The trail only grows, so what is counted is counted in the database, and only the decisions the rules compare are
    // read, without their snapshots unless something is hidden from the caller (AU-135).
    let owned = scope.owned_pids(&ctx).await?;
    let mut compared = sqlx::QueryBuilder::new("SELECT entity_pid, action, actor, CASE WHEN ");
    compared
        .push_bind(!scope.is_empty())
        .push(" THEN snapshot::text END AS snapshot FROM audit_logs WHERE action = ANY(")
        .push_bind(COMPARED_ACTIONS.to_vec())
        .push(") AND actor IS NOT NULL");
    scope.audit_visible(&caller, &owned, &mut compared);
    compared.push(" ORDER BY id");
    let mut audit_rows: Vec<ComparedRow> = compared
        .build_query_as()
        .fetch_all(crate::db::pool(&ctx))
        .await?;
    audit_rows.retain(|row| !row.snapshot.as_deref().is_some_and(|s| scope.mentions(s)));
    let line_item: std::collections::BTreeMap<Uuid, Uuid> = live!(budget_lines, &ctx, &scope)
        .iter()
        .map(|line| (line.pid, line.plan_pid))
        .collect();
    let mut findings: Vec<serde_json::Value> = Vec::new();

    // Rule 1: the same actor recorded a gate review AND a tranche
    // release on the same plan.
    let gate_actors: std::collections::BTreeSet<(Uuid, &str)> = audit_rows
        .iter()
        .filter(|row| row.action == "gate_reviewed")
        .map(|row| (row.entity_pid, row.actor.as_str()))
        .collect();
    for row in audit_rows
        .iter()
        .filter(|row| row.action == "budget_line_released")
    {
        let actor = row.actor.as_str();
        let Some(item_pid) = line_item.get(&row.entity_pid) else {
            continue;
        };
        if gate_actors.contains(&(*item_pid, actor)) {
            findings.push(serde_json::json!({
                "rule": "gate_and_release_same_actor",
                "detail": "the actor who recorded a gate review also released a funding tranche on the same item",
                "actor": actor,
                "item": by_pid.get(item_pid).map(|i| item_ref(i)),
            }));
        }
    }

    // Rule 2: the same actor created AND decided the same proposal.
    let created_by: std::collections::BTreeMap<Uuid, &str> = audit_rows
        .iter()
        .filter(|row| row.action == "proposal_created")
        .map(|row| (row.entity_pid, row.actor.as_str()))
        .collect();
    for row in audit_rows.iter().filter(|row| {
        matches!(
            row.action.as_str(),
            "proposal_approved" | "proposal_rejected" | "proposal_promoted"
        )
    }) {
        let actor = row.actor.as_str();
        if created_by.get(&row.entity_pid) == Some(&actor) {
            findings.push(serde_json::json!({
                "rule": "propose_and_decide_same_actor",
                "detail": format!("the proposal's creator also recorded `{}`", row.action),
                "actor": actor,
                "proposal_pid": row.entity_pid,
            }));
        }
    }

    // Rule 3: merges recorded with no reason.
    for merge in sqlx::query_as::<_, merge_records::Model>("SELECT * FROM merge_records")
        .fetch_all(crate::db::pool(&ctx))
        .await?
        .into_iter()
        .filter(|m| !scope.plan(&m.main_pid) && !scope.plan(&m.duplicate_pid))
    {
        if merge.reason.as_deref().is_none_or(|r| r.trim().is_empty()) {
            findings.push(serde_json::json!({
                "rule": "merge_without_reason",
                "detail": "a record merge was performed with no recorded reason",
                "main_pid": merge.main_pid,
                "duplicate_pid": merge.duplicate_pid,
                "actor": merge.actor,
            }));
        }
    }

    // Rule 4: actor-less mutations (submitted without a verified token).
    let actorless = count_actorless(&ctx, &caller, &scope, &owned).await?;

    let body = serde_json::json!({
        "as_of": crate::datetime::Timestamp::now(),
        "note": "rules compare recorded audit actors (bearer subjects) only — \
                 never identities from other spaces (e.g. approver_ref URNs); rows about \
                 rates and costs are not counted without finance access",
        "findings": findings,
        "actorless_actions": actorless,
    });
    conditional(&headers, &body)
}

/// Query for the evidence pack: window + format.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct EvidenceQuery {
    /// Start of the evidence window (date or RFC 3339); absent means 90 days before the end.
    from: Option<String>,
    /// End of the evidence window; absent means now.
    to: Option<String>,
    /// `json` (default) or `csv` (flat audit rows).
    format: Option<String>,
}

/// The most audit rows one evidence pack holds.
const PACK_ROWS: usize = 2000;

/// `GET /api/auditor/evidence-pack?from=&to=&format=json|csv` — the
/// period's decisions plus its audit rows (cap 2000, in the order written, oldest first) in
/// one bundle; `csv` flattens the audit rows for spreadsheet review. A pack that stopped at the cap says so
/// (`truncated`); a CSV has no field for it, so its file name and the `x-report-truncated` header say it.
///
/// A bulk export of governance/audit content is itself audited
/// (SEC-PPM-2), the same posture `case-service`'s bulk export uses
/// (SEC-B8) and `agents/share/bulk-import-export.md` §8 requires;
/// delivery is gated on that write succeeding.
#[debug_handler]
async fn evidence_pack(
    axa::extract::Query(query): axa::extract::Query<EvidenceQuery>,
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
) -> Result<Response> {
    authorize_oversight_read(&caller)?;
    let win = WindowQuery {
        from: query.from.clone(),
        to: query.to.clone(),
    };
    let (from, to) = window(&win);
    let format = query.format.clone().unwrap_or_else(|| "json".to_string());
    // On the pool, before the read: an export whose audit row cannot be written is not served (NFR-6); the error is
    // passed on (an outage stays `503`), as before SQ-1.
    AuditModel::record_on(
        crate::db::pool(&ctx),
        Uuid::nil(),
        "oversight_evidence_pack_exported",
        caller.actor(),
        Some(serde_json::json!({ "from": from, "to": to, "format": format })),
    )
    .await?;
    // One more than the pack holds, to know whether there are more (AU-132).
    let mut audit_rows: Vec<audit_logs::Model> = sqlx::query_as(
        "SELECT * FROM audit_logs WHERE created_at >= $1 AND created_at <= $2 ORDER BY id LIMIT $3",
    )
    .bind(from)
    .bind(to)
    .bind(i64::try_from(PACK_ROWS + 1).unwrap_or(i64::MAX))
    .fetch_all(crate::db::pool(&ctx))
    .await?;
    let truncated = audit_rows.len() > PACK_ROWS;
    audit_rows.truncate(PACK_ROWS);
    super::cost_rates::withhold_costs(&caller, &mut audit_rows);
    if query.format.as_deref() == Some("csv") {
        let mut csv = String::from("created_at,actor,action,entity_pid\n");
        for row in &audit_rows {
            let _ = writeln!(
                csv,
                "{},{},{},{}",
                row.created_at.to_utc().to_rfc3339(),
                crate::visibility::csv_field(row.actor.as_deref().unwrap_or("")),
                crate::visibility::csv_field(&row.action),
                row.entity_pid,
            );
        }
        let response = axum::response::Response::builder()
            .header("content-type", "text/csv; charset=utf-8")
            .body(axum::body::Body::from(csv))
            .map_err(|e| Error::Any(e.into()))?;
        return Ok(if truncated {
            super::visibility::say_truncated(response, "evidence-pack", true)
        } else {
            response
        });
    }
    let decisions: Vec<serde_json::Value> = decision_entries(&ctx, &privileged_scope())
        .await?
        .into_iter()
        .filter(|(at, _)| *at >= from && *at <= to)
        .map(|(_, entry)| entry)
        .collect();
    format::json(serde_json::json!({
        "window": { "from": from, "to": to },
        "audit_rows": audit_rows,
        "truncated": truncated,
        "decisions": decisions,
        "note": "audit rows capped at 2000, in the order written (oldest first); narrow the window for completeness",
    }))
}

// ─── Compliance ─────────────────────────────────────────────────────────────

/// `GET /api/compliance/register` — risks categorized `compliance`,
/// exposure-sorted, mirroring the technical-debt register.
#[debug_handler]
async fn compliance_register(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    headers: HeaderMap,
) -> Result<Response> {
    let scope = super::plan_access::HiddenScope::of_totals(&ctx, &caller).await?;
    let body = risk_register_body(&ctx, "compliance", &scope).await?;
    conditional(&headers, &body)
}

/// Query for conformance findings: the gate-recency threshold.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct ConformanceQuery {
    /// Calendar days an unfinished, target-dated item may go without a gate
    /// review before it is a finding, 1 to 365 (default 90); outside that, `422`.
    review_days: Option<u32>,
}

/// `GET /api/compliance/findings?review_days=` — derived conformance
/// checks, each with its rule disclosed. A findings list — no
/// invented compliance score.
#[debug_handler]
async fn compliance_findings(
    axa::extract::Query(query): axa::extract::Query<ConformanceQuery>,
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    headers: HeaderMap,
) -> Result<Response> {
    let scope = super::plan_access::HiddenScope::of(&ctx, &caller).await?;
    let review_days = i64::from(super::within(
        query.review_days,
        "review_days",
        (1, 365),
        90,
    )?);
    let now = crate::datetime::Timestamp::now();
    let today = crate::tz::deployment_date(now);
    let items = live!(plans, &ctx, &scope);
    let risk_rows = live!(risks, &ctx, &scope);
    let review_rows = scope.keep(
        sqlx::query_as::<_, gate_reviews::Model>("SELECT * FROM gate_reviews")
            .fetch_all(crate::db::pool(&ctx))
            .await?,
    );
    let mut findings: Vec<serde_json::Value> = Vec::new();

    // Rule 1: unfinished item past its target date with no gate review
    // in the last `review_days` calendar days.
    let last_review: std::collections::BTreeMap<Uuid, crate::datetime::Timestamp> = review_rows
        .iter()
        .fold(std::collections::BTreeMap::new(), |mut acc, review| {
            let at = review.decided_at.to_utc();
            let entry = acc.entry(review.plan_pid).or_insert(at);
            if at > *entry {
                *entry = at;
            }
            acc
        });
    for item in &items {
        let finished = super::visibility::is_finished(item);
        let target = item
            .data
            .get("target_date")
            .and_then(|v| v.as_str())
            .and_then(|s| crate::visibility::parse_flex_date(s, true));
        if !finished && target.is_some_and(|t| t < today) {
            let stale = last_review
                .get(&item.pid)
                .is_none_or(|at| (now - *at).num_days() > review_days);
            if stale {
                findings.push(serde_json::json!({
                    "rule": "overdue_item_without_recent_gate_review",
                    "detail": format!("past target with no gate review in {review_days} calendar days"),
                    "item": item_ref(item),
                }));
            }
        }
    }

    // Rule 2: escalated risks with no owner.
    for risk in risk_rows
        .iter()
        .filter(|r| r.escalated_at.is_some() && r.owner_ref.is_none())
    {
        findings.push(serde_json::json!({
            "rule": "escalated_risk_without_owner",
            "detail": "an escalated risk has no recorded owner",
            "risk_pid": risk.pid,
            "title": risk.title,
        }));
    }

    // Rule 3: open/mitigating risks past their review date.
    for risk in risk_rows.iter().filter(|r| {
        matches!(r.status.as_str(), "open" | "mitigating")
            && r.review_date.is_some_and(|d| d < today)
    }) {
        findings.push(serde_json::json!({
            "rule": "risk_past_review_date",
            "detail": "an open risk is past its scheduled review date",
            "risk_pid": risk.pid,
            "title": risk.title,
            "review_date": risk.review_date,
        }));
    }

    // Rule 4: approving gate decisions recorded without an approver.
    for review in review_rows.iter().filter(|r| {
        matches!(r.decision.as_str(), "approved" | "approved_with_conditions")
            && r.approver_ref.is_none()
    }) {
        findings.push(serde_json::json!({
            "rule": "gate_approval_without_approver",
            "detail": "an approving gate decision carries no approver_ref",
            "review_pid": review.pid,
            "gate": review.gate,
        }));
    }

    let body = serde_json::json!({
        "as_of": now,
        "review_days": review_days,
        "findings": findings,
    });
    conditional(&headers, &body)
}

// ─── CRO ────────────────────────────────────────────────────────────────────

/// `GET /api/risk/heatmap` — the CRO view: probability×impact matrix
/// over open risks, top exposures, per-portfolio posture,
/// concentration (disclosed 25% threshold), review hygiene, and the
/// declared risk appetite (or an honest "not configured").
#[debug_handler]
#[expect(clippy::too_many_lines)] // one pass: matrix + posture + hygiene + appetite
async fn risk_heatmap(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    headers: HeaderMap,
) -> Result<Response> {
    let scope = super::plan_access::HiddenScope::of_totals(&ctx, &caller).await?;
    let today = crate::tz::deployment_today();
    let items = live!(plans, &ctx, &scope);
    let risk_rows = live!(risks, &ctx, &scope);
    let by_pid: std::collections::BTreeMap<Uuid, &plans::Model> =
        items.iter().map(|i| (i.pid, i)).collect();
    let open: Vec<&risks::Model> = risk_rows
        .iter()
        .filter(|r| matches!(r.status.as_str(), "open" | "mitigating"))
        .collect();

    let cells = insights::heatmap_cells(
        &open
            .iter()
            .map(|r| (r.probability, r.impact))
            .collect::<Vec<_>>(),
    );
    let mut top: Vec<&&risks::Model> = open.iter().collect();
    top.sort_by_key(|r| std::cmp::Reverse(r.probability * r.impact));
    let top_risks: Vec<serde_json::Value> = top
        .iter()
        .take(10)
        .map(|risk| {
            serde_json::json!({
                "pid": risk.pid, "title": risk.title,
                "exposure": risk.probability * risk.impact,
                "category": risk.category.as_deref().unwrap_or("delivery"),
                "item": by_pid.get(&risk.plan_pid).map(|i| item_ref(i)),
            })
        })
        .collect();

    // Posture per portfolio bucket.
    let bucket_of = |pid: &Uuid| -> Option<Uuid> {
        by_pid.get(pid).and_then(|item| {
            if item.kind.as_deref() == Some("Portfolio") {
                Some(item.pid)
            } else {
                item.parent_pid
            }
        })
    };
    let mut posture: std::collections::BTreeMap<Option<Uuid>, (i32, usize, usize)> =
        std::collections::BTreeMap::new();
    for risk in &risk_rows {
        let bucket = bucket_of(&risk.plan_pid);
        let entry = posture.entry(bucket).or_default();
        if matches!(risk.status.as_str(), "open" | "mitigating") {
            entry.0 += risk.probability * risk.impact;
        }
        if risk.escalated_at.is_some() {
            entry.1 += 1;
        }
        if risk.status == "materialized" {
            entry.2 += 1;
        }
    }
    let posture: Vec<serde_json::Value> = posture
        .iter()
        .map(|(bucket, (exposure, escalated, materialized))| {
            serde_json::json!({
                "portfolio": bucket.and_then(|pid| by_pid.get(&pid)).map(|i| item_ref(i)),
                "open_exposure": exposure,
                "escalated": escalated,
                "materialized": materialized,
            })
        })
        .collect();

    // Concentration: risks carrying >= 25% of estate open exposure.
    let estate_exposure: i32 = open.iter().map(|r| r.probability * r.impact).sum();
    let concentration: Vec<serde_json::Value> = open
        .iter()
        .filter(|r| estate_exposure > 0 && (r.probability * r.impact) * 4 >= estate_exposure)
        .map(|risk| {
            serde_json::json!({
                "pid": risk.pid, "title": risk.title,
                "exposure": risk.probability * risk.impact,
                "share_threshold": "25% of estate open exposure",
            })
        })
        .collect();

    // Hygiene: open risks past their review date.
    let overdue_reviews: Vec<&&risks::Model> = open
        .iter()
        .filter(|r| r.review_date.is_some_and(|d| d < today))
        .collect();
    let overdue_reviews_total = overdue_reviews.len();
    let overdue_reviews: Vec<serde_json::Value> = overdue_reviews
        .into_iter()
        .take(10)
        .map(|risk| {
            serde_json::json!({
                "pid": risk.pid, "title": risk.title, "review_date": risk.review_date,
            })
        })
        .collect();

    // Declared appetite (or an honest absence).
    let appetite = insights::parse_appetite(
        std::env::var("PROJECT_PORTFOLIO_MANAGEMENT_RISK_APPETITE")
            .ok()
            .as_deref(),
    );
    let breaches: Vec<serde_json::Value> = match &appetite {
        None => Vec::new(),
        Some(appetite) => {
            let mut breaches = Vec::new();
            if let Some(max) = appetite.max_open_exposure
                && estate_exposure > max
            {
                breaches.push(serde_json::json!({
                    "rule": "estate_open_exposure_above_appetite",
                    "exposure": estate_exposure, "max": max,
                }));
            }
            if let Some(max) = appetite.max_item_exposure {
                for risk in open.iter().filter(|r| r.probability * r.impact > max) {
                    breaches.push(serde_json::json!({
                        "rule": "risk_exposure_above_appetite",
                        "pid": risk.pid, "title": risk.title,
                        "exposure": risk.probability * risk.impact, "max": max,
                    }));
                }
            }
            breaches
        }
    };

    let body = serde_json::json!({
        "as_of": crate::datetime::Timestamp::now(),
        "open_risks": open.len(),
        "estate_open_exposure": estate_exposure,
        "cells": cells,
        "top_risks": top_risks,
        "posture": posture,
        "concentration": concentration,
        "overdue_reviews": overdue_reviews,
        "overdue_reviews_total": overdue_reviews_total,
        "appetite": appetite,
        "appetite_note": if appetite.is_some() {
            "declared via PROJECT_PORTFOLIO_MANAGEMENT_RISK_APPETITE"
        } else {
            "no risk appetite configured; no thresholds invented"
        },
        "breaches": breaches,
    });
    conditional(&headers, &body)
}

// ─── CISO ───────────────────────────────────────────────────────────────────

/// `GET /api/security/register` — risks categorized `security`, plus
/// the disclosed heuristic: items at `g3_delivery` or later with no
/// security-category risk ever recorded (a proxy for "no security
/// review happened", stated as such).
#[debug_handler]
async fn security_register(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    headers: HeaderMap,
) -> Result<Response> {
    let scope = super::plan_access::HiddenScope::of_totals(&ctx, &caller).await?;
    let mut body = risk_register_body(&ctx, "security", &scope).await?;
    let items = live!(plans, &ctx, &scope);
    let risk_rows = live!(risks, &ctx, &scope);
    let with_security: std::collections::HashSet<Uuid> = risk_rows
        .iter()
        .filter(|r| r.category.as_deref() == Some("security"))
        .map(|r| r.plan_pid)
        .collect();
    let late = ["g3_delivery", "g4_launch", "g5_benefits"];
    let unreviewed: Vec<serde_json::Value> = items
        .iter()
        .filter(|item| {
            item.stage
                .as_deref()
                .is_some_and(|stage| late.contains(&stage))
                && !with_security.contains(&item.pid)
        })
        .map(|item| serde_json::json!({ "item": item_ref(item), "stage": item.stage }))
        .collect();
    if let Some(map) = body.as_object_mut() {
        map.insert(
            "unreviewed_at_late_stage".to_string(),
            serde_json::json!({
                "heuristic": "items at g3_delivery+ with no security-category risk ever recorded — a proxy, not proof of a missing review",
                "items": unreviewed,
            }),
        );
    }
    conditional(&headers, &body)
}

// ─── Regulator ──────────────────────────────────────────────────────────────

/// `GET /api/regulator/extract` — deliberately coarse aggregates per
/// portfolio: stage, member counts, gate-decision counts, per-currency
/// spend totals, and benefit claims. No person references, no
/// item-level budgets — coarseness is the design. Under enforcement,
/// an ABAC `mask` obligation additionally drops portfolio names.
#[debug_handler]
#[expect(clippy::too_many_lines)] // one linear pipeline: load, derive, shape
async fn regulator_extract(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    headers: HeaderMap,
) -> Result<Response> {
    let scope = super::plan_access::HiddenScope::of(&ctx, &caller).await?;
    // Record-level pass: read with no resource attrs; a policy may
    // attach the `mask` obligation (e.g. for dept=regulator tokens).
    let obligations = authorize_record(&caller, Action::Read, &std::collections::BTreeMap::new())
        .map_err(|(status, reason)| {
        Error::CustomError(status, axa::error::ErrorDetail::new("forbidden", reason))
    })?;
    let masked = crate::auth::masks(&obligations);

    let items = live!(plans, &ctx, &scope);
    let budget_rows = live!(budget_lines, &ctx, &scope);
    let benefit_rows = live!(benefits, &ctx, &scope);
    let review_rows = scope.keep(
        sqlx::query_as::<_, gate_reviews::Model>("SELECT * FROM gate_reviews")
            .fetch_all(crate::db::pool(&ctx))
            .await?,
    );

    let mut portfolios = Vec::new();
    for portfolio in items
        .iter()
        .filter(|i| i.kind.as_deref() == Some("Portfolio"))
    {
        let member_pids: std::collections::HashSet<Uuid> = items
            .iter()
            .filter(|i| i.pid == portfolio.pid || i.parent_pid == Some(portfolio.pid))
            .map(|i| i.pid)
            .collect();
        let mut members: std::collections::BTreeMap<&str, usize> =
            std::collections::BTreeMap::new();
        for item in items.iter().filter(|i| member_pids.contains(&i.pid)) {
            *members
                .entry(item.kind.as_deref().unwrap_or("unspecified"))
                .or_default() += 1;
        }
        let mut gates: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
        for review in review_rows
            .iter()
            .filter(|r| member_pids.contains(&r.plan_pid))
        {
            *gates.entry(review.decision.as_str()).or_default() += 1;
        }
        let lines: Vec<&budget_lines::Model> = budget_rows
            .iter()
            .filter(|b| member_pids.contains(&b.plan_pid))
            .collect();
        let spend = super::or_overflow(
            insights::variance_by_currency(&money_lines(&lines)),
            "portfolio spend",
        )?
        .into_iter()
        .map(|row| {
            serde_json::json!({
                "currency": row.currency,
                "planned_minor": row.planned_minor,
                "actual_minor": row.actual_minor,
            })
        })
        .collect::<Vec<_>>();
        let mut benefits_per_currency: std::collections::BTreeMap<&str, (i64, i64)> =
            std::collections::BTreeMap::new();
        for benefit in benefit_rows
            .iter()
            .filter(|b| member_pids.contains(&b.plan_pid))
        {
            if let Some(currency) = benefit.currency.as_deref() {
                let entry = benefits_per_currency.entry(currency).or_default();
                entry.0 = super::or_overflow(
                    entry.0.checked_add(benefit.target_minor.unwrap_or(0)),
                    "benefit targets",
                )?;
                entry.1 = super::or_overflow(
                    entry.1.checked_add(benefit.realized_minor),
                    "realized benefits",
                )?;
            }
        }
        let benefits_view: Vec<serde_json::Value> = benefits_per_currency
            .iter()
            .map(|(currency, (target, realized))| {
                serde_json::json!({
                    "currency": currency,
                    "target_minor": target,
                    "realized_minor": realized,
                })
            })
            .collect();
        portfolios.push(serde_json::json!({
            "pid": portfolio.pid,
            "name": if masked { serde_json::Value::Null } else { serde_json::json!(portfolio.name) },
            "stage": portfolio.stage,
            "members": members,
            "gate_decisions": gates,
            "spend": spend,
            "benefits": benefits_view,
        }));
    }
    let body = serde_json::json!({
        "as_of": crate::datetime::Timestamp::now(),
        "masked": masked,
        "note": "deliberately coarse: portfolio-level aggregates only — no person references, no item-level budgets; `mask` obligation additionally withholds names",
        "portfolios": portfolios,
    });
    conditional(&headers, &body)
}

// ─── Shared ─────────────────────────────────────────────────────────────────

/// The category risk-register body (compliance / security), mirroring
/// the technical-debt register's shape.
async fn risk_register_body(
    ctx: &AppContext,
    category: &str,
    scope: &super::plan_access::HiddenScope,
) -> Result<serde_json::Value> {
    let items = live!(plans, ctx, scope);
    let risk_rows = live!(risks, ctx, scope);
    let by_pid: std::collections::BTreeMap<Uuid, &plans::Model> =
        items.iter().map(|i| (i.pid, i)).collect();
    let mut rows = category_risks(&risk_rows, category);
    rows.sort_by_key(|r| std::cmp::Reverse(r.probability * r.impact));
    let mut statuses: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
    for risk in &rows {
        *statuses.entry(risk.status.as_str()).or_default() += 1;
    }
    let open_exposure: i32 = rows
        .iter()
        .filter(|r| matches!(r.status.as_str(), "open" | "mitigating"))
        .map(|r| r.probability * r.impact)
        .sum();
    let register: Vec<serde_json::Value> = rows
        .iter()
        .map(|risk| {
            serde_json::json!({
                "pid": risk.pid,
                "title": risk.title,
                "status": risk.status,
                "exposure": risk.probability * risk.impact,
                "escalated": risk.escalated_at.is_some(),
                "owner_ref": risk.owner_ref,
                "item": by_pid.get(&risk.plan_pid).map(|i| item_ref(i)),
            })
        })
        .collect();
    Ok(serde_json::json!({
        "as_of": crate::datetime::Timestamp::now(),
        "note": format!("risks with category `{category}`; exposure = probability x impact"),
        "open_exposure": open_exposure,
        "statuses": statuses,
        "register": register,
    }))
}

/// ETag-conditional JSON response; the tag excludes `as_of`.
fn conditional(headers: &HeaderMap, body: &serde_json::Value) -> Result<Response> {
    let mut fingerprint = body.clone();
    if let Some(map) = fingerprint.as_object_mut() {
        map.remove("as_of");
    }
    super::conditional_json(headers, &super::etag_of(&fingerprint), body)
}

/// The oversight routes (read-only GETs plus the snapshot POST).
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/board/pack", get(board_pack))
        .add("/board/investments", get(board_investments))
        .add("/board/snapshots", post(take_snapshot))
        .add("/board/trends", get(board_trends))
        .add("/auditor/trail", get(auditor_trail))
        .add("/auditor/findings", get(auditor_findings))
        .add("/auditor/evidence-pack", get(evidence_pack))
        .add("/compliance/register", get(compliance_register))
        .add("/compliance/findings", get(compliance_findings))
        .add("/risk/heatmap", get(risk_heatmap))
        .add("/security/register", get(security_register))
        .add("/regulator/extract", get(regulator_extract))
}
