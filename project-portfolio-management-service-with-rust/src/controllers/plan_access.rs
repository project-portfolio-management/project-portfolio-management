//! Private plans (RM-8): mark a plan private and name who may see it. Pure
//! rules in [`crate::plan_access`].
//!
//! **What is enforced.** Any request addressed to a plan —
//! `/api/plans/{pid}` and everything beneath it — passes a guard layer that
//! answers `404` to a non-member. Plan **lists, search and duplicate checks**
//! omit private plans for non-members. Discussion, watchers, approvals,
//! custom fields and "My work" resolve their subjects through the same
//! check. A member (or an `access=admin` caller) sees the plan everywhere.
//!
//! **Aggregates (RM-8b).** Every cross-plan view — at-a-glance, executive, board,
//! financials, capacity, risk, compliance, engineering, scenarios, prioritization,
//! rollups, the audit and event feeds, and the rest — loads its rows through one
//! shared `HiddenScope`, so a private plan contributes to **no** total, list,
//! ranking or count for someone outside it. A private-plan test compares every
//! aggregate route before and after a private plan appears, and another enumerates
//! the mounted routes so a new one cannot skip the decision. What stays full by
//! design: the admin-only bulk reads (board pack, board investments, board trends,
//! auditor trail, evidence pack), which answer 403 to everyone else.

use super::unprocessable;
use std::collections::HashSet;

use crate::prelude::*;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response as AxumResponse};
use serde::Deserialize;
use uuid::Uuid;

use super::governance::find_item;
use crate::auth::{AuthUser, MaybeAuthUser};
use crate::models::_entities::plan_access_settings as plan_access;
use crate::models::audit_logs::Model as AuditModel;
use crate::plan_access as rules;

/// The member ids stored on an access row; unreadable JSON yields no members, which hides the plan from everyone but admins rather than exposing it.
fn members_of(row: &plan_access::Model) -> Vec<String> {
    serde_json::from_value(row.members.clone()).unwrap_or_default()
}

/// Record that a visibility lookup failed and is being answered by hiding (CQ-6): an error log naming
/// the lookup, and `visibility_lookup_failed_total`. Failing closed stays the rule; failing silently
/// does not, because a database fault would otherwise look like an empty portfolio.
fn fail_closed(lookup: &'static str, error: &sqlx::Error) {
    crate::metrics::Metrics::with(|m| m.visibility_lookup_failed_total.inc());
    let _ = LOOKUP_FAILED.try_with(|f| f.store(true, std::sync::atomic::Ordering::Relaxed));
    tracing::error!(lookup, %error, "visibility lookup failed; hiding what could not be checked");
}

/// Whether a visibility lookup has failed so far in this request (false outside a request scoped by [`lookup_fault_mw`]).
pub(crate) fn lookup_failed() -> bool {
    LOOKUP_FAILED
        .try_with(|f| f.load(std::sync::atomic::Ordering::Relaxed))
        .unwrap_or(false)
}

tokio::task_local! {
    /// Set by [`fail_closed`] during a request scoped by [`lookup_fault_mw`].
    static LOOKUP_FAILED: std::sync::atomic::AtomicBool;
}

/// A read (`GET`, `HEAD`, or `POST /api/plans/check-duplicates`) whose visibility lookup failed answers `503`, not a `200` with less in it (CQ-6).
///
/// `hidden_plans` and `readable_plans` return sets, so a fault shows up as an empty one; this
/// records the fault for the request and replaces a successful read with `503`. Writes are left
/// alone: the write has already happened and a `503` would invite a retry of it.
pub async fn lookup_fault_mw(req: Request, next: Next) -> AxumResponse {
    // These read by `POST` (they take a body); a miss there reads as "no duplicates" or "nothing matched" (AU-69,
    // AU-83). A reconcile writes nothing. An export and an import queue a job, so each checks for itself before it does
    // (AU-86).
    let is_read = matches!(
        *req.method(),
        axum::http::Method::GET | axum::http::Method::HEAD
    ) || (*req.method() == axum::http::Method::POST
        && matches!(
            req.uri().path(),
            "/api/plans/check-duplicates" | "/api/ledger/reconcile"
        ));
    LOOKUP_FAILED
        .scope(std::sync::atomic::AtomicBool::new(false), async move {
            let response = next.run(req).await;
            let failed = LOOKUP_FAILED.with(|f| f.load(std::sync::atomic::Ordering::Relaxed));
            if is_read && failed && response.status().is_success() {
                return super::problem(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "unavailable",
                    "could not check who may see this; try again",
                )
                .into_response();
            }
            response
        })
        .await
}

/// Whether a set of claims holds `access=admin`.
pub(crate) fn is_admin(claims: Option<&authentication_verifier::Claims>) -> bool {
    claims.is_some_and(|c| crate::auth::has_attr(c, "access", "admin"))
}

/// The caller's `clearance` attribute (RG-7): the first value, if any.
pub(crate) fn clearance_of(claims: Option<&authentication_verifier::Claims>) -> Option<String> {
    claims
        .and_then(|c| c.attrs.get("clearance"))
        .and_then(|v| v.first())
        .cloned()
}

/// The stored handling marks of some plans (`None` for all). Empty with no scheme configured.
async fn stored_marks(
    ctx: &AppContext,
    pids: Option<&[Uuid]>,
) -> std::result::Result<Vec<(Uuid, String)>, sqlx::Error> {
    if !crate::handling_marks::scheme().is_on() {
        return Ok(Vec::new());
    }
    match pids {
        Some(p) => {
            sqlx::query_as(
                "SELECT plan_pid, mark FROM plan_handling_marks WHERE plan_pid = ANY($1)",
            )
            .bind(p)
            .fetch_all(crate::db::pool(ctx))
            .await
        }
        None => {
            sqlx::query_as("SELECT plan_pid, mark FROM plan_handling_marks")
                .fetch_all(crate::db::pool(ctx))
                .await
        }
    }
}

/// The plans among `pids` (all marked plans for `None`) hidden from `caller` by their handling mark
/// (RG-7). A lookup failure hides every candidate (fail closed).
pub(crate) async fn mark_hidden(
    ctx: &AppContext,
    pids: Option<&[Uuid]>,
    caller: &MaybeAuthUser,
) -> std::result::Result<HashSet<Uuid>, sqlx::Error> {
    let scheme = crate::handling_marks::scheme();
    let clearance = clearance_of(caller.claims());
    Ok(stored_marks(ctx, pids)
        .await?
        .into_iter()
        .filter(|(_, m)| !scheme.can_see(Some(m), clearance.as_deref()))
        .map(|(p, _)| p)
        .collect())
}

/// For each of `pids`, the token subjects that hold a **live break-glass grant** on it (RG-10): not
/// revoked and not expired. A lookup failure gives an empty answer, which means no extra access (fail
/// closed).
pub(crate) async fn grant_subs(
    ctx: &AppContext,
    pids: &[Uuid],
) -> std::collections::HashMap<Uuid, Vec<String>> {
    let mut out: std::collections::HashMap<Uuid, Vec<String>> = std::collections::HashMap::new();
    if pids.is_empty() {
        return out;
    }
    let rows: Vec<(Uuid, String)> = match sqlx::query_as(
        "SELECT plan_pid, sub FROM break_glass_grants
         WHERE plan_pid = ANY($1) AND revoked_at IS NULL AND expires_at > $2",
    )
    .bind(pids)
    .bind(crate::datetime::Timestamp::now())
    .fetch_all(crate::db::pool(ctx))
    .await
    {
        Ok(rows) => rows,
        Err(error) => {
            fail_closed("break_glass_grants", &error);
            return out;
        }
    };
    for (plan_pid, sub) in rows {
        out.entry(plan_pid).or_default().push(sub);
    }
    out
}

/// The plan pids among `pids` that are private **and** hidden from `caller`.
pub(crate) async fn hidden_plans(
    ctx: &AppContext,
    pids: &[Uuid],
    caller: &MaybeAuthUser,
) -> HashSet<Uuid> {
    if pids.is_empty() {
        return HashSet::new();
    }
    // Hidden by handling mark (RG-7): applies to everyone, administrators included.
    let by_mark = match mark_hidden(ctx, Some(pids), caller).await {
        Ok(hidden) => hidden,
        Err(error) => {
            fail_closed("handling_marks", &error);
            return pids.iter().copied().collect();
        }
    };
    let rows: Vec<plan_access::Model> = match sqlx::query_as(
        "SELECT * FROM plan_access_settings WHERE plan_pid = ANY($1) AND private = true",
    )
    .bind(pids)
    .fetch_all(crate::db::pool(ctx))
    .await
    {
        Ok(rows) => rows,
        Err(error) => {
            // Fail closed on a lookup error: hide what we could not check.
            fail_closed("plan_access_settings", &error);
            return pids.iter().copied().collect();
        }
    };
    let admin = is_admin(caller.claims());
    // A live break-glass grant makes the grantee a temporary member for visibility (RG-10).
    let granted = grant_subs(ctx, pids).await;
    let mut hidden: HashSet<Uuid> = rows
        .into_iter()
        .filter(|r| {
            let mut members = members_of(r);
            members.extend(granted.get(&r.plan_pid).cloned().unwrap_or_default());
            !rules::can_see(true, &members, caller.actor(), admin)
        })
        .map(|r| r.plan_pid)
        .collect();
    hidden.extend(by_mark);
    hidden
}

/// The subset of `pids` whose plan is live and **readable** by `caller`: not
/// private-and-hidden, and not denied by the record-level ABAC policy.
/// (A plan that does not exist is simply not in the result.)
pub(crate) async fn readable_plans(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
    pids: &[Uuid],
) -> HashSet<Uuid> {
    if pids.is_empty() {
        return HashSet::new();
    }
    let rows: Vec<(Uuid, Option<String>)> = match sqlx::query_as(
        "SELECT pid, stage FROM plans WHERE pid = ANY($1) AND deleted_at IS NULL",
    )
    .bind(pids)
    .fetch_all(crate::db::pool(ctx))
    .await
    {
        Ok(rows) => rows,
        Err(error) => {
            fail_closed("readable_plans", &error);
            return HashSet::new();
        }
    };
    let hidden = hidden_plans(ctx, pids, caller).await;
    rows.into_iter()
        .filter(|(pid, _)| !hidden.contains(pid))
        .filter(|(_, stage)| {
            crate::auth::authorize_record(
                caller,
                authentication_verifier::Action::Read,
                &crate::auth::plan_resource_attrs(stage.as_deref()),
            )
            .is_ok()
        })
        .map(|(pid, _)| pid)
        .collect()
}

/// `404` unless `caller` can read `plan`, the same answer as a record that does not exist. For a route outside the plan guard
/// (`privacy_mw` covers only `/api/plans/{uuid}...`) that reaches a plan through a record's own pid or a field of the body.
pub(crate) async fn require_readable(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
    plan: Uuid,
) -> Result<()> {
    if readable_plans(ctx, caller, &[plan]).await.contains(&plan) {
        Ok(())
    } else {
        Err(Error::NotFound)
    }
}

/// [`require_readable`] for a record that may belong to no plan, or to one since deleted. The lists that show such a record
/// ask only whether the plan is hidden, so a deleted plan must not turn a listed record into a `404`.
pub(crate) async fn require_readable_if_any(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
    plan: Option<Uuid>,
) -> Result<()> {
    let Some(plan) = plan else {
        return Ok(());
    };
    if hidden_plans(ctx, &[plan], caller).await.contains(&plan) {
        return Err(Error::NotFound);
    }
    let live = sqlx::query_scalar::<_, i32>(
        "SELECT 1 FROM plans WHERE pid = $1 AND deleted_at IS NULL LIMIT 1",
    )
    .bind(plan)
    .fetch_optional(crate::db::pool(ctx))
    .await?
    .is_some();
    if live {
        require_readable(ctx, caller, plan).await
    } else {
        Ok(())
    }
}

/// `column` is none of `pids`, as **one** bound value: pushes `{column} <> ALL($n::uuid[])` with the pids bound as one
/// array. [`HiddenScope::owned_pids`] can run past the 65,535 bind parameters Postgres allows, which one parameter per
/// pid (`NOT IN (…)`) would turn into a failed query. `column` is a literal at every call, never input.
pub(crate) fn push_none_of(
    q: &mut sqlx::QueryBuilder<sqlx::Postgres>,
    column: &'static str,
    pids: impl IntoIterator<Item = Uuid>,
) {
    q.push(column)
        .push(" <> ALL(")
        .push_bind(pids.into_iter().collect::<Vec<Uuid>>())
        .push("::uuid[])");
}

/// Notifications sent to someone by name because they must act or be told, whether or not they can read the plan: an
/// invitation to review, a request to approve, a process step, and the notice that a plan was opened by break-glass.
const ADDRESSED_KINDS: &[&str] = &[
    "approval_requested",
    "break_glass",
    "process_notice",
    "process_todo",
    "review_invited",
];

/// **The one shared "what may this caller see" query** (RM-8b): the private plans
/// hidden from them, and the tasks inside those plans. Every cross-plan aggregate
/// loads its rows and passes them through [`HiddenScope::keep`] (or asks
/// [`HiddenScope::plan`] / [`HiddenScope::node`]), so a hidden plan contributes to
/// no total, list, ranking or count. Empty (and free) when nothing is private.
#[derive(Debug, Default, Clone)]
pub(crate) struct HiddenScope {
    /// Private plans the caller is not a member of.
    plans: HashSet<Uuid>,
    /// Tasks inside those hidden plans.
    tasks: HashSet<Uuid>,
}

/// A row that belongs to a plan, so it can be kept out of a view that may not see it.
pub(crate) trait PlanScoped {
    /// The plan this row belongs to (a plan is its own).
    fn scope_plan(&self) -> Option<Uuid>;
}

/// Implement [`PlanScoped`] for entities whose rows carry a `plan_pid`, so each is hidden with its plan.
macro_rules! scoped_by_plan_pid {
    ($($m:ident),* $(,)?) => {$(
        impl PlanScoped for crate::models::_entities::$m::Model {
            fn scope_plan(&self) -> Option<Uuid> { Some(self.plan_pid) }
        }
    )*};
}
scoped_by_plan_pid!(
    risks,
    budget_lines,
    milestones,
    tasks,
    allocations,
    time_entries,
    objective_links,
    benefits,
    gate_reviews,
    devops_events,
    controls,
    sprints,
    components,
);
/// Rows that belong to no single plan (a scenario's members are filtered by its own handlers).
macro_rules! scoped_by_nothing {
    ($($m:ident),* $(,)?) => {$(
        impl PlanScoped for crate::models::_entities::$m::Model {
            fn scope_plan(&self) -> Option<Uuid> { None }
        }
    )*};
}
scoped_by_nothing!(scenarios, ideas);
impl PlanScoped for crate::models::_entities::controlled_documents::Model {
    /// A document that belongs to a plan is hidden with it; a free-standing one is public.
    fn scope_plan(&self) -> Option<Uuid> {
        self.plan_pid
    }
}
impl PlanScoped for crate::models::_entities::canvases::Model {
    /// A canvas on a plan is hidden with it; a free-standing one is public.
    fn scope_plan(&self) -> Option<Uuid> {
        self.plan_pid
    }
}
impl PlanScoped for crate::models::_entities::plan_templates::Model {
    /// A template is a snapshot of the plan it came from: hidden with it.
    fn scope_plan(&self) -> Option<Uuid> {
        self.source_plan_pid
    }
}
impl PlanScoped for crate::models::_entities::reviews::Model {
    /// A review of a plan is hidden with the plan.
    fn scope_plan(&self) -> Option<Uuid> {
        (self.subject_kind == "plan").then_some(self.subject_pid)
    }
}
impl PlanScoped for crate::models::_entities::proposals::Model {
    /// A proposal that became a plan is that plan's: hidden with it.
    fn scope_plan(&self) -> Option<Uuid> {
        self.promoted_plan_pid
    }
}
impl PlanScoped for crate::models::_entities::limit_overrides::Model {
    /// A milestone-limit override belongs to its plan and is hidden with it; an objective-limit
    /// override is portfolio-wide.
    fn scope_plan(&self) -> Option<Uuid> {
        self.plan_pid
    }
}
impl PlanScoped for crate::models::_entities::plans::Model {
    fn scope_plan(&self) -> Option<Uuid> {
        Some(self.pid)
    }
}

impl HiddenScope {
    /// The scope for `caller`: every private plan they are not a member of.
    ///
    /// # Errors
    ///
    /// A lookup failure is an error, never an empty scope: not knowing what is
    /// private must not turn into showing it.
    pub(crate) async fn of(ctx: &AppContext, caller: &MaybeAuthUser) -> Result<Self> {
        let mut private: Vec<Uuid> =
            sqlx::query_scalar("SELECT plan_pid FROM plan_access_settings WHERE private = true")
                .fetch_all(crate::db::pool(ctx))
                .await?;
        // Plans with a handling mark are candidates too (RG-7).
        private.extend(stored_marks(ctx, None).await?.into_iter().map(|(p, _)| p));
        private.sort();
        private.dedup();
        if private.is_empty() {
            return Ok(Self::default());
        }
        let plans = hidden_plans(ctx, &private, caller).await;
        if plans.is_empty() {
            return Ok(Self::default());
        }
        let tasks: Vec<Uuid> = sqlx::query_scalar("SELECT pid FROM tasks WHERE plan_pid = ANY($1)")
            .bind(plans.iter().copied().collect::<Vec<_>>())
            .fetch_all(crate::db::pool(ctx))
            .await?;
        let tasks = tasks.into_iter().collect();
        Ok(Self { plans, tasks })
    }

    /// The scope for a total, list or ranking of what is going on now: [`Self::of`], and every deleted plan with its
    /// tasks, whose records stay in the database but count for nothing (spec §10.3, AU-65). History views (audit,
    /// events, decisions) use [`Self::of`]: a deleted plan's past stays on the record.
    ///
    /// # Errors
    ///
    /// As [`Self::of`].
    pub(crate) async fn of_totals(ctx: &AppContext, caller: &MaybeAuthUser) -> Result<Self> {
        let mut scope = Self::of(ctx, caller).await?;
        let deleted: Vec<Uuid> =
            sqlx::query_scalar("SELECT pid FROM plans WHERE deleted_at IS NOT NULL")
                .fetch_all(crate::db::pool(ctx))
                .await?;
        if deleted.is_empty() {
            return Ok(scope);
        }
        let tasks: Vec<Uuid> = sqlx::query_scalar("SELECT pid FROM tasks WHERE plan_pid = ANY($1)")
            .bind(&deleted)
            .fetch_all(crate::db::pool(ctx))
            .await?;
        scope.plans.extend(deleted);
        scope.tasks.extend(tasks);
        Ok(scope)
    }

    /// Whether nothing is hidden from this caller.
    pub(crate) fn is_empty(&self) -> bool {
        self.plans.is_empty()
    }

    /// The hidden plans, for a list that must filter in its query so that paging stays true.
    pub(crate) fn plan_pids(&self) -> Vec<Uuid> {
        self.plans.iter().copied().collect()
    }

    /// The notifications `caller`'s own inbox keeps: not those about something in a hidden plan, whose stored words can quote
    /// it, unless they were sent to the caller by name ([`ADDRESSED_KINDS`]). Pushes `AND (subject_pid <> ALL(…) OR kind =
    /// ANY(…))` onto a query over `notifications` that already has a `WHERE`, or nothing when nothing is hidden.
    ///
    /// # Errors
    ///
    /// When the owned pids cannot be read ([`Self::owned_pids`]).
    pub(crate) async fn notes_visible(
        &self,
        ctx: &AppContext,
        q: &mut sqlx::QueryBuilder<sqlx::Postgres>,
    ) -> Result<()> {
        if self.is_empty() {
            return Ok(());
        }
        let owned = self.owned_pids(ctx).await?;
        q.push(" AND (");
        push_none_of(q, "subject_pid", owned);
        q.push(" OR kind = ANY(")
            .push_bind(ADDRESSED_KINDS.to_vec())
            .push("))");
        Ok(())
    }

    /// Whether [`Self::notes_visible`] leaves this notification out.
    pub(crate) async fn hides_note(
        &self,
        ctx: &AppContext,
        note: &crate::models::_entities::notifications::Model,
    ) -> Result<bool> {
        Ok(!self.is_empty()
            && !ADDRESSED_KINDS.contains(&note.kind.as_str())
            && self.owned_pids(ctx).await?.contains(&note.subject_pid))
    }

    /// Whether this plan is hidden.
    pub(crate) fn plan(&self, pid: &Uuid) -> bool {
        self.plans.contains(pid)
    }

    /// Whether a node (a plan or a task) is hidden.
    pub(crate) fn node(&self, pid: &Uuid) -> bool {
        self.plans.contains(pid) || self.tasks.contains(pid)
    }

    /// The pids of everything that belongs to a hidden plan (tasks, risks, budget lines,
    /// milestones, bookings, benefits, time entries, sprints, components, controls,
    /// gate reviews, deployments, alignments, RACI rows, checklists, change requests,
    /// escalations, cutover decisions, approvals, comments, attachments): what an audit or
    /// event row about "an entity" must not be shown for.
    pub(crate) async fn owned_pids(&self, ctx: &AppContext) -> Result<HashSet<Uuid>> {
        let mut out: HashSet<Uuid> = self
            .plans
            .iter()
            .chain(self.tasks.iter())
            .copied()
            .collect();
        if self.plans.is_empty() {
            return Ok(out);
        }
        let hidden: Vec<Uuid> = self.plans.iter().copied().collect();
        extend_plan_owned_pids(ctx, &hidden, &mut out).await?;
        extend_indirect_owned_pids(ctx, &hidden, &mut out).await?;
        Ok(out)
    }

    /// Whether `text` (a serialized snapshot or event) names a hidden plan, anywhere in it as a pid is written, or a task of
    /// one, as a word of its own in either case. One pass over the text, whatever the number of hidden plans.
    pub(crate) fn mentions(&self, text: &str) -> bool {
        /// Characters of a pid as it is written, and how many come before its first hyphen.
        const PID: usize = 36;
        const HEAD: usize = 8;
        let bytes = text.as_bytes();
        let of_a_word = |b: Option<&u8>| b.is_some_and(|b| b.is_ascii_hexdigit() || *b == b'-');
        bytes.iter().enumerate().any(|(hyphen, b)| {
            if *b != b'-' {
                return false;
            }
            let Some(start) = hyphen.checked_sub(HEAD) else {
                return false;
            };
            let Some(written) = text.get(start..start + PID) else {
                return false;
            };
            let Ok(pid) = Uuid::try_parse(written) else {
                return false;
            };
            let alone = !of_a_word(start.checked_sub(1).and_then(|before| bytes.get(before)))
                && !of_a_word(bytes.get(start + PID));
            (self.plans.contains(&pid) && !written.bytes().any(|b| b.is_ascii_uppercase()))
                || (alone && self.tasks.contains(&pid))
        })
    }

    /// The audit rows the caller may see: none about, or naming, anything in a hidden plan, and none about rates and
    /// costs without finance access (SA-5).
    pub(crate) async fn visible_audit(
        &self,
        ctx: &AppContext,
        caller: &MaybeAuthUser,
        mut rows: Vec<crate::models::_entities::audit_logs::Model>,
    ) -> Result<Vec<crate::models::_entities::audit_logs::Model>> {
        if !super::cost_rates::may_see_rates(caller) {
            rows.retain(|row| !super::cost_rates::is_cost_audit(row));
        }
        if self.is_empty() {
            return Ok(rows);
        }
        let owned = self.owned_pids(ctx).await?;
        Ok(rows
            .into_iter()
            .filter(|r| {
                !owned.contains(&r.entity_pid)
                    && !r
                        .snapshot
                        .as_ref()
                        .is_some_and(|s| self.mentions(&s.to_string()))
            })
            .collect())
    }

    /// The part of [`Self::visible_audit`] that needs no snapshot, as conditions on a query over `audit_logs` that already
    /// has a `WHERE`. `owned` is [`Self::owned_pids`]. A caller from whom something is hidden ([`Self::is_empty`]) must
    /// also be spared the rows whose snapshot [`Self::mentions`] it, which costs far less here than as a search in the
    /// database for each hidden plan.
    pub(crate) fn audit_visible(
        &self,
        caller: &MaybeAuthUser,
        owned: &HashSet<Uuid>,
        q: &mut sqlx::QueryBuilder<sqlx::Postgres>,
    ) {
        if !super::cost_rates::may_see_rates(caller) {
            q.push(" AND action <> ALL(")
                .push_bind(super::cost_rates::COST_AUDITS.to_vec())
                .push(")");
        }
        if !self.is_empty() {
            q.push(" AND ");
            push_none_of(q, "entity_pid", owned.iter().copied());
        }
    }

    /// The edges the caller may see: those with **neither** end hidden.
    pub(crate) fn keep_edges<T>(&self, rows: Vec<T>, ends: impl Fn(&T) -> (Uuid, Uuid)) -> Vec<T> {
        if self.is_empty() {
            return rows;
        }
        rows.into_iter()
            .filter(|r| {
                let (a, b) = ends(r);
                !self.node(&a) && !self.node(&b)
            })
            .collect()
    }

    /// The rows the caller may see: those not belonging to a hidden plan.
    pub(crate) fn keep<T: PlanScoped>(&self, rows: Vec<T>) -> Vec<T> {
        if self.is_empty() {
            return rows;
        }
        rows.into_iter()
            .filter(|r| r.scope_plan().is_none_or(|p| !self.plans.contains(&p)))
            .collect()
    }
}

/// Builds compile-time `(table_name, static_sql)` pairs so queries stay `&'static str` (`SqlSafeStr`)
/// while the census test can inspect every table name.
macro_rules! static_pid_queries {
    ($name:ident, $column:literal, [$($t:literal),* $(,)?]) => {
        const $name: &[(&str, &str)] = &[
            $(($t, concat!("SELECT pid FROM ", $t, " WHERE ", $column, " = ANY($1)")),)*
        ];
    };
}

static_pid_queries!(
    PLAN_OWNED_TABLES,
    "plan_pid",
    [
        "access_confirmations",
        "access_records",
        "adoption_snapshots",
        "allocations",
        "automations",
        "benefit_validations",
        "benefits",
        "break_glass_grants",
        "budget_baselines",
        "budget_lines",
        "buffer_plans",
        "buffer_recovery_actions",
        "buffer_snapshots",
        "business_case_targets",
        "canvases",
        "capacity_commitments",
        "change_requests",
        "components",
        "controls",
        "cutover_decisions",
        "delivery_confidence_assessments",
        "delivery_exceptions",
        "deployment_moves",
        "devops_events",
        "earned_value_settings",
        "earned_value_snapshots",
        "escalations",
        "gate_reviews",
        "issues",
        "kpis",
        "lessons",
        "limit_overrides",
        "meetings",
        "milestones",
        "objective_links",
        "onboarding_cases",
        "peer_demand_sends",
        "phase_transitions",
        "plan_access_settings",
        "plan_frameworks",
        "plan_handling_marks",
        "plan_issue_types",
        "plan_links",
        "plan_modules",
        "plan_role_members",
        "plan_tolerances",
        "planned_gates",
        "programme_buffers",
        "programme_profiles",
        "programme_status_decisions",
        "programme_thresholds",
        "programme_triages",
        "public_roadmaps",
        "raci_assignments",
        "risks",
        "satisfaction_responses",
        "schedule_baselines",
        "sprints",
        "start_overrides",
        "start_queue_entries",
        "status_updates",
        "task_ccpm_estimates",
        "task_transitions",
        "threshold_decisions",
        "time_entries",
        "time_entry_costs",
        "total_project_control",
        "value_points",
        "workflows",
    ]
);

static_pid_queries!(
    SUBJECT_OWNED_TABLES,
    "subject_pid",
    [
        "approval_requests",
        "attachments",
        "automation_runs",
        "comments",
        "custom_field_values",
        "guest_grants",
        "limit_overrides",
        "notifications",
        "process_executions",
        "reactions",
        "reviews",
        "scheduled_actions",
        "watchers",
    ]
);

/// Collects pids from every table directly keyed by `plan_pid` for `hidden`.
async fn extend_plan_owned_pids(
    ctx: &AppContext,
    hidden: &[Uuid],
    out: &mut HashSet<Uuid>,
) -> Result<()> {
    let db = crate::db::pool(ctx);
    for &(_table, sql) in PLAN_OWNED_TABLES {
        out.extend(
            sqlx::query_scalar::<_, Uuid>(sql)
                .bind(hidden)
                .fetch_all(db)
                .await?,
        );
    }
    Ok(())
}

/// Collects pids from grandchild and polymorphic `subject_pid` tables referencing hidden records.
async fn extend_indirect_owned_pids(
    ctx: &AppContext,
    hidden: &[Uuid],
    out: &mut HashSet<Uuid>,
) -> Result<()> {
    let db = crate::db::pool(ctx);
    macro_rules! pids_of {
        ($table:literal, $column:literal, $among:expr) => {
            sqlx::query_scalar::<_, Uuid>(concat!(
                "SELECT pid FROM ",
                $table,
                " WHERE ",
                $column,
                " = ANY($1)"
            ))
            .bind($among)
            .fetch_all(db)
            .await?
        };
    }
    let canvases: Vec<Uuid> = pids_of!("canvases", "plan_pid", hidden);
    if !canvases.is_empty() {
        out.extend(pids_of!("canvas_items", "canvas_pid", &canvases));
    }
    let milestone_pids: Vec<Uuid> = pids_of!("milestones", "plan_pid", hidden);
    if !milestone_pids.is_empty() {
        out.extend(pids_of!(
            "milestone_signoffs",
            "milestone_pid",
            &milestone_pids
        ));
    }
    let promoted: Vec<Uuid> = pids_of!("proposals", "promoted_plan_pid", hidden);
    out.extend(promoted.iter().copied());
    let doc_pids: Vec<Uuid> = pids_of!("controlled_documents", "plan_pid", hidden);
    if !doc_pids.is_empty() {
        out.extend(doc_pids.iter().copied());
        out.extend(pids_of!("document_versions", "document_pid", &doc_pids));
    }
    let subjects: Vec<Uuid> = out.iter().copied().collect();
    for &(_table, sql) in SUBJECT_OWNED_TABLES {
        out.extend(
            sqlx::query_scalar::<_, Uuid>(sql)
                .bind(&subjects)
                .fetch_all(db)
                .await?,
        );
    }
    Ok(())
}

/// The plan a path addresses: `/api/plans/{uuid}` or anything beneath it.
///
/// The segment is percent-decoded **before** it is parsed, because the handlers see it
/// decoded: a guard that parsed the raw text would be skipped by `%7B<uuid>%7D` (a braced
/// form `Uuid::parse_str` accepts) while the handler served the plan.
fn plan_pid_of(path: &str) -> Option<Uuid> {
    let rest = path.strip_prefix("/api/plans/")?;
    let raw = rest.split('/').next()?;
    Uuid::parse_str(&percent_decode(raw)).ok()
}

/// Decode `%XX` escapes (invalid ones are left as they are).
fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            let pair = (
                char::from(b[i + 1]).to_digit(16),
                char::from(b[i + 2]).to_digit(16),
            );
            if let (Some(h), Some(l)) = pair {
                out.push(u8::try_from(h * 16 + l).unwrap_or(b'%'));
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod path_tests {
    use super::*;

    const P: &str = "3f2c6b7e-0000-4000-8000-0000000000a1";

    #[test]
    fn every_spelling_the_handler_would_accept_is_guarded() {
        let want = Uuid::parse_str(P).ok();
        for path in [
            format!("/api/plans/{P}"),
            format!("/api/plans/{P}/cpm"),
            format!("/api/plans/%7B{P}%7D/cpm"),
            format!("/api/plans/%7b{P}%7d"),
            format!("/api/plans/{}", P.replace('-', "")),
            format!("/api/plans/urn:uuid:{P}/tasks"),
            "/api/plans/%33f2c6b7e-0000-4000-8000-0000000000a1/cpm".to_string(),
        ] {
            assert_eq!(plan_pid_of(&path), want, "{path}");
        }
        for path in [
            "/api/plans/search",
            "/api/plans",
            "/api/other/x",
            "/api/plans/%zz",
            "/api/plans/%",
        ] {
            assert_eq!(plan_pid_of(path), None, "{path}");
        }
    }

    /// CQ-25: every plan-link and task-link route sits under `/api/plans/{pid}/`, so the guard
    /// above decides privacy for all of them (the CHANGELOG once said they skip the check).
    /// Read from the controller's own route table, so a link route added elsewhere fails here.
    #[test]
    fn every_link_route_is_behind_the_privacy_guard() {
        let source = include_str!("plan_links.rs");
        assert!(source.contains(".prefix(\"/api\")"));
        let routes: Vec<&str> = source
            .lines()
            .filter_map(|l| l.trim().strip_prefix(".add(\""))
            .filter_map(|l| l.split('"').next())
            .collect();
        assert!(routes.len() >= 7, "{routes:?}");
        let want = Uuid::parse_str(P).ok();
        for route in routes {
            let path = format!("/api{route}")
                .replace("{pid}", P)
                .replace("{lpid}", P)
                .replace("{tpid}", P);
            assert_eq!(plan_pid_of(&path), want, "{route} is not under the guard");
        }
    }

    /// A new route outside the guard has to say how it treats a plan the caller cannot read, whatever its method: the audit
    /// behind OC-13 to OC-23 found routes that had simply never been asked, because only GETs were in a census.
    #[test]
    fn every_route_outside_the_guard_is_declared() {
        const CLASSES: &[&str] = &["checks", "filters", "own", "admin", "no-plan", "left-open"];
        let declared: std::collections::BTreeMap<&str, &str> =
            include_str!("../../plan-guard-census.txt")
                .lines()
                .filter(|l| !l.starts_with('#') && !l.is_empty())
                .map(|l| l.split_once('\t').expect("route<TAB>class"))
                .collect();
        for (route, class) in &declared {
            assert!(CLASSES.contains(class), "{route}: unknown class {class}");
        }
        let outside: std::collections::BTreeSet<&str> = include_str!("../../api-routes.txt")
            .lines()
            .filter(|l| l.contains(" /"))
            .filter(|l| {
                !l.split_once(' ')
                    .is_some_and(|(_, p)| p.starts_with("/api/plans/{pid}"))
            })
            .collect();
        let missing: Vec<_> = outside
            .iter()
            .filter(|r| !declared.contains_key(*r))
            .collect();
        assert!(
            missing.is_empty(),
            "add to plan-guard-census.txt: {missing:?}"
        );
        let stale: Vec<_> = declared.keys().filter(|r| !outside.contains(*r)).collect();
        assert!(stale.is_empty(), "no longer mounted: {stale:?}");
    }
}

/// The guard layer: a request addressed to a private plan by a non-member is
/// `404` (existence is not disclosed). Every other request passes untouched.
/// A failed privacy lookup is `503` for every plan, since whether the plan is
/// private is the thing that could not be checked (CQ-6).
pub async fn privacy_mw(State(ctx): State<AppContext>, req: Request, next: Next) -> AxumResponse {
    let mut label: Option<String> = None;
    if let Some(plan_pid) = plan_pid_of(req.uri().path()) {
        // Handling mark (RG-7): too high for the caller is a 404, whoever the caller is; otherwise the
        // plan's mark goes out on the response.
        let scheme = crate::handling_marks::scheme();
        if scheme.is_on() {
            let claims = crate::auth::request_claims(req.headers()).await.ok();
            let clearance = clearance_of(claims.as_ref());
            let stored = stored_marks(&ctx, Some(&[plan_pid])).await;
            let mark = match &stored {
                Ok(v) => v.first().map(|(_, m)| m.clone()),
                // Could not check: say nothing is there.
                Err(error) => {
                    fail_closed("handling_marks", error);
                    Some(scheme.levels().last().cloned().unwrap_or_default())
                }
            };
            if stored.is_err() || !scheme.can_see(mark.as_deref(), clearance.as_deref()) {
                return axa::Error::NotFound.into_response();
            }
            label = scheme.effective(mark.as_deref()).map(str::to_string);
        }
        let private: std::result::Result<Option<plan_access::Model>, sqlx::Error> = sqlx::query_as(
            "SELECT * FROM plan_access_settings WHERE plan_pid = $1 AND private = true LIMIT 1",
        )
        .bind(plan_pid)
        .fetch_optional(crate::db::pool(&ctx))
        .await;
        // Could not tell whether the plan is private: refuse rather than pass (CQ-6). This
        // used to fall through to the handler, which a non-member must not reach.
        if let Err(error) = &private {
            fail_closed("plan_access_settings", error);
            return super::problem(
                StatusCode::SERVICE_UNAVAILABLE,
                "unavailable",
                "could not check who may see this plan; try again",
            )
            .into_response();
        }
        if let Ok(Some(row)) = private {
            let claims = crate::auth::request_claims(req.headers()).await.ok();
            let sub = claims.as_ref().map(|c| c.sub.as_str());
            let members = members_of(&row);
            let admin = is_admin(claims.as_ref());
            if !rules::can_see(true, &members, sub, admin) {
                // Not a member. A live break-glass grant (RG-10) opens it, and every request it
                // opens is audited, so the use of the grant is as visible as its opening.
                let granted = grant_subs(&ctx, &[plan_pid]).await;
                let via_grant = sub.is_some_and(|s| {
                    granted
                        .get(&plan_pid)
                        .is_some_and(|v| v.iter().any(|g| g == s))
                });
                if !via_grant {
                    return axa::Error::NotFound.into_response();
                }
                // Fail closed: a break-glass request that cannot be audited is not served, so the use
                // of the grant is never invisible.
                if let Err(error) = AuditModel::record_on(
                    crate::db::pool(&ctx),
                    plan_pid,
                    "break_glass_access",
                    sub,
                    Some(serde_json::json!({
                        "method": req.method().as_str(), "path": req.uri().path(),
                    })),
                )
                .await
                {
                    return super::audit_failed(error).into_response();
                }
            }
        }
    }
    let mut response = next.run(req).await;
    if let Some(l) = label
        && let Ok(v) = axum::http::HeaderValue::from_str(&crate::handling_marks::header_value(&l))
    {
        response.headers_mut().insert("x-handling-mark", v);
    }
    response
}

/// A plan's access row, if it has one.
async fn access_row(ctx: &AppContext, plan_pid: Uuid) -> Result<Option<plan_access::Model>> {
    Ok(
        sqlx::query_as("SELECT * FROM plan_access_settings WHERE plan_pid = $1 LIMIT 1")
            .bind(plan_pid)
            .fetch_optional(crate::db::pool(ctx))
            .await?,
    )
}

/// `GET /api/plans/{pid}/access`.
#[debug_handler]
async fn get_access(State(ctx): State<AppContext>, Path(pid): Path<String>) -> Result<Response> {
    let plan = find_item(&ctx, &pid).await?;
    let row = access_row(&ctx, plan.pid).await?;
    format::json(serde_json::json!({
        "plan_pid": plan.pid,
        "private": row.as_ref().is_some_and(|r| r.private),
        "members": row.as_ref().map_or_default(members_of),
    }))
}

/// `PUT /api/plans/{pid}/access` body.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct AccessPayload {
    /// `true` hides the plan from everyone who is not a member or an admin.
    private: bool,
    /// User ids allowed to see a private plan; the caller is added automatically when making it private. Normalized by the rules module.
    #[serde(default)]
    members: Vec<String>,
    /// `true` agrees that opening the plan makes its published roadmap public (RE-42); without it that is a `409`.
    #[serde(default)]
    confirm_roadmap_public: bool,
}

/// Refuse changing access settings of a private plan unless the caller is a listed member or an administrator.
pub(crate) fn require_private_member_or_admin(
    row: Option<&plan_access::Model>,
    claims: &authentication_verifier::Claims,
) -> Result<()> {
    if let Some(r) = row
        && r.private
        && !rules::can_see(
            true,
            &members_of(r),
            Some(&claims.sub),
            is_admin(Some(claims)),
        )
    {
        return Err(super::forbidden(
            "only a member or administrator may change access to a private plan",
        ));
    }
    Ok(())
}

/// Transaction-scoped [`require_private_member_or_admin`] check for a plan.
pub(crate) async fn require_private_member_or_admin_on(
    tx: &mut crate::db::Tx,
    plan_pid: Uuid,
    claims: &authentication_verifier::Claims,
) -> Result<()> {
    let row: Option<plan_access::Model> =
        sqlx::query_as("SELECT * FROM plan_access_settings WHERE plan_pid = $1 LIMIT 1 FOR SHARE")
            .bind(plan_pid)
            .fetch_optional(tx.conn())
            .await?;
    require_private_member_or_admin(row.as_ref(), claims)
}

/// `PUT /api/plans/{pid}/access` — make a plan private (with its members) or
/// public again. The caller is always added as a member when making a plan
/// private, so a plan can never be locked away from the person who locked it.
/// Only someone who can already see the plan reaches this (the guard layer).
#[debug_handler]
async fn put_access(
    State(ctx): State<AppContext>,
    AuthUser(claims): AuthUser,
    Path(pid): Path<String>,
    Json(p): Json<AccessPayload>,
) -> Result<Response> {
    let plan = find_item(&ctx, &pid).await?;
    let mut members = rules::normalize_members(&p.members).map_err(|m| unprocessable(&m))?;
    if p.private {
        let me = Uuid::parse_str(&claims.sub)
            .map_err(|_| {
                unprocessable(
                    "sub_not_addressable: a private plan needs a member identity that is a user id",
                )
            })?
            .to_string();
        if !members.contains(&me) {
            members.push(me);
        }
    }
    let mut tx = crate::db::begin(&ctx).await?;
    super::advisory_lock_on(&mut tx, "plan_access", plan.pid).await?;
    let existing: Option<plan_access::Model> =
        sqlx::query_as("SELECT * FROM plan_access_settings WHERE plan_pid = $1 LIMIT 1 FOR UPDATE")
            .bind(plan.pid)
            .fetch_optional(tx.conn())
            .await?;
    require_private_member_or_admin(existing.as_ref(), &claims)?;
    let opens_roadmap = super::public_reader::opens_roadmap(
        &mut tx,
        plan.pid,
        super::public_reader::PlanOpening::Private(p.private),
        p.confirm_roadmap_public,
    )
    .await?;
    let before = existing.as_ref().map(|r| (r.private, members_of(r)));
    match existing {
        Some(row) => {
            // `fetch_one`: an update that finds no row is an error, as before SQ-1.
            sqlx::query_scalar::<_, i64>(
                "UPDATE plan_access_settings SET private = $1, members = $2 WHERE id = $3 RETURNING id",
            )
            .bind(p.private)
            .bind(serde_json::json!(members))
            .bind(row.id)
            .fetch_one(tx.conn())
            .await?;
        }
        None => {
            sqlx::query(
                "INSERT INTO plan_access_settings (pid, plan_pid, private, members) VALUES ($1, $2, $3, $4)",
            )
            .bind(Uuid::new_v4())
            .bind(plan.pid)
            .bind(p.private)
            .bind(serde_json::json!(members))
            .execute(tx.conn())
            .await?;
        }
    }
    AuditModel::record_on(
        tx.conn(),
        plan.pid,
        "plan_access_changed",
        Some(&claims.sub),
        Some(serde_json::json!({
            "before": before,
            "after": { "private": p.private, "members": members },
            "roadmap_made_public": opens_roadmap,
        })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(
        serde_json::json!({ "plan_pid": plan.pid, "private": p.private, "members": members }),
    )
}

/// The plan-access routes.
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/plans/{pid}/access", get(get_access))
        .add("/plans/{pid}/access", put(put_access))
}

#[cfg(test)]
mod tests {
    use super::{HiddenScope, PLAN_OWNED_TABLES, SUBJECT_OWNED_TABLES};
    use uuid::Uuid;

    /// The rule of [`HiddenScope::mentions`] as it was written before AU-135: slow, and plainly right.
    fn mentions_plainly(scope: &HiddenScope, text: &str) -> bool {
        scope.plans.iter().any(|p| text.contains(&p.to_string()))
            || text
                .split(|c: char| !c.is_ascii_hexdigit() && c != '-')
                .filter(|word| word.len() == 36)
                .any(|word| Uuid::parse_str(word).is_ok_and(|pid| scope.tasks.contains(&pid)))
    }

    #[test]
    fn a_text_names_a_hidden_plan_or_task_by_the_same_rule_as_ever() {
        let (plan, task, other) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        let scope = HiddenScope {
            plans: [plan].into(),
            tasks: [task].into(),
        };
        let mut hits = 0;
        let mut texts = vec![String::new(), "-".into(), "é-é".into(), "a-b-c-".repeat(20)];
        for pid in [plan, task, other] {
            let lower = pid.to_string();
            let cut: String = lower.chars().take(35).collect();
            for written in [lower.to_uppercase(), pid.simple().to_string(), cut, lower] {
                for before in ["", " ", "a", "é", "-", "x", "12345678-", "urn:uuid:"] {
                    for after in ["", " ", "a", "é", "-", "x", "-4444-4444"] {
                        texts.push(format!("{before}{written}{after}"));
                        texts.push(format!("{before}{other}{written}{after}"));
                    }
                }
            }
        }
        for text in &texts {
            let plainly = mentions_plainly(&scope, text);
            assert_eq!(scope.mentions(text), plainly, "{text}");
            hits += usize::from(plainly);
        }
        assert!(
            hits > 50 && hits < texts.len() / 2,
            "{hits} of {}",
            texts.len()
        );
        assert!(!HiddenScope::default().mentions(&plan.to_string()));
    }
    use std::collections::BTreeSet;
    use std::path::Path;

    /// Census guard (F-1): every `_entities/*.rs` row with `pub pid: Uuid` and `pub plan_pid:` or
    /// `pub subject_pid:` must appear in `HiddenScope::owned_pids`, so new plan-owned tables
    /// cannot silently leak private-plan audit entries.
    #[test]
    fn every_plan_owned_and_subject_owned_entity_is_in_hidden_scope() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/models/_entities");
        let mut entity_plan_owned = BTreeSet::new();
        let mut entity_subject_owned = BTreeSet::new();
        let mut all_entities = BTreeSet::new();

        for entry in std::fs::read_dir(&dir).expect("read _entities directory") {
            let path = entry.expect("dir entry").path();
            if path.extension().and_then(|s| s.to_str()) != Some("rs") {
                continue;
            }
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            if matches!(stem, "mod" | "prelude") {
                continue;
            }
            all_entities.insert(stem.to_string());
            let src = std::fs::read_to_string(&path).expect("read entity file");
            if !src.contains("pub pid: Uuid") {
                continue;
            }
            if src.contains("pub plan_pid: Uuid") || src.contains("pub plan_pid: Option<Uuid>") {
                entity_plan_owned.insert(stem.to_string());
            }
            if src.contains("pub subject_pid: Uuid")
                || src.contains("pub subject_pid: Option<Uuid>")
            {
                entity_subject_owned.insert(stem.to_string());
            }
        }

        let mut covered_plan: BTreeSet<String> = PLAN_OWNED_TABLES
            .iter()
            .map(|(t, _)| (*t).to_string())
            .collect();
        // Handled explicitly in `HiddenScope::tasks` and `extend_indirect_owned_pids`.
        covered_plan.insert("tasks".to_string());
        covered_plan.insert("controlled_documents".to_string());

        let missing_plan: Vec<_> = entity_plan_owned.difference(&covered_plan).collect();
        assert!(
            missing_plan.is_empty(),
            "plan-owned entities missing from HiddenScope::owned_pids: {missing_plan:?}"
        );
        let stale_plan: Vec<_> = PLAN_OWNED_TABLES
            .iter()
            .filter(|(t, _)| !all_entities.contains(*t))
            .collect();
        assert!(
            stale_plan.is_empty(),
            "PLAN_OWNED_TABLES names non-existent entities: {stale_plan:?}"
        );

        let covered_subject: BTreeSet<String> = SUBJECT_OWNED_TABLES
            .iter()
            .map(|(t, _)| (*t).to_string())
            .collect();
        let missing_subject: Vec<_> = entity_subject_owned.difference(&covered_subject).collect();
        assert!(
            missing_subject.is_empty(),
            "subject_pid entities missing from HiddenScope::owned_pids: {missing_subject:?}"
        );
        let stale_subject: Vec<_> = SUBJECT_OWNED_TABLES
            .iter()
            .filter(|(t, _)| !all_entities.contains(*t))
            .collect();
        assert!(
            stale_subject.is_empty(),
            "SUBJECT_OWNED_TABLES names non-existent entities: {stale_subject:?}"
        );
    }

    #[tokio::test]
    async fn access_lookups_fail_closed_when_database_is_unreachable() {
        use super::{AppContext, MaybeAuthUser, Uuid, grant_subs, hidden_plans, readable_plans};
        let pool = sqlx::postgres::PgPoolOptions::new()
            .acquire_timeout(std::time::Duration::from_millis(50))
            .connect_lazy("postgres://nobody:nothing@127.0.0.1:1/none")
            .unwrap();
        let env = axa::Environment::Test;
        let cfg = axa::config::Config::from_env(&env, &axa::config::Defaults::default()).unwrap();
        let ctx = AppContext::new(env, pool, cfg);
        let anon = MaybeAuthUser(None);
        let id = Uuid::new_v4();

        assert!(grant_subs(&ctx, &[]).await.is_empty());
        assert!(grant_subs(&ctx, &[id]).await.is_empty());
        assert!(hidden_plans(&ctx, &[id], &anon).await.contains(&id));
        assert!(readable_plans(&ctx, &anon, &[id]).await.is_empty());
    }

    #[test]
    fn require_private_member_or_admin_checks_membership() {
        use super::{Uuid, plan_access, require_private_member_or_admin};
        let make_claims = |sub: &str, admin: bool| -> authentication_verifier::Claims {
            let mut attrs = serde_json::Map::new();
            if admin {
                attrs.insert("access".into(), serde_json::json!(["admin"]));
            }
            serde_json::from_value(serde_json::json!({
                "sub": sub, "email": "", "name": "", "iss": "", "aud": "",
                "exp": 0, "iat": 0, "sid": "", "attrs": attrs,
            }))
            .unwrap()
        };
        let row = plan_access::Model {
            id: 1,
            pid: Uuid::new_v4(),
            plan_pid: Uuid::new_v4(),
            private: true,
            members: serde_json::json!(["member-1"]),
            created_at: crate::datetime::Timestamp::now().into(),
            updated_at: crate::datetime::Timestamp::now().into(),
        };
        assert!(require_private_member_or_admin(None, &make_claims("outsider", false)).is_ok());
        assert!(
            require_private_member_or_admin(Some(&row), &make_claims("outsider", false)).is_err()
        );
        assert!(
            require_private_member_or_admin(Some(&row), &make_claims("member-1", false)).is_ok()
        );
        assert!(
            require_private_member_or_admin(Some(&row), &make_claims("outsider", true)).is_ok()
        );
        let public = plan_access::Model {
            private: false,
            ..row
        };
        assert!(
            require_private_member_or_admin(Some(&public), &make_claims("outsider", false)).is_ok()
        );
    }
}
