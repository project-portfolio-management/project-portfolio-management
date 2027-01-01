//! Plan CRUD + matching endpoints over the single recursive `plans`
//! collection.
//!
//! The API DTO is `project_portfolio_management_matcher::Plan` itself — the service
//! stores it verbatim (as JSONB) and matches with the canonical
//! `project-portfolio-management-matcher` engine, so there is no separate model or adapter
//! to drift. The former kinds (Portfolio / Project / Product / Program /
//! Practice / Process / Purpose / Pathway) were unified into one
//! recursive tree: any plan may contain
//! any other via `parent_ref`, `kind` is an optional descriptive label,
//! and matching is not gated by kind.

use crate::prelude::*;
use axa::error::ErrorDetail;
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use project_portfolio_management_matcher::{MatchConfig, MatchingEngine, Plan, PlanKind};
use serde::{Deserialize, Serialize};

use crate::auth::{AuthUser, MaybeAuthUser};
use crate::merge::merge_plans;
use crate::metrics::Metrics;
use crate::models::audit_logs::Model as AuditModel;
use crate::models::merge_records::Model as MergeRecordModel;
use crate::models::plans::Model as PlanModel;
use crate::streaming;

/// Maximum number of stored rows scanned in-memory.
///
/// `check-duplicates` no longer scans (it blocks on the search index —
/// see [`CHECK_DUPLICATES_CANDIDATE_LIMIT`]); this cap remains in use by
/// [`super::governance`]'s proposal-duplicate scan, which has no index
/// backing it yet.
pub const CHECK_DUPLICATES_SCAN_CAP: u64 = 1000;

/// Maximum number of **blocked candidates** `check-duplicates` scores a
/// query against.
///
/// The search index supplies these, so this bounds how many *plausible*
/// records are scored rather than how much of the table is read — which
/// is what removes the old scale cliff, where record 1001 was
/// unreachable however obvious a duplicate it was.
pub const CHECK_DUPLICATES_CANDIDATE_LIMIT: usize = 200;

/// How many of the index's candidates `check-duplicates` reads to find
/// [`CHECK_DUPLICATES_CANDIDATE_LIMIT`] the caller can see (AU-58): ten
/// times the limit, as a list reads past hidden rows.
pub const CHECK_DUPLICATES_CANDIDATE_SCAN: usize = 2000;

/// Parse an optional descriptive `kind` label from a string, accepting
/// both the singular `PlanKind` variant name (`"Project"`) and the legacy
/// plural collection segment (`"projects"`). `None` for anything else —
/// `kind` is optional metadata, so an unrecognized value simply means "no
/// kind".
#[must_use]
pub fn parse_kind_label(s: &str) -> Option<PlanKind> {
    match s.trim().to_ascii_lowercase().as_str() {
        "portfolio" | "portfolios" => Some(PlanKind::Portfolio),
        "project" | "projects" => Some(PlanKind::Project),
        "product" | "products" => Some(PlanKind::Product),
        "program" | "programs" => Some(PlanKind::Program),
        "practice" | "practices" => Some(PlanKind::Practice),
        "process" | "processes" => Some(PlanKind::Process),
        "purpose" | "purposes" => Some(PlanKind::Purpose),
        "pathway" | "pathways" => Some(PlanKind::Pathway),
        "proposal" | "proposals" => Some(PlanKind::Proposal),
        _ => None,
    }
}

/// Validate an incoming `Plan` payload.
///
/// Returns `422` (family convention) listing every field-level problem at
/// once (see [`crate::validation`]). `kind` is optional descriptive
/// metadata and is no longer cross-checked against a collection.
///
/// # Errors
///
/// `422` when any validation rule fails.
pub fn validate(wi: &Plan) -> Result<()> {
    let problems = crate::validation::problems(wi);
    if problems.is_empty() {
        return Ok(());
    }
    Err(Error::CustomError(
        StatusCode::UNPROCESSABLE_ENTITY,
        ErrorDetail::new("validation", problems.join("; ")),
    ))
}

/// `422` for a plan date nothing could read (AU-29) or a lead that is no reference (AU-123), unless `held`, the plan as stored, has it already.
fn validate_new(wi: &Plan, held: Option<&Plan>) -> Result<()> {
    let problems = crate::validation::new_value_problems(wi, held);
    if problems.is_empty() {
        return Ok(());
    }
    let said: Vec<String> = problems.into_iter().map(|(_, said)| said).collect();
    Err(Error::CustomError(
        StatusCode::UNPROCESSABLE_ENTITY,
        ErrorDetail::new("validation", said.join("; ")),
    ))
}

/// Most candidates one `POST /api/plans/match` ranks.
const MAX_MATCH_CANDIDATES: usize = 1000;

/// [`validate`] for a plan inside a larger body, saying where it is.
fn validate_at(place: &str, wi: &Plan) -> Result<()> {
    let problems = crate::validation::problems(wi);
    if problems.is_empty() {
        return Ok(());
    }
    Err(Error::CustomError(
        StatusCode::UNPROCESSABLE_ENTITY,
        ErrorDetail::new("validation", format!("{place}: {}", problems.join("; "))),
    ))
}

/// `404` if the body places a plan under one that does not exist or that the caller cannot see, one answer for both. A plan
/// already under `current` keeps it: a member of a child need not be able to read its parent to edit the child.
pub(crate) async fn require_visible_parent(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
    wi: &Plan,
    current: Option<&str>,
) -> Result<()> {
    let parsed = |raw: Option<&str>| raw.and_then(|s| uuid::Uuid::parse_str(s.trim()).ok());
    let parent = parsed(wi.parent_ref.as_deref());
    let Some(parent) = parent.filter(|p| Some(*p) != parsed(current)) else {
        return Ok(());
    };
    // Any row, deleted or not, as before.
    let exists = sqlx::query_scalar::<_, i32>("SELECT 1 FROM plans WHERE pid = $1 LIMIT 1")
        .bind(parent)
        .fetch_optional(crate::db::pool(ctx))
        .await?
        .is_some();
    let hidden = super::plan_access::hidden_plans(ctx, &[parent], caller)
        .await
        .contains(&parent);
    if exists && !hidden {
        Ok(())
    } else {
        Err(Error::NotFound)
    }
}

/// Reject a `parent_ref` that would create a containment cycle: the new
/// parent must not be the plan itself, nor any of the plan's own
/// descendants (i.e. the plan must not appear among the parent's
/// ancestors). A no-op when the payload has no valid-UUID `parent_ref`.
///
/// `self_pid` is the plan being created/updated (`None` on create, since
/// a fresh pid cannot yet be anyone's ancestor).
///
/// # Errors
///
/// `422` when the edge would introduce a cycle.
pub(crate) async fn check_no_cycle(
    ctx: &AppContext,
    self_pid: Option<uuid::Uuid>,
    wi: &Plan,
) -> Result<()> {
    let Some(parent) = wi
        .parent_ref
        .as_deref()
        .and_then(|s| uuid::Uuid::parse_str(s.trim()).ok())
    else {
        return Ok(());
    };
    if let Some(self_pid) = self_pid {
        if parent == self_pid {
            return cycle_error();
        }
        // Walk the parent's ancestor chain; if we are in it, this edge
        // closes a loop.
        let ancestors = PlanModel::ancestor_pids(ctx, parent).await?;
        if ancestors.contains(&self_pid) {
            return cycle_error();
        }
    }
    Ok(())
}

/// Same as [`check_no_cycle`], evaluated inside an open reparenting transaction.
pub(crate) async fn check_no_cycle_on(
    tx: &mut crate::db::Tx,
    self_pid: uuid::Uuid,
    wi: &Plan,
) -> Result<()> {
    let Some(parent) = wi
        .parent_ref
        .as_deref()
        .and_then(|s| uuid::Uuid::parse_str(s.trim()).ok())
    else {
        return Ok(());
    };
    if parent == self_pid {
        return cycle_error();
    }
    let ancestors = PlanModel::ancestor_pids_on(tx, parent).await?;
    if ancestors.contains(&self_pid) {
        return cycle_error();
    }
    Ok(())
}

/// Open a transaction holding the reparenting lock. A write that changes a parent checks for a loop
/// ([`check_no_cycle_on`]) and writes in it, so two cannot link plans into a loop (AU-75).
///
/// # Errors
///
/// When the transaction or the lock fails.
pub(crate) async fn reparent_tx(ctx: &AppContext) -> Result<crate::db::Tx> {
    let mut tx = crate::db::begin(ctx).await?;
    super::advisory_lock_on(&mut tx, "plan_reparent", uuid::Uuid::nil()).await?;
    Ok(tx)
}

/// The shared `422` for a containment cycle.
fn cycle_error() -> Result<()> {
    Err(Error::CustomError(
        StatusCode::UNPROCESSABLE_ENTITY,
        ErrorDetail::new("validation", "parent_ref would create a containment cycle"),
    ))
}

/// A lightweight reference to a stored plan: its public id and name.
#[derive(Debug, Serialize)]
struct PlanRef {
    /// The plan's public id (UUID v4), as a string.
    pid: String,
    /// The plan's denormalized name.
    name: String,
}

impl PlanRef {
    /// Project a stored [`PlanModel`] down to its `{pid, name}` ref.
    fn of(m: &PlanModel) -> Self {
        Self {
            pid: m.pid.to_string(),
            name: m.name.clone(),
        }
    }
}

/// Each of `rows` as `caller` may read it, projected to a [`PlanRef`], or `None` for a row that is not there (a
/// search hit no live plan answers), is hidden from the caller (`hidden`: a private plan they are not a member of, or
/// a handling mark), or that the caller's record-level ABAC policy does not allow them to read. One entry per row, in
/// order, so a page [`super::pagination::Page::fill`] fills counts every row it read (FR-46).
///
/// `get_one`/`get_export` already run [`crate::auth::authorize_record`]
/// per plan (keyed on `resource.stage`, PPM-3); `list` and `search` did
/// not, so a policy that **denies** read past some stage still let
/// those plans' pid + name leak through the collection endpoints even
/// though the direct `GET /{pid}` would `403` — a collection read
/// disclosing more than the equivalent single read (spec SEC-PPM-1;
/// `agents/share/security.md` invariant 5). A denied row is **omitted**,
/// not surfaced with an error, since the array as a whole still
/// succeeds for the rows the caller may see.
///
/// There is no `mask` **obligation** step here (unlike `get_one`): a
/// [`PlanRef`] carries only `{pid, name}` — it never held `lead_ref`/
/// `owner_org_id`/`owner_org_name` to begin with, so there is nothing
/// left for that obligation to redact on this projection.
///
/// With `PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH` off (the default)
/// or no configured deny rule, `authorize_record` never denies, so only
/// `hidden` and missing rows are `None`.
fn readable_refs(
    rows: &[Option<PlanModel>],
    caller: &MaybeAuthUser,
    hidden: &std::collections::HashSet<uuid::Uuid>,
) -> Vec<Option<PlanRef>> {
    rows.iter()
        .map(|row| {
            row.as_ref()
                .filter(|row| !hidden.contains(&row.pid))
                .filter(|row| {
                    crate::auth::authorize_record(
                        caller,
                        authentication_verifier::Action::Read,
                        &crate::auth::plan_resource_attrs(row.stage.as_deref()),
                    )
                    .is_ok()
                })
                .map(PlanRef::of)
        })
        .collect()
}

/// [`readable_refs`] for rows just read: which of them are private plans hidden from the caller is looked up first.
async fn visible_refs(
    ctx: &AppContext,
    rows: &[Option<PlanModel>],
    caller: &MaybeAuthUser,
) -> Vec<Option<PlanRef>> {
    let pids: Vec<uuid::Uuid> = rows.iter().flatten().map(|r| r.pid).collect();
    let hidden = super::plan_access::hidden_plans(ctx, &pids, caller).await;
    readable_refs(rows, caller, &hidden)
}

/// A filled page of refs, the hidden rows dropped.
fn respond_refs(filled: axa::cursor_pagination::Filled<Option<PlanRef>>) -> Response {
    super::pagination::Page::respond_filled(axa::cursor_pagination::Filled {
        rows: filled.rows.into_iter().flatten().collect::<Vec<_>>(),
        next: filled.next,
    })
}

/// Body of `POST /{collection}/match`: a query plus the explicit
/// candidate list to rank it against (no persistence is touched).
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct MatchRequest {
    /// The plan to score against each candidate.
    #[schemars(with = "serde_json::Value")]
    query: Plan,
    /// The candidate plans to rank.
    #[schemars(with = "Vec<serde_json::Value>")]
    candidates: Vec<Plan>,
}

/// Query string for `GET /plans`: an optional parent roll-up filter.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct ListParams {
    /// When set, list only the direct children of this parent plan.
    #[serde(default)]
    parent: Option<String>,
}

// ─── Pagination (agents/share/restful.md) ───────────────────────────────
//
// The paging mechanics (`resolve`, then axa's `Page::respond`) live in
// [`super::pagination`], shared with every other collection-read
// controller (automation, collaboration, …).

/// Default page size for `GET /api/plans` — the cap this endpoint
/// applied before pagination.
pub const LIST_DEFAULT_LIMIT: u64 = 100;

/// Default page size for `GET /api/plans/search`.
pub const SEARCH_DEFAULT_LIMIT: u64 = 50;

/// Parse index hits into UUIDs, dropping any that will not parse.
///
/// A malformed stored id can only come from a corrupted index, and the
/// right response is to ignore that hit rather than fail a search that
/// has other perfectly good results.
fn parse_pids(hits: &[String]) -> Vec<uuid::Uuid> {
    hits.iter()
        .filter_map(|s| match uuid::Uuid::parse_str(s) {
            Ok(id) => Some(id),
            Err(err) => {
                tracing::warn!(hit = %s, error = %err, "index hit is not a UUID; ignoring");
                None
            }
        })
        .collect()
}

/// Query string for `GET /plans/search`: the `q` name term.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct SearchParams {
    /// The full-text query.
    q: Option<String>,
    /// Typo-tolerant retrieval (Levenshtein ≤ 2) instead of exact terms.
    #[serde(default)]
    fuzzy: bool,
    /// Phonetic (Soundex) retrieval; takes precedence over `fuzzy`.
    #[serde(default)]
    phonetic: bool,
    /// Optional exact `kind` filter (e.g. `project`) — a caller-requested
    /// narrowing, never a gate the service imposes.
    #[serde(default)]
    kind: Option<String>,
}

/// Body of `POST /{collection}/merge`: which duplicate folds into which
/// survivor, and (optionally) why.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct MergeRequest {
    /// The surviving plan's public id.
    main_pid: String,
    /// The duplicate to merge in and soft-delete.
    duplicate_pid: String,
    /// Optional operator-supplied reason, recorded in the merge history.
    #[serde(default)]
    reason: Option<String>,
}

/// A scored `check-duplicates` hit.
#[derive(Debug, Serialize)]
struct ScoredRef {
    /// The matched plan's public id (UUID v4), as a string.
    pid: String,
    /// The matched plan's denormalized name.
    name: String,
    /// The match score in `[0.0, 1.0]`.
    score: f64,
    /// The confidence band (the matcher's `Confidence`, `Debug`-formatted).
    confidence: String,
    /// Whether the score cleared the match threshold (always `true` here).
    is_match: bool,
}

/// Descending-by-score comparator for `check-duplicates` ranking. A NaN
/// score (not produced in practice) is treated as `Equal`, never panics.
fn score_desc(a: f64, b: f64) -> std::cmp::Ordering {
    b.partial_cmp(&a).unwrap_or(std::cmp::Ordering::Equal)
}

/// `GET /api/plans/{pid}` query.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct GetParams {
    /// Embed named sub-resources (`milestones,risks,tasks,…`), RM-12.
    #[serde(default)]
    include: Option<String>,
}

/// `POST /api/plans` query.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct CreateParams {
    /// Start the plan with a module preset (`personal`: tasks and time
    /// only) instead of the deployment default.
    #[serde(default)]
    modules_preset: Option<String>,
    /// Bypass real-time duplicate detection (FR-11a) for deliberate near-duplicates.
    #[serde(default)]
    force: bool,
}

/// Create a plan. `POST /api/plans`.
///
/// Unless `?force=true` is set, checks the search index for likely visible duplicates
/// (FR-11a, kind-agnostic, filtered by caller visibility) and returns `409 Conflict`
/// with `{ error, code, detail, candidates }` when matches exist.
///
/// # Errors
///
/// `409` on likely visible duplicates (unless `force=true`); `422` on validation failure or a containment cycle;
/// `503` when the visibility lookup fails during duplicate checking.
#[debug_handler]
async fn create(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Query(params): Query<CreateParams>,
    Json(wi): Json<Plan>,
) -> Result<Response> {
    validate(&wi)?;
    validate_new(&wi, None)?;
    require_visible_parent(&ctx, &caller, &wi, None).await?;
    check_no_cycle(&ctx, None, &wi).await?;
    // Resolve the preset before writing anything, so a bad one creates no plan.
    let modules = match params.modules_preset.as_deref() {
        None => None,
        Some("personal") => Some(
            crate::modules::PERSONAL
                .iter()
                .map(|m| (*m).to_string())
                .collect::<std::collections::BTreeSet<String>>(),
        ),
        Some(_) => {
            return Err(Error::CustomError(
                StatusCode::UNPROCESSABLE_ENTITY,
                ErrorDetail::new("validation", "modules_preset must be \"personal\""),
            ));
        }
    };
    if !params.force {
        match matching_visible_duplicates(&ctx, &caller, &wi).await? {
            None => {
                tracing::warn!(
                    "search index unavailable during POST /api/plans; skipping FR-11a duplicate check"
                );
            }
            Some(candidates) => {
                if super::plan_access::lookup_failed() {
                    return Ok(super::problem(
                        StatusCode::SERVICE_UNAVAILABLE,
                        "unavailable",
                        "could not check who may see candidate duplicates; try again",
                    )
                    .into_response());
                }
                if !candidates.is_empty() {
                    let candidates_val = serde_json::to_value(&candidates).map_err(|e| {
                        Error::string(&format!("serialize duplicate candidates: {e}"))
                    })?;
                    return Ok(super::problem(
                        StatusCode::CONFLICT,
                        "duplicate_detected",
                        "likely duplicate plan(s) found; pass ?force=true to create anyway",
                    )
                    .with_extension("error", serde_json::Value::from("duplicate_detected"))
                    .with_extension("candidates", candidates_val)
                    .into_response());
                }
            }
        }
    }
    let mut tx = crate::db::begin(&ctx).await?;
    let model = streaming::create_in_tx(&mut tx, &wi, caller.actor()).await?;
    if modules.is_some() {
        super::modules::set_modules_in_tx(&mut tx, model.pid, None, modules, caller.actor())
            .await?;
    }
    tx.commit().await?;
    streaming::after_create_commit(&model, &wi, caller.actor()).await;
    Metrics::with(|m| m.plan_created_total.inc());
    format::json(PlanRef::of(&model))
}

/// Fetch a plan by public id. `GET /api/plans/{pid}`.
///
/// Responds with the full stored `Plan`, unless the record-level ABAC
/// decision carries the `mask` **obligation**, in which case the
/// redacted view ([`crate::privacy::mask_plan`]) is returned instead —
/// that is how a deployment grants a partial read without a second
/// endpoint.
///
/// # Errors
///
/// `404` unknown pid; `403` when the record-level ABAC policy denies
/// reading this specific plan (e.g. a `resource.stage`-gated rule) with
/// enforcement on.
#[debug_handler]
async fn get_one(
    Path(pid): Path<String>,
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Query(params): Query<GetParams>,
) -> Result<Response> {
    let model = PlanModel::find_by_pid(&ctx, &pid).await?;
    let plan = model.to_plan()?;
    let obligations = crate::auth::authorize_record(
        &caller,
        authentication_verifier::Action::Read,
        &crate::auth::plan_resource_attrs(model.stage.as_deref()),
    )
    .map_err(super::record_rejection)?;
    // A guest never sees people references: their view is always the masked one.
    let masked = crate::auth::masks(&obligations) || super::guests::caller_is_guest(&caller);
    let body = if masked {
        serde_json::json!(crate::privacy::mask_plan(&plan))
    } else {
        serde_json::json!(plan)
    };
    let tagged = |body: serde_json::Value| {
        let mut res = format::json(body)?;
        if let Ok(tag) = HeaderValue::from_str(&plan_tag(&plan, masked)) {
            res.headers_mut().insert(header::ETAG, tag);
        }
        Ok(res)
    };
    // RM-12: without `include` the response is the bare plan, unchanged.
    let Some(raw) = params.include.as_deref() else {
        return tagged(body);
    };
    let names = super::includes::parse(raw).map_err(|m| {
        Error::CustomError(
            StatusCode::UNPROCESSABLE_ENTITY,
            ErrorDetail::new("validation", m),
        )
    })?;
    let found = super::includes::build(&ctx, model.pid, &names, masked).await?;
    format::json(serde_json::json!({
        "plan": body,
        "included": found.included,
        "omitted": found.omitted,
        "truncated": found.truncated,
    }))
}

/// The masked view of a plan.
///
/// `GET /api/plans/{pid}/masked`. Returns `200` with the record redacted
/// per [`crate::privacy::mask_plan`] — `lead_ref` dropped, `owner_org_id`
/// / `owner_org_name` masked to their tail — regardless of the caller's
/// policy. `404` for an unknown pid.
///
/// Distinct from the `mask` obligation on `GET /{pid}`: that one is the
/// deployment deciding what a caller may see, while this endpoint is a
/// caller *asking* for the redacted form.
#[debug_handler]
async fn get_masked(
    Path(pid): Path<String>,
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
) -> Result<Response> {
    let model = PlanModel::find_by_pid(&ctx, &pid).await?;
    crate::auth::authorize_record(
        &caller,
        authentication_verifier::Action::Read,
        &crate::auth::plan_resource_attrs(model.stage.as_deref()),
    )
    .map_err(super::record_rejection)?;
    format::json(crate::privacy::mask_plan(&model.to_plan()?))
}

/// Data-subject access export for one plan (the right of access under any applicable law; WW-1.8).
///
/// `GET /api/plans/{pid}/export`. Returns `200` with the envelope from
/// [`crate::privacy::export_plan`]; `404` for an unknown pid.
///
/// **Every export is audited**, including a masked one: a read of
/// owner/lead information is itself worth recording. The audit row is
/// written before the response so a failure to record it cannot be
/// traded for a silent disclosure.
///
/// A caller the policy would mask gets a **masked** export, and the
/// envelope says so — an access request answered with redactions must
/// not look like a complete answer.
///
/// # Errors
///
/// `404` unknown pid; `403` when the record-level ABAC policy denies
/// reading this specific plan; otherwise DB/parse errors.
#[debug_handler]
async fn get_export(
    Path(pid): Path<String>,
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
) -> Result<Response> {
    let model = PlanModel::find_by_pid(&ctx, &pid).await?;
    let plan = model.to_plan()?;
    let obligations = crate::auth::authorize_record(
        &caller,
        authentication_verifier::Action::Read,
        &crate::auth::plan_resource_attrs(model.stage.as_deref()),
    )
    .map_err(super::record_rejection)?;
    let masked = crate::auth::masks(&obligations);
    AuditModel::record_on(
        crate::db::pool(&ctx),
        model.pid,
        "exported",
        caller.actor(),
        Some(serde_json::json!({ "masked": masked })),
    )
    .await?;
    format::json(crate::privacy::export_plan(
        &plan,
        &model.pid.to_string(),
        masked,
    ))
}

/// An edit by a caller who is shown the masked record keeps what the mask hid (`crate::privacy::restore_masked`).
fn keep_what_was_masked(caller: &MaybeAuthUser, stored: &PlanModel, edit: &mut Plan) -> Result<()> {
    let masked = shown_masked(caller, stored.stage.as_deref());
    crate::privacy::restore_masked(&stored.to_plan()?, edit, masked);
    Ok(())
}

/// Whether this caller is shown a plan at `stage` redacted. A caller who may not read it is shown none of it.
pub(super) fn shown_masked(caller: &MaybeAuthUser, stage: Option<&str>) -> bool {
    crate::auth::authorize_record(
        caller,
        authentication_verifier::Action::Read,
        &crate::auth::plan_resource_attrs(stage),
    )
    .map_or(true, |obligations| crate::auth::masks(&obligations))
}

/// The entity tag of a plan as a caller is shown it (RE-43): a masked reader's tag does not change with what the mask hides,
/// which their edit keeps anyway.
fn plan_tag(plan: &Plan, masked: bool) -> String {
    let shown = if masked {
        serde_json::json!(crate::privacy::mask_plan(plan))
    } else {
        serde_json::json!(plan)
    };
    let hex = crate::artifacts::sha256_hex(shown.to_string().as_bytes());
    format!("W/\"{}\"", &hex[..16])
}

/// Refuse with `403` an edit the caller may not make, then with `412` one that sent `If-Match` when `plan` is no longer as
/// they read it (RE-43). A value that cannot be read names nothing.
fn check_edit(caller: &MaybeAuthUser, headers: &HeaderMap, plan: &PlanModel) -> Result<()> {
    // Record-level ABAC (PPM-3): the item's phase-gate stage is a `resource.stage` attribute, so "deny write past gate N
    // unless access=admin" is a policy statement. A no-op while enforcement is off.
    crate::auth::authorize_record(
        caller,
        authentication_verifier::Action::Write,
        &crate::auth::plan_resource_attrs(plan.stage.as_deref()),
    )
    .map_err(super::record_rejection)?;
    let Some(sent) = headers.get(header::IF_MATCH) else {
        return Ok(());
    };
    let masked =
        shown_masked(caller, plan.stage.as_deref()) || super::guests::caller_is_guest(caller);
    let now = plan_tag(&plan.to_plan()?, masked);
    if sent
        .to_str()
        .is_ok_and(|sent| super::goals::if_match_names(sent, &now))
    {
        return Ok(());
    }
    Err(Error::CustomError(
        StatusCode::PRECONDITION_FAILED,
        ErrorDetail::new(
            "precondition_failed",
            "the plan changed since you read it; read it again, then retry",
        ),
    ))
}

/// Lock a live plan for the rest of the transaction.
async fn lock_live(tx: &mut crate::db::Tx, pid: uuid::Uuid) -> Result<PlanModel> {
    sqlx::query_as("SELECT * FROM plans WHERE pid = $1 AND deleted_at IS NULL FOR UPDATE")
        .bind(pid)
        .fetch_optional(tx.conn())
        .await?
        .ok_or(Error::NotFound)
}

/// Lock a live plan for an edit, and check the edit against it as it is now (`check_edit`).
async fn lock_for_edit(
    tx: &mut crate::db::Tx,
    pid: uuid::Uuid,
    headers: &HeaderMap,
    caller: &MaybeAuthUser,
) -> Result<PlanModel> {
    let locked = lock_live(tx, pid).await?;
    check_edit(caller, headers, &locked)?;
    Ok(locked)
}

/// Replace a plan's payload. `PUT /api/plans/{pid}`. With `If-Match` (the `ETag` of the plan as read, RE-43), a plan changed or
/// moved since is refused with `412`; without it the write goes ahead.
///
/// # Errors
///
/// `404` unknown pid; `412` as above; `409` if the plan moved while being edited; `422` on validation failure or a containment cycle.
#[debug_handler]
async fn update(
    Path(pid): Path<String>,
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    headers: HeaderMap,
    Json(mut wi): Json<Plan>,
) -> Result<Response> {
    validate(&wi)?;
    let model = PlanModel::find_by_pid(&ctx, &pid).await?;
    // Before the parent is looked at: an old parent the caller cannot see would otherwise read as a `404`, not as a
    // plan moved since. Checked again under the lock.
    check_edit(&caller, &headers, &model)?;
    let held = model.to_plan()?;
    let current = held.parent_ref;
    require_visible_parent(&ctx, &caller, &wi, current.as_deref()).await?;
    let reparenting = current != wi.parent_ref;
    let plan_pid = model.pid;
    let old_target_date = held.target_date;
    let updated = if reparenting {
        // Serialize concurrent reparentings so two plans cannot link to each other into a cycle.
        let mut tx = crate::db::begin(&ctx).await?;
        super::advisory_lock_on(&mut tx, "plan_reparent", uuid::Uuid::nil()).await?;
        let locked = lock_for_edit(&mut tx, plan_pid, &headers, &caller).await?;
        check_no_cycle_on(&mut tx, locked.pid, &wi).await?;
        validate_new(&wi, Some(&locked.to_plan()?))?;
        keep_what_was_masked(&caller, &locked, &mut wi)?;
        let updated = streaming::update_in_tx(&mut tx, locked, &wi, caller.actor()).await?;
        tx.commit().await?;
        streaming::after_update_commit(&updated, &wi, caller.actor()).await;
        updated
    } else {
        check_no_cycle(&ctx, Some(model.pid), &wi).await?;
        // The plan is locked and its parent and stage read again: a reparenting made since it was read is not written
        // over with the old one (AU-80). The caller reads the plan again and decides.
        let mut tx = crate::db::begin(&ctx).await?;
        let locked = lock_for_edit(&mut tx, plan_pid, &headers, &caller).await?;
        let held = locked.to_plan()?;
        if held.parent_ref != current {
            return Err(super::conflict(
                "the plan was moved while you edited it; read it again",
            ));
        }
        validate_new(&wi, Some(&held))?;
        keep_what_was_masked(&caller, &locked, &mut wi)?;
        let updated = streaming::update_in_tx(&mut tx, locked, &wi, caller.actor()).await?;
        tx.commit().await?;
        streaming::after_update_commit(&updated, &wi, caller.actor()).await;
        updated
    };
    // Audit is written inside `update_in_tx` (see `streaming`).
    Metrics::with(|m| m.plan_updated_total.inc());

    // T-28g's deadline-shift trigger (FR-32): narrowed to `target_date`
    // — "the plan's end" — the same way `milestone_due` was narrowed to
    // one field rather than guessing a general task-date convention.
    // Unlike a task-status trigger, `from_status`/`to_status` here
    // carry the **old/new date strings themselves**, not a status
    // filter — a rule for this trigger kind is refused one at write
    // time (`automation::validate_trigger`), so every rule matches on
    // the trigger firing at all, and it is the *action* that reads the
    // two dates to compute a shift.
    if old_target_date != wi.target_date {
        super::automation::fire(
            &ctx,
            &crate::automation::TriggerFact {
                kind: "plan_timeframe_changed".to_string(),
                plan_pid,
                from_status: old_target_date,
                to_status: wi.target_date.clone(),
            },
            "plan",
            plan_pid,
            caller.actor(),
        )
        .await;
    }

    format::json(PlanRef::of(&updated))
}

/// A plan that holds the work of other plans ([`super::cpm::linked_plans`]) is not deleted from
/// under them: the dependants are named (those the caller may read) and counted. `label` is what the answer calls the plan.
async fn refuse_if_linked(
    ctx: &AppContext,
    pid: uuid::Uuid,
    caller: &MaybeAuthUser,
    label: &str,
) -> Result<()> {
    let (named, restricted) = super::cpm::external_dependants(ctx, pid, caller).await?;
    if !named.is_empty() || restricted > 0 {
        return Err(Error::CustomError(
            axum::http::StatusCode::CONFLICT,
            axa::error::ErrorDetail::new(
                "conflict",
                format!(
                    "other plans are linked to {label}, or to its tasks: {} plan(s) you can read{}{}; remove those links first",
                    named.len(),
                    if named.is_empty() {
                        String::new()
                    } else {
                        format!(
                            " ({})",
                            named
                                .iter()
                                .map(|(_, n)| n.as_str())
                                .collect::<Vec<_>>()
                                .join(", ")
                        )
                    },
                    if restricted > 0 {
                        format!(" and {restricted} you cannot see")
                    } else {
                        String::new()
                    },
                ),
            ),
        ));
    }
    Ok(())
}

/// [`refuse_if_linked`] for a plan that the transaction holds: a link being made holds its plans too, so it is seen here or
/// finds the plan gone. Gives the transaction back, or ends it and then says why: the census of the pool's uses knows this name.
async fn unlinked_tx(
    mut tx: crate::db::Tx,
    ctx: &AppContext,
    pid: uuid::Uuid,
    caller: &MaybeAuthUser,
    label: &str,
) -> Result<crate::db::Tx> {
    if super::cpm::linked_plans(tx.conn(), pid).await?.is_empty() {
        return Ok(tx);
    }
    tx.rollback().await?;
    refuse_if_linked(ctx, pid, caller, label).await?;
    Err(super::conflict(
        "the links to the plan are changing; read it again, then retry",
    ))
}

/// Soft-delete a plan. `DELETE /api/plans/{pid}`.
///
/// # Errors
///
/// `404` unknown pid; `409` while other plans are linked to it or to its tasks.
#[debug_handler]
async fn remove(
    Path(pid): Path<String>,
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
) -> Result<Response> {
    let model = PlanModel::find_by_pid(&ctx, &pid).await?;
    crate::auth::authorize_record(
        &caller,
        authentication_verifier::Action::Delete,
        &crate::auth::plan_resource_attrs(model.stage.as_deref()),
    )
    .map_err(super::record_rejection)?;
    refuse_if_linked(&ctx, model.pid, &caller, "this one").await?;
    // The plan is locked and the caller's right to delete it decided again on its stage as it is now, and the
    // links are looked for again.
    let mut held = crate::db::begin(&ctx).await?;
    let locked = lock_live(&mut held, model.pid).await?;
    crate::auth::authorize_record(
        &caller,
        authentication_verifier::Action::Delete,
        &crate::auth::plan_resource_attrs(locked.stage.as_deref()),
    )
    .map_err(super::record_rejection)?;
    let mut tx = unlinked_tx(held, &ctx, locked.pid, &caller, "this one").await?;
    // Audit is written inside `delete_in_tx` (see `streaming`).
    streaming::delete_in_tx(&mut tx, &locked, caller.actor()).await?;
    tx.commit().await?;
    streaming::after_delete_commit(&locked, caller.actor()).await;
    Metrics::with(|m| m.plan_deleted_total.inc());
    format::empty_json()
}

/// List active plans, newest first, 100 a page by default. Accepts `?parent=<pid>` to roll up one
/// plan's direct children. A page reads on past the plans the caller may not see, so it is full while visible
/// plans remain (FR-46). `GET /api/plans`.
///
/// # Errors
///
/// A DB error when the query fails.
#[debug_handler]
async fn list(
    axa::extract::Query(params): axa::extract::Query<ListParams>,
    State(ctx): State<AppContext>,
    cursor: super::pagination::Cursor,
    caller: MaybeAuthUser,
) -> Result<Response> {
    let page = cursor.page(LIST_DEFAULT_LIMIT)?;
    let parent = params
        .parent
        .as_deref()
        .map(str::trim)
        .filter(|p| !p.is_empty());
    let (ctx, caller) = (&ctx, &caller);
    // Read past the plans the caller may not see, so the page is full and its next link true (FR-46).
    let filled = page
        .fill(
            move |limit, offset| async move {
                let rows = PlanModel::list_paged(
                    ctx,
                    parent,
                    u64::try_from(limit).unwrap_or(0),
                    u64::try_from(offset).unwrap_or(0),
                )
                .await?;
                let rows: Vec<Option<PlanModel>> = rows.into_iter().map(Some).collect();
                Ok(visible_refs(ctx, &rows, caller).await)
            },
            Option::is_some,
        )
        .await?;
    Ok(respond_refs(filled))
}

/// Full-text plan search: `GET /api/plans/search?q=`.
/// Tantivy-backed over name, alternate names, owner org name,
/// identifiers, keywords, tags, and goal titles; `?fuzzy=true`
/// tolerates typos, `?phonetic=true` matches on how the name sounds,
/// and `?kind=` optionally narrows to one exact kind label (an opt-in
/// filter, not a gate — matching stays kind-agnostic).
///
/// # Errors
///
/// `400` when `q` is missing or blank; `503` when the search index is
/// unavailable.
#[debug_handler]
async fn search(
    axa::extract::Query(params): axa::extract::Query<SearchParams>,
    State(ctx): State<AppContext>,
    cursor: super::pagination::Cursor,
    caller: MaybeAuthUser,
) -> Result<Response> {
    let q = params.q.unwrap_or_default();
    if q.trim().is_empty() {
        return bad_request("query parameter `q` is required");
    }
    let page = cursor.page(SEARCH_DEFAULT_LIMIT)?;
    // An unavailable index is reported, never disguised as "no matches":
    // an operator must be able to tell a broken index from an empty one.
    let Some(engine) = crate::search::engine() else {
        return Err(Error::CustomError(
            StatusCode::SERVICE_UNAVAILABLE,
            ErrorDetail::new("search_unavailable", "the search index is unavailable"),
        ));
    };
    let mode = if params.phonetic {
        crate::search::SearchMode::Phonetic
    } else if params.fuzzy {
        crate::search::SearchMode::Fuzzy
    } else {
        crate::search::SearchMode::Exact
    };
    let (ctx, caller, q, kind) = (&ctx, &caller, q.trim(), params.kind.as_deref());
    // Read past the hits the caller may not see, so the page is full and its next link true (FR-46). Every hit is
    // one entry, a hit no live plan answers included, so a batch shorter than asked for means the hits have ended.
    let filled = page
        .fill(
            move |limit, offset| async move {
                let (hits, _index_total) = engine.search_page(
                    q,
                    mode,
                    kind,
                    usize::try_from(limit).unwrap_or(0),
                    usize::try_from(offset).unwrap_or(0),
                )?;
                let found = PlanModel::find_by_pids(ctx, &parse_pids(&hits)).await?;
                let rows: Vec<Option<PlanModel>> = hits
                    .iter()
                    .map(|hit| {
                        uuid::Uuid::parse_str(hit)
                            .ok()
                            .and_then(|pid| found.iter().find(|row| row.pid == pid).cloned())
                    })
                    .collect();
                Ok(visible_refs(ctx, &rows, caller).await)
            },
            Option::is_some,
        )
        .await?;
    Ok(respond_refs(filled))
}

/// Score a query against an explicit candidate list (no persistence).
/// `POST /api/plans/match`.
///
/// The query and every candidate must pass the checks create makes (AU-45): the matcher's cost grows with the
/// length of their lists.
///
/// # Errors
///
/// `422` on more than 1000 candidates, or a query or candidate that create would refuse as invalid.
#[debug_handler]
async fn match_against(Json(req): Json<MatchRequest>) -> Result<Response> {
    // The matching runs on the request's own thread, so the count is bounded as well as each plan.
    if req.candidates.len() > MAX_MATCH_CANDIDATES {
        return Err(Error::CustomError(
            StatusCode::UNPROCESSABLE_ENTITY,
            ErrorDetail::new(
                "validation",
                format!("candidates: more than {MAX_MATCH_CANDIDATES}"),
            ),
        ));
    }
    validate_at("query", &req.query)?;
    for (i, candidate) in req.candidates.iter().enumerate() {
        validate_at(&format!("candidates[{i}]"), candidate)?;
    }
    let engine = MatchingEngine::new(MatchConfig::default());
    let results = engine.rank(&req.query, &req.candidates);
    format::json(results)
}

/// The first [`CHECK_DUPLICATES_CANDIDATE_LIMIT`] of the index's candidates, in its order, that the caller can see.
///
/// Hidden ones are dropped before the limit, not after, so they take no place from a duplicate the caller can see
/// (AU-58). A private or handling-marked plan, and one the record-level policy denies, is hidden.
async fn visible_candidates(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
    pids: &[uuid::Uuid],
) -> Result<Vec<PlanModel>> {
    let mut visible = Vec::new();
    for batch in pids.chunks(CHECK_DUPLICATES_CANDIDATE_LIMIT) {
        let rows = PlanModel::find_by_pids(ctx, batch).await?;
        let seen: Vec<uuid::Uuid> = rows.iter().map(|r| r.pid).collect();
        let hidden = super::plan_access::hidden_plans(ctx, &seen, caller).await;
        visible.extend(rows.into_iter().filter(|row| {
            !hidden.contains(&row.pid)
                && crate::auth::authorize_record(
                    caller,
                    authentication_verifier::Action::Read,
                    &crate::auth::plan_resource_attrs(row.stage.as_deref()),
                )
                .is_ok()
        }));
        if visible.len() >= CHECK_DUPLICATES_CANDIDATE_LIMIT {
            visible.truncate(CHECK_DUPLICATES_CANDIDATE_LIMIT);
            break;
        }
    }
    Ok(visible)
}

/// Score blocked visible candidates from the search index against `query`, returning `None`
/// when the search index is not initialized, or `Some(hits)` sorted descending by score.
async fn matching_visible_duplicates(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
    query: &Plan,
) -> Result<Option<Vec<ScoredRef>>> {
    let Some(index) = crate::search::engine() else {
        return Ok(None);
    };
    let engine = MatchingEngine::new(MatchConfig::default());
    let found = index.candidates(query, CHECK_DUPLICATES_CANDIDATE_SCAN)?;
    let mut hits: Vec<ScoredRef> = Vec::new();
    for row in visible_candidates(ctx, caller, &parse_pids(&found)).await? {
        let r = engine.match_plans(query, &row.to_plan()?);
        if r.is_match {
            hits.push(ScoredRef {
                pid: row.pid.to_string(),
                name: row.name.clone(),
                score: r.score,
                confidence: format!("{:?}", r.confidence),
                is_match: r.is_match,
            });
        }
    }
    hits.sort_by(|a, b| score_desc(a.score, b.score));
    Ok(Some(hits))
}

/// Find stored plans matching the query above the threshold.
/// `POST /api/plans/check-duplicates`.
///
/// The search index supplies a **blocked** candidate set — plausible
/// matches via fuzzy name, exact identifier, and phonetic retrieval — of
/// which up to [`CHECK_DUPLICATES_CANDIDATE_LIMIT`] the caller can see are
/// each scored against the query. Deliberately **not** filtered by `kind`: the matcher is
/// kind-agnostic, so a `Portfolio`-labelled plan and a
/// `Program`-labelled plan may still be the same identity (see
/// `src/search/mod.rs`).
///
/// A candidate the caller's record-level ABAC policy denies reading is
/// **omitted**, same as [`readable_refs`] does for `list`/`search` (spec
/// SEC-PPM-1) — a duplicate check must not reveal a plan's existence to
/// a caller who could not `GET` it directly.
///
/// # Errors
///
/// `422` on a query that create would refuse as invalid (AU-45); `503` when the search index is unavailable, so
/// duplicates cannot be checked; a DB error when the row fetch fails.
#[debug_handler]
async fn check_duplicates(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Json(query): Json<Plan>,
) -> Result<Response> {
    validate(&query)?;
    // Blocking, not scanning: the index supplies plausible candidates,
    // so a duplicate's reachability depends on how similar it is rather
    // than on how recently it was inserted. An unavailable index is
    // surfaced rather than silently answering "no duplicates", which
    // would let a caller create a duplicate believing it had been
    // checked.
    let Some(hits) = matching_visible_duplicates(&ctx, &caller, &query).await? else {
        return Err(Error::CustomError(
            StatusCode::SERVICE_UNAVAILABLE,
            ErrorDetail::new(
                "search_unavailable",
                "the search index is unavailable, so duplicates cannot be checked",
            ),
        ));
    };
    format::json(hits)
}

/// Merge a confirmed-duplicate plan into a surviving one.
/// `POST /api/plans/merge`.
///
/// # Errors
///
/// `404` unknown pid; `409` while other plans, the survivor among them, are linked to the duplicate or to its tasks;
/// `422` self-merge, or a combined plan that create would refuse as invalid.
#[debug_handler]
async fn merge(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Json(req): Json<MergeRequest>,
) -> Result<Response> {
    let (main_pid, duplicate_pid) = (
        PlanModel::find_by_pid(&ctx, &req.main_pid).await?.pid,
        PlanModel::find_by_pid(&ctx, &req.duplicate_pid).await?.pid,
    );
    if main_pid == duplicate_pid {
        return Err(Error::CustomError(
            StatusCode::UNPROCESSABLE_ENTITY,
            ErrorDetail::new("validation", "main_pid and duplicate_pid must differ"),
        ));
    }
    // The route needs an administrator, whom a handling mark and record-level ABAC still bind.
    super::plan_access::require_readable(&ctx, &caller, main_pid).await?;
    super::plan_access::require_readable(&ctx, &caller, duplicate_pid).await?;

    // A merge can give the survivor a parent. It is checked and written under the reparenting lock, on both plans as
    // they are once it is held (AU-75).
    let mut held = reparent_tx(&ctx).await?;
    let mut locked: Vec<PlanModel> = sqlx::query_as(
        "SELECT * FROM plans WHERE pid = ANY($1) AND deleted_at IS NULL ORDER BY id FOR UPDATE",
    )
    .bind(vec![main_pid, duplicate_pid])
    .fetch_all(held.conn())
    .await?;
    let [Some(main), Some(duplicate)] = [main_pid, duplicate_pid].map(|pid| {
        locked
            .iter()
            .position(|m| m.pid == pid)
            .map(|at| locked.swap_remove(at))
    }) else {
        return Err(Error::NotFound);
    };
    crate::auth::authorize_record(
        &caller,
        authentication_verifier::Action::Write,
        &crate::auth::plan_resource_attrs(main.stage.as_deref()),
    )
    .map_err(super::record_rejection)?;
    crate::auth::authorize_record(
        &caller,
        authentication_verifier::Action::Delete,
        &crate::auth::plan_resource_attrs(duplicate.stage.as_deref()),
    )
    .map_err(super::record_rejection)?;
    // The duplicate is deleted, so what refuses its delete refuses the merge: the links are not moved (AU-113, AU-64).
    let mut tx = unlinked_tx(held, &ctx, duplicate.pid, &caller, "the duplicate").await?;

    let mut outcome = merge_plans(
        &main.to_plan()?,
        &duplicate.to_plan()?,
        [main.pid, duplicate.pid],
    );
    // The survivor keeps its own parent, else takes the duplicate's, else has none (AU-82). A parent that is the
    // duplicate being deleted or the survivor itself (AU-73), or that would close a loop, is passed over.
    let candidates = [main.to_plan()?.parent_ref, duplicate.to_plan()?.parent_ref];
    let mut chosen = None;
    for candidate in candidates.into_iter().flatten() {
        let named = uuid::Uuid::parse_str(candidate.trim()).ok();
        if named.is_some_and(|p| p == duplicate.pid || p == main.pid) {
            continue;
        }
        outcome.merged.parent_ref = Some(candidate.clone());
        match check_no_cycle_on(&mut tx, main.pid, &outcome.merged).await {
            Ok(()) => {
                chosen = Some(candidate);
                break;
            }
            Err(Error::CustomError(StatusCode::UNPROCESSABLE_ENTITY, _)) => {}
            Err(other) => return Err(other),
        }
    }
    outcome.merged.parent_ref = chosen;
    // Two valid plans can add up to an invalid one, which an edit would then refuse (AU-59). Nothing is cut to fit.
    validate_at("merged plan", &outcome.merged)?;

    // The merge record is part of the merge: one that cannot be written refuses it (AU-80).
    MergeRecordModel::record_on(
        tx.conn(),
        main.pid,
        duplicate.pid,
        req.reason.as_deref(),
        caller.actor(),
        Some(outcome.transferred),
    )
    .await?;
    let (merged, dup_pid, _dup_name) =
        streaming::merge_and_emit(tx, main, duplicate, &outcome.merged, caller.actor()).await?;
    // The two audit entries (survivor "merged", duplicate "merged_into")
    // are written inside `merge_and_emit` (see `streaming`).
    Metrics::with(|m| m.plan_merged_total.inc());

    format::json(serde_json::json!({
        "main_pid": merged.pid.to_string(),
        "duplicate_pid": dup_pid.to_string(),
        "main": merged.to_plan()?,
    }))
}

/// Recent merge-history records (cap 100). `GET /api/plans/merges/recent`.
///
/// # Errors
///
/// A DB error when the query fails.
#[debug_handler]
async fn recent_merges(State(ctx): State<AppContext>, caller: MaybeAuthUser) -> Result<Response> {
    let scope = super::plan_access::HiddenScope::of(&ctx, &caller).await?;
    // A merge that touched a plan the caller may not see is not in their history.
    let rows: Vec<_> = MergeRecordModel::recent(&ctx, 100)
        .await?
        .into_iter()
        .filter(|m| !scope.plan(&m.main_pid) && !scope.plan(&m.duplicate_pid))
        .collect();
    format::json(rows)
}

/// Recent audit entries (cap 100), without those about rates and costs unless the caller has finance access.
/// `GET /api/plans/audit/recent`.
///
/// # Errors
///
/// A DB error when the query fails.
#[debug_handler]
async fn recent_audit(State(ctx): State<AppContext>, caller: MaybeAuthUser) -> Result<Response> {
    let scope = super::plan_access::HiddenScope::of(&ctx, &caller).await?;
    // Entries about anything in a plan the caller may not see are not in their feed.
    let rows = scope
        .visible_audit(&ctx, &caller, AuditModel::recent(&ctx, 100).await?)
        .await?;
    format::json(rows)
}

/// Audit trail for a single plan, or another record, filtered as the recent entries are. `GET /api/plans/{pid}/audit`.
///
/// # Errors
///
/// `400` when `pid` is not a UUID.
#[debug_handler]
async fn entity_audit(
    Path(pid): Path<String>,
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
) -> Result<Response> {
    let Ok(uuid) = uuid::Uuid::parse_str(&pid) else {
        return bad_request("invalid pid");
    };
    // The route takes any entity's pid, and the guard only knows plans, so the rows pass the same filter as the feed.
    let scope = super::plan_access::HiddenScope::of(&ctx, &caller).await?;
    let rows = scope
        .visible_audit(&ctx, &caller, AuditModel::for_entity(&ctx, uuid).await?)
        .await?;
    format::json(rows)
}

/// Recent events (cap 100), from whichever transport is active — the
/// in-memory ring buffer (`memory`) or the `axa_outbox` table
/// (`outbox`); the wire shape is identical. `GET /api/plans/events/recent`.
///
/// # Errors
///
/// A DB error when the outbox query fails.
#[debug_handler]
async fn recent_events(State(ctx): State<AppContext>, caller: MaybeAuthUser) -> Result<Response> {
    let scope = super::plan_access::HiddenScope::of(&ctx, &caller).await?;
    let owned = scope.owned_pids(&ctx).await?;
    let events: Vec<_> = streaming::recent_events(&ctx, 100)
        .await?
        .into_iter()
        .filter(|e| {
            let text = serde_json::to_string(e).unwrap_or_default();
            scope.is_empty()
                || (!scope.mentions(&text) && !owned.iter().any(|p| text.contains(&p.to_string())))
        })
        .collect();
    format::json(events)
}

/// Echo the verified bearer-token claims. `GET /api/plans/whoami`;
/// `401` without a valid token.
///
/// # Errors
///
/// `401` missing/invalid token.
#[debug_handler]
async fn whoami(AuthUser(claims): AuthUser) -> Result<Response> {
    format::json(claims)
}

/// Build the `/api/plans` route table (CRUD + match + check-duplicates +
/// merge + audit / events + whoami) over the single recursive collection.
///
/// Order matters: the literal sub-paths (`/search`, `/match`, …) sit
/// before the `/{pid}` catch-alls so they are not shadowed.
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/plans")
        .add("/", post(create))
        .add("/", get(list))
        .add("/search", get(search))
        .add("/match", post(match_against))
        .add("/check-duplicates", post(check_duplicates))
        .add("/merge", post(merge))
        .add("/merges/recent", get(recent_merges))
        .add("/whoami", get(whoami))
        .add("/audit/recent", get(recent_audit))
        .add("/events/recent", get(recent_events))
        .add("/{pid}", get(get_one))
        .add("/{pid}", put(update))
        .add("/{pid}", delete(remove))
        .add("/{pid}/masked", get(get_masked))
        .add("/{pid}/export", get(get_export))
        .add("/{pid}/audit", get(entity_audit))
}

#[cfg(test)]
mod tests {
    use super::*;
    use project_portfolio_management_matcher::Plan;

    /// Pins the validation status: a blank name is `422`.
    #[test]
    fn blank_name_validation_returns_422() {
        let wi = Plan::new("");
        let err = validate(&wi).expect_err("blank name must fail");
        match err {
            Error::CustomError(status, _) => assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY),
            other => panic!("expected CustomError(422), got {other:?}"),
        }
    }

    /// The complement: a real name passes (kind is optional now).
    #[test]
    fn valid_name_passes() {
        let wi = Plan::new("Apollo platform migration");
        assert!(validate(&wi).is_ok());
    }

    /// Every `PlanKind` label parses from both its singular variant
    /// name and its legacy plural collection segment, case-insensitively.
    #[test]
    fn parse_kind_label_accepts_every_kind_singular_and_plural() {
        let cases = [
            ("portfolio", "portfolios", PlanKind::Portfolio),
            ("project", "projects", PlanKind::Project),
            ("product", "products", PlanKind::Product),
            ("program", "programs", PlanKind::Program),
            ("practice", "practices", PlanKind::Practice),
            ("process", "processes", PlanKind::Process),
            ("purpose", "purposes", PlanKind::Purpose),
            ("pathway", "pathways", PlanKind::Pathway),
            ("proposal", "proposals", PlanKind::Proposal),
        ];
        for (singular, plural, want) in cases {
            assert_eq!(parse_kind_label(singular), Some(want), "{singular}");
            assert_eq!(parse_kind_label(plural), Some(want), "{plural}");
            assert_eq!(
                parse_kind_label(&format!("  {} ", singular.to_uppercase())),
                Some(want),
                "{singular} (trimmed / upper)"
            );
        }
        assert_eq!(parse_kind_label("plan"), None);
        assert_eq!(parse_kind_label(""), None);
    }

    /// Pins the documented scan cap.
    #[test]
    fn check_duplicates_scan_cap_is_the_documented_value() {
        assert_eq!(CHECK_DUPLICATES_SCAN_CAP, 1000);
    }

    /// Pins the ranking comparator: best score first; NaN treated equal.
    #[test]
    fn score_desc_orders_and_handles_nan() {
        use std::cmp::Ordering;
        assert_eq!(score_desc(0.9, 0.4), Ordering::Less);
        assert_eq!(score_desc(0.4, 0.9), Ordering::Greater);
        assert_eq!(score_desc(0.5, 0.5), Ordering::Equal);
        assert_eq!(score_desc(f64::NAN, 0.5), Ordering::Equal);
    }
}
