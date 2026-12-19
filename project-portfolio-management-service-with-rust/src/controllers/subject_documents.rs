//! References to a person that sit inside a stored document, where [`crate::subjects::COLUMNS`] cannot name them (AU-120):
//! the lead of a plan (`plans.data`) and the person of each step of a process (`process_versions.steps`). An export
//! lists them and an erasure replaces them, as it does the columns.

use super::subjects::replacement_for;
use crate::models::_entities::plans::Model as PlanModel;
use crate::prelude::*;
use uuid::Uuid;

/// The plans, deleted ones too, whose lead is in the bound list.
const LED: &str = "LOWER(TRIM(data->>'lead_ref')) = ANY($1)";
/// The versions of processes with a step for someone in the bound list.
const STEPPED: &str = "EXISTS (SELECT 1 FROM json_array_elements(steps) AS s \
                       WHERE LOWER(TRIM(s->>'person_ref')) = ANY($1))";

/// `text` with the person in it replaced, or `None` when it names someone else. `forms` are in lower case.
fn replaced(text: &str, forms: &[String], pseudo: Uuid) -> Option<String> {
    let lower = text.trim().to_ascii_lowercase();
    forms
        .contains(&lower)
        .then(|| replacement_for(&lower, pseudo))
}

/// How many documents name the person: plans led, then versions of processes.
pub(super) async fn count(tx: &mut crate::db::Tx, forms: &[String]) -> Result<(u64, u64)> {
    let mut found = [0u64; 2];
    for (n, (table, named)) in found
        .iter_mut()
        .zip([("plans", LED), ("process_versions", STEPPED)])
    {
        let rows: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT COUNT(*) FROM {table} WHERE {named}"
        )))
        .bind(forms)
        .fetch_one(tx.conn())
        .await?;
        *n = u64::try_from(rows).unwrap_or(0);
    }
    Ok((found[0], found[1]))
}

/// Replace the person in every such document; how many changed, as [`count`] gives them. A plan is written as an edit
/// writes it, with new digests: the old ones would report the erasure as tampering.
pub(super) async fn replace(
    tx: &mut crate::db::Tx,
    forms: &[String],
    pseudo: Uuid,
) -> Result<(u64, u64)> {
    let (mut led, mut stepped) = (0, 0);
    let plans: Vec<PlanModel> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT * FROM plans WHERE {LED} ORDER BY id FOR UPDATE"
    )))
    .bind(forms)
    .fetch_all(tx.conn())
    .await?;
    for model in plans {
        let mut plan = model.to_plan().map_err(Error::Model)?;
        let Some(next) = plan
            .lead_ref
            .as_deref()
            .and_then(|r| replaced(r, forms, pseudo))
        else {
            continue;
        };
        plan.lead_ref = Some(next);
        model.update_data_on(tx, &plan).await?;
        led += 1;
    }
    let versions: Vec<(i64, serde_json::Value)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT id, steps FROM process_versions WHERE {STEPPED} ORDER BY id FOR UPDATE"
    )))
    .bind(forms)
    .fetch_all(tx.conn())
    .await?;
    for (id, mut steps) in versions {
        for step in steps.as_array_mut().into_iter().flatten() {
            let next = step["person_ref"]
                .as_str()
                .and_then(|r| replaced(r, forms, pseudo));
            if let Some(next) = next {
                step["person_ref"] = next.into();
            }
        }
        sqlx::query("UPDATE process_versions SET steps = $1 WHERE id = $2")
            .bind(steps)
            .bind(id)
            .execute(tx.conn())
            .await?;
        stepped += 1;
    }
    Ok((led, stepped))
}

/// The documents that name the person, for an export: the table, the column and what each says of them, up to `limit`
/// rows each. The other people in a document are left out.
pub(super) async fn export(
    ctx: &AppContext,
    forms: &[String],
    limit: i64,
) -> Result<Vec<(&'static str, &'static str, Vec<serde_json::Value>)>> {
    let led = format!(
        "SELECT jsonb_build_object('pid', pid, 'name', name, 'lead_ref', data->>'lead_ref')
         FROM plans WHERE {LED} ORDER BY id LIMIT $2"
    );
    let stepped = "SELECT jsonb_build_object('process_pid', v.process_pid, 'version', v.version, 'step', s.n,
                          'kind', s.step->>'kind', 'title', s.step->>'title', 'person_ref', s.step->>'person_ref')
         FROM process_versions v, json_array_elements(v.steps) WITH ORDINALITY AS s(step, n)
         WHERE LOWER(TRIM(s.step->>'person_ref')) = ANY($1) ORDER BY v.id, s.n LIMIT $2";
    let mut out = Vec::new();
    for (table, column, sql) in [
        ("plans", "data", led),
        ("process_versions", "steps", stepped.to_string()),
    ] {
        let rows: Vec<serde_json::Value> = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .bind(forms)
            .bind(limit)
            .fetch_all(crate::db::pool(ctx))
            .await?;
        if !rows.is_empty() {
            out.push((table, column, rows));
        }
    }
    Ok(out)
}
