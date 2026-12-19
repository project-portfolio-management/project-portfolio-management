//! References to a person that sit inside a stored document, where [`crate::subjects::COLUMNS`] cannot name them (AU-120):
//! the lead of a plan (`plans.data`) and whatever [`crate::subjects::DOCUMENTS`] lists. An export lists them and an
//! erasure replaces them, as it does the columns.

use super::subjects::{replacement_for, update_refused};
use crate::models::_entities::plans::Model as PlanModel;
use crate::prelude::*;
use crate::subjects::{DOCUMENTS, OWN_ROWS, mentions, replace_mentions};
use uuid::Uuid;

/// The plans, deleted ones too, whose lead is in the bound list.
const LED: &str = "LOWER(TRIM(data->>'lead_ref')) = ANY($1)";

/// A table, its column and how many of its rows name the person.
pub(super) type Found = (&'static str, &'static str, u64);

/// Hold the process runs the person started, then the plans they lead, until the transaction ends. Before anything else
/// is written, and in the order in which a decision on an approval takes them, so that neither waits for the other.
pub(super) async fn hold_first(tx: &mut crate::db::Tx, forms: &[String]) -> Result<()> {
    sqlx::query(
        "SELECT id FROM process_executions WHERE LOWER(TRIM(started_by)) = ANY($1) ORDER BY id FOR UPDATE",
    )
    .bind(forms)
    .fetch_all(tx.conn())
    .await?;
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "SELECT id FROM plans WHERE {LED} ORDER BY id FOR UPDATE"
    )))
    .bind(forms)
    .fetch_all(tx.conn())
    .await?;
    Ok(())
}

/// Count the documents that name the person, and with `apply` replace the person in them. `forms` are those of
/// [`crate::subjects::forms`], in lower case. With `own_go`, the person's own rows are deleted, so they are not counted.
pub(super) async fn touch(
    tx: &mut crate::db::Tx,
    forms: &[String],
    pseudo: Uuid,
    (apply, own_go): (bool, bool),
) -> Result<Vec<Found>> {
    let mut out = vec![("plans", "data", touch_led(tx, forms, pseudo, apply).await?)];
    for (table, column) in DOCUMENTS {
        let mut rows = 0;
        for (id, mut document) in naming(tx.conn(), table, column, forms, (apply, own_go)).await? {
            let with = |form: &str| replacement_for(form, pseudo);
            let replaced = if *table == "process_versions" {
                // A title can read like a reference. It is free text, and the database keeps it as it was.
                let people = document.as_array_mut().into_iter().flatten();
                people
                    .filter_map(|step| step.get_mut("person_ref"))
                    .fold(false, |any, person| {
                        replace_mentions(person, forms, &with) | any
                    })
            } else {
                replace_mentions(&mut document, forms, &with)
            };
            if !replaced {
                continue;
            }
            rows += 1;
            if apply {
                sqlx::query(sqlx::AssertSqlSafe(format!(
                    "UPDATE \"{table}\" SET \"{column}\" = $1 WHERE id = $2"
                )))
                .bind(document)
                .bind(id)
                .execute(tx.conn())
                .await
                .map_err(|error| update_refused(table, column, &error))?;
            }
        }
        out.push((table, column, rows));
    }
    out.retain(|found| found.2 > 0);
    Ok(out)
}

/// The rows of one column whose text has the person's id in it: those that may name the person. They are held with
/// `hold`, as they are written back whole, and the person's own rows are left out with `own_go`.
async fn naming<'c>(
    db: impl sqlx::PgExecutor<'c>,
    table: &str,
    column: &str,
    forms: &[String],
    (hold, own_go): (bool, bool),
) -> Result<Vec<(i64, serde_json::Value)>> {
    // As JSON writes it, without the quotes around it.
    let id = serde_json::Value::from(forms.first().map_or("", String::as_str)).to_string();
    let mut query = sqlx::QueryBuilder::new(format!(
        "SELECT id::bigint, \"{column}\" FROM \"{table}\" WHERE STRPOS(LOWER(\"{column}\"::text), "
    ));
    query
        .push_bind(id.trim_matches('"').to_string())
        .push(") > 0");
    if let Some((_, owner)) = OWN_ROWS.iter().find(|(t, _)| own_go && *t == table) {
        query
            .push(format!(" AND LOWER(TRIM(\"{owner}\")) <> ALL("))
            .push_bind(forms.to_vec())
            .push(")");
    }
    query.push(" ORDER BY id");
    if hold {
        query.push(" FOR UPDATE");
    }
    Ok(query.build_query_as().fetch_all(db).await?)
}

/// The same for the leads of plans. The row is written as an edit writes it, with new digests: the old ones would
/// report the erasure as tampering. There is no audit row and no event for each plan, only the one of the erasure.
async fn touch_led(
    tx: &mut crate::db::Tx,
    forms: &[String],
    pseudo: Uuid,
    apply: bool,
) -> Result<u64> {
    let plans: Vec<PlanModel> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT * FROM plans WHERE {LED} ORDER BY id{}",
        if apply { " FOR UPDATE" } else { "" }
    )))
    .bind(forms)
    .fetch_all(tx.conn())
    .await?;
    for model in &plans {
        // Also in a preview, which so says that one cannot be read.
        let mut plan = model.to_plan().map_err(|_| {
            super::conflict(&format!(
                "the plan {} cannot be read, so its lead cannot be replaced; nothing was changed",
                model.pid
            ))
        })?;
        if apply && let Some(lead) = &plan.lead_ref {
            plan.lead_ref = Some(replacement_for(&lead.trim().to_lowercase(), pseudo));
            model
                .update_data_on(tx, &plan)
                .await
                .map_err(|error| update_refused("plans", "data", &error))?;
        }
    }
    Ok(u64::try_from(plans.len()).unwrap_or(u64::MAX))
}

/// What names the person, for an export: the table, the column and the places, each with what is around it, up to
/// `limit` for a column.
pub(super) async fn export(
    ctx: &AppContext,
    forms: &[String],
    limit: usize,
) -> Result<Vec<(&'static str, &'static str, Vec<serde_json::Value>)>> {
    let led: Vec<serde_json::Value> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT jsonb_build_object('pid', pid, 'name', name, 'lead_ref', data->>'lead_ref')
         FROM plans WHERE {LED} ORDER BY id LIMIT $2"
    )))
    .bind(forms)
    .bind(i64::try_from(limit).unwrap_or(i64::MAX))
    .fetch_all(crate::db::pool(ctx))
    .await?;
    let mut out = vec![("plans", "data", led)];
    for (table, column) in DOCUMENTS {
        let places = naming(crate::db::pool(ctx), table, column, forms, (false, false))
            .await?
            .into_iter()
            .flat_map(|(id, document)| {
                mentions(&document, forms).into_iter().map(
                    move |(at, around)| serde_json::json!({ "id": id, "at": at, "in": around }),
                )
            })
            .take(limit)
            .collect();
        out.push((table, column, places));
    }
    out.retain(|found| !found.2.is_empty());
    Ok(out)
}
