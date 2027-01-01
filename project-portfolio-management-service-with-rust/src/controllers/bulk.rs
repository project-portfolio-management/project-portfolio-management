//! Bulk import / export of plans (T-8). Design: `spec/bulk-import-export.md`;
//! pure codecs and rules in [`crate::bulk`].
//!
//! A `POST` returns **202 with a job id** after storing the source (import) or
//! the authorized plan list (export) and queueing a [`BulkWorker`]; the work
//! runs there, reading and writing artifacts ([`crate::artifacts`]).
//!
//! **Authorization happens when the job is requested**, with the caller's real
//! identity, because a worker has no claims: an export stores the list of
//! plans the caller may read (private plans and record-level policy applied);
//! `full` masking and soft-deleted rows need the *destructive* right. An
//! import is a destructive named POST at the guard.
//!
//! **Imports go through the normal create / update path** (`create_in_tx`,
//! `update_in_tx`), so events and audit are exactly as for a single request,
//! and each row's outcome is recorded in `bulk_job_rows` in the same transaction,
//! so a job that starts again after its worker died repeats no row (AU-88).
//! Per-row **record-level stage policy is not applied to imports** — the
//! background worker has no claims — which is why the whole import is a
//! destructive action. One bad row never aborts the load; the counters always
//! reconcile.

use super::forbidden;
use super::unprocessable;
use crate::prelude::*;
use axa::error::ErrorDetail;
use axa::middleware::body_limit;
use axa::worker::BackgroundWorker;
use axum::body::Bytes;
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::IntoResponse;
use project_portfolio_management_matcher::{MatchConfig, MatchingEngine};
use serde::Deserialize;
use uuid::Uuid;

use super::plan_access::readable_plans;
use crate::artifacts::{self, Store};
use crate::auth::{AuthUser, MaybeAuthUser};
use crate::bulk::{self, Counters, Decoded, Key, RowError};
use crate::models::_entities::{artifacts as artifact_rows, bulk_jobs, plans, review_queue_items};
use crate::models::audit_logs::Model as AuditModel;
use crate::models::plans::Model as PlanModel;
use crate::streaming;
use crate::workers::bulk::{BulkWorker, BulkWorkerArgs};

/// Entity name recorded on every `bulk_jobs` row; only plans are bulk-loaded today.
const ENTITY: &str = "plans";
/// Default import size cap: 50 MiB.
const DEFAULT_IMPORT_MAX: usize = 50 * 1024 * 1024;
/// A `running` job not touched for this long is considered abandoned.
const LEASE_SECS: i32 = 600;
/// Plans one export may carry.
const MAX_EXPORT_ROWS: u64 = 100_000;
/// The most jobs one answer lists.
const JOBS_LISTED: usize = 200;
/// The most held rows one answer lists.
const QUEUE_LISTED: usize = 500;
/// The most expired files one sweep deletes; the next takes the rest.
const ARTIFACTS_SWEPT: usize = 1000;

/// Now, as a time stamp with an offset, the type the time columns bind as.
fn stamp() -> crate::datetime::OffsetDateTime {
    crate::datetime::Timestamp::now().into()
}

/// Maximum accepted import body in bytes: `PROJECT_PORTFOLIO_MANAGEMENT_BULK_MAX_BYTES` when it parses, otherwise the 50 MiB default.
fn import_max() -> usize {
    std::env::var("PROJECT_PORTFOLIO_MANAGEMENT_BULK_MAX_BYTES")
        .ok()
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(DEFAULT_IMPORT_MAX)
}

/// How long a stored source/result artifact lives before it expires: `PROJECT_PORTFOLIO_MANAGEMENT_BULK_TTL_HOURS` (default 24), never less than one hour.
fn ttl() -> crate::datetime::Duration {
    let hours = std::env::var("PROJECT_PORTFOLIO_MANAGEMENT_BULK_TTL_HOURS")
        .ok()
        .and_then(|v| v.trim().parse::<i64>().ok())
        .unwrap_or(24);
    // A count of hours past the range of a `Duration` reads as the default, 24 (the documented default above).
    crate::datetime::Duration::try_hours(hours.max(1))
        .unwrap_or_else(|| crate::datetime::Duration::hours(DEFAULT_TTL_HOURS))
}

/// The default lifetime of a stored artifact, in hours.
const DEFAULT_TTL_HOURS: i32 = 24;

/// Whether the caller is an administrator under the plan-access rules (used to let admins see every job).
fn is_admin(caller: &MaybeAuthUser) -> bool {
    super::plan_access::is_admin(caller.claims())
}

/// Whether the caller holds the destructive right (always true when
/// enforcement is off).
fn destructive_ok(caller: &MaybeAuthUser) -> bool {
    crate::auth::authorize_record(
        caller,
        authentication_verifier::Action::Destructive,
        &std::collections::BTreeMap::new(),
    )
    .is_ok()
}

// ───────────────────────────── job helpers ─────────────────────────────

/// Writes `bytes` to the artifact store and records an `artifacts` row (size, SHA-256, expiry from [`ttl`], creator). The hash is what [`read_artifact`] later verifies.
async fn store_artifact(
    ctx: &AppContext,
    kind: &str,
    filename: &str,
    content_type: &str,
    bytes: Vec<u8>,
    actor: Option<&str>,
) -> Result<artifact_rows::Model> {
    let sha = artifacts::sha256_hex(&bytes);
    let size = i64::try_from(bytes.len()).unwrap_or(i64::MAX);
    let key = tokio::task::spawn_blocking(move || Store::from_env().put(&bytes))
        .await
        .map_err(|e| Error::string(&e.to_string()))?
        .map_err(|e| Error::string(&format!("could not store the file: {e}")))?;
    let expires_at = crate::datetime::Timestamp::now()
        .checked_add_signed(ttl())
        .ok_or_else(|| Error::string("the artifact expiry is outside the range of dates"))?;
    // The columns the insert set before SQ-1, no more.
    Ok(sqlx::query_as(
        "INSERT INTO artifacts
             (pid, kind, filename, content_type, size_bytes, sha256, storage_key, created_by, expires_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
         RETURNING *",
    )
    .bind(Uuid::new_v4())
    .bind(kind)
    .bind(filename)
    .bind(content_type)
    .bind(size)
    .bind(sha)
    .bind(key)
    .bind(actor)
    .bind(crate::datetime::OffsetDateTime::from(expires_at))
    .fetch_one(crate::db::pool(ctx))
    .await?)
}

/// Loads an artifact row and its bytes from the store, returning `NotFound` when the row, key or object is missing and an error when the stored hash no longer matches (integrity check).
pub(crate) async fn read_artifact(
    ctx: &AppContext,
    pid: Uuid,
) -> Result<(artifact_rows::Model, Vec<u8>)> {
    let row: artifact_rows::Model =
        sqlx::query_as("SELECT * FROM artifacts WHERE pid = $1 LIMIT 1")
            .bind(pid)
            .fetch_optional(crate::db::pool(ctx))
            .await?
            .ok_or(Error::NotFound)?;
    let key = row.storage_key.clone().ok_or(Error::NotFound)?;
    let bytes = tokio::task::spawn_blocking(move || Store::from_env().get(&key))
        .await
        .map_err(|e| Error::string(&e.to_string()))?
        .map_err(|_| Error::NotFound)?;
    if artifacts::sha256_hex(&bytes) != row.sha256 {
        return Err(Error::string(
            "a stored artifact failed its integrity check",
        ));
    }
    Ok((row, bytes))
}

/// Fetches a job by public id; when `kind` is given and differs (import vs export) the job is reported as `NotFound` rather than leaking its existence.
async fn find_job(ctx: &AppContext, pid: &str, kind: Option<&str>) -> Result<bulk_jobs::Model> {
    let pid = super::parse_pid(pid)?;
    let job: bulk_jobs::Model = sqlx::query_as("SELECT * FROM bulk_jobs WHERE pid = $1 LIMIT 1")
        .bind(pid)
        .fetch_optional(crate::db::pool(ctx))
        .await?
        .ok_or(Error::NotFound)?;
    if kind.is_some_and(|k| job.kind != k) {
        return Err(Error::NotFound);
    }
    Ok(job)
}

/// A job is visible to its requester (and to an admin). Anyone else gets the
/// same `404` as an unknown id.
fn visible(job: &bulk_jobs::Model, caller: &MaybeAuthUser) -> Result<()> {
    if job.requested_by.as_deref() == caller.actor() || is_admin(caller) {
        Ok(())
    } else {
        Err(Error::NotFound)
    }
}

/// Builds the JSON representation of a job: status, progress, row counters and artifact references, with the artifact expiry when one is known.
fn job_view(
    job: &bulk_jobs::Model,
    artifact_expiry: Option<crate::datetime::Timestamp>,
) -> serde_json::Value {
    let id = job.pid;
    let counters = Counters {
        total: job.rows_total,
        created: job.rows_created,
        updated: job.rows_updated,
        unchanged: job.rows_unchanged,
        queued_for_review: job.rows_queued_for_review,
        failed: job.rows_failed,
    };
    serde_json::json!({
        "job_id": id,
        "kind": job.kind,
        "status": job.status,
        "format": job.format,
        "counts": counters,
        "reconciles": counters.reconciles(),
        "rows_omitted": job.rows_omitted,
        "errors_url": (job.rows_failed > 0 && job.error_artifact.is_some())
            .then(|| format!("/api/plans/bulk-jobs/{id}/errors")),
        "review_url": (job.rows_queued_for_review > 0)
            .then(|| format!("/api/plans/review-queue?job={id}")),
        "download_url": (job.kind == "export" && job.result_artifact.is_some()
            && matches!(job.status.as_str(), "completed" | "completed_with_errors"))
            .then(|| format!("/api/plans/export/{id}/download")),
        "expires_at": artifact_expiry,
        "failure_reason": job.failure_reason,
        "progress": job.progress,
        "cancel_requested": job.cancel_requested_at.is_some(),
        "cancelled": job.status == "cancelled",
        "note": (job.status == "cancelled").then(|| format!(
            "cancelled: {} row(s) were processed and kept, {} were not reached",
            job.rows_total, job.rows_omitted)),
        "started_at": job.started_at,
        "finished_at": job.finished_at,
    })
}

/// Renders a job as an HTTP JSON response, looking up the expiry of its result (or else source) artifact for the view.
async fn job_response(ctx: &AppContext, job: &bulk_jobs::Model) -> Result<Response> {
    let expiry = match job.result_artifact.or(job.source_artifact) {
        // Only the expiry is read.
        Some(a) => sqlx::query_scalar::<_, Option<crate::datetime::OffsetDateTime>>(
            "SELECT expires_at FROM artifacts WHERE pid = $1 LIMIT 1",
        )
        .bind(a)
        .fetch_optional(crate::db::pool(ctx))
        .await?
        .flatten()
        .map(|e| e.to_utc()),
        None => None,
    };
    format::json(job_view(job, expiry))
}

/// The `202 Accepted` response returned when a job is queued, carrying the job id and its status.
fn accepted(job: &bulk_jobs::Model) -> Response {
    (
        StatusCode::ACCEPTED,
        axum::Json(serde_json::json!({ "job_id": job.pid, "status": job.status })),
    )
        .into_response()
}

/// Hands the job to the background [`BulkWorker`]; the worker re-reads the job by pid, so only the pid travels. Once
/// the queue has it, `dispatched_at` records so; a job whose hand-off failed keeps none and is handed over again by
/// a keyed replay or the sweep (AU-93).
async fn queue_job(ctx: &AppContext, job: &bulk_jobs::Model) -> Result<()> {
    BulkWorker::perform_later(ctx, BulkWorkerArgs { job_pid: job.pid }).await?;
    sqlx::query("UPDATE bulk_jobs SET dispatched_at = $1 WHERE pid = $2")
        .bind(stamp())
        .bind(job.pid)
        .execute(crate::db::pool(ctx))
        .await?;
    Ok(())
}

// ───────────────────────────── import ─────────────────────────────

/// `POST /api/plans/import` query. A name it does not have is refused (`400`): an unread `dry_run` would write
/// what its sender meant only to rehearse (AU-260).
#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct ImportParams {
    /// `jsonl` (default) or `csv`.
    #[serde(default)]
    format: Option<String>,
    /// What a keyless row that looks like a duplicate does: `review`
    /// (default; held for a human) or `create` (no duplicate detection).
    #[serde(default)]
    on_keyless: Option<String>,
}

/// The answer to an import that repeats an `Idempotency-Key`: the original job, handed to the queue again if its
/// first hand-off failed (AU-93). `None` when no import has used the key.
async fn replay_of(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
    key: &str,
) -> Result<Option<Response>> {
    let Some(existing) = sqlx::query_as::<_, bulk_jobs::Model>(
        "SELECT * FROM bulk_jobs WHERE entity = $1 AND kind = 'import' AND idempotency_key = $2 LIMIT 1",
    )
    .bind(ENTITY)
    .bind(key)
    .fetch_optional(crate::db::pool(ctx))
    .await?
    else {
        return Ok(None);
    };
    visible(&existing, caller)?;
    let existing = if existing.status == "queued" && existing.dispatched_at.is_none() {
        queue_job(ctx, &existing).await?;
        find_job(ctx, &existing.pid.to_string(), None)
            .await
            .unwrap_or(existing)
    } else {
        existing
    };
    Ok(Some(
        (
            StatusCode::OK,
            axum::Json(serde_json::json!({ "job_id": existing.pid, "status": existing.status, "replayed": true })),
        )
            .into_response(),
    ))
}

/// The plans hidden from whoever asks for an import, to travel with the job: it runs after the request, with no
/// token to ask. A lookup that failed, in whole or in part, would record too little or every private plan as hidden
/// and run the job on that, so it is a `503` instead (AU-86).
async fn hidden_for_job(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
) -> std::result::Result<serde_json::Value, Response> {
    match super::plan_access::HiddenScope::of(ctx, caller).await {
        Ok(scope) if !super::plan_access::lookup_failed() => {
            Ok(serde_json::json!(scope.plan_pids()))
        }
        outcome => {
            if let Err(error) = outcome {
                tracing::error!(%error, "visibility lookup failed; the import was not queued");
            }
            Err(super::problem(
                axum::http::StatusCode::SERVICE_UNAVAILABLE,
                "unavailable",
                "could not check who may see this; try again",
            )
            .into_response())
        }
    }
}

/// `POST /api/plans/import` — queue an import of the request body.
#[debug_handler]
async fn import(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    headers: HeaderMap,
    Query(p): Query<ImportParams>,
    body: Bytes,
) -> Result<Response> {
    let format = p.format.as_deref().unwrap_or("jsonl");
    if !["jsonl", "csv"].contains(&format) {
        return Err(unprocessable("format must be jsonl or csv"));
    }
    let on_keyless = p.on_keyless.as_deref().unwrap_or("review");
    if !["review", "create"].contains(&on_keyless) {
        return Err(unprocessable("on_keyless must be review or create"));
    }
    if body.is_empty() {
        return Err(unprocessable("the import body is empty"));
    }
    if body.len() > import_max() {
        return Err(unprocessable(&format!(
            "the import is over the {} byte limit",
            import_max()
        )));
    }
    let key = headers
        .get("idempotency-key")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|k| !k.is_empty())
        .map(|k| k.chars().take(200).collect::<String>());
    if let Some(k) = &key
        && let Some(replayed) = replay_of(&ctx, &caller, k).await?
    {
        return Ok(replayed);
    }
    let ctype = if format == "csv" {
        "text/csv"
    } else {
        "application/x-ndjson"
    };
    // Before the file or the job is stored, as an export does (AU-86).
    let hidden = match hidden_for_job(&ctx, &caller).await {
        Ok(hidden) => hidden,
        Err(refusal) => return Ok(refusal),
    };
    // Which plans the caller reads in full, by the stage the read decision turns on. A stage not listed (one first used
    // after this request, too) counts as redacted, so the stored lead is kept. Read before the file is stored too, so a
    // failure here leaves no file without a job.
    let stages: Vec<Option<String>> =
        sqlx::query_scalar("SELECT DISTINCT stage FROM plans WHERE deleted_at IS NULL")
            .fetch_all(crate::db::pool(&ctx))
            .await?;
    let source = store_artifact(
        &ctx,
        "bulk_source",
        "import-source",
        ctype,
        body.to_vec(),
        caller.actor(),
    )
    .await?;
    let unmasked: Vec<Option<String>> = stages
        .into_iter()
        .filter(|stage| !super::plans::shown_masked(&caller, stage.as_deref()))
        .collect();
    // The job row and the audit row of its request are one change.
    let mut tx = crate::db::begin(&ctx).await?;
    let job = new_job(
        &mut tx,
        "import",
        format,
        key,
        caller.actor(),
        serde_json::json!({ "on_keyless": on_keyless, "hidden_plans": hidden, "unmasked_stages": unmasked }),
        Some(source.pid),
    )
    .await?;
    AuditModel::record_on(
        tx.conn(),
        job.pid,
        "bulk_import_requested",
        caller.actor(),
        None,
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    queue_job(&ctx, &job).await?;
    // Re-read: in the foreground profile the job has already run.
    let fresh = find_job(&ctx, &job.pid.to_string(), None)
        .await
        .unwrap_or(job);
    Ok(accepted(&fresh))
}

/// Inserts a new `queued` job row with all counters zero and no timing or failure data. On a [`crate::db::Session`],
/// so a caller may use a transaction.
async fn new_job(
    db: &mut impl crate::db::Session,
    kind: &str,
    format: &str,
    key: Option<String>,
    actor: Option<&str>,
    params: serde_json::Value,
    source: Option<Uuid>,
) -> Result<bulk_jobs::Model> {
    // The columns the insert set before SQ-1, no more.
    Ok(sqlx::query_as(
        "INSERT INTO bulk_jobs
             (pid, entity, kind, status, format, idempotency_key, requested_by, params, rows_total, rows_created,
              rows_updated, rows_unchanged, rows_queued_for_review, rows_failed, rows_omitted, source_artifact,
              result_artifact, error_artifact, started_at, finished_at, failure_reason, progress, cancel_requested_at,
              cancelled_by)
         VALUES ($1, $2, $3, 'queued', $4, $5, $6, $7, 0, 0, 0, 0, 0, 0, 0, $8, NULL, NULL, NULL, NULL, NULL, 0, NULL,
                 NULL)
         RETURNING *",
    )
    .bind(Uuid::new_v4())
    .bind(ENTITY)
    .bind(kind)
    .bind(format)
    .bind(key)
    .bind(actor)
    .bind(params)
    .bind(source)
    .fetch_one(db.ex())
    .await?)
}

// ───────────────────────────── export ─────────────────────────────

/// `POST /api/plans/export` body.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct ExportBody {
    #[serde(default)]
    /// Output format, `csv` or `jsonl`; absent means the endpoint default.
    format: Option<String>,
    /// `masked` (default) or `full`.
    #[serde(default)]
    masking_profile: Option<String>,
    #[serde(default)]
    /// Whether soft-deleted plans are included; needs the destructive right.
    include_soft_deleted: bool,
    #[serde(default)]
    /// Optional plan kind filter.
    kind: Option<String>,
    #[serde(default)]
    /// Optional case-insensitive name substring filter.
    name_like: Option<String>,
}

/// `POST /api/plans/export` — queue an export of the plans the caller may read.
#[debug_handler]
async fn export(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Json(b): Json<ExportBody>,
) -> Result<Response> {
    let format = b.format.as_deref().unwrap_or("jsonl");
    if !["jsonl", "csv"].contains(&format) {
        return Err(unprocessable("format must be jsonl or csv"));
    }
    let profile = b.masking_profile.as_deref().unwrap_or("masked");
    if !["masked", "full"].contains(&profile) {
        return Err(unprocessable("masking_profile must be masked or full"));
    }
    // People references are personal data: `full` and soft-deleted rows are
    // gated behind the destructive right.
    if (profile == "full" || b.include_soft_deleted) && !destructive_ok(&caller) {
        return Err(forbidden(
            "a full (unmasked) or soft-deleted export needs the destructive right",
        ));
    }
    // SQL from literals; every filter value is bound.
    let mut q = sqlx::QueryBuilder::<sqlx::Postgres>::new("SELECT * FROM plans WHERE TRUE");
    if !b.include_soft_deleted {
        q.push(" AND deleted_at IS NULL");
    }
    if let Some(kind) = b.kind.as_deref().filter(|k| !k.trim().is_empty()) {
        q.push(" AND kind = ").push_bind(kind);
    }
    if let Some(like) = b.name_like.as_deref().filter(|n| !n.trim().is_empty()) {
        // A case-insensitive substring match; `%` and `_` in the filter keep their `LIKE` meaning, as before.
        let pattern = format!("%{}%", like.trim().to_lowercase());
        q.push(" AND LOWER(name) LIKE ").push_bind(pattern);
    }
    q.push(" ORDER BY id LIMIT ")
        .push_bind(i64::try_from(MAX_EXPORT_ROWS + 1).unwrap_or(i64::MAX));
    let candidates: Vec<plans::Model> = q.build_query_as().fetch_all(crate::db::pool(&ctx)).await?;
    if candidates.len() as u64 > MAX_EXPORT_ROWS {
        return Err(unprocessable(&format!(
            "an export carries at most {MAX_EXPORT_ROWS} plans; narrow the filter"
        )));
    }
    let live: Vec<Uuid> = candidates
        .iter()
        .filter(|p| p.deleted_at.is_none())
        .map(|p| p.pid)
        .collect();
    let readable = readable_plans(&ctx, &caller, &live).await;
    // A failed lookup would queue an export of nothing: refuse before the job exists (AU-83).
    if super::plan_access::lookup_failed() {
        return Ok(super::problem(
            axum::http::StatusCode::SERVICE_UNAVAILABLE,
            "unavailable",
            "could not check who may see this; try again",
        )
        .into_response());
    }
    // A soft-deleted plan is only reachable with the destructive right, which
    // was required above; a live one must be readable by this caller.
    let pids: Vec<Uuid> = candidates
        .iter()
        .filter(|p| p.deleted_at.is_some() || readable.contains(&p.pid))
        .map(|p| p.pid)
        .collect();
    let omitted = candidates.len() - pids.len();
    let job = new_job(
        &mut crate::db::pool(&ctx),
        "export",
        format,
        None,
        caller.actor(),
        serde_json::json!({
            "masking_profile": profile,
            "include_soft_deleted": b.include_soft_deleted,
            "filter": { "kind": b.kind, "name_like": b.name_like },
            "pids": pids,
            "omitted": omitted,
        }),
        None,
    )
    .await?;
    queue_job(&ctx, &job).await?;
    let fresh = find_job(&ctx, &job.pid.to_string(), None)
        .await
        .unwrap_or(job);
    Ok(accepted(&fresh))
}

// ───────────────────────────── cancel ─────────────────────────────

/// `POST /api/plans/bulk-jobs/{id}/cancel` — ask a job to stop.
///
/// Cooperative: a **queued** job is cancelled at once (it never runs); a
/// **running** one is told to stop and ends `cancelled` after the row it is on,
/// keeping what it finished and counting what it did not reach. Cancelling a job
/// that has already finished (or already been cancelled) is a no-op, not an error.
/// Only the requester or an admin may cancel (anyone else gets the `404` an unknown
/// id would). Audited, once.
#[debug_handler]
async fn cancel_job(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(id): Path<String>,
) -> Result<Response> {
    let job = find_job(&ctx, &id, None).await?;
    visible(&job, &caller)?;
    let now = crate::datetime::Timestamp::now();
    let who = caller.actor().map(str::to_string);
    // Queued: cancel it before it starts. The claim in `run_job` needs `queued`, so
    // the two cannot both win.
    let mut tx = crate::db::begin(&ctx).await?;
    let queued = sqlx::query(
        "UPDATE bulk_jobs
         SET status = 'cancelled', cancelled_by = $1, cancel_requested_at = $2, finished_at = $2, updated_at = $2
         WHERE pid = $3 AND status = 'queued'",
    )
    .bind(&who)
    .bind(now)
    .bind(job.pid)
    .execute(tx.conn())
    .await?;
    let (changed, kind) = if queued.rows_affected() == 1 {
        // A job waiting to start again keeps the count of what its earlier run wrote (AU-88).
        settle_counts(tx.conn(), job.pid).await?;
        (true, "bulk_job_cancelled")
    } else {
        let running = sqlx::query(
            "UPDATE bulk_jobs
             SET cancel_requested_at = $1, cancelled_by = $2, updated_at = $1
             WHERE pid = $3 AND status = 'running' AND cancel_requested_at IS NULL",
        )
        .bind(now)
        .bind(&who)
        .bind(job.pid)
        .execute(tx.conn())
        .await?;
        (running.rows_affected() == 1, "bulk_job_cancel_requested")
    };
    if changed {
        AuditModel::record_on(
            tx.conn(),
            job.pid,
            kind,
            caller.actor(),
            Some(serde_json::json!({ "kind": job.kind })),
        )
        .await
        .map_err(super::audit_failed)?;
    }
    tx.commit().await?;
    let now_job = find_job(&ctx, &id, None).await?;
    format::json(serde_json::json!({
        "job_id": now_job.pid,
        "status": now_job.status,
        "cancel_requested": now_job.cancel_requested_at.is_some(),
        "changed": changed,
        "note": if changed { "asked to stop: a running job finishes the row it is on, keeps what it processed, and ends cancelled" }
                else { "nothing to cancel: the job has already finished, or was already asked to stop" },
    }))
}

// ───────────────────────────── status / download ─────────────────────────────

/// `GET /api/plans/import/{id}`.
#[debug_handler]
async fn import_status(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(id): Path<String>,
) -> Result<Response> {
    let job = find_job(&ctx, &id, Some("import")).await?;
    visible(&job, &caller)?;
    job_response(&ctx, &job).await
}

/// `GET /api/plans/export/{id}`.
#[debug_handler]
async fn export_status(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(id): Path<String>,
) -> Result<Response> {
    let job = find_job(&ctx, &id, Some("export")).await?;
    visible(&job, &caller)?;
    job_response(&ctx, &job).await
}

/// `GET /api/plans/export/{id}/download` — the export file.
#[debug_handler]
async fn export_download(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(id): Path<String>,
) -> Result<axum::response::Response> {
    let job = find_job(&ctx, &id, Some("export")).await?;
    visible(&job, &caller)?;
    let artifact = job.result_artifact.ok_or(Error::NotFound)?;
    let (row, bytes) = read_artifact(&ctx, artifact).await?;
    Ok((
        [
            (header::CONTENT_TYPE, row.content_type.clone()),
            (
                header::CONTENT_DISPOSITION,
                artifacts::content_disposition(&row.filename),
            ),
            (
                header::HeaderName::from_static("x-content-type-options"),
                "nosniff".to_string(),
            ),
            (header::CACHE_CONTROL, "private, no-store".to_string()),
        ],
        bytes,
    )
        .into_response())
}

/// `GET /api/plans/bulk-jobs` query.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct JobListParams {
    #[serde(default)]
    /// Filter by job kind (`import` or `export`); absent means both.
    kind: Option<String>,
    #[serde(default)]
    /// Filter by job status; absent means any status.
    status: Option<String>,
}

/// `GET /api/plans/bulk-jobs` — the caller's newest 200 jobs (an admin: the newest 200 of everyone's).
#[debug_handler]
async fn list_jobs(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Query(p): Query<JobListParams>,
) -> Result<Response> {
    let mut q =
        sqlx::QueryBuilder::<sqlx::Postgres>::new("SELECT * FROM bulk_jobs WHERE entity = ");
    q.push_bind(ENTITY);
    if let Some(k) = p.kind {
        q.push(" AND kind = ").push_bind(k);
    }
    if let Some(s) = p.status {
        q.push(" AND status = ").push_bind(s);
    }
    // Whose jobs is decided before the limit: filtered after it, a caller whose jobs are older than the newest 200
    // of everyone's saw none of them (AU-99). The check on each row below stays.
    if !is_admin(&caller) {
        match caller.actor() {
            Some(actor) => q.push(" AND requested_by = ").push_bind(actor.to_string()),
            None => q.push(" AND requested_by IS NULL"),
        };
    }
    q.push(" ORDER BY id DESC LIMIT ")
        .push_bind(super::one_more(JOBS_LISTED));
    let mut rows: Vec<bulk_jobs::Model> =
        q.build_query_as().fetch_all(crate::db::pool(&ctx)).await?;
    let truncated = super::cut(&mut rows, JOBS_LISTED);
    let mine: Vec<serde_json::Value> = rows
        .iter()
        .filter(|j| visible(j, &caller).is_ok())
        .map(|j| job_view(j, None))
        .collect();
    Ok(super::say_cut(format::json(mine)?, truncated))
}

/// `GET /api/plans/bulk-jobs/{id}/errors` query.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct ErrorsParams {
    #[serde(default)]
    /// Error report format, `csv` or `jsonl`; absent means the default (csv).
    format: Option<String>,
}

/// `GET /api/plans/bulk-jobs/{id}/errors?format=csv|jsonl` — the per-row error
/// report: `row_number, source_line, field, code, message`.
#[debug_handler]
async fn job_errors(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(id): Path<String>,
    Query(p): Query<ErrorsParams>,
) -> Result<axum::response::Response> {
    let job = find_job(&ctx, &id, None).await?;
    visible(&job, &caller)?;
    let artifact = job.error_artifact.ok_or(Error::NotFound)?;
    let (_, bytes) = read_artifact(&ctx, artifact).await?;
    let text = String::from_utf8_lossy(&bytes).to_string();
    let errors: Vec<RowError> = text
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .map(|v| row_error_of(&v))
        .collect();
    if p.format.as_deref() == Some("jsonl") {
        return Ok((
            [(header::CONTENT_TYPE, "application/x-ndjson".to_string())],
            bulk::errors_jsonl(&errors),
        )
            .into_response());
    }
    Ok((
        [(header::CONTENT_TYPE, "text/csv".to_string())],
        bulk::errors_csv(&errors),
    )
        .into_response())
}

/// Reads one stored error record (a line of the error report, or an entry of `bulk_job_rows.row_errors`).
fn row_error_of(v: &serde_json::Value) -> RowError {
    RowError {
        row_number: usize::try_from(v["row_number"].as_u64().unwrap_or(0)).unwrap_or(0),
        source_line: usize::try_from(v["source_line"].as_u64().unwrap_or(0)).unwrap_or(0),
        field: v["field"].as_str().unwrap_or_default().to_string(),
        code: code_of(v["code"].as_str().unwrap_or_default()),
        message: v["message"].as_str().unwrap_or_default().to_string(),
    }
}

/// Map a stored error code back to its `'static` form.
fn code_of(s: &str) -> &'static str {
    const CODES: &[&str] = &[
        "decode",
        "validation",
        "cycle",
        "unknown_pid",
        "search_unavailable",
        "unmapped_field",
        "conflict",
        "not_found",
        "moved",
        "internal",
    ];
    CODES
        .iter()
        .find(|c| **c == s)
        .copied()
        .unwrap_or("internal")
}

// ───────────────────────────── review queue ─────────────────────────────

/// `GET /api/plans/review-queue` query.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct QueueParams {
    #[serde(default)]
    /// Filter by review-item status; absent means the default open items.
    status: Option<String>,
    #[serde(default)]
    /// Restrict to items produced by this job; absent means all jobs.
    job: Option<Uuid>,
}

/// `GET /api/plans/review-queue` — rows held for a decision.
#[debug_handler]
async fn list_queue(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Query(p): Query<QueueParams>,
) -> Result<Response> {
    let scope = super::plan_access::HiddenScope::of(&ctx, &caller).await?;
    let mut q = sqlx::QueryBuilder::<sqlx::Postgres>::new(
        "SELECT * FROM review_queue_items WHERE status = ",
    );
    q.push_bind(p.status.as_deref().unwrap_or("pending"));
    if let Some(job) = p.job {
        q.push(" AND job_pid = ").push_bind(job);
    }
    q.push(" ORDER BY id LIMIT ")
        .push_bind(super::one_more(QUEUE_LISTED));
    let mut rows: Vec<review_queue_items::Model> =
        q.build_query_as().fetch_all(crate::db::pool(&ctx)).await?;
    let truncated = super::cut(&mut rows, QUEUE_LISTED);
    let held: Vec<_> = rows
        .into_iter()
        .map(|row| without_hidden(row, &scope))
        .collect();
    Ok(super::say_cut(format::json(held)?, truncated))
}

/// A held row with the matches the reader may not see taken out: they name plans.
fn without_hidden(
    mut row: review_queue_items::Model,
    scope: &super::plan_access::HiddenScope,
) -> review_queue_items::Model {
    if let Some(matches) = row.matches.as_array_mut() {
        matches.retain(|m| {
            m["pid"]
                .as_str()
                .and_then(|s| Uuid::parse_str(s).ok())
                .is_none_or(|pid| !scope.plan(&pid))
        });
    }
    let parent = row.candidate["parent_ref"]
        .as_str()
        .and_then(|s| Uuid::parse_str(s.trim()).ok());
    if parent.is_some_and(|p| scope.plan(&p)) {
        row.candidate["parent_ref"] = serde_json::Value::Null;
    }
    row
}

/// Fetches a review-queue item by public id, `NotFound` when unknown.
async fn find_item(ctx: &AppContext, pid: &str) -> Result<review_queue_items::Model> {
    let pid = super::parse_pid(pid)?;
    sqlx::query_as("SELECT * FROM review_queue_items WHERE pid = $1 LIMIT 1")
        .bind(pid)
        .fetch_optional(crate::db::pool(ctx))
        .await?
        .ok_or(Error::NotFound)
}

/// Locks a review-queue item for the rest of the transaction; `409` once it is decided.
async fn lock_pending(tx: &mut crate::db::Tx, id: i64) -> Result<review_queue_items::Model> {
    let item: review_queue_items::Model =
        sqlx::query_as("SELECT * FROM review_queue_items WHERE id = $1 FOR UPDATE")
            .bind(id)
            .fetch_optional(tx.conn())
            .await?
            .ok_or(Error::NotFound)?;
    if item.status != "pending" {
        return Err(super::conflict(&format!(
            "the item is already {}",
            item.status
        )));
    }
    Ok(item)
}

/// `POST /api/plans/review-queue/{pid}/confirm` — it is a new plan after all:
/// create it, in the transaction that marks the row (AU-110). (Merging into a match is not implemented; reject and use
/// `POST /api/plans/merge`.)
#[debug_handler]
async fn confirm_item(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
) -> Result<Response> {
    let item = find_item(&ctx, &pid).await?;
    if item.status != "pending" {
        return Err(Error::CustomError(
            StatusCode::CONFLICT,
            ErrorDetail::new("conflict", format!("the item is already {}", item.status)),
        ));
    }
    let plan: project_portfolio_management_matcher::Plan =
        serde_json::from_value(item.candidate.clone())
            .map_err(|_| unprocessable("the held candidate is no longer a valid plan"))?;
    super::plans::validate(&plan)?;
    super::plans::require_visible_parent(&ctx, &caller, &plan, None).await?;
    let scope = super::plan_access::HiddenScope::of(&ctx, &caller).await?;
    // A second confirmation waits here, and finds the row decided.
    let mut tx = crate::db::begin(&ctx).await?;
    let item = lock_pending(&mut tx, item.id).await?;
    // Looked for again under the lock imports make plans under: a plan may have been given one of the row's keys since
    // the row was held, by another item of the same row for one, and a second plan must not get it (AU-262).
    super::advisory_lock_on(&mut tx, "plan-import", "all").await?;
    for key in bulk::keys_of(None, &plan) {
        if find_by_key(&mut tx, &key).await?.is_some() {
            return Err(super::conflict(
                "a plan has one of this row's keys now; reject the item",
            ));
        }
    }
    let model = streaming::create_in_tx(&mut tx, &plan, caller.actor()).await?;
    let row: review_queue_items::Model = sqlx::query_as(
        "UPDATE review_queue_items
         SET status = 'confirmed', resolved_by = $1, resolved_at = $2, resolution_pid = $3
         WHERE id = $4
         RETURNING *",
    )
    .bind(caller.actor())
    .bind(stamp())
    .bind(model.pid)
    .bind(item.id)
    .fetch_one(tx.conn())
    .await?;
    tx.commit().await?;
    streaming::after_create_commit(&model, &plan, caller.actor()).await;
    format::json(without_hidden(row, &scope))
}

/// `POST /api/plans/review-queue/{pid}/reject` — it is a duplicate: discard
/// the candidate (nothing was created).
#[debug_handler]
async fn reject_item(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
) -> Result<Response> {
    let item = find_item(&ctx, &pid).await?;
    let scope = super::plan_access::HiddenScope::of(&ctx, &caller).await?;
    let mut tx = crate::db::begin(&ctx).await?;
    let item = lock_pending(&mut tx, item.id).await?;
    let row: review_queue_items::Model = sqlx::query_as(
        "UPDATE review_queue_items SET status = 'rejected', resolved_by = $1, resolved_at = $2 WHERE id = $3
         RETURNING *",
    )
    .bind(caller.actor())
    .bind(stamp())
    .bind(item.id)
    .fetch_one(tx.conn())
    .await?;
    // Where the row came from; what it held stays in the queue.
    AuditModel::record_on(
        tx.conn(),
        row.pid,
        "import_row_rejected",
        caller.actor(),
        Some(serde_json::json!({ "job_pid": row.job_pid, "source_line": row.source_line })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(without_hidden(row, &scope))
}

// ───────────────────────────── sweep ─────────────────────────────

/// `POST /api/plans/bulk-jobs/sweep` — delete expired artifact files (the rows
/// stay as tombstones) and re-queue `running` jobs abandoned past the lease.
/// Admin only.
#[debug_handler]
async fn sweep(State(ctx): State<AppContext>, AuthUser(claims): AuthUser) -> Result<Response> {
    if !claims
        .attrs
        .get("access")
        .is_some_and(|v| v.iter().any(|a| a == "admin"))
    {
        return Err(forbidden("the sweep needs the admin attribute"));
    }
    format::json(run_sweep(&ctx).await?)
}

/// The sweep itself, shared with any scheduler.
///
/// # Errors
///
/// Propagates database errors.
pub async fn run_sweep(ctx: &AppContext) -> Result<serde_json::Value> {
    let now = crate::datetime::Timestamp::now();
    // Unordered, as before.
    let mut expired: Vec<artifact_rows::Model> = sqlx::query_as(
        "SELECT * FROM artifacts WHERE expires_at < $1 AND storage_key IS NOT NULL LIMIT $2",
    )
    .bind(now)
    .bind(super::one_more(ARTIFACTS_SWEPT))
    .fetch_all(crate::db::pool(ctx))
    .await?;
    let capped = super::cut(&mut expired, ARTIFACTS_SWEPT);
    let mut deleted = 0usize;
    let mut kept = 0usize;
    for a in expired {
        if let Some(key) = a.storage_key.clone() {
            // The key is the only way back to the file: it is cleared once the file is gone (a file already absent
            // counts), and kept when the removal failed, so the next sweep tries again (AU-94).
            let removed = tokio::task::spawn_blocking(move || Store::from_env().remove(&key)).await;
            if !matches!(removed, Ok(Ok(()))) {
                tracing::error!(artifact = %a.pid, "an expired artifact's file could not be removed; kept for the next sweep");
                kept += 1;
                continue;
            }
        }
        // By id, as the update of the row read above was before SQ-1; no row back is an error, as it was.
        sqlx::query_scalar::<_, i64>(
            "UPDATE artifacts SET storage_key = NULL WHERE id = $1 RETURNING id",
        )
        .bind(a.id)
        .fetch_one(crate::db::pool(ctx))
        .await?;
        deleted += 1;
    }
    let lease_cutoff = now
        .checked_sub_signed(crate::datetime::Duration::seconds(LEASE_SECS))
        .ok_or_else(|| Error::string("the lease cutoff is outside the range of dates"))?;
    // One conditional statement reclaims every expired lease and drops its token, so a heartbeat that lands between
    // a read and a write cannot be overwritten, and the old worker can write the job no more (AU-90).
    let stale: Vec<bulk_jobs::Model> = sqlx::query_as(
        "UPDATE bulk_jobs SET status = 'queued', claim_token = NULL, updated_at = $1
         WHERE status = 'running' AND updated_at < $2
         RETURNING *",
    )
    .bind(crate::datetime::OffsetDateTime::from(now))
    .bind(lease_cutoff)
    .fetch_all(crate::db::pool(ctx))
    .await?;
    let mut requeued = 0usize;
    for j in stale {
        queue_job(ctx, &j).await?;
        requeued += 1;
    }
    // A queued job whose hand-off failed, or that has waited past the lease, is handed over again (AU-93).
    let owed: Vec<bulk_jobs::Model> = sqlx::query_as(
        "SELECT * FROM bulk_jobs WHERE status = 'queued' AND (dispatched_at IS NULL OR updated_at < $1) ORDER BY id",
    )
    .bind(lease_cutoff)
    .fetch_all(crate::db::pool(ctx))
    .await?;
    let mut redispatched = 0usize;
    for j in owed {
        queue_job(ctx, &j).await?;
        redispatched += 1;
    }
    // A finished job's counts and error report were taken from its row records, which are then kept as long as its
    // files are and no longer (AU-88).
    let rows_cutoff = now
        .checked_sub_signed(ttl())
        .ok_or_else(|| Error::string("the retention cutoff is outside the range of dates"))?;
    let job_rows_deleted = sqlx::query(
        "DELETE FROM bulk_job_rows r USING bulk_jobs j
         WHERE j.pid = r.job_pid AND j.status NOT IN ('queued', 'running') AND j.finished_at < $1",
    )
    .bind(rows_cutoff)
    .execute(crate::db::pool(ctx))
    .await?
    .rows_affected();
    Ok(serde_json::json!({
        "artifacts_deleted": deleted,
        "artifacts_kept": kept,
        "artifacts_capped": capped,
        "jobs_requeued": requeued,
        "jobs_redispatched": redispatched,
        "job_rows_deleted": job_rows_deleted,
    }))
}

// ───────────────────────────── the worker's work ─────────────────────────────

/// Run one queued job to its terminal state. Idempotent: a job that is not
/// `queued` (already claimed, or finished) is left alone.
///
/// # Errors
///
/// Propagates database errors; a job-level failure is recorded on the job
/// (`failed` + `failure_reason`) rather than returned.
pub async fn run_job(ctx: &AppContext, job_pid: Uuid) -> Result<()> {
    let now = crate::datetime::Timestamp::now();
    // The claim writes a fresh token; every later write of this run needs it (AU-90).
    let claimed = sqlx::query(
        "UPDATE bulk_jobs SET status = 'running', started_at = $1, updated_at = $1, claim_token = $3
         WHERE pid = $2 AND status = 'queued'",
    )
    .bind(now)
    .bind(job_pid)
    .bind(Uuid::new_v4())
    .execute(crate::db::pool(ctx))
    .await?;
    if claimed.rows_affected() != 1 {
        return Ok(()); // someone else holds it, or it is done
    }
    let job = find_job(ctx, &job_pid.to_string(), None).await?;
    let outcome = if job.kind == "import" {
        run_import(ctx, &job).await
    } else {
        run_export(ctx, &job).await
    };
    if let Err(JobErr(reason)) = outcome {
        // Only while this run still holds the lease: a job the sweep handed to another worker is that worker's to end.
        // A failed import still counts the rows it wrote before it failed, in the same transaction (AU-88).
        let mut tx = crate::db::begin(ctx).await?;
        let failed = sqlx::query(
            "UPDATE bulk_jobs SET status = 'failed', failure_reason = $1, finished_at = $2, updated_at = $3,
                 result_artifact = NULL
             WHERE id = $4 AND status = 'running' AND claim_token = $5",
        )
        .bind(reason)
        .bind(stamp())
        .bind(stamp())
        .bind(job.id)
        .bind(job.claim_token)
        .execute(tx.conn())
        .await?
        .rows_affected();
        if failed == 1 {
            settle_counts(tx.conn(), job.pid).await?;
        }
        tx.commit().await?;
    }
    Ok(())
}

/// Builds a per-row error record tied to the decoded row's number and source line, with a stable machine `code` and a human message.
fn row_error(d: &Decoded, field: &str, code: &'static str, message: String) -> RowError {
    RowError {
        row_number: d.row_number,
        source_line: d.source_line,
        field: field.to_string(),
        code,
        message,
    }
}

/// Extracts a human-readable message from an error, preferring the custom error detail, then its code.
fn text_of(e: &Error) -> String {
    match e {
        Error::CustomError(_, d) => d
            .detail
            .clone()
            .or_else(|| d.code.clone())
            .unwrap_or_default(),
        other => other.to_string(),
    }
}

/// The live plan with an identifier (`$1`, a JSON array of one), the oldest of several. All are found first and then
/// sorted: with the limit in the same step PostgreSQL expects many, and reads the plans in order of `id` until one fits
/// rather than use `plans_identifiers` (AU-136).
pub const BY_IDENTIFIER: &str = "WITH found AS MATERIALIZED (\
     SELECT * FROM plans WHERE deleted_at IS NULL AND (data->'identifiers') @> $1::jsonb) \
     SELECT * FROM found ORDER BY id LIMIT 1";

/// The live plan of an owner (`$1`) with a code (`$2`), the oldest of several.
pub const BY_OWNER_AND_CODE: &str = "SELECT * FROM plans WHERE deleted_at IS NULL \
     AND data->>'owner_org_id' = $1 AND data->>'code' = $2 ORDER BY id LIMIT 1";

/// The live plans of the very same name (`$1`) but some (`$2`), the newest first, at most `$3`.
pub const BY_NAME: &str = "SELECT * FROM plans WHERE deleted_at IS NULL \
     AND name = $1 AND pid <> ALL($2) ORDER BY id DESC LIMIT $3";

/// Finds the live (not soft-deleted) plan matching one import key: by pid, by an identifier scheme/value pair, or by owner organisation and code. The raw SQL binds every imported value as a parameter and orders by id so a duplicate key resolves deterministically.
async fn find_by_key(db: &mut impl crate::db::Session, key: &Key) -> Result<Option<PlanModel>> {
    // Bound parameters in a plain statement: no SQL is built from the imported values.
    let row = match key {
        Key::Pid(p) => {
            sqlx::query_as("SELECT * FROM plans WHERE deleted_at IS NULL AND pid = $1 LIMIT 1")
                .bind(*p)
                .fetch_optional(db.ex())
                .await?
        }
        Key::Identifier { scheme, value } => {
            let probe = serde_json::json!([{ "scheme": scheme, "value": value }]).to_string();
            sqlx::query_as(BY_IDENTIFIER)
                .bind(probe)
                .fetch_optional(db.ex())
                .await?
        }
        Key::OwnerCode { owner, code } => {
            sqlx::query_as(BY_OWNER_AND_CODE)
                .bind(owner)
                .bind(code)
                .fetch_optional(db.ex())
                .await?
        }
    };
    Ok(row)
}

/// What happened to one imported row; mirrors the job counters.
enum RowOutcome {
    /// A new plan was created.
    Created,
    /// An existing plan was changed.
    Updated,
    /// The row matched a plan and carried no change.
    Unchanged,
    /// The row was ambiguous or keyless and was held in the review queue instead of being written.
    Queued,
    /// The row failed; its error records say why.
    Failed,
}

impl RowOutcome {
    /// The value stored in `bulk_job_rows.outcome`.
    const fn as_str(&self) -> &'static str {
        match self {
            Self::Created => "created",
            Self::Updated => "updated",
            Self::Unchanged => "unchanged",
            Self::Queued => "queued_for_review",
            Self::Failed => "failed",
        }
    }
}

/// Records what the job did with one source row (AU-88), only while `run` still holds the job's lease. On a
/// transaction, the record commits with the row's own writes or not at all, so a job that starts again neither
/// repeats a recorded row nor skips an unwritten one. The job row is locked `FOR SHARE` until that transaction
/// ends, so the sweep reclaims the job only after the row it is on has committed, and the next worker reads that
/// row as recorded. Whether this call recorded it: `false` when the lease is gone or the row already has a record
/// ([`lease_held`] tells which).
async fn record_row<'e, E: sqlx::Executor<'e, Database = sqlx::Postgres>>(
    db: E,
    run: &ImportRun<'_>,
    d: &Decoded,
    outcome: &RowOutcome,
    plan_pid: Option<Uuid>,
    errors: &[RowError],
) -> std::result::Result<bool, sqlx::Error> {
    let recorded = sqlx::query(
        "INSERT INTO bulk_job_rows (job_pid, row_number, outcome, plan_pid, row_errors)
         SELECT j.pid, $2, $3, $4, $5 FROM bulk_jobs j
         WHERE j.pid = $1 AND j.status = 'running' AND j.claim_token = $6
         FOR SHARE OF j
         ON CONFLICT (job_pid, row_number) DO NOTHING",
    )
    .bind(run.job_pid)
    .bind(i32::try_from(d.row_number).unwrap_or(i32::MAX))
    .bind(outcome.as_str())
    .bind(plan_pid)
    .bind(serde_json::json!(errors))
    .bind(run.claim_token)
    .execute(db)
    .await?;
    Ok(recorded.rows_affected() == 1)
}

/// Whether `run` still holds the job's lease.
async fn lease_held<'e, E: sqlx::Executor<'e, Database = sqlx::Postgres>>(
    db: E,
    run: &ImportRun<'_>,
) -> std::result::Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM bulk_jobs WHERE pid = $1 AND status = 'running' AND claim_token = $2)",
    )
    .bind(run.job_pid)
    .bind(run.claim_token)
    .fetch_one(db)
    .await
}

/// [`record_row`] in the transaction of a row's own writes. A row that takes no record must not commit: the lease
/// is gone ([`RowErr::Lost`]), or the row is already recorded ([`RowErr::Recorded`]).
async fn record_written(
    tx: &mut crate::db::Tx,
    run: &ImportRun<'_>,
    d: &Decoded,
    outcome: &RowOutcome,
    plan_pid: Option<Uuid>,
) -> std::result::Result<(), RowErr> {
    if record_row(tx.conn(), run, d, outcome, plan_pid, &[]).await? {
        Ok(())
    } else if lease_held(tx.conn(), run).await? {
        Err(RowErr::Recorded)
    } else {
        Err(RowErr::Lost)
    }
}

/// [`record_row`] for a row that wrote nothing (unchanged, or failed), outside any transaction. Whether the job is
/// still this worker's: a row already recorded keeps its record, and only a lost lease is `false`.
async fn record_alone(
    ctx: &AppContext,
    run: &ImportRun<'_>,
    d: &Decoded,
    outcome: &RowOutcome,
    plan_pid: Option<Uuid>,
    errors: &[RowError],
) -> std::result::Result<bool, sqlx::Error> {
    Ok(
        record_row(crate::db::pool(ctx), run, d, outcome, plan_pid, errors).await?
            || lease_held(crate::db::pool(ctx), run).await?,
    )
}

/// The field of a row that names no plan the job may touch: a pid that names nothing, or anything in `hidden`.
fn unknown_field(
    plan: &project_portfolio_management_matcher::Plan,
    existing: Option<&PlanModel>,
    keys: &[Key],
    hidden: &std::collections::HashSet<Uuid>,
) -> Option<&'static str> {
    let parent = plan
        .parent_ref
        .as_deref()
        .and_then(|s| Uuid::parse_str(s.trim()).ok());
    if parent.is_some_and(|p| hidden.contains(&p)) {
        return Some("parent_ref");
    }
    let hits_hidden = existing.is_some_and(|m| hidden.contains(&m.pid));
    (hits_hidden || (existing.is_none() && matches!(keys.first(), Some(Key::Pid(_)))))
        .then_some("pid")
}

/// The plans hidden from whoever asked for this import, as recorded with the job.
fn hidden_of(job: &bulk_jobs::Model) -> std::collections::HashSet<Uuid> {
    job.params["hidden_plans"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().and_then(|s| Uuid::parse_str(s).ok()))
        .collect()
}

/// How many plan documents [`NearKeys::top_up`] reads with one statement.
const NEAR_KEYS_BATCH: i64 = 500;

/// The identifier and code keys of the live plans as the matcher compares them (AU-262), which no index holds: read
/// once by a job, then topped up with the plans made since.
#[derive(Default)]
struct NearKeys {
    /// The highest plan `id` read.
    read_to: i64,
    /// The plans that had each key when it was read.
    plans: std::collections::HashMap<Key, Vec<Uuid>>,
}

impl NearKeys {
    /// Notes the keys `plan` is known by.
    fn add(&mut self, pid: Uuid, plan: &project_portfolio_management_matcher::Plan) {
        for key in bulk::compared_keys(plan) {
            self.plans.entry(key).or_default().push(pid);
        }
    }

    /// Reads the plans made since the last call, [`NEAR_KEYS_BATCH`] documents at a time.
    async fn top_up(&mut self, tx: &mut crate::db::Tx) -> std::result::Result<(), sqlx::Error> {
        loop {
            let rows: Vec<(i64, Uuid, serde_json::Value)> = sqlx::query_as(
                "SELECT id, pid, data FROM plans WHERE deleted_at IS NULL AND id > $1 ORDER BY id LIMIT $2",
            )
            .bind(self.read_to)
            .bind(NEAR_KEYS_BATCH)
            .fetch_all(tx.conn())
            .await?;
            if rows.is_empty() {
                return Ok(());
            }
            for (id, pid, data) in rows {
                self.read_to = id;
                if let Ok(plan) = serde_json::from_value(data) {
                    self.add(pid, &plan);
                }
            }
        }
    }
}

/// The visible plans a keyed row, which found none by its keys as written, shares a key with as the matcher compares
/// them (AU-262).
async fn near_key_hits(
    tx: &mut crate::db::Tx,
    plan: &project_portfolio_management_matcher::Plan,
    run: &ImportRun<'_>,
) -> std::result::Result<Vec<serde_json::Value>, RowErr> {
    let mut near = run.near.lock().await;
    near.top_up(tx).await?;
    let pids: Vec<Uuid> = bulk::compared_keys(plan)
        .iter()
        .filter_map(|key| near.plans.get(key))
        .flatten()
        .copied()
        .filter(|pid| !run.hidden.contains(pid))
        .collect();
    // Read again: the plan may have changed or gone since its key was read. The matcher decides.
    let rows: Vec<PlanModel> = sqlx::query_as(
        "SELECT * FROM plans WHERE deleted_at IS NULL AND pid = ANY($1) ORDER BY id LIMIT $2",
    )
    .bind(pids)
    .bind(i64::try_from(IMPORT_CANDIDATE_LIMIT).unwrap_or(i64::MAX))
    .fetch_all(tx.conn())
    .await?;
    Ok(matches_among(plan, &rows))
}

/// What one import job was asked to do, for each of its rows.
struct ImportRun<'a> {
    /// What a keyless row that looks like a duplicate does.
    on_keyless: &'a str,
    /// Who asked for the import.
    actor: Option<&'a str>,
    /// The job.
    job_pid: Uuid,
    /// The token of this worker's claim on the job; a row is recorded only while it is still the job's.
    claim_token: Option<Uuid>,
    /// The plans hidden from whoever asked.
    hidden: std::collections::HashSet<Uuid>,
    /// The stages whose plans whoever asked reads in full; `None` for a job queued before this was recorded.
    unmasked_stages: Option<Vec<Option<String>>>,
    /// The plans' keys as the matcher compares them.
    near: tokio::sync::Mutex<NearKeys>,
}

impl ImportRun<'_> {
    /// Whether whoever asked is shown this plan redacted.
    fn shown_masked(&self, plan: &PlanModel) -> bool {
        self.unmasked_stages
            .as_ref()
            .is_some_and(|stages| !stages.contains(&plan.stage))
    }
}

/// How many of the index's candidates, hidden ones not counted, an imported row is scored against.
const IMPORT_CANDIDATE_LIMIT: usize = 50;

/// Why a job stops when another worker has taken it.
const LEASE_LOST: &str = "the job's lease was lost to another worker";

/// Error from a single imported row, unified at [`process_row`]'s boundary.
enum RowErr {
    /// A row-scoped validation/domain error naming its field and code.
    Row {
        /// The offending field, or `""` for row-wide errors.
        field: &'static str,
        /// Stable machine error code.
        code: &'static str,
        /// Human-readable reason.
        message: String,
    },
    /// The search index could not be queried for duplicate detection.
    SearchUnavailable(String),
    /// An unexpected storage or framework error.
    Internal(String),
    /// The job's lease is no longer this worker's.
    Lost,
    /// The row already has a record: it was written before, and is not written again.
    Recorded,
    /// The row found no plan, and one with its key was there once it could write: another import made it.
    Meanwhile,
}

impl RowErr {
    /// Convert into the single-element row-error list reported on the job.
    fn into_errors(self, d: &Decoded) -> Vec<RowError> {
        let (field, code, message) = match self {
            Self::Row {
                field,
                code,
                message,
            } => (field, code, message),
            Self::SearchUnavailable(message) => ("", "search_unavailable", message),
            Self::Internal(message) => ("", "internal", message),
            Self::Lost | Self::Recorded => ("", "internal", LEASE_LOST.into()),
            Self::Meanwhile => (
                "",
                "conflict",
                "another import made this plan at the same moment; import the row again".into(),
            ),
        };
        vec![row_error(d, field, code, message)]
    }
}

impl From<Error> for RowErr {
    fn from(e: Error) -> Self {
        Self::Internal(text_of(&e))
    }
}

impl From<sqlx::Error> for RowErr {
    fn from(e: sqlx::Error) -> Self {
        Self::Internal(e.to_string())
    }
}

impl From<axa::model::ModelError> for RowErr {
    fn from(e: axa::model::ModelError) -> Self {
        Self::Internal(e.to_string())
    }
}

/// Job-level failure reason collected via `?` in `run_import`/`run_export` and recorded on `bulk_jobs`.
struct JobErr(String);

impl From<String> for JobErr {
    fn from(s: String) -> Self {
        Self(s)
    }
}

impl From<&'static str> for JobErr {
    fn from(s: &'static str) -> Self {
        Self(s.to_string())
    }
}

impl From<sqlx::Error> for JobErr {
    fn from(e: sqlx::Error) -> Self {
        Self(e.to_string())
    }
}

impl From<serde_json::Error> for JobErr {
    fn from(e: serde_json::Error) -> Self {
        Self(e.to_string())
    }
}

impl From<Error> for JobErr {
    fn from(e: Error) -> Self {
        Self(text_of(&e))
    }
}

impl From<axa::model::ModelError> for JobErr {
    fn from(e: axa::model::ModelError) -> Self {
        Self(e.to_string())
    }
}

/// The visible plans a keyless row matches, as the review queue shows them. An index that cannot be asked is an
/// error, not "no match".
async fn duplicate_hits(
    ctx: &AppContext,
    plan: &project_portfolio_management_matcher::Plan,
    run: &ImportRun<'_>,
) -> std::result::Result<Vec<serde_json::Value>, RowErr> {
    let Some(index) = crate::search::engine() else {
        return Err(RowErr::SearchUnavailable(
            "the search index is unavailable, so duplicates cannot be checked".into(),
        ));
    };
    // A title must not find a hidden plan here either: held or created, the answer is the one no match gives. They
    // are dropped before the places are shared and limited, so they take none from a visible duplicate (AU-70).
    let mut routes = index
        // Hidden plans can take at most as many places of a route as there are of them.
        .candidate_routes(
            plan,
            super::plans::CHECK_DUPLICATES_CANDIDATE_SCAN
                .min(IMPORT_CANDIDATE_LIMIT + run.hidden.len()),
        )
        .map_err(|e| RowErr::SearchUnavailable(e.to_string()))?;
    for route in routes.each_mut() {
        route.retain(|pid| !run.hidden.contains(pid));
    }
    let pids = routes.share(IMPORT_CANDIDATE_LIMIT);
    Ok(matches_among(
        plan,
        &PlanModel::find_by_pids(ctx, &pids).await?,
    ))
}

/// The visible plans of the very same name that a keyless row matches, read under the import lock. The index learns of
/// a plan only after its commit, so another import of the same file may have made one it did not show.
async fn same_name_hits(
    tx: &mut crate::db::Tx,
    plan: &project_portfolio_management_matcher::Plan,
    run: &ImportRun<'_>,
) -> std::result::Result<Vec<serde_json::Value>, RowErr> {
    let hidden: Vec<Uuid> = run.hidden.iter().copied().collect();
    let rows: Vec<PlanModel> = sqlx::query_as(BY_NAME)
        .bind(&plan.name)
        .bind(hidden)
        .bind(i64::try_from(IMPORT_CANDIDATE_LIMIT).unwrap_or(i64::MAX))
        .fetch_all(tx.conn())
        .await?;
    Ok(matches_among(plan, &rows))
}

/// Those of `rows` that the matcher takes for `plan`, as the review queue shows them.
fn matches_among(
    plan: &project_portfolio_management_matcher::Plan,
    rows: &[PlanModel],
) -> Vec<serde_json::Value> {
    let engine = MatchingEngine::new(MatchConfig::default());
    let mut hits = Vec::new();
    for r in rows {
        if let Ok(c) = r.to_plan() {
            let m = engine.match_plans(plan, &c);
            if m.is_match {
                hits.push(
                    serde_json::json!({ "pid": r.pid, "name": r.name, "score": m.score,
                                              "confidence": format!("{:?}", m.confidence) }),
                );
            }
        }
    }
    hits
}

/// The row's error for a plan date nothing could read (AU-29) or a lead that is no reference (AU-123), unless the stored
/// plan has it already.
fn refuse_bad_value(
    plan: &project_portfolio_management_matcher::Plan,
    held: Option<&project_portfolio_management_matcher::Plan>,
) -> std::result::Result<(), RowErr> {
    match crate::validation::new_value_problems(plan, held)
        .into_iter()
        .next()
    {
        Some((field, message)) => Err(RowErr::Row {
            field,
            code: "validation",
            message,
        }),
        None => Ok(()),
    }
}

/// The plan an imported row makes of the stored `model`, whose payload is `held`.
fn written_over(
    held: &project_portfolio_management_matcher::Plan,
    model: &PlanModel,
    row: &project_portfolio_management_matcher::Plan,
    d: &Decoded,
    run: &ImportRun<'_>,
) -> std::result::Result<project_portfolio_management_matcher::Plan, RowErr> {
    // What the row does not state stays as stored (AU-250), the lead a masked export leaves out included (AU-252).
    let mut merged =
        bulk::overlay(held, row, &d.given).map_err(|e| RowErr::Internal(e.to_string()))?;
    // A row from a masked export must not store the mask.
    crate::privacy::restore_masked(held, &mut merged, run.shown_masked(model));
    // Nor does a row move the phase, so a row differing only in that is unchanged.
    merged.phase = model.phase_to_keep();
    Ok(merged)
}

/// Fallible core of [`process_row`]. A row that succeeds is recorded here, in the transaction of its own writes.
async fn process_row_inner(
    ctx: &AppContext,
    d: &Decoded,
    pid: Option<&str>,
    plan: &project_portfolio_management_matcher::Plan,
    run: &ImportRun<'_>,
) -> std::result::Result<(), RowErr> {
    if let Err(e) = super::plans::validate(plan) {
        return Err(RowErr::Row {
            field: "",
            code: "validation",
            message: text_of(&e),
        });
    }
    let keys = bulk::keys_of(pid, plan);
    // A pid that names nothing is an error, never a silent create.
    let mut existing: Option<PlanModel> = None;
    for key in &keys {
        existing = find_by_key(&mut crate::db::pool(ctx), key).await?;
        // A pid comes first and ends the search: one that names nothing must not reach a plan by another key (AU-261).
        if existing.is_some() || matches!(key, Key::Pid(_)) {
            break;
        }
    }
    if let Some(field) = unknown_field(plan, existing.as_ref(), &keys, &run.hidden) {
        return Err(RowErr::Row {
            field,
            code: "unknown_pid",
            message: "no live plan has this pid".into(),
        });
    }
    if let Some(model) = existing {
        // A key this row gives a plan is one a later row can differ from only in case.
        run.near.lock().await.add(model.pid, plan);
        let current = model.to_plan()?;
        let merged = written_over(&current, &model, plan, d, run)?;
        if serde_json::to_value(&current).ok() == serde_json::to_value(&merged).ok() {
            let unchanged = RowOutcome::Unchanged;
            return if record_alone(ctx, run, d, &unchanged, Some(model.pid), &[]).await? {
                Ok(())
            } else {
                Err(RowErr::Lost)
            };
        }
        return update_row(ctx, d, &model, &current, plan, run).await;
    }
    refuse_bad_value(plan, None)?;
    if let Err(e) = super::plans::check_no_cycle(ctx, None, plan).await {
        return Err(RowErr::Row {
            field: "parent_ref",
            code: "cycle",
            message: text_of(&e),
        });
    }
    // Keyless ⇒ the normal duplicate detection decides.
    let review = keys.is_empty() && run.on_keyless == "review";
    let mut hits = if review {
        duplicate_hits(ctx, plan, run).await?
    } else {
        Vec::new()
    };
    // Imports make plans one at a time, and each looks again once it has the lock: two imports of one file, both of
    // which found nothing, would make every plan twice (AU-174).
    let mut tx = crate::db::begin(ctx).await?;
    super::advisory_lock_on(&mut tx, "plan-import", "all").await?;
    for key in &keys {
        if find_by_key(&mut tx, key).await?.is_some() {
            return Err(RowErr::Meanwhile);
        }
    }
    if review && hits.is_empty() {
        hits = same_name_hits(&mut tx, plan, run).await?;
    }
    // A key that differs from a plan's only as the matcher ignores would make a certain duplicate (AU-262).
    if !keys.is_empty() {
        hits = near_key_hits(&mut tx, plan, run).await?;
    }
    if !hits.is_empty() {
        // The columns the insert set before SQ-1, no more.
        sqlx::query(
            "INSERT INTO review_queue_items
                 (pid, status, provenance, candidate, matches, job_pid, source_line, resolved_by, resolved_at,
                  resolution_pid, resolution_comment)
             VALUES ($1, 'pending', 'import', $2, $3, $4, $5, NULL, NULL, NULL, NULL)",
        )
        .bind(Uuid::new_v4())
        .bind(serde_json::to_value(plan).unwrap_or_default())
        .bind(serde_json::json!(hits))
        .bind(run.job_pid)
        .bind(i32::try_from(d.source_line).unwrap_or(i32::MAX))
        .execute(tx.conn())
        .await?;
        record_written(&mut tx, run, d, &RowOutcome::Queued, None).await?;
        tx.commit().await?;
        return Ok(());
    }
    // The plan, its event, its audit row and the row's record commit together, so a job that starts again after
    // this point does not create the plan a second time (AU-88).
    let model = streaming::create_in_tx(&mut tx, plan, run.actor).await?;
    record_written(&mut tx, run, d, &RowOutcome::Created, Some(model.pid)).await?;
    tx.commit().await?;
    streaming::after_create_commit(&model, plan, run.actor).await;
    Ok(())
}

/// Writes an imported row over a stored plan. A row that changes the parent is checked and written under the
/// reparenting lock (AU-75), locking the live plan row before applying masking/phase rules so integrity digests and
/// deletion state stay consistent (AU-80).
async fn update_row(
    ctx: &AppContext,
    d: &Decoded,
    model: &PlanModel,
    current: &project_portfolio_management_matcher::Plan,
    raw_plan: &project_portfolio_management_matcher::Plan,
    run: &ImportRun<'_>,
) -> std::result::Result<(), RowErr> {
    // Only the refusal is a cycle; a failure to check or write is not.
    let cycle = |e: Error| match e {
        Error::CustomError(StatusCode::UNPROCESSABLE_ENTITY, _) => RowErr::Row {
            field: "parent_ref",
            code: "cycle",
            message: text_of(&e),
        },
        other => RowErr::Internal(other.to_string()),
    };
    let prepare = |locked: &PlanModel| -> std::result::Result<project_portfolio_management_matcher::Plan, RowErr> {
        let latest = locked.to_plan()?;
        // Over the locked plan, so what the row does not state is not taken from an earlier reading of it.
        let prepared = written_over(&latest, locked, raw_plan, d, run)?;
        refuse_bad_value(&prepared, Some(&latest))?;
        Ok(prepared)
    };
    // Only a row that states another parent moves the plan.
    if !d.given.contains("parent_ref") || current.parent_ref == raw_plan.parent_ref {
        super::plans::check_no_cycle(ctx, Some(model.pid), raw_plan)
            .await
            .map_err(cycle)?;
        // The plan is locked and its parent read again, so a reparenting made since is not written over (AU-80).
        let mut tx = crate::db::begin(ctx).await?;
        let locked: PlanModel =
            sqlx::query_as("SELECT * FROM plans WHERE pid = $1 AND deleted_at IS NULL FOR UPDATE")
                .bind(model.pid)
                .fetch_optional(tx.conn())
                .await?
                .ok_or_else(|| RowErr::Row {
                    field: "pid",
                    code: "not_found",
                    message: "the plan no longer exists".into(),
                })?;
        // A row that names no parent writes none over a newer one: the locked plan's stays (AU-250).
        if d.given.contains("parent_ref") && locked.to_plan()?.parent_ref != current.parent_ref {
            return Err(RowErr::Row {
                field: "parent_ref",
                code: "moved",
                message: "the plan was moved while the import ran; import the row again".into(),
            });
        }
        let plan = prepare(&locked)?;
        let updated = streaming::update_in_tx(&mut tx, locked, &plan, run.actor).await?;
        record_written(&mut tx, run, d, &RowOutcome::Updated, Some(updated.pid)).await?;
        tx.commit().await?;
        streaming::after_update_commit(&updated, &plan, run.actor).await;
        return Ok(());
    }
    let mut tx = super::plans::reparent_tx(ctx).await?;
    let locked: PlanModel =
        sqlx::query_as("SELECT * FROM plans WHERE pid = $1 AND deleted_at IS NULL FOR UPDATE")
            .bind(model.pid)
            .fetch_optional(tx.conn())
            .await?
            .ok_or_else(|| RowErr::Row {
                field: "pid",
                code: "not_found",
                message: "the plan no longer exists".into(),
            })?;
    let plan = prepare(&locked)?;
    super::plans::check_no_cycle_on(&mut tx, locked.pid, &plan)
        .await
        .map_err(cycle)?;
    let updated = streaming::update_in_tx(&mut tx, locked, &plan, run.actor).await?;
    record_written(&mut tx, run, d, &RowOutcome::Updated, Some(updated.pid)).await?;
    tx.commit().await?;
    streaming::after_update_commit(&updated, &plan, run.actor).await;
    Ok(())
}

/// Validates, matches and applies one imported row through the normal create/update path, so events and audit match a
/// single request, and records what became of it (AU-88). A pid naming no live plan is an error, never a silent
/// create. A row that reaches a plan in `hidden` gets the error of one that matched nothing. A row's own failure is
/// recorded and the job goes on; only losing the job to another worker, or failing to record, stops it.
async fn process_row(
    ctx: &AppContext,
    d: &Decoded,
    pid: Option<&str>,
    plan: &project_portfolio_management_matcher::Plan,
    run: &ImportRun<'_>,
) -> std::result::Result<(), JobErr> {
    let mut tried = process_row_inner(ctx, d, pid, plan, run).await;
    if matches!(tried, Err(RowErr::Meanwhile)) {
        // The plan is there now, so the row changes it, as when the two imports run one after the other.
        tried = process_row_inner(ctx, d, pid, plan, run).await;
    }
    let errors = match tried {
        Ok(()) | Err(RowErr::Recorded) => return Ok(()),
        Err(RowErr::Lost) => return Err(JobErr(LEASE_LOST.into())),
        Err(e) => e.into_errors(d),
    };
    // No transaction is open here: the row's own was rolled back. A row already recorded is one whose commit
    // landed though it reported a failure, and its record stands.
    if record_alone(ctx, run, d, &RowOutcome::Failed, None, &errors).await? {
        Ok(())
    } else {
        Err(JobErr(LEASE_LOST.into()))
    }
}

/// The rows of this job already recorded, and the plan the last of them wrote. Empty for a job running for the
/// first time.
async fn recorded_rows(
    ctx: &AppContext,
    job_pid: Uuid,
) -> std::result::Result<(std::collections::HashSet<usize>, Option<Uuid>), JobErr> {
    let rows: Vec<(i32, String, Option<Uuid>)> = sqlx::query_as(
        "SELECT row_number, outcome, plan_pid FROM bulk_job_rows WHERE job_pid = $1 ORDER BY row_number",
    )
    .bind(job_pid)
    .fetch_all(crate::db::pool(ctx))
    .await?;
    let last_written = rows
        .iter()
        .rev()
        .filter(|(_, outcome, _)| outcome == "created" || outcome == "updated")
        .find_map(|(_, _, plan)| *plan);
    let done = rows
        .iter()
        .filter_map(|(n, _, _)| usize::try_from(*n).ok())
        .collect();
    Ok((done, last_written))
}

/// Puts the last plan an earlier run of the job wrote into the search index again: that run may have died between
/// the row's commit and its indexing. Rows are written and indexed one after another, so no earlier row can be
/// owed. A plan deleted since is left out.
async fn reindex_last_written(
    ctx: &AppContext,
    last: Option<Uuid>,
) -> std::result::Result<(), JobErr> {
    let Some(pid) = last else { return Ok(()) };
    for model in PlanModel::find_by_pids(ctx, &[pid]).await? {
        if let Ok(plan) = model.to_plan() {
            streaming::index_best_effort(model.pid, &plan).await;
        }
    }
    Ok(())
}

/// Writes an import job's counts from its recorded rows, for a job that ends without finishing (failed, or cancelled
/// while it waited to start again): what an earlier run wrote is still counted. Such a job has no error report.
async fn settle_counts<'e, E: sqlx::Executor<'e, Database = sqlx::Postgres>>(
    db: E,
    job_pid: Uuid,
) -> std::result::Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE bulk_jobs j
         SET rows_total = t.total, rows_created = t.created, rows_updated = t.updated,
             rows_unchanged = t.unchanged, rows_queued_for_review = t.queued, rows_failed = t.failed
         FROM (SELECT COUNT(*) AS total,
                      COUNT(*) FILTER (WHERE outcome = 'created') AS created,
                      COUNT(*) FILTER (WHERE outcome = 'updated') AS updated,
                      COUNT(*) FILTER (WHERE outcome = 'unchanged') AS unchanged,
                      COUNT(*) FILTER (WHERE outcome = 'queued_for_review') AS queued,
                      COUNT(*) FILTER (WHERE outcome = 'failed') AS failed
               FROM bulk_job_rows WHERE job_pid = $1) t
         WHERE j.pid = $1 AND j.kind = 'import'",
    )
    .bind(job_pid)
    .execute(db)
    .await?;
    Ok(())
}

/// The job's counters and error records, read from its recorded rows, so they are the same whichever run of the job
/// processed a row (AU-88).
async fn tally(
    ctx: &AppContext,
    job_pid: Uuid,
) -> std::result::Result<(Counters, Vec<RowError>), JobErr> {
    let counts: Vec<(String, i64)> = sqlx::query_as(
        "SELECT outcome, COUNT(*) FROM bulk_job_rows WHERE job_pid = $1 GROUP BY outcome ORDER BY outcome",
    )
    .bind(job_pid)
    .fetch_all(crate::db::pool(ctx))
    .await?;
    let mut c = Counters::default();
    for (outcome, n) in counts {
        c.total += n;
        match outcome.as_str() {
            "created" => c.created += n,
            "updated" => c.updated += n,
            "unchanged" => c.unchanged += n,
            "queued_for_review" => c.queued_for_review += n,
            _ => c.failed += n,
        }
    }
    let failed: Vec<(serde_json::Value,)> = sqlx::query_as(
        "SELECT row_errors FROM bulk_job_rows WHERE job_pid = $1 AND outcome = 'failed' ORDER BY row_number",
    )
    .bind(job_pid)
    .fetch_all(crate::db::pool(ctx))
    .await?;
    let errors = failed
        .iter()
        .flat_map(|(v,)| v.as_array().into_iter().flatten().map(row_error_of))
        .collect();
    Ok((c, errors))
}

/// Records the terminal state of a job: status derived from the counters, progress 100, counters, omitted count, result/error artifacts and finish time.
async fn finish<'e, E: sqlx::Executor<'e, Database = sqlx::Postgres>>(
    db: E,
    job: &bulk_jobs::Model,
    c: Counters,
    omitted: i64,
    result: Option<Uuid>,
    errors: Option<Uuid>,
) -> std::result::Result<(), JobErr> {
    // By id, as the update of the job was before SQ-1; no row back is an error, as it was.
    sqlx::query_scalar::<_, i64>(
        "UPDATE bulk_jobs
         SET status = $1, progress = 100, rows_total = $2, rows_created = $3, rows_updated = $4,
             rows_unchanged = $5, rows_queued_for_review = $6, rows_failed = $7, rows_omitted = $8,
             result_artifact = $9, error_artifact = $10, finished_at = $11, updated_at = $12
         WHERE id = $13 AND status = 'running' AND claim_token = $14
         RETURNING id",
    )
    .bind(c.status())
    .bind(c.total)
    .bind(c.created)
    .bind(c.updated)
    .bind(c.unchanged)
    .bind(c.queued_for_review)
    .bind(c.failed)
    .bind(omitted)
    .bind(result)
    .bind(errors)
    .bind(stamp())
    .bind(stamp())
    .bind(job.id)
    .bind(job.claim_token)
    .fetch_one(db)
    .await?;
    Ok(())
}

/// Record how far a running job is and renew its lease (`updated_at`), only while the worker holding `claim_token`
/// still owns it (AU-90). A trigger in the database makes the stored value monotone even if two updates race or a
/// caller passes a lower number. Whether the lease is still this worker's: `false` when the sweep reclaimed it, or
/// the job is no longer running.
///
/// # Errors
///
/// Propagates database errors.
pub async fn heartbeat(
    ctx: &AppContext,
    job: Uuid,
    claim_token: Option<Uuid>,
    percent: i32,
) -> Result<bool> {
    let renewed = sqlx::query(
        "UPDATE bulk_jobs SET progress = GREATEST(progress, $1), updated_at = $2
         WHERE pid = $3 AND status = 'running' AND claim_token = $4",
    )
    .bind(percent)
    .bind(stamp())
    .bind(job)
    .bind(claim_token)
    .execute(crate::db::pool(ctx))
    .await?;
    Ok(renewed.rows_affected() == 1)
}

/// A heartbeat inside a job: a lost lease stops the job, as another worker now runs it.
async fn set_progress(
    ctx: &AppContext,
    job: &bulk_jobs::Model,
    percent: i32,
) -> std::result::Result<(), JobErr> {
    if heartbeat(ctx, job.pid, job.claim_token, percent).await? {
        Ok(())
    } else {
        Err(JobErr(LEASE_LOST.into()))
    }
}

/// Whether someone asked for this job to stop.
async fn cancel_requested(ctx: &AppContext, job: Uuid) -> bool {
    // A failed read is "no", as before.
    sqlx::query_scalar::<_, bool>(
        "SELECT cancel_requested_at IS NOT NULL FROM bulk_jobs WHERE pid = $1 LIMIT 1",
    )
    .bind(job)
    .fetch_optional(crate::db::pool(ctx))
    .await
    .ok()
    .flatten()
    .unwrap_or(false)
}

/// End a job that was cancelled part-way: `cancelled`, with what was processed kept
/// and counted and what was not reached in `rows_omitted`.
async fn finish_cancelled(
    ctx: &AppContext,
    job: &bulk_jobs::Model,
    c: Counters,
    not_reached: i64,
    errors: Option<Uuid>,
) -> std::result::Result<(), JobErr> {
    // By id, as the update of the job was before SQ-1; no row back is an error, as it was.
    sqlx::query_scalar::<_, i64>(
        "UPDATE bulk_jobs
         SET status = $1, rows_total = $2, rows_created = $3, rows_updated = $4, rows_unchanged = $5,
             rows_queued_for_review = $6, rows_failed = $7, rows_omitted = $8, error_artifact = $9,
             finished_at = $10, updated_at = $11
         WHERE id = $12 AND status = 'running' AND claim_token = $13
         RETURNING id",
    )
    .bind(bulk::Counters::cancelled_status())
    .bind(c.total)
    .bind(c.created)
    .bind(c.updated)
    .bind(c.unchanged)
    .bind(c.queued_for_review)
    .bind(c.failed)
    .bind(not_reached)
    .bind(errors)
    .bind(stamp())
    .bind(stamp())
    .bind(job.id)
    .bind(job.claim_token)
    .fetch_one(crate::db::pool(ctx))
    .await?;
    AuditModel::record_or_log_on(
        crate::db::pool(ctx),
        job.pid,
        "bulk_job_cancelled",
        job.cancelled_by.as_deref().or(job.requested_by.as_deref()),
        Some(serde_json::json!({ "counts": c, "not_reached": not_reached })),
    )
    .await;
    Ok(())
}

/// Worker body for an import: reads and decodes the source, enforces the row cap, processes each row while polling for cancellation, then stores the error report and finishes the job. Errors returned here fail the whole job.
async fn run_import(ctx: &AppContext, job: &bulk_jobs::Model) -> std::result::Result<(), JobErr> {
    let source = job.source_artifact.ok_or("the job has no source file")?;
    let (_, bytes) = read_artifact(ctx, source).await?;
    let text = String::from_utf8(bytes).map_err(|_| "the source is not valid UTF-8")?;
    let decoded = if job.format == "csv" {
        bulk::decode_csv(&text)?
    } else {
        bulk::decode_jsonl(&text)
    };
    if decoded.len() > bulk::MAX_ROWS {
        return Err(JobErr(format!(
            "an import carries at most {} rows",
            bulk::MAX_ROWS
        )));
    }
    let on_keyless = job.params["on_keyless"]
        .as_str()
        .unwrap_or("review")
        .to_string();
    let run = ImportRun {
        on_keyless: &on_keyless,
        actor: job.requested_by.as_deref(),
        job_pid: job.pid,
        claim_token: job.claim_token,
        hidden: hidden_of(job),
        unmasked_stages: serde_json::from_value(job.params["unmasked_stages"].clone())
            .unwrap_or_default(),
        near: tokio::sync::Mutex::default(),
    };
    // A job that starts again (its worker died, and the sweep re-queued it) takes up after the rows already
    // recorded: each was recorded in the transaction that wrote it, so none is written twice (AU-88).
    let (done, last_written) = recorded_rows(ctx, job.pid).await?;
    reindex_last_written(ctx, last_written).await?;
    let total_rows = i64::try_from(decoded.len()).unwrap_or(i64::MAX);
    let mut cancelled = cancel_requested(ctx, job.pid).await;
    for (n, d) in decoded.iter().enumerate() {
        if cancelled {
            break;
        }
        if !done.contains(&d.row_number) {
            match &d.result {
                Err(errs) => {
                    if !record_alone(ctx, &run, d, &RowOutcome::Failed, None, errs).await? {
                        return Err(JobErr(LEASE_LOST.into()));
                    }
                }
                Ok((pid, plan)) => process_row(ctx, d, pid.as_deref(), plan, &run).await?,
            }
        }
        // Each row is complete before the next begins, so stopping here leaves no
        // half-written row. Look at the cancel flag every few rows, and say how far we are.
        if (n + 1) % bulk::CANCEL_CHECK_EVERY == 0 {
            let reached = i64::try_from(n + 1).unwrap_or(i64::MAX);
            set_progress(ctx, job, bulk::progress_percent(reached, total_rows)).await?;
            cancelled = cancel_requested(ctx, job.pid).await;
        }
    }
    let (counters, errors) = tally(ctx, job.pid).await?;
    debug_assert!(counters.reconciles());
    let error_artifact = if errors.is_empty() {
        None
    } else {
        Some(
            store_artifact(
                ctx,
                "bulk_errors",
                "import-errors.jsonl",
                "application/x-ndjson",
                bulk::errors_jsonl(&errors).into_bytes(),
                run.actor,
            )
            .await?
            .pid,
        )
    };
    if cancelled && counters.total < total_rows {
        return finish_cancelled(
            ctx,
            job,
            counters,
            total_rows - counters.total,
            error_artifact,
        )
        .await;
    }
    finish(crate::db::pool(ctx), job, counters, 0, None, error_artifact).await?;
    AuditModel::record_or_log_on(
        crate::db::pool(ctx),
        job.pid,
        "bulk_import_finished",
        run.actor,
        Some(serde_json::json!({ "counts": counters })),
    )
    .await;
    Ok(())
}

/// Worker body for an export: loads the plans authorized when the job was requested, encodes them in the job's format and masking profile, stores the result artifact and finishes the job.
async fn run_export(ctx: &AppContext, job: &bulk_jobs::Model) -> std::result::Result<(), JobErr> {
    let pids: Vec<Uuid> = job.params["pids"].as_array().map_or_default(|a| {
        a.iter()
            .filter_map(|v| v.as_str().and_then(|s| Uuid::parse_str(s).ok()))
            .collect()
    });
    let masked = job.params["masking_profile"].as_str() != Some("full");
    let omitted = job.params["omitted"].as_i64().unwrap_or(0);
    let mut items: Vec<(Uuid, serde_json::Value)> = Vec::new();
    let chunks = i64::try_from(pids.chunks(500).count()).unwrap_or(1);
    for (n, chunk) in pids.chunks(500).enumerate() {
        if cancel_requested(ctx, job.pid).await {
            // A partial export would pass for a whole one, so a cancelled export
            // produces no file; it says so and reports how far it got.
            let c = Counters::default();
            let done = i64::try_from(items.len()).unwrap_or(i64::MAX);
            let c = Counters {
                total: done,
                unchanged: done,
                ..c
            };
            return finish_cancelled(
                ctx,
                job,
                c,
                i64::try_from(pids.len()).unwrap_or(0) - done,
                None,
            )
            .await;
        }
        set_progress(
            ctx,
            job,
            bulk::progress_percent(i64::try_from(n).unwrap_or(0), chunks),
        )
        .await?;
        let rows: Vec<plans::Model> =
            sqlx::query_as("SELECT * FROM plans WHERE pid = ANY($1) ORDER BY id")
                .bind(chunk)
                .fetch_all(crate::db::pool(ctx))
                .await?;
        for r in rows {
            let plan = PlanModel::to_plan(&r)?;
            let plan = if masked {
                crate::privacy::mask_plan(&plan)
            } else {
                plan
            };
            items.push((r.pid, serde_json::to_value(&plan)?));
        }
    }
    items.sort_by_key(|(pid, _)| *pid);
    // A masked file does not name the lead at all, so importing it leaves every lead as it is (AU-252).
    let (body, ctype, name) = if job.format == "csv" {
        let encode = if masked {
            bulk::encode_masked_csv
        } else {
            bulk::encode_csv
        };
        (encode(&items), "text/csv", "plans-export.csv")
    } else {
        let encode = if masked {
            bulk::encode_masked_jsonl
        } else {
            bulk::encode_jsonl
        };
        (encode(&items), "application/x-ndjson", "plans-export.jsonl")
    };
    let artifact = store_artifact(
        ctx,
        "bulk_result",
        name,
        ctype,
        body.into_bytes(),
        job.requested_by.as_deref(),
    )
    .await?;
    let counters = Counters {
        total: i64::try_from(items.len()).unwrap_or(i64::MAX),
        created: 0,
        updated: 0,
        unchanged: i64::try_from(items.len()).unwrap_or(i64::MAX),
        queued_for_review: 0,
        failed: 0,
    };
    publish_export(ctx, job, counters, omitted, &artifact, items.len()).await
}

/// Every export is audited — **even a zero-row one** — and the file is published (the job's `result_artifact`) only in
/// the transaction that writes that audit row, so an unaudited export is never downloadable (spec §8, AU-92).
async fn publish_export(
    ctx: &AppContext,
    job: &bulk_jobs::Model,
    counters: Counters,
    omitted: i64,
    artifact: &artifact_rows::Model,
    rows: usize,
) -> std::result::Result<(), JobErr> {
    let mut tx = crate::db::begin(ctx).await?;
    let written: std::result::Result<(), JobErr> = async {
        finish(tx.conn(), job, counters, omitted, Some(artifact.pid), None).await?;
        AuditModel::record_on(
            tx.conn(),
            job.pid,
            "bulk_export",
            job.requested_by.as_deref(),
            Some(serde_json::json!({
                "masking_profile": job.params["masking_profile"],
                "include_soft_deleted": job.params["include_soft_deleted"],
                "filter": job.params["filter"],
                "rows": rows,
                "omitted": omitted,
            })),
        )
        .await?;
        Ok(())
    }
    .await;
    if let Err(e) = written {
        // Nothing audited it and nothing will publish it: remove the file now rather than at its expiry, as a full
        // export holds people's data. A failed commit is left to the expiry sweep, since it may have landed.
        drop(tx);
        discard_artifact(ctx, artifact).await;
        return Err(e);
    }
    tx.commit().await?;
    Ok(())
}

/// Removes a stored file that will never be published, and clears its key, as the expiry sweep would. Best effort: a
/// failure leaves the file to that sweep.
async fn discard_artifact(ctx: &AppContext, artifact: &artifact_rows::Model) {
    if let Some(key) = artifact.storage_key.clone() {
        let _ = tokio::task::spawn_blocking(move || Store::from_env().remove(&key)).await;
    }
    let _ = sqlx::query("UPDATE artifacts SET storage_key = NULL WHERE id = $1")
        .bind(artifact.id)
        .execute(crate::db::pool(ctx))
        .await;
}

/// The bulk routes.
pub fn routes() -> Routes {
    // A transport ceiling a little over the cap; a cap within 64 KiB of `usize::MAX` has the cap as its ceiling, and the
    // handler refuses anything over the cap either way.
    let cap = import_max();
    let ceiling = cap.checked_add(64 * 1024).unwrap_or(cap);
    Routes::new()
        .prefix("/api")
        .add("/plans/import", body_limit(post(import), ceiling))
        .add("/plans/import/{id}", get(import_status))
        .add("/plans/export", post(export))
        .add("/plans/export/{id}", get(export_status))
        .add("/plans/export/{id}/download", get(export_download))
        .add("/plans/bulk-jobs", get(list_jobs))
        .add("/plans/bulk-jobs/sweep", post(sweep))
        .add("/plans/bulk-jobs/{id}/errors", get(job_errors))
        .add("/plans/bulk-jobs/{id}/cancel", post(cancel_job))
        .add("/plans/review-queue", get(list_queue))
        .add("/plans/review-queue/{pid}/confirm", post(confirm_item))
        .add("/plans/review-queue/{pid}/reject", post(reject_item))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_converters_and_hidden_parent_detection() {
        let code_only = Error::CustomError(
            StatusCode::BAD_REQUEST,
            ErrorDetail {
                code: Some("bad_thing".into()),
                detail: None,
                errors: None,
            },
        );
        assert_eq!(text_of(&code_only), "bad_thing");
        assert!(!text_of(&Error::NotFound).is_empty());

        let hidden_pid = Uuid::new_v4();
        let mut plan = project_portfolio_management_matcher::Plan::new("P");
        plan.parent_ref = Some(hidden_pid.to_string());
        let hidden = std::collections::HashSet::from([hidden_pid]);
        assert_eq!(unknown_field(&plan, None, &[], &hidden), Some("parent_ref"));

        let d = Decoded {
            given: std::collections::BTreeSet::new(),
            row_number: 1,
            source_line: 2,
            result: Err(vec![]),
        };
        let e1 = RowErr::from(Error::NotFound).into_errors(&d);
        assert_eq!(e1[0].code, "internal");
        let e2 = RowErr::from(sqlx::Error::RowNotFound).into_errors(&d);
        assert_eq!(e2[0].code, "internal");
        let e3 = RowErr::from(axa::model::ModelError::EntityNotFound).into_errors(&d);
        assert_eq!(e3[0].code, "internal");
        let e4 = RowErr::SearchUnavailable("down".into()).into_errors(&d);
        assert_eq!(e4[0].code, "search_unavailable");

        assert_eq!(JobErr::from("x").0, "x");
        assert_eq!(JobErr::from(String::from("y")).0, "y");
        assert!(!JobErr::from(sqlx::Error::RowNotFound).0.is_empty());
        assert!(
            !JobErr::from(axa::model::ModelError::EntityNotFound)
                .0
                .is_empty()
        );
        let ser_err = serde_json::from_str::<serde_json::Value>("{").unwrap_err();
        assert!(!JobErr::from(ser_err).0.is_empty());
        assert!(!JobErr::from(Error::NotFound).0.is_empty());
    }
}
