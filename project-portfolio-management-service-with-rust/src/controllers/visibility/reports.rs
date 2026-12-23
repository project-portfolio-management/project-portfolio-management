//! Saved reports and running them.

use super::super::unprocessable;
use crate::artifacts;
use axum::http::{StatusCode, header};
use serde::Deserialize;
use std::fmt::Write as _;
use uuid::Uuid;

use super::super::plans::parse_kind_label;
use crate::auth::MaybeAuthUser;
use crate::models::_entities::{budget_lines, plans, report_definitions};
use crate::models::audit_logs::Model as AuditModel;
use crate::models::visibility as vis_models;
use crate::prelude::*;
use crate::validation::MAX_TEXT_LEN;
use crate::visibility as rules;

/// `POST /api/reports` body (PPM-9).
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct ReportPayload {
    /// Report name; required, capped at `MAX_TEXT_LEN`.
    name: String,
    /// Legacy collection label. Blank means all plans; otherwise it must be a plan kind and acts as a kind filter.
    collection: String,
    /// Saved filter object; `stage`, `status` and `name_like` are honoured at run time. Defaults to null.
    #[serde(default)]
    filters: serde_json::Value,
    /// Columns to project, in order; each must be in `REPORT_FIELDS` and at least one is required.
    fields: Vec<String>,
    /// Optional one-field grouping (T-28e); see [`GROUP_FIELDS`].
    #[serde(default)]
    group_by: Option<String>,
}

/// Columns a report may project.
const REPORT_FIELDS: &[&str] = &[
    "pid",
    "kind",
    "name",
    "stage",
    "status",
    "start_date",
    "target_date",
    "created_at",
];

/// Columns a report may group by — the categorical ones; `pid`, `name`
/// and `created_at` are unique-ish and would make one group per plan.
const GROUP_FIELDS: &[&str] = &["kind", "stage", "status", "start_date", "target_date"];

/// `POST /api/reports` handler. Validates every field of the definition and reports all problems in one 422, then saves it and audits `report_saved` in one transaction.
#[debug_handler]
pub(super) async fn create_report(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Json(payload): Json<ReportPayload>,
) -> Result<Response> {
    let mut problems = Vec::new();
    if payload.name.trim().is_empty() || crate::validation::too_long(&payload.name, MAX_TEXT_LEN) {
        problems.push("name is required (and capped)".to_string());
    }
    // `collection` is legacy metadata now that there is one recursive
    // `plans` collection: blank means "all plans", and a non-blank value
    // is accepted only as an optional kind filter
    // (portfolio/project/product/program/practice/process/purpose/pathway/proposal).
    if !payload.collection.trim().is_empty() && parse_kind_label(&payload.collection).is_none() {
        problems.push(
            "collection must be blank (all plans) or a kind (portfolio/project/product/program/practice/process/purpose/pathway/proposal)"
                .to_string(),
        );
    }
    if payload.fields.is_empty() {
        problems.push("fields must name at least one column".to_string());
    }
    for field in &payload.fields {
        if !REPORT_FIELDS.contains(&field.as_str()) {
            problems.push(format!(
                "unknown field {field:?} (allowed: {REPORT_FIELDS:?})"
            ));
        }
    }
    if let Some(group) = payload
        .group_by
        .as_deref()
        .filter(|g| !GROUP_FIELDS.contains(g))
    {
        problems.push(format!(
            "unknown group_by {group:?} (allowed: {GROUP_FIELDS:?})"
        ));
    }
    if !problems.is_empty() {
        return Err(unprocessable(&problems.join("; ")));
    }
    let row_pid = Uuid::new_v4();
    let mut tx = crate::db::begin(&ctx).await?;
    // The columns the insert set before SQ-1, no more.
    sqlx::query(
        "INSERT INTO report_definitions (pid, name, collection, filters, fields, group_by, deleted_at)
         VALUES ($1, $2, $3, $4, $5, $6, NULL)",
    )
    .bind(row_pid)
    .bind(&payload.name)
    .bind(&payload.collection)
    .bind(&payload.filters)
    .bind(serde_json::json!(payload.fields))
    .bind(&payload.group_by)
    .execute(tx.conn())
    .await?;
    AuditModel::record_on(tx.conn(), row_pid, "report_saved", caller.actor(), None)
        .await
        .map_err(super::super::audit_failed)?;
    tx.commit().await?;
    format::json(serde_json::json!({ "pid": row_pid.to_string() }))
}

/// `GET /api/reports` — saved definitions.
#[debug_handler]
pub(super) async fn list_reports(State(ctx): State<AppContext>) -> Result<Response> {
    let rows: Vec<report_definitions::Model> =
        sqlx::query_as("SELECT * FROM report_definitions WHERE deleted_at IS NULL ORDER BY id")
            .fetch_all(crate::db::pool(&ctx))
            .await?;
    format::json(rows)
}

/// `DELETE /api/reports/{pid}` — soft-delete a definition.
#[debug_handler]
pub(super) async fn delete_report(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
) -> Result<Response> {
    let pid = super::super::parse_pid(&pid)?;
    let row = vis_models::find_report(&ctx, pid).await?;
    let row_pid = row.pid;
    let deleted_at: crate::datetime::OffsetDateTime = crate::datetime::Timestamp::now().into();
    let mut tx = crate::db::begin(&ctx).await?;
    // The one column the update set before SQ-1, by id; no row back is an error, as before.
    let _: i64 = sqlx::query_scalar(
        "UPDATE report_definitions SET deleted_at = $1 WHERE id = $2 RETURNING id",
    )
    .bind(deleted_at)
    .bind(row.id)
    .fetch_one(tx.conn())
    .await?;
    AuditModel::record_on(tx.conn(), row_pid, "report_deleted", caller.actor(), None)
        .await
        .map_err(super::super::audit_failed)?;
    tx.commit().await?;
    format::empty_json()
}

/// One projected report cell.
fn report_cell(model: &plans::Model, field: &str) -> String {
    match field {
        "pid" => model.pid.to_string(),
        "kind" => model
            .kind
            .clone()
            .unwrap_or_else(|| "unspecified".to_string()),
        "name" => model.name.clone(),
        "stage" => model.stage.clone().unwrap_or_default(),
        "created_at" => model.created_at.to_rfc3339(),
        "status" | "start_date" | "target_date" => model
            .data
            .get(field)
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string(),
        _ => String::new(),
    }
}

/// `GET /api/reports/{pid}/run?format=json|csv` — execute a saved
/// report synchronously (row cap 1000; scheduled/bulk-artifact runs
/// are the family bulk machinery, roadmap).
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct RunParams {
    /// Output format, `json` or `csv`; absent means json.
    #[serde(default)]
    format: Option<String>,
}

/// The most plans one run reads, newest first.
const MAX_PLANS_READ: i64 = 1000;

/// Set to `true` on a run that stopped at [`MAX_PLANS_READ`].
pub(crate) const TRUNCATED_HEADER: &str = "x-report-truncated";

/// `GET /api/reports/{pid}/run` handler. Runs a saved report for the caller, hiding plans the caller's access scope excludes, so two callers can get different rows from the same definition. The newest 1,000 plans are read and then filtered. A run that left older plans unread says `truncated` (JSON), sends `x-report-truncated: true`, and for CSV names the file `…-truncated.csv`.
#[debug_handler]
pub(super) async fn run_report(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
    Query(params): Query<RunParams>,
) -> Result<Response> {
    let pid = super::super::parse_pid(&pid)?;
    let def = vis_models::find_report(&ctx, pid).await?;
    let scope = super::super::plan_access::HiddenScope::of(&ctx, &caller).await?;
    execute_report(&ctx, &def, params.format.as_deref(), &scope).await
}

/// Run a saved report definition to a response (shared by the on-demand run and
/// the scheduled run, T-28e, so the two can never produce different output).
pub(crate) async fn execute_report(
    ctx: &AppContext,
    def: &report_definitions::Model,
    format: Option<&str>,
    scope: &super::super::plan_access::HiddenScope,
) -> Result<Response> {
    let params = RunParams {
        format: format.map(str::to_string),
    };
    // The report's legacy `collection` is now an optional kind filter over
    // the single recursive `plans` collection: blank (or unrecognized) ⇒
    // all plans; a kind label ⇒ that kind only (filtered in-memory below).
    let kind_filter = parse_kind_label(&def.collection);
    let fields: Vec<String> = serde_json::from_value(def.fields.clone()).unwrap_or_default();
    let stage = def.filters.get("stage").and_then(|v| v.as_str());
    let status = def.filters.get("status").and_then(|v| v.as_str());
    let name_like = def
        .filters
        .get("name_like")
        .and_then(|v| v.as_str())
        .map(str::to_lowercase);
    // The newest 1,000 plans the caller may see: hidden ones are left out in the query (AU-24). One more is read to say
    // whether older plans were not looked at (AU-37); the filters apply to those read.
    let mut rows: Vec<plans::Model> = sqlx::query_as(
        "SELECT * FROM plans WHERE deleted_at IS NULL AND pid <> ALL($1::uuid[]) ORDER BY id DESC LIMIT $2",
    )
    .bind(scope.plan_pids())
    .bind(MAX_PLANS_READ + 1)
    .fetch_all(crate::db::pool(ctx))
    .await?;
    let limit = usize::try_from(MAX_PLANS_READ).unwrap_or(usize::MAX);
    let truncated = rows.len() > limit;
    rows.truncate(limit);
    let selected: Vec<&plans::Model> = rows
        .iter()
        .filter(|m| {
            kind_filter
                .is_none_or(|want| m.kind.as_deref().and_then(parse_kind_label) == Some(want))
        })
        .filter(|m| stage.is_none_or(|want| m.stage.as_deref() == Some(want)))
        .filter(|m| {
            status.is_none_or(|want| m.data.get("status").and_then(|v| v.as_str()) == Some(want))
        })
        .filter(|m| {
            name_like
                .as_deref()
                .is_none_or(|want| m.name.to_lowercase().contains(want))
        })
        .collect();
    let csv = params.format.as_deref() == Some("csv");
    let response = match def.group_by.as_deref() {
        Some(field) => run_grouped(ctx, &def.name, field, &selected, csv, truncated).await?,
        None => run_listed(def, &fields, &selected, csv, truncated)?,
    };
    Ok(if truncated {
        say_truncated(response, &def.name, csv)
    } else {
        response
    })
}

/// A run that stopped says so beside its body, as a CSV has no field for it (AU-56): the header, and for a CSV
/// download the file's name.
pub(crate) fn say_truncated(mut response: Response, name: &str, csv: bool) -> Response {
    let headers = response.headers_mut();
    headers.insert(TRUNCATED_HEADER, header::HeaderValue::from_static("true"));
    let file = artifacts::filename_with_tail(name, "-truncated.csv");
    // A sanitized name always makes a valid header value; one that did not would leave the header above.
    if csv && let Ok(value) = header::HeaderValue::from_str(&artifacts::content_disposition(&file))
    {
        headers.insert(header::CONTENT_DISPOSITION, value);
    }
    response
}

/// A CSV answer.
fn csv_response(csv: String) -> Response {
    (
        StatusCode::OK,
        [(
            header::CONTENT_TYPE,
            header::HeaderValue::from_static("text/csv"),
        )],
        csv,
    )
        .into_response()
}

/// An ungrouped run: one row per plan, the report's fields as columns.
fn run_listed(
    def: &report_definitions::Model,
    fields: &[String],
    selected: &[&plans::Model],
    as_csv: bool,
    truncated: bool,
) -> Result<Response> {
    if as_csv {
        let mut csv = fields
            .iter()
            .map(|f| rules::csv_field(f))
            .collect::<Vec<_>>()
            .join(",");
        csv.push('\n');
        for model in selected {
            let line = fields
                .iter()
                .map(|f| rules::csv_field(&report_cell(model, f)))
                .collect::<Vec<_>>()
                .join(",");
            csv.push_str(&line);
            csv.push('\n');
        }
        return Ok(csv_response(csv));
    }
    let objects: Vec<serde_json::Value> = selected
        .iter()
        .map(|model| {
            fields
                .iter()
                .map(|f| (f.clone(), serde_json::json!(report_cell(model, f))))
                .collect::<serde_json::Map<String, serde_json::Value>>()
                .into()
        })
        .collect();
    format::json(serde_json::json!({
        "name": def.name,
        "collection": def.collection,
        "rows": objects.len(),
        "data": objects,
        "truncated": truncated,
    }))
}

/// A grouped run (T-28e): one row per group value with the plan count
/// and the group's budget lines summed **per currency** — currencies are
/// never merged, and a group with no lines reports an empty `money`.
async fn run_grouped(
    ctx: &AppContext,
    name: &str,
    group_field: &str,
    selected: &[&plans::Model],
    as_csv: bool,
    truncated: bool,
) -> Result<Response> {
    let pids: Vec<Uuid> = selected.iter().map(|m| m.pid).collect();
    // In the database's order, as before (no `ORDER BY`); the pids bound as one array.
    let lines: Vec<budget_lines::Model> = sqlx::query_as(
        "SELECT * FROM budget_lines WHERE deleted_at IS NULL AND plan_pid = ANY($1)",
    )
    .bind(pids)
    .fetch_all(crate::db::pool(ctx))
    .await?;
    let entries = selected
        .iter()
        .map(|m| {
            let value = match report_cell(m, group_field) {
                v if v.is_empty() => "unspecified".to_string(),
                v => v,
            };
            let money = lines
                .iter()
                .filter(|b| b.plan_pid == m.pid)
                .map(|b| crate::insights::MoneyLine {
                    currency: b.currency.clone(),
                    planned_minor: b.planned_minor,
                    actual_minor: b.actual_minor,
                })
                .collect();
            (value, money)
        })
        .collect();
    let groups = super::super::or_overflow(
        crate::insights::group_report(entries),
        "grouped budget lines",
    )?;
    if as_csv {
        let mut csv = format!(
            "{},plans,currency,planned_minor,actual_minor,remaining_minor,line_count\n",
            rules::csv_field(group_field)
        );
        for g in &groups {
            let head = format!("{},{}", rules::csv_field(&g.value), g.count);
            if g.money.is_empty() {
                let _ = writeln!(csv, "{head},,,,,");
            }
            for r in &g.money {
                let _ = writeln!(
                    csv,
                    "{head},{},{},{},{},{}",
                    rules::csv_field(&r.currency),
                    r.planned_minor,
                    r.actual_minor,
                    r.remaining_minor,
                    r.line_count
                );
            }
        }
        return Ok(csv_response(csv));
    }
    format::json(serde_json::json!({
        "name": name,
        "group_by": group_field,
        "rows": selected.len(),
        "groups": groups,
        "truncated": truncated,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn model(data: serde_json::Value) -> plans::Model {
        let at = crate::datetime::OffsetDateTime::parse_from_rfc3339("2026-10-01T09:30:00+00:00")
            .unwrap();
        plans::Model {
            created_at: at,
            updated_at: at,
            id: 1,
            pid: Uuid::from_u128(1),
            kind: None,
            name: "Alpha".to_string(),
            data,
            parent_pid: None,
            active: true,
            stage: None,
            phase: None,
            deleted_at: None,
            content_hash: None,
            content_hash_sha3: None,
            content_mac: None,
        }
    }

    #[test]
    fn report_cell_projects_the_stored_columns() {
        let mut m = model(json!({}));
        m.kind = Some("Project".to_string());
        m.stage = Some("g1_business_case".to_string());
        assert_eq!(report_cell(&m, "pid"), Uuid::from_u128(1).to_string());
        assert_eq!(report_cell(&m, "kind"), "Project");
        assert_eq!(report_cell(&m, "name"), "Alpha");
        assert_eq!(report_cell(&m, "stage"), "g1_business_case");
        assert_eq!(report_cell(&m, "created_at"), "2026-10-01T09:30:00+00:00");
    }

    #[test]
    fn report_cell_says_unspecified_for_a_missing_kind_and_blank_for_a_missing_stage() {
        let m = model(json!({}));
        assert_eq!(report_cell(&m, "kind"), "unspecified");
        assert_eq!(report_cell(&m, "stage"), "");
    }

    #[test]
    fn report_cell_reads_payload_fields_and_ignores_unknown_ones() {
        let m = model(json!({"status": "Active", "start_date": "2026-01", "target_date": 7}));
        assert_eq!(report_cell(&m, "status"), "Active");
        assert_eq!(report_cell(&m, "start_date"), "2026-01");
        assert_eq!(report_cell(&m, "target_date"), "", "a non-string is blank");
        assert_eq!(report_cell(&m, "budget"), "", "an unknown field is blank");
    }
}
