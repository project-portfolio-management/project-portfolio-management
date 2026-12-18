//! The access review (RG-9): the grants that stand today across the plans, longest unreviewed first, for
//! periodic recertification. Rules in [`crate::access_review`].
//!
//! **Administrators only** (`access=admin`; the `access_review` area is closed to the policy file).
//! Plans the caller cannot read are still left out of the answer. `?format=csv` returns a spreadsheet
//! with a column for the reviewer's decision. Read-only and audited.

use super::refuse;
use crate::prelude::*;
use axum::Json;
use axum::http::{StatusCode, header};
use axum::response::IntoResponse;
use serde::Deserialize;
use uuid::Uuid;

use crate::access_review::{self as rules, Confirmation, DEFAULT_STALE_DAYS, Entry};
use crate::auth::MaybeAuthUser;
use crate::models::_entities::{access_confirmations, access_records};
use crate::models::audit_logs::Model as AuditModel;

/// The day a ledger row counts from: its `recorded_on`, but never later than the day it was written. The service refuses a
/// later date (AG-26); a row from before that would otherwise outrank every revocation and confirmation until its day came.
pub(super) fn counts_from(r: &access_records::Model) -> crate::datetime::Date {
    let written = crate::tz::deployment_today_at(r.created_at.to_utc(), crate::tz::today_zone());
    r.recorded_on.min(written)
}

/// A ledger row as the rules read it.
fn entry_of(r: access_records::Model) -> Entry {
    let recorded_on = counts_from(&r);
    Entry {
        id: r.id,
        plan_pid: r.plan_pid,
        person_ref: r.person_ref,
        access: r.access,
        action: r.action,
        recorded_on,
        recorded_at: Some(r.created_at.to_utc()),
        recorded_by: r.recorded_by,
        note: r.note,
    }
}

/// The confirmations on `plan` (or on every plan) that the caller can read, as the rules read them.
async fn confirmations_of(
    ctx: &AppContext,
    plan: Option<Uuid>,
    readable: &std::collections::HashSet<Uuid>,
) -> Result<Vec<Confirmation>> {
    let rows: Vec<access_confirmations::Model> = sqlx::query_as(
        "SELECT * FROM access_confirmations WHERE $1::uuid IS NULL OR plan_pid = $1 ORDER BY id",
    )
    .bind(plan)
    .fetch_all(crate::db::pool(ctx))
    .await?;
    Ok(rows
        .into_iter()
        .filter(|c| readable.contains(&c.plan_pid))
        .map(|c| Confirmation {
            id: c.id,
            plan_pid: c.plan_pid,
            person_ref: c.person_ref,
            access: c.access,
            confirmed_on: c.confirmed_on,
            confirmed_at: Some(c.created_at.to_utc()),
            confirmed_by: Some(c.confirmed_by),
        })
        .collect())
}

/// Query parameters for the access review.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct Params {
    /// Restrict the review to grants on one plan; absent covers every plan the caller can read.
    #[serde(default)]
    plan: Option<Uuid>,
    /// Calendar days after which a grant is flagged for review.
    #[serde(default)]
    older_than_days: Option<i64>,
    /// Output format, `json` (default) or `csv`; anything else is a 422.
    #[serde(default)]
    format: Option<String>,
}

/// `GET /api/access-review` — the grants that stand today.
#[debug_handler]
async fn review(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Query(q): Query<Params>,
) -> Result<Response> {
    if !crate::auth::area_allows(
        &caller,
        "access_review",
        authentication_verifier::Action::Write,
    ) {
        return Err(refuse(
            StatusCode::FORBIDDEN,
            "forbidden",
            "the access review needs access=admin",
        ));
    }
    let stale = q.older_than_days.unwrap_or(DEFAULT_STALE_DAYS);
    if stale < 0 {
        return Err(refuse(
            StatusCode::UNPROCESSABLE_ENTITY,
            "unprocessable_entity",
            "older_than_days cannot be negative",
        ));
    }
    let csv = match q.format.as_deref() {
        None | Some("json") => false,
        Some("csv") => true,
        Some(_) => {
            return Err(refuse(
                StatusCode::UNPROCESSABLE_ENTITY,
                "unprocessable_entity",
                "format must be json or csv",
            ));
        }
    };
    let rows: Vec<access_records::Model> = sqlx::query_as(
        "SELECT * FROM access_records WHERE $1::uuid IS NULL OR plan_pid = $1 ORDER BY id",
    )
    .bind(q.plan)
    .fetch_all(crate::db::pool(&ctx))
    .await?;
    let mut plans: Vec<Uuid> = rows.iter().map(|r| r.plan_pid).collect();
    plans.sort();
    plans.dedup();
    let readable = super::plan_access::readable_plans(&ctx, &caller, &plans).await;
    let entries: Vec<Entry> = rows
        .into_iter()
        .filter(|r| readable.contains(&r.plan_pid))
        .map(entry_of)
        .collect();
    let confirmations = confirmations_of(&ctx, q.plan, &readable).await?;
    let today = crate::tz::deployment_today();
    let standing = rules::standing(&entries, &confirmations, today, stale);
    AuditModel::record_on(
        crate::db::pool(&ctx),
        Uuid::nil(),
        "access_review_read",
        caller.actor(),
        Some(serde_json::json!({ "grants": standing.len(), "older_than_days": stale })),
    )
    .await
    .map_err(super::audit_failed)?;
    if csv {
        return Ok((
            [
                (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
                (
                    header::CONTENT_DISPOSITION,
                    "attachment; filename=\"access-review.csv\"",
                ),
            ],
            rules::to_csv(&standing),
        )
            .into_response());
    }
    let due = standing.iter().filter(|s| s.review_due).count();
    format::json(serde_json::json!({
        "as_of": today,
        "older_than_days": stale,
        "standing": standing.len(),
        "review_due": due,
        "grants": standing.iter().map(|s| serde_json::json!({
            "plan_pid": s.entry.plan_pid, "person_ref": s.entry.person_ref,
            "access": s.entry.access, "granted_on": s.entry.recorded_on,
            "granted_by": s.entry.recorded_by, "note": s.entry.note,
            "age_calendar_days": s.age_calendar_days, "review_due": s.review_due,
            "last_confirmed_on": s.confirmation.as_ref().map(|c| c.confirmed_on),
            "last_confirmed_by": s.confirmation.as_ref().and_then(|c| c.confirmed_by.clone()),
            "review_age_calendar_days": s.review_age_calendar_days,
        })).collect::<Vec<_>>(),
        "note": "A grant stands when the latest ledger entry for the person, plan and access is a grant. This is what people recorded, not what the identity provider enforces: compare the two. A grant is due for review when it has gone older_than_days since it was granted or last confirmed. Longest unreviewed first.",
    }))
}

/// Whether `person_ref` is the caller `actor`: the token subject itself, or a `person:`/`worker:` reference made from it (case-insensitive).
fn is_own(actor: &str, person_ref: &str) -> bool {
    let trimmed = person_ref.trim();
    trimmed.eq_ignore_ascii_case(actor)
        || trimmed
            .strip_prefix("person:")
            .or_else(|| trimmed.strip_prefix("worker:"))
            .is_some_and(|id| id.eq_ignore_ascii_case(actor))
}

#[cfg(test)]
mod tests {
    use super::is_own;

    #[test]
    fn a_reviewer_is_the_subject_or_the_person_or_worker_made_from_it() {
        assert!(is_own("abc", "abc"));
        assert!(is_own("abc", "ABC"));
        assert!(is_own("abc", "person:abc"));
        assert!(is_own("abc", "person:ABC"));
        assert!(is_own("abc", "worker:abc"));
        assert!(is_own("abc", "worker:ABC"));
        assert!(!is_own("abc", "person:abd"));
        assert!(!is_own("abc", "organization:abc"));
    }
}

/// Body of `POST /api/access-review/confirmations`.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct ConfirmBody {
    /// The plan the grant is on.
    plan_pid: Uuid,
    /// The person who holds it, as a `person:` or `worker:` reference.
    person_ref: String,
    /// The access, as it was recorded (compared without case).
    access: String,
    /// An optional note, at most 500 characters.
    #[serde(default)]
    note: Option<String>,
}

/// `POST /api/access-review/confirmations` — a named reviewer looked at a standing grant and kept it. Append-only, audited.
///
/// A reviewer cannot confirm their own grant. A grant that does not stand (never granted, or revoked since) is a `409`:
/// confirming it would make a removed access look reviewed. Removing access stays `POST /api/plans/{pid}/access-records`.
#[debug_handler]
async fn confirm(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Json(b): Json<ConfirmBody>,
) -> Result<Response> {
    if !crate::auth::area_allows(
        &caller,
        "access_review",
        authentication_verifier::Action::Write,
    ) {
        return Err(refuse(
            StatusCode::FORBIDDEN,
            "forbidden",
            "confirming access needs access=admin",
        ));
    }
    let mut problems = Vec::new();
    if !super::governance::valid_ref(&b.person_ref, &["person", "worker"]) {
        problems.push("person_ref must be a person:/worker: URN");
    }
    if b.access.trim().is_empty() || b.access.chars().count() > 120 {
        problems.push("access is required (up to 120 characters)");
    }
    if b.note.as_deref().is_some_and(|n| n.chars().count() > 500) {
        problems.push("note is at most 500 characters");
    }
    if !problems.is_empty() {
        return Err(super::unprocessable_entity(&problems.join("; ")));
    }
    if caller.actor().is_some_and(|me| is_own(me, &b.person_ref)) {
        return Err(refuse(
            StatusCode::FORBIDDEN,
            "own_grant",
            "a reviewer cannot confirm their own access",
        ));
    }
    let readable = super::plan_access::readable_plans(&ctx, &caller, &[b.plan_pid]).await;
    if !readable.contains(&b.plan_pid) {
        return Err(refuse(StatusCode::NOT_FOUND, "not_found", "no such plan"));
    }
    let today = crate::tz::deployment_today();
    let wanted = b.access.trim().to_lowercase();
    // With enforcement off there is no caller to name; the row says so rather than naming nobody.
    let by = caller.actor().unwrap_or("(authentication off)").to_string();
    let mut tx = crate::db::begin(&ctx).await?;
    // Serialize per plan inside the tx so a concurrent revocation cannot race a confirmation.
    super::advisory_lock_on(&mut tx, "access_review", b.plan_pid).await?;
    let rows: Vec<access_records::Model> = sqlx::query_as(
        "SELECT * FROM access_records WHERE plan_pid = $1 AND person_ref = $2 ORDER BY id",
    )
    .bind(b.plan_pid)
    .bind(&b.person_ref)
    .fetch_all(tx.conn())
    .await?;
    let entries: Vec<Entry> = rows.into_iter().map(entry_of).collect();
    if !rules::standing(&entries, &[], today, DEFAULT_STALE_DAYS)
        .iter()
        .any(|s| s.entry.access.trim().to_lowercase() == wanted)
    {
        return Err(refuse(
            StatusCode::CONFLICT,
            "no_standing_grant",
            "that grant does not stand: it was never recorded, or it has been revoked",
        ));
    }
    let row: access_confirmations::Model = sqlx::query_as(
        "INSERT INTO access_confirmations (pid, plan_pid, person_ref, access, confirmed_on, confirmed_by, note, created_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, clock_timestamp()) RETURNING *",
    )
    .bind(Uuid::new_v4())
    .bind(b.plan_pid)
    .bind(&b.person_ref)
    .bind(b.access.trim())
    .bind(today)
    .bind(&by)
    .bind(b.note.clone().filter(|n| !n.trim().is_empty()))
    .fetch_one(tx.conn())
    .await?;
    AuditModel::record_on(
        tx.conn(),
        row.pid,
        "access_confirmed",
        caller.actor(),
        Some(serde_json::json!({ "plan_pid": row.plan_pid, "person_ref": row.person_ref, "access": row.access })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(serde_json::json!({
        "pid": row.pid, "confirmed_on": row.confirmed_on, "confirmed_by": row.confirmed_by,
    }))
}

/// The access-review routes.
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/access-review", get(review))
        .add("/access-review/confirmations", post(confirm))
}
