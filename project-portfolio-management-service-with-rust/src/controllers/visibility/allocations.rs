//! Resource allocations, the skill gap and the capacity rollup.

use super::super::register::Told;
use super::super::unprocessable;
use serde::Deserialize;
use uuid::Uuid;

use crate::auth::MaybeAuthUser;
use crate::models::_entities::allocations;
use crate::models::audit_logs::Model as AuditModel;
use crate::models::visibility as vis_models;
use crate::prelude::*;
use crate::validation::{MAX_ARRAY_LEN, MAX_ITEM_LEN};
use crate::visibility as rules;
use crate::workers_client;

/// `POST /api/plans/{pid}/allocations` body.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct AllocationPayload {
    /// `person:` / `worker:` `EntityRef` URN. Omit it with `placeholder: true`.
    #[serde(default)]
    person_ref: String,
    /// Role-only demand with no person yet (SC-7): needs a `role`, takes no
    /// `person_ref`, and is resolved to a named person later.
    #[serde(default)]
    placeholder: bool,
    /// Role the booking is for; required for a placeholder, optional otherwise.
    #[serde(default)]
    role: Option<String>,
    /// Percent of the person's capacity (1–100).
    percent: i32,
    /// First day of the booking; absent means open-ended at the start.
    #[serde(default)]
    start_date: Option<crate::datetime::Date>,
    /// Last day of the booking (not before `start_date`); absent means open-ended.
    #[serde(default)]
    end_date: Option<crate::datetime::Date>,
    /// Short skill tags this allocation requires (T-28c). Only the
    /// requirement tags land here — never any resolved skill data.
    #[serde(default)]
    skills_required: Vec<String>,
    /// `committed` (default, firm) or `proposed` (hoped for; PJ-4). A proposal
    /// never counts toward committed utilization or over-allocation.
    #[serde(default)]
    booking: Option<String>,
    /// Asked of the resource manager (PJ-4).
    #[serde(default)]
    requested: bool,
}

/// `POST /api/plans/{pid}/allocations` — book a person (or a role placeholder) on a plan. A committed booking needs the plan's register guard; a proposed one does not. Audited as `allocation_added`.
#[debug_handler]
pub(super) async fn create_allocation(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
    Json(payload): Json<AllocationPayload>,
) -> Result<Response> {
    let mut problems = Vec::new();
    if payload.placeholder {
        if !payload.person_ref.is_empty() {
            problems.push("a placeholder takes no person_ref".to_string());
        }
        if payload.role.as_deref().is_none_or(|r| r.trim().is_empty()) {
            problems.push("a placeholder needs a role".to_string());
        }
    } else if !super::super::governance::valid_ref(&payload.person_ref, &["person", "worker"]) {
        problems.push("person_ref must be a person:/worker: URN".to_string());
    }
    if !(1..=100).contains(&payload.percent) {
        problems.push(format!("percent must be 1–100, got {}", payload.percent));
    }
    if let (Some(start), Some(end)) = (payload.start_date, payload.end_date)
        && end < start
    {
        problems.push("end_date is before start_date".to_string());
    }
    if payload
        .booking
        .as_deref()
        .is_some_and(|b| !["proposed", "committed"].contains(&b))
    {
        problems.push("booking must be proposed or committed".to_string());
    }
    if payload.skills_required.len() > MAX_ARRAY_LEN {
        problems.push(format!("skills_required: exceeds {MAX_ARRAY_LEN} entries"));
    }
    for (i, tag) in payload.skills_required.iter().enumerate() {
        if tag.trim().is_empty() {
            problems.push(format!("skills_required[{i}]: must not be blank"));
        } else if tag.chars().count() > MAX_ITEM_LEN {
            problems.push(format!(
                "skills_required[{i}]: exceeds {MAX_ITEM_LEN} characters"
            ));
        }
    }
    if !problems.is_empty() {
        return Err(unprocessable(&problems.join("; ")));
    }
    let item = super::super::governance::find_item(&ctx, &pid).await?;
    let booking = payload.booking.as_deref().unwrap_or("committed");
    super::super::register::guard_booking(&ctx, &caller, item.pid, booking, Told::Details).await?;
    // The pid first and then the placeholder's, as the insert drew them before SQ-1.
    let row_pid = Uuid::new_v4();
    let person_ref = if payload.placeholder {
        format!(
            "{}{}",
            crate::portfolio_resources::PLACEHOLDER_PREFIX,
            Uuid::new_v4()
        )
    } else {
        payload.person_ref.clone()
    };
    let mut tx = crate::db::begin(&ctx).await?;
    let row_pid: Uuid = sqlx::query_scalar(
        "INSERT INTO allocations
             (pid, plan_pid, person_ref, role, percent, booking, requested, start_date, end_date,
              deleted_at, skills_required)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
         RETURNING pid",
    )
    .bind(row_pid)
    .bind(item.pid)
    .bind(person_ref)
    .bind(payload.role.clone())
    .bind(payload.percent)
    .bind(booking)
    .bind(payload.requested)
    .bind(payload.start_date)
    .bind(payload.end_date)
    .bind(None::<crate::datetime::OffsetDateTime>)
    .bind(serde_json::json!(payload.skills_required))
    .fetch_one(tx.conn())
    .await?;
    AuditModel::record_on(tx.conn(), row_pid, "allocation_added", caller.actor(), None)
        .await
        .map_err(super::super::audit_failed)?;
    tx.commit().await?;
    format::json(serde_json::json!({ "pid": row_pid.to_string() }))
}

/// `GET /api/plans/{pid}/skill-gap` — for every allocation on this
/// plan carrying `skills_required` tags, resolve the assigned
/// person's held skills live against the worker service (by
/// `EntityRef`, TTL-cached, T-28c) and report each tag's status.
#[debug_handler]
pub(super) async fn skill_gap(
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let item = super::super::governance::find_item(&ctx, &pid).await?;
    let rows = vis_models::allocations_for(&ctx, item.pid).await?;
    let base_url = std::env::var(workers_client::BASE_URL_ENV).ok();
    let mut findings = Vec::new();
    for row in &rows {
        let tags: Vec<String> =
            serde_json::from_value(row.skills_required.clone()).unwrap_or_default();
        // A placeholder has no person whose skills could be held yet.
        if tags.is_empty() || crate::portfolio_resources::is_placeholder(&row.person_ref) {
            continue;
        }
        let resolved = workers_client::resolve_skills(base_url.as_deref(), &row.person_ref).await;
        let (held, reason) = match &resolved {
            Ok(held) => (Some(held.as_slice()), None),
            Err(reason) => (None, Some(reason.as_str())),
        };
        findings.extend(rules::skill_gap(
            row.pid,
            &row.person_ref,
            &tags,
            held,
            reason,
        ));
    }
    format::json(serde_json::json!({ "plan_pid": item.pid.to_string(), "findings": findings }))
}

/// `GET /api/plans/{pid}/allocations`.
#[debug_handler]
pub(super) async fn list_allocations(
    State(ctx): State<AppContext>,
    Path(pid): Path<String>,
) -> Result<Response> {
    let item = super::super::governance::find_item(&ctx, &pid).await?;
    format::json(vis_models::allocations_for(&ctx, item.pid).await?)
}

/// A plan's live booking as it is now, for what is judged before the transaction that changes it.
pub(crate) async fn find_allocation(
    ctx: &AppContext,
    plan: Uuid,
    pid: Uuid,
) -> Result<allocations::Model> {
    sqlx::query_as(
        "SELECT * FROM allocations WHERE pid = $1 AND plan_pid = $2 AND deleted_at IS NULL",
    )
    .bind(pid)
    .bind(plan)
    .fetch_optional(crate::db::pool(ctx))
    .await?
    .ok_or(Error::NotFound)
}

/// A plan's live booking, held until the transaction ends.
pub(crate) async fn lock_allocation(
    tx: &mut crate::db::Tx,
    plan: Uuid,
    pid: Uuid,
) -> Result<allocations::Model> {
    sqlx::query_as(
        "SELECT * FROM allocations WHERE pid = $1 AND plan_pid = $2 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(pid)
    .bind(plan)
    .fetch_optional(tx.conn())
    .await?
    .ok_or(Error::NotFound)
}

/// What `person` would carry over the span of `booking` if it were theirs and firm. It takes the lock that a change of
/// the person's availability takes, so of two bookings made firm at the same moment the second counts the first (AU-174).
pub(crate) async fn load_with(
    tx: &mut crate::db::Tx,
    person: &str,
    booking: &allocations::Model,
) -> Result<crate::availability::Load> {
    super::super::advisory_lock_on(tx, "availability", person).await?;
    let from = booking
        .start_date
        .unwrap_or_else(crate::tz::deployment_today);
    let to = booking.end_date.unwrap_or_else(|| {
        // A year on, or the last date a `Date` holds when a year on is past it.
        from.checked_add_days(crate::datetime::Days::new(365))
            .unwrap_or(crate::datetime::Date::MAX)
    });
    let firm: Vec<allocations::Model> = sqlx::query_as(
        "SELECT * FROM allocations
         WHERE person_ref = $1 AND deleted_at IS NULL AND booking = 'committed' AND id <> $2",
    )
    .bind(person)
    .bind(booking.id)
    .fetch_all(tx.conn())
    .await?;
    let allocs: Vec<crate::availability::Alloc> = firm
        .iter()
        .chain(std::iter::once(booking))
        .map(|a| crate::availability::Alloc {
            percent: a.percent,
            start: a.start_date,
            end: a.end_date,
        })
        .collect();
    let ranges = super::super::availability::ranges_on(tx, person).await?;
    Ok(crate::availability::load(from, to, &allocs, &ranges))
}

/// `POST …/allocations/{a_pid}/commit` query.
#[derive(Debug, Deserialize, Default, schemars::JsonSchema)]
pub(crate) struct CommitBody {
    /// Commit even though it would push the person over their capacity.
    #[serde(default)]
    confirm: bool,
}

/// `POST /api/plans/{pid}/allocations/{a_pid}/commit` — turn a proposed booking
/// into a committed one (PJ-4). Allowed to the named person, a resource manager
/// or an admin. If, with this booking firm, the person would be **over their
/// capacity on any day** (PJ-3 availability), the answer is `409` with the
/// numbers, and only `?confirm=true` commits it anyway (audited as an
/// over-commitment). The plan's register guard judges it as it does a booking made firm at once (AU-175); a refusal
/// names the code and not the details.
#[debug_handler]
pub(super) async fn commit_allocation(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path((pid, a_pid)): Path<(String, String)>,
    Query(body): Query<CommitBody>,
) -> Result<Response> {
    let confirm = body.confirm;
    let item = super::super::governance::find_item(&ctx, &pid).await?;
    let a_pid = super::super::parse_pid(&a_pid)?;
    let seen = find_allocation(&ctx, item.pid, a_pid).await?;
    if !super::super::availability::may_manage_person(&caller, &seen.person_ref) {
        return Err(Error::NotFound);
    }
    if seen.booking == "proposed" {
        super::super::register::guard_booking(&ctx, &caller, item.pid, "committed", Told::CodeOnly)
            .await?;
    }
    let mut tx = crate::db::begin(&ctx).await?;
    // Read once the row is this request's own, so a booking resolved, committed or removed meanwhile is seen (AU-174).
    let allocation = lock_allocation(&mut tx, item.pid, a_pid).await?;
    if !super::super::availability::may_manage_person(&caller, &allocation.person_ref) {
        return Err(Error::NotFound);
    }
    if allocation.booking == "committed" {
        return Err(Error::CustomError(
            axum::http::StatusCode::CONFLICT,
            axa::error::ErrorDetail::new("conflict", "this booking is already committed"),
        ));
    }
    let load = load_with(&mut tx, &allocation.person_ref, &allocation).await?;
    let over = load.days_over > 0;
    if over && !confirm {
        return Err(Error::CustomError(
            axum::http::StatusCode::CONFLICT,
            axa::error::ErrorDetail::new(
                "over_capacity",
                format!(
                    "committing this would put the person over capacity on {} calendar day(s) (peak {}% against {}); repeat the request with ?confirm=true to commit anyway. Over: {}",
                    load.days_over,
                    load.peak_demand,
                    load.capacity_phrase(),
                    serde_json::to_string(&load.over).unwrap_or_default()
                ),
            ),
        ));
    }
    let row_pid = allocation.pid;
    // `fetch_one`: an update that finds no row is an error, as before SQ-1.
    sqlx::query_scalar::<_, i64>("UPDATE allocations SET booking = $1 WHERE id = $2 RETURNING id")
        .bind("committed")
        .bind(allocation.id)
        .fetch_one(tx.conn())
        .await?;
    AuditModel::record_on(
        tx.conn(),
        row_pid,
        "allocation_committed",
        caller.actor(),
        Some(
            serde_json::json!({ "over_capacity": over, "days_over": load.days_over,
                                  "peak_percent": load.peak_demand, "days_capacity_unknown": load.days_unknown }),
        ),
    )
    .await
    .map_err(super::super::audit_failed)?;
    tx.commit().await?;
    format::json(
        // CF-7: only a provable over-commitment needs confirming; days with no declared capacity are counted, not judged.
        serde_json::json!({ "pid": row_pid, "booking": "committed", "over_capacity": load.over(),
                            "days_capacity_unknown": load.days_unknown }),
    )
}

/// `DELETE /api/plans/{pid}/allocations/{a_pid}` — soft-delete.
#[debug_handler]
pub(super) async fn delete_allocation(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path((pid, a_pid)): Path<(String, String)>,
) -> Result<Response> {
    let item = super::super::governance::find_item(&ctx, &pid).await?;
    let a_pid = super::super::parse_pid(&a_pid)?;
    let deleted_at = crate::datetime::OffsetDateTime::from(crate::datetime::Timestamp::now());
    let mut tx = crate::db::begin(&ctx).await?;
    let allocation = lock_allocation(&mut tx, item.pid, a_pid).await?;
    let row_pid = allocation.pid;
    // `fetch_one`: an update that finds no row is an error, as before SQ-1.
    sqlx::query_scalar::<_, i64>(
        "UPDATE allocations SET deleted_at = $1 WHERE id = $2 RETURNING id",
    )
    .bind(Some(deleted_at))
    .bind(allocation.id)
    .fetch_one(tx.conn())
    .await?;
    AuditModel::record_on(
        tx.conn(),
        row_pid,
        "allocation_removed",
        caller.actor(),
        None,
    )
    .await
    .map_err(super::super::audit_failed)?;
    tx.commit().await?;
    format::empty_json()
}

/// `GET /api/capacity?from=&to=` — the per-person capacity rollup
/// over a window (default: today → today + 30 calendar days). Summed percent
/// over 100 ⇒ over-allocated (PPM-8).
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct CapacityParams {
    /// Window start; absent means today in the deployment's time zone.
    #[serde(default)]
    from: Option<crate::datetime::Date>,
    /// Window end; absent means 30 days after `from`. Not before `from`; at most ten years.
    #[serde(default)]
    to: Option<crate::datetime::Date>,
}

/// `GET /api/capacity` — per-person capacity over the window, counting only plans the caller may see; proposed bookings are a separate series and never added to committed load.
#[debug_handler]
pub(super) async fn capacity(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Query(params): Query<CapacityParams>,
) -> Result<Response> {
    let scope = super::super::plan_access::HiddenScope::of_totals(&ctx, &caller).await?;
    let today = crate::tz::deployment_today();
    let from = params.from.unwrap_or(today);
    let to = params.to.unwrap_or_else(|| {
        // Thirty days on, or the last date a `Date` holds when that is past it.
        from.checked_add_days(crate::datetime::Days::new(30))
            .unwrap_or(crate::datetime::Date::MAX)
    });
    if to < from {
        return Err(unprocessable("to is before from"));
    }
    if (to - from).num_days() > crate::availability::MAX_WINDOW_DAYS {
        return Err(unprocessable("the window may span at most ten years"));
    }
    let rows = scope.keep(vis_models::all_allocations(&ctx).await?);
    // PJ-4: proposed bookings are reported as their own series, never merged in.
    let proposed_rows: Vec<_> = scope
        .keep(vis_models::all_allocations_with_proposed(&ctx).await?)
        .into_iter()
        .filter(|a| a.booking == "proposed")
        .collect();
    let all_ranges = super::super::availability::all_ranges(&ctx).await?;
    let mut people: Vec<&str> = rows
        .iter()
        .chain(proposed_rows.iter())
        .map(|a| a.person_ref.as_str())
        .collect();
    people.sort_unstable();
    people.dedup();
    let mut out = Vec::with_capacity(people.len());
    for person in people {
        let theirs: Vec<(
            i32,
            Option<crate::datetime::Date>,
            Option<crate::datetime::Date>,
        )> = rows
            .iter()
            .filter(|a| a.person_ref == person)
            .map(|a| (a.percent, a.start_date, a.end_date))
            .collect();
        let total = rules::summed_percent(&theirs, from, to);
        // PJ-3: capacity is read per day from the person's availability ranges. CF-7: a day no range covers has
        // no declared capacity; it is over only past 100% (no range allows more), and otherwise unknown, so the
        // person is `over_allocated: null` rather than within capacity.
        let ranges = all_ranges.get(person).map_or(&[][..], Vec::as_slice);
        let in_window: Vec<_> = ranges
            .iter()
            .copied()
            .filter(|r| r.from <= to && r.to >= from)
            .collect();
        let allocs: Vec<crate::availability::Alloc> = theirs
            .iter()
            .map(|(percent, start, end)| crate::availability::Alloc {
                percent: *percent,
                start: *start,
                end: *end,
            })
            .collect();
        let load = crate::availability::load(from, to, &allocs, &in_window);
        let proposed: Vec<&allocations::Model> = proposed_rows
            .iter()
            .filter(|a| {
                a.person_ref == person
                    && a.start_date.is_none_or(|s| s <= to)
                    && a.end_date.is_none_or(|e| e >= from)
            })
            .collect();
        let would_exceed = if proposed.is_empty() {
            Some(false)
        } else {
            let mut both = allocs.clone();
            both.extend(proposed.iter().map(|a| crate::availability::Alloc {
                percent: a.percent,
                start: a.start_date,
                end: a.end_date,
            }));
            crate::availability::load(from, to, &both, &in_window).over()
        };
        let over_allocated = load.over();
        out.push(serde_json::json!({
            "person_ref": person,
            "allocated_percent": total,
            "over_allocated": over_allocated,
            "over_allocated_reason": over_allocated.is_none().then_some("capacity_undeclared"),
            "allocations": theirs.len(),
            "capacity": {
                "source": load.source(),
                "min_percent": load.min_capacity,
                "undeclared_days": load.days_undeclared,
                "unknown_days": load.days_unknown,
            },
            "peak_percent": load.peak_demand,
            "over_capacity": load.over,
            // The proposed series: what is hoped for, kept apart from the firm
            // figures above. `would_exceed_capacity` asks whether committing all
            // of it would push this person over their capacity on any day.
            "proposed": {
                "percent": proposed.iter().map(|a| i64::from(a.percent)).sum::<i64>(),
                "allocations": proposed.len(),
                "would_exceed_capacity": would_exceed,
            },
        }));
    }
    out.sort_by_key(|v| -v["allocated_percent"].as_i64().unwrap_or(0));
    format::json(serde_json::json!({ "from": from, "to": to, "people": out }))
}
