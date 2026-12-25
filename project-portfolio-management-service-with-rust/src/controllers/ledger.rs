//! The portfolio ledger (EX-12). Rules in [`crate::ledger`].
//!
//! * `POST`/`GET /api/funding-allocations`: money a funding source allocated, on a date (append-only);
//! * `PUT /api/plans/{pid}/budget-lines/{line}/funding-allocation`: which allocation a line draws on;
//! * `GET /api/funding-allocations/{pid}/trace`: **what did this allocation buy?** in one answer: the budget
//!   lines that draw on it, their gates, the milestones met on those plans, the benefits validated on them,
//!   per currency, and the money **not traced** to any line, with its amount;
//! * `PUT`/`GET /api/cost-codes`: the map from the finance system's cost codes to budget lines;
//! * `POST /api/ledger/reconcile`: a CSV ledger export set beside the register. It writes nothing.
//!
//! Only plans the caller may read are traced: a line of a plan they cannot read is nowhere in the answer, so
//! to them the money on it shows as not traced.

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::prelude::*;
use axa::error::ErrorDetail;
use axum::http::StatusCode;
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use super::unprocessable_entity as unprocessable;
use crate::auth::MaybeAuthUser;
use crate::ledger::{self as rules, Line};
use crate::models::_entities::{
    benefit_validations, benefits, budget_lines, cost_code_maps as codes,
    funding_allocations as allocations, funding_sources, milestones,
};
use crate::models::audit_logs::Model as AuditModel;

/// Map a database error to an HTTP error. A violation of the one-code,
/// one-line constraint (`ccm_once`) becomes `409` with a readable message.
fn db_err(e: &sqlx::Error) -> Error {
    let t = e.to_string();
    if t.contains("ccm_once") {
        return Error::CustomError(
            StatusCode::CONFLICT,
            ErrorDetail::new(
                "conflict",
                "that cost code is already mapped: map it to one line only",
            ),
        );
    }
    Error::string(&t)
}

/// The routes.
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/funding-allocations", post(create))
        .add("/funding-allocations", get(list))
        .add("/funding-allocations/{pid}/trace", get(trace))
        .add(
            "/plans/{pid}/budget-lines/{line}/funding-allocation",
            put(attach),
        )
        .add("/cost-codes", put(map_code))
        .add("/cost-codes", get(list_codes))
        .add("/ledger/reconcile", post(reconcile))
}

/// The live plans the caller may read; the trace and totals only ever count
/// lines on these, so unreadable plans' money shows as untraced.
async fn visible_plans(ctx: &AppContext, caller: &MaybeAuthUser) -> Result<HashSet<Uuid>> {
    let all: Vec<Uuid> = sqlx::query_scalar("SELECT pid FROM plans WHERE deleted_at IS NULL")
        .fetch_all(crate::db::pool(ctx))
        .await?;
    Ok(super::plan_access::readable_plans(ctx, caller, &all).await)
}

// ---- allocations ----------------------------------------------------------------------------

#[derive(Debug, Deserialize, schemars::JsonSchema)]
/// `POST /api/funding-allocations` body. Allocations are append-only.
pub(crate) struct NewAllocation {
    /// Public id of the funding source the money comes from.
    funding_source_pid: Uuid,
    /// Allocated amount in minor currency units.
    amount_minor: i64,
    /// ISO currency code; amounts in different currencies are never summed.
    currency: String,
    /// The date the funding source made the allocation.
    allocated_on: crate::datetime::Date,
    #[serde(default)]
    /// Optional external reference (for example a finance document number).
    reference: Option<String>,
}

/// Render an allocation with its funding source name.
fn view(a: &allocations::Model, source: &str) -> Value {
    json!({ "pid": a.pid, "funding_source_pid": a.funding_source_pid, "funding_source": source, "amount_minor": a.amount_minor,
        "currency": a.currency, "allocated_on": a.allocated_on, "reference": a.reference })
}

/// `POST /api/funding-allocations`
#[debug_handler]
async fn create(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Json(b): Json<NewAllocation>,
) -> Result<Response> {
    let src: funding_sources::Model =
        sqlx::query_as("SELECT * FROM funding_sources WHERE pid = $1 LIMIT 1")
            .bind(b.funding_source_pid)
            .fetch_optional(crate::db::pool(&ctx))
            .await?
            .ok_or_else(|| unprocessable("funding_source_pid is not a funding source"))?;
    let mut problems = Vec::new();
    if b.amount_minor <= 0 {
        problems.push("amount_minor must be above 0");
    }
    if !crate::governance::valid_currency(&b.currency) {
        problems.push("currency must be an ISO 4217 code");
    }
    if b.allocated_on > crate::tz::deployment_today() {
        problems.push("allocated_on is not in the future");
    }
    if b.reference
        .as_deref()
        .is_some_and(|r| r.chars().count() > 120)
    {
        problems.push("reference is at most 120 characters");
    }
    if !problems.is_empty() {
        return Err(unprocessable(&problems.join("; ")));
    }
    let mut tx = crate::db::begin(&ctx).await?;
    let row: allocations::Model = sqlx::query_as(
        "INSERT INTO funding_allocations
             (pid, funding_source_pid, amount_minor, currency, allocated_on, reference, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING *",
    )
    .bind(Uuid::new_v4())
    .bind(src.pid)
    .bind(b.amount_minor)
    .bind(&b.currency)
    .bind(b.allocated_on)
    .bind(
        b.reference
            .map(|r| r.trim().to_string())
            .filter(|r| !r.is_empty()),
    )
    .bind(caller.actor())
    .fetch_one(tx.conn())
    .await?;
    AuditModel::record_on(
        tx.conn(),
        row.pid,
        "funding_allocation_recorded",
        caller.actor(),
        Some(json!({ "amount_minor": row.amount_minor, "currency": row.currency })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(view(&row, &src.name))
}

/// The lines drawing on each allocation that the caller may read. A line that moved to another source before AU-170 was
/// fixed may still name its old allocation; it does not count there.
async fn lines_by_allocation(
    ctx: &AppContext,
    visible: &HashSet<Uuid>,
) -> Result<HashMap<Uuid, Vec<budget_lines::Model>>> {
    let mut out: HashMap<Uuid, Vec<budget_lines::Model>> = HashMap::new();
    for l in sqlx::query_as::<_, budget_lines::Model>(
        "SELECT b.* FROM budget_lines b
         JOIN funding_allocations a ON a.pid = b.funding_allocation_pid
              AND a.funding_source_pid = b.funding_source_pid
         WHERE b.deleted_at IS NULL
         ORDER BY b.id",
    )
    .fetch_all(crate::db::pool(ctx))
    .await?
    {
        if visible.contains(&l.plan_pid)
            && let Some(a) = l.funding_allocation_pid
        {
            out.entry(a).or_default().push(l);
        }
    }
    Ok(out)
}

/// `GET /api/funding-allocations` — each allocation, how much of it budget lines you may read draw on, and
/// the money not traced to any line.
#[debug_handler]
async fn list(State(ctx): State<AppContext>, caller: MaybeAuthUser) -> Result<Response> {
    let visible = visible_plans(&ctx, &caller).await?;
    let by = lines_by_allocation(&ctx, &visible).await?;
    let names: HashMap<Uuid, String> =
        sqlx::query_as::<_, (Uuid, String)>("SELECT pid, name FROM funding_sources")
            .fetch_all(crate::db::pool(&ctx))
            .await?
            .into_iter()
            .collect();
    let rows: Vec<allocations::Model> =
        sqlx::query_as("SELECT * FROM funding_allocations ORDER BY allocated_on DESC, id DESC")
            .fetch_all(crate::db::pool(&ctx))
            .await?;
    let listed = rows.iter().map(|a| {
        let lines = by.get(&a.pid).map_or(&[][..], Vec::as_slice);
        let planned = super::total_of(
            lines.iter().map(|l| l.planned_minor),
            "planned on an allocation",
        )?;
        let untraced =
            super::or_overflow(rules::untraced(a.amount_minor, planned), "untraced money")?;
        let mut v = view(
            a,
            names.get(&a.funding_source_pid).map_or("", String::as_str),
        );
        v["planned_on_lines_minor"] = json!(planned);
        v["untraced_minor"] = json!(untraced);
        v["lines"] = json!(lines.len());
        Ok(v)
    });
    format::json(json!({ "allocations": listed.collect::<Result<Vec<_>>>()? }))
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
/// `PUT /api/plans/{pid}/budget-lines/{line}/funding-allocation` body.
pub(crate) struct AttachBody {
    /// The allocation the line draws on; `null` detaches it.
    #[serde(default)]
    funding_allocation_pid: Option<Uuid>,
}

/// `PUT /api/plans/{pid}/budget-lines/{line}/funding-allocation`
#[debug_handler]
async fn attach(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path((pid, line)): Path<(String, Uuid)>,
    Json(b): Json<AttachBody>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    let mut tx = crate::db::begin(&ctx).await?;
    // Locked, so that the source checked here is still the line's when it is attached (AU-170).
    let row: budget_lines::Model = sqlx::query_as(
        "SELECT * FROM budget_lines WHERE pid = $1 AND plan_pid = $2 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(line)
    .bind(plan.pid)
    .fetch_optional(tx.conn())
    .await?
    .ok_or(Error::NotFound)?;
    if let Some(a) = b.funding_allocation_pid {
        let alloc: allocations::Model =
            sqlx::query_as("SELECT * FROM funding_allocations WHERE pid = $1 LIMIT 1")
                .bind(a)
                .fetch_optional(tx.conn())
                .await?
                .ok_or_else(|| unprocessable("funding_allocation_pid is not an allocation"))?;
        if row.funding_source_pid != Some(alloc.funding_source_pid) {
            return Err(unprocessable(
                "the line's funding source must be the allocation's source: set the line's funding source first",
            ));
        }
        if row.currency != alloc.currency {
            return Err(unprocessable(
                "the line and the allocation are in different currencies",
            ));
        }
    }
    sqlx::query("UPDATE budget_lines SET funding_allocation_pid = $1 WHERE id = $2 RETURNING id")
        .bind(b.funding_allocation_pid)
        .bind(row.id)
        .fetch_one(tx.conn())
        .await?;
    AuditModel::record_on(
        tx.conn(),
        plan.pid,
        "budget_line_allocation_set",
        caller.actor(),
        Some(json!({ "line": line, "allocation": b.funding_allocation_pid })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(json!({ "line": line, "funding_allocation_pid": b.funding_allocation_pid }))
}

/// `GET /api/funding-allocations/{pid}/trace` — what the allocation bought.
#[debug_handler]
#[expect(clippy::too_many_lines)]
async fn trace(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
) -> Result<Response> {
    let pid = super::parse_pid(&pid)?;
    let a: allocations::Model =
        sqlx::query_as("SELECT * FROM funding_allocations WHERE pid = $1 LIMIT 1")
            .bind(pid)
            .fetch_optional(crate::db::pool(&ctx))
            .await?
            .ok_or(Error::NotFound)?;
    let source: String =
        sqlx::query_scalar("SELECT name FROM funding_sources WHERE pid = $1 LIMIT 1")
            .bind(a.funding_source_pid)
            .fetch_optional(crate::db::pool(&ctx))
            .await?
            .unwrap_or_default();
    let visible = visible_plans(&ctx, &caller).await?;
    let lines = lines_by_allocation(&ctx, &visible)
        .await?
        .remove(&a.pid)
        .unwrap_or_default();
    let plan_ids: Vec<Uuid> = lines
        .iter()
        .map(|l| l.plan_pid)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let names: HashMap<Uuid, String> =
        sqlx::query_as::<_, (Uuid, String)>("SELECT pid, name FROM plans WHERE pid = ANY($1)")
            .bind(&plan_ids)
            .fetch_all(crate::db::pool(&ctx))
            .await?
            .into_iter()
            .collect();
    // Milestones met on those plans.
    let ms: Vec<milestones::Model> = if plan_ids.is_empty() {
        Vec::new()
    } else {
        sqlx::query_as("SELECT * FROM milestones WHERE plan_pid = ANY($1) AND deleted_at IS NULL")
            .bind(&plan_ids)
            .fetch_all(crate::db::pool(&ctx))
            .await?
    };
    let derived =
        super::milestones::derive(&ctx, &ms, crate::tz::deployment_today(), 14, 5, false).await?;
    let milestone_rows: Vec<Value> = derived.json.iter().map(|(_, _, v)| json!({
        "plan": names.get(&Uuid::parse_str(v["plan_pid"].as_str().unwrap_or("")).unwrap_or_default()), "name": v["name"], "due": v["due"],
        "met": v["achieved"], "met_on": v["achieved_on"],
    })).collect();
    let met = milestone_rows.iter().filter(|m| m["met"] == true).count();
    // Benefits validated on those plans, per currency.
    let bens: Vec<benefits::Model> = if plan_ids.is_empty() {
        Vec::new()
    } else {
        sqlx::query_as("SELECT * FROM benefits WHERE plan_pid = ANY($1) AND deleted_at IS NULL")
            .bind(&plan_ids)
            .fetch_all(crate::db::pool(&ctx))
            .await?
    };
    let bids: Vec<Uuid> = bens.iter().map(|b| b.pid).collect();
    let vals = if bids.is_empty() {
        Vec::new()
    } else {
        sqlx::query_as::<_, benefit_validations::Model>(
            "SELECT * FROM benefit_validations WHERE benefit_pid = ANY($1)",
        )
        .bind(bids)
        .fetch_all(crate::db::pool(&ctx))
        .await?
    };
    let mut validated: BTreeMap<String, i64> = BTreeMap::new();
    let mut planned_b: BTreeMap<String, i64> = BTreeMap::new();
    // A validation states the amount validated to date, so the latest one per benefit counts.
    let mut latest: HashMap<Uuid, &benefit_validations::Model> = HashMap::new();
    for v in &vals {
        if latest.get(&v.benefit_pid).is_none_or(|x| x.id < v.id) {
            latest.insert(v.benefit_pid, v);
        }
    }
    for v in latest.values() {
        let total = validated.entry(v.currency.clone()).or_default();
        super::add_to(total, v.amount_minor, "validated benefits")?;
    }
    for b in &bens {
        if let (Some(c), Some(t)) = (&b.currency, b.target_minor) {
            super::add_to(
                planned_b.entry(c.clone()).or_default(),
                t,
                "planned benefits",
            )?;
        }
    }
    let planned = super::total_of(
        lines.iter().map(|l| l.planned_minor),
        "planned on an allocation",
    )?;
    let actual = super::total_of(
        lines.iter().map(|l| l.actual_minor),
        "spent on an allocation",
    )?;
    let gated = lines.iter().filter(|l| l.gate.is_some()).count();
    let released = lines.iter().filter(|l| l.released_at.is_some()).count();
    let untraced = super::or_overflow(rules::untraced(a.amount_minor, planned), "untraced money")?;
    let why = rules::untraced_reason(!lines.is_empty(), untraced);
    format::json(json!({
        "allocation": view(&a, &source),
        "currency": a.currency,
        "lines": lines.iter().map(|l| json!({ "line_pid": l.pid, "plan_pid": l.plan_pid, "plan": names.get(&l.plan_pid), "description": l.description,
            "category": l.category, "planned_minor": l.planned_minor, "actual_minor": l.actual_minor, "gate": l.gate, "released": l.released_at.is_some() })).collect::<Vec<_>>(),
        "money": {
            "allocated_minor": a.amount_minor, "planned_on_lines_minor": planned, "spent_minor": actual,
            "untraced_minor": untraced,
            "untraced_reason": why.map(|w| w.1), "untraced_reason_code": why.map(|w| w.0),
        },
        "gates": { "lines_with_a_gate": gated, "released": released },
        "milestones": { "met": met, "total": milestone_rows.len(), "items": milestone_rows },
        "benefits": {
            "validated_by_currency": validated.iter().map(|(c, v)| json!({ "currency": c, "validated_minor": v })).collect::<Vec<_>>(),
            "planned_by_currency": planned_b.iter().map(|(c, v)| json!({ "currency": c, "planned_minor": v })).collect::<Vec<_>>(),
            "benefits": bens.len(),
        },
        "note": "What the allocation bought, in one answer: the budget lines that draw on it, their gates, the milestones met and the benefits validated on those plans. Money allocated but not on any line is untraced and is shown with its amount. Plans you may not read are not in this answer, so to you the money on their lines shows as untraced.",
    }))
}

// ---- cost codes -----------------------------------------------------------------------------

#[derive(Debug, Deserialize, schemars::JsonSchema)]
/// `PUT /api/cost-codes` body.
pub(crate) struct CodeBody {
    /// The finance system's cost code; each code maps to at most one line.
    cost_code: String,
    /// Public id of the budget line the code maps to.
    budget_line_pid: Uuid,
}

/// `PUT /api/cost-codes` — map a finance cost code to a budget line (one code, one line).
#[debug_handler]
async fn map_code(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Json(b): Json<CodeBody>,
) -> Result<Response> {
    let code = b.cost_code.trim().to_string();
    if !(1..=60).contains(&code.chars().count()) {
        return Err(unprocessable("cost_code is 1 to 60 characters"));
    }
    let line: budget_lines::Model =
        sqlx::query_as("SELECT * FROM budget_lines WHERE pid = $1 AND deleted_at IS NULL LIMIT 1")
            .bind(b.budget_line_pid)
            .fetch_optional(crate::db::pool(&ctx))
            .await?
            .ok_or_else(|| unprocessable("budget_line_pid is not a budget line"))?;
    // The line sits on a plan: the caller must be able to read it, or the answer is the same as for no line.
    if !visible_plans(&ctx, &caller).await?.contains(&line.plan_pid) {
        return Err(unprocessable("budget_line_pid is not a budget line"));
    }
    let existing: Option<i64> = sqlx::query_scalar(
        "SELECT id FROM cost_code_maps WHERE lower(btrim(cost_code)) = lower($1) LIMIT 1",
    )
    .bind(&code)
    .fetch_optional(crate::db::pool(&ctx))
    .await?;
    let mut tx = crate::db::begin(&ctx).await?;
    let row: codes::Model = if let Some(id) = existing {
        sqlx::query_as("UPDATE cost_code_maps SET budget_line_pid = $1 WHERE id = $2 RETURNING *")
            .bind(line.pid)
            .bind(id)
            .fetch_one(tx.conn())
            .await
            .map_err(|e| db_err(&e))?
    } else {
        sqlx::query_as(
            "INSERT INTO cost_code_maps (pid, cost_code, budget_line_pid, created_by)
             VALUES ($1, $2, $3, $4)
             RETURNING *",
        )
        .bind(Uuid::new_v4())
        .bind(code)
        .bind(line.pid)
        .bind(caller.actor())
        .fetch_one(tx.conn())
        .await
        .map_err(|e| db_err(&e))?
    };
    AuditModel::record_on(
        tx.conn(),
        row.pid,
        "cost_code_mapped",
        caller.actor(),
        Some(json!({ "line": line.pid })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(json!({ "cost_code": row.cost_code, "budget_line_pid": row.budget_line_pid }))
}

/// `GET /api/cost-codes` — the mapped codes whose line is on a plan you may read.
#[debug_handler]
async fn list_codes(State(ctx): State<AppContext>, caller: MaybeAuthUser) -> Result<Response> {
    let visible = visible_plans(&ctx, &caller).await?;
    let lines: HashMap<Uuid, budget_lines::Model> = sqlx::query_as::<_, budget_lines::Model>(
        "SELECT * FROM budget_lines WHERE deleted_at IS NULL",
    )
    .fetch_all(crate::db::pool(&ctx))
    .await?
    .into_iter()
    .map(|l| (l.pid, l))
    .collect();
    let rows: Vec<codes::Model> = sqlx::query_as("SELECT * FROM cost_code_maps ORDER BY cost_code")
        .fetch_all(crate::db::pool(&ctx))
        .await?;
    format::json(
        json!({ "cost_codes": rows.iter().filter(|c| lines.get(&c.budget_line_pid).is_some_and(|l| visible.contains(&l.plan_pid)))
        .map(|c| json!({ "cost_code": c.cost_code, "budget_line_pid": c.budget_line_pid })).collect::<Vec<_>>() }),
    )
}

/// `POST /api/ledger/reconcile` — body: a CSV export (`cost_code,amount_minor,currency`). Writes nothing.
#[debug_handler]
async fn reconcile(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    body: String,
) -> Result<Response> {
    if body.len() > 1_000_000 {
        return Err(unprocessable("the file is over 1 MB: split it"));
    }
    let rows = rules::parse(&body).map_err(|p| unprocessable(&p.join("; ")))?;
    let visible = visible_plans(&ctx, &caller).await?;
    let lines: HashMap<Uuid, budget_lines::Model> = sqlx::query_as::<_, budget_lines::Model>(
        "SELECT * FROM budget_lines WHERE deleted_at IS NULL",
    )
    .fetch_all(crate::db::pool(&ctx))
    .await?
    .into_iter()
    .map(|l| (l.pid, l))
    .collect();
    let map: HashMap<String, Line> =
        sqlx::query_as::<_, codes::Model>("SELECT * FROM cost_code_maps")
            .fetch_all(crate::db::pool(&ctx))
            .await?
            .into_iter()
            .filter_map(|c| {
                let l = lines.get(&c.budget_line_pid)?;
                visible.contains(&l.plan_pid).then(|| {
                    (
                        c.cost_code.trim().to_lowercase(),
                        Line {
                            line_pid: l.pid,
                            currency: l.currency.clone(),
                            actual_minor: l.actual_minor,
                        },
                    )
                })
            })
            .collect();
    let report = rules::reconcile(&rows, &map).map_err(|p| unprocessable(&p))?;
    format::json(json!({
        "rows": rows.len(), "report": report,
        "note": "Each row's cost code is looked up in the cost-code map; the rows for a code are summed and set beside what the register holds as spent on the line. A code that is not mapped (or maps to a line you may not read) is listed as unmatched with its amount. A row in another currency than its line is a mismatch and is not summed in. Nothing is written.",
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::response::IntoResponse;

    #[test]
    fn db_err_maps_ccm_once_to_conflict_and_others_to_internal() {
        let conflict = db_err(&sqlx::Error::Protocol("duplicate key ccm_once".into()));
        assert_eq!(conflict.into_response().status(), StatusCode::CONFLICT);
        let other = db_err(&sqlx::Error::Protocol("boom".into()));
        assert_eq!(
            other.into_response().status(),
            StatusCode::INTERNAL_SERVER_ERROR
        );
    }
}
