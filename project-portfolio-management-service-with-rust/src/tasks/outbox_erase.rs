//! `outbox_erase` task: blank the payload of a record's outbox events that hold text that should never have been typed
//! (OA-10, `operations/free-text.md`).
//!
//! ```text
//! cargo run -- task outbox_erase key:<pid> text:<words>                                   # dry run: lists them
//! cargo run -- task outbox_erase key:<pid> text:<words> apply:true by:<who> reason:<code>  # erased, recorded
//! ```
//!
//! The outbox is kept with no end date and only ever appended to (the retention schedule's `EVT` class): the one removal
//! is `axa::outbox::erase`, which blanks one event's payload and keeps who did it and why in the outbox's record. This task
//! finds the events of one record (`key`, the record's pid) with a string value in their payload that holds `text`
//! (exactly as written: case and Unicode form count; keys are not searched, but a word such as `created` matches the
//! event's kind, so read the dry run), lists them, and with
//! `apply:true` erases them all in one transaction, with an `outbox_erased` audit row naming the events, who and why
//! (never the text). An erased event is never published again; one already delivered
//! stays with whoever received it. A payload sealed at rest cannot be searched, so such events are counted, not erased.
//! An event a relay is sending at that moment is refused, and nothing is erased: run it again.

use crate::prelude::*;

/// What one run is asked to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ask {
    /// The record's pid, as the outbox's `key`.
    pub key: String,
    /// The text to look for in each payload, exactly as written.
    pub text: String,
    /// Who erases and why (`None` for a dry run).
    pub erase: Option<(String, String)>,
}

/// What one run found and did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    /// The events whose payload holds the text, oldest first: `(event id, kind)`.
    pub found: Vec<(uuid::Uuid, String)>,
    /// The record's events whose payload is sealed, which could not be searched.
    pub sealed: i64,
    /// Events erased; `0` on a dry run.
    pub erased: u64,
}

/// Reads the arguments.
///
/// # Errors
///
/// An unknown argument, no `key` or `text`, a `text` under three characters, or `apply:true` without `by` and `reason`.
pub fn ask<'a>(args: impl IntoIterator<Item = (&'a String, &'a String)>) -> Result<Ask> {
    let (mut key, mut text, mut apply, mut by, mut reason) = (None, None, false, None, None);
    for (name, value) in args {
        match name.as_str() {
            "key" => key = Some(value.trim().to_string()),
            "text" => text = Some(value.clone()),
            "apply" => {
                apply = matches!(
                    value.trim().to_ascii_lowercase().as_str(),
                    "true" | "yes" | "1"
                );
            }
            "by" => by = Some(value.trim().to_string()),
            "reason" => reason = Some(value.trim().to_string()),
            _ => return Err(Error::string(&format!("unknown argument {name:?}"))),
        }
    }
    let key = key
        .filter(|k| uuid::Uuid::parse_str(k).is_ok())
        .ok_or_else(|| Error::string("key:<pid> is needed, and must be the record's UUID"))?;
    // A short text would match payloads it was not meant for.
    let text = text
        .filter(|t| t.chars().count() >= 3)
        .ok_or_else(|| Error::string("text:<words> of at least three characters is needed"))?;
    let erase = if apply {
        match (by, reason) {
            (Some(by), Some(reason)) if !by.is_empty() && !reason.is_empty() => Some((by, reason)),
            _ => {
                return Err(Error::string(
                    "apply:true needs by:<who> and reason:<code>, which the outbox's record keeps on each erasure",
                ));
            }
        }
    } else {
        None
    };
    Ok(Ask { key, text, erase })
}

/// Lists the record's events that hold the text and, when asked, erases them in one transaction.
///
/// # Errors
///
/// A failed statement, `by` or `reason` refused by the record, or an event being sent at that moment.
pub async fn run(ctx: &AppContext, ask: &Ask) -> Result<Report> {
    let found: Vec<(uuid::Uuid, String)> = sqlx::query_as(
        "SELECT e.event_id, e.kind FROM axa_outbox_events e JOIN axa_outbox_payloads p ON p.event_id = e.event_id
         WHERE e.key = $1 AND p.payload IS NOT NULL
           AND EXISTS (SELECT 1 FROM jsonb_path_query(p.payload, 'strict $.**') v
                       WHERE jsonb_typeof(v) = 'string' AND strpos(v #>> '{}', $2) > 0)
         ORDER BY e.id",
    )
    .bind(&ask.key)
    .bind(&ask.text)
    .fetch_all(crate::db::pool(ctx))
    .await?;
    let sealed: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM axa_outbox_events e JOIN axa_outbox_payloads p ON p.event_id = e.event_id
         WHERE e.key = $1 AND p.sealed IS NOT NULL",
    )
    .bind(&ask.key)
    .fetch_one(crate::db::pool(ctx))
    .await?;
    let mut erased = 0;
    if let Some((by, reason)) = &ask.erase {
        let outbox_err = |e: sqlx::Error| Error::string(&format!("outbox: {e}"));
        let mut tx = crate::db::begin(ctx).await.map_err(outbox_err)?;
        // Only the events this run blanked: one blanked meanwhile by another run is not this erasure's.
        let mut erased_ids: Vec<String> = Vec::new();
        for (event, _) in &found {
            if tx
                .erase_outbox(*event, by, reason)
                .await
                .map_err(outbox_err)?
            {
                erased += 1;
                erased_ids.push(event.to_string());
            }
        }
        // On the audit trail too, in the same transaction: which events, by whom and why, never the text erased.
        if erased > 0 {
            let entity =
                uuid::Uuid::parse_str(&ask.key).map_err(|_| Error::string("key is not a UUID"))?;
            crate::models::audit_logs::Model::record_on(
                tx.conn(),
                entity,
                "outbox_erased",
                Some(by.as_str()),
                Some(serde_json::json!({ "events": erased_ids, "reason": reason })),
            )
            .await?;
        }
        tx.commit().await.map_err(outbox_err)?;
    }
    Ok(Report {
        found,
        sealed,
        erased,
    })
}

/// The `outbox_erase` CLI task.
pub struct OutboxErase;

#[async_trait]
impl Task for OutboxErase {
    /// Task metadata for the command line.
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "outbox_erase".to_string(),
            detail: "Blank the payload of a record's outbox events that hold some text. Dry run unless apply:true. \
                     Args: key:<pid> text:<words> [apply:true by:<who> reason:<code>]."
                .to_string(),
        }
    }

    /// Lists the events, and erases them with `apply:true`.
    ///
    /// # Errors
    ///
    /// As [`ask`] and [`run`].
    async fn run(&self, ctx: &AppContext, vars: &task::Vars) -> Result<()> {
        let ask = ask(&vars.cli)?;
        let report = run(ctx, &ask).await?;
        println!(
            "{}: {} event(s) of {} hold the text",
            if ask.erase.is_some() {
                "outbox erase (APPLIED)"
            } else {
                "outbox erase (dry run: nothing changed; add apply:true by:<who> reason:<code>)"
            },
            report.found.len(),
            ask.key
        );
        for (event, kind) in &report.found {
            println!("  {event} {kind}");
        }
        if report.sealed > 0 {
            println!(
                "{} sealed payload(s) of this record could not be searched",
                report.sealed
            );
        }
        if ask.erase.is_some() {
            println!("{} erased", report.erased);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    const PID: &str = "3f2c6b7e-0000-4000-8000-0000000000a1";

    fn args(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect()
    }

    #[test]
    fn it_is_a_dry_run_unless_asked_and_names_who_and_why_when_it_is() {
        let dry = ask(&args(&[("key", PID), ("text", "Zebedee")])).unwrap();
        assert_eq!(dry.erase, None);
        assert!(
            ask(&args(&[
                ("key", PID),
                ("text", "Zebedee"),
                ("apply", "true")
            ]))
            .is_err()
        );
        let applied = ask(&args(&[
            ("key", PID),
            ("text", "Zebedee"),
            ("apply", "true"),
            ("by", "ops-test"),
            ("reason", "withdrawn_name"),
        ]))
        .unwrap();
        assert_eq!(
            applied.erase,
            Some(("ops-test".into(), "withdrawn_name".into()))
        );
    }

    #[test]
    fn it_needs_a_record_and_a_text_long_enough_to_mean_something() {
        assert!(ask(&args(&[("text", "Zebedee")])).is_err(), "no key");
        assert!(
            ask(&args(&[("key", "p1"), ("text", "Zebedee")])).is_err(),
            "a key that is not a UUID"
        );
        assert!(ask(&args(&[("key", PID)])).is_err(), "no text");
        assert!(
            ask(&args(&[("key", PID), ("text", "Ze")])).is_err(),
            "too short"
        );
        assert!(
            ask(&args(&[("key", PID), ("text", "Zebedee"), ("other", "x")])).is_err(),
            "unknown"
        );
    }
}
