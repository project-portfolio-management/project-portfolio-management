//! The weekly portfolio-exceptions digest (NC-17). Rules in [`crate::exceptions_digest`].
//!
//! * `GET /api/exceptions/digest`: the digest as the caller would see it (the plans they can read);
//! * [`send_weekly`]: what the `exceptions_digest` task runs. It builds the digest as the system identity, so a
//!   private plan or a plan under a handling mark is never in it, and sends it as an `exceptions_digest` notification to each
//!   person in `PROJECT_PORTFOLIO_MANAGEMENT_DIGEST_RECIPIENTS` (comma-separated `person:` references). The
//!   notification goes through the recipient's own sinks and preferences like any other. A recipient who already has
//!   one from this week (Monday to Sunday of the deployment's "today") is skipped, so running the task twice, or beside the
//!   scheduler, sends once.

use std::collections::HashMap;

use crate::datetime::Date;
use crate::prelude::*;
use serde_json::json;
use uuid::Uuid;

use crate::auth::MaybeAuthUser;
use crate::exceptions_digest::{self as rules, Digest, Item, Kind};
use crate::models::_entities::{delivery_exceptions, escalations};

/// The environment variable naming who receives the weekly digest.
pub const RECIPIENTS_ENV: &str = "PROJECT_PORTFOLIO_MANAGEMENT_DIGEST_RECIPIENTS";

/// The notification kind.
const KIND: &str = "exceptions_digest";

/// The red and amber tolerance dimensions in `pictures`, and the names of the plans they are on.
fn tolerance_items(pictures: &[serde_json::Value]) -> (Vec<Item>, HashMap<Uuid, String>) {
    let mut items = Vec::new();
    let mut names: HashMap<Uuid, String> = HashMap::new();
    for p in pictures {
        let (Some(pid), Some(name)) = (
            p["plan_pid"].as_str().and_then(|s| Uuid::parse_str(s).ok()),
            p["plan_name"].as_str(),
        ) else {
            continue;
        };
        names.insert(pid, name.to_string());
        for d in p["dimensions"].as_array().into_iter().flatten() {
            let severity = match d["status"].as_str() {
                Some("red") => 0,
                Some("amber") => 2,
                _ => continue,
            };
            items.push(Item {
                kind: Kind::Tolerance,
                plan_pid: pid,
                plan_name: name.to_string(),
                summary: format!(
                    "{} tolerance {} ({}% of the limit)",
                    d["dimension"].as_str().unwrap_or("?"),
                    d["status"].as_str().unwrap_or("?"),
                    d["usage_percent"]
                ),
                severity,
            });
        }
    }
    (items, names)
}

/// Build the digest for `caller`: every red or amber tolerance, open threshold exception and live escalation on a
/// plan they can read.
///
/// # Errors
///
/// When a database statement fails.
pub(crate) async fn gather(ctx: &AppContext, caller: &MaybeAuthUser) -> Result<Digest> {
    let today = crate::tz::deployment_today();
    let (pictures, plans_not_measured) = super::tolerances::pictures(ctx, caller, None).await?;
    let (mut items, mut names) = tolerance_items(&pictures);

    // Threshold exceptions and escalations: only on plans the caller can read.
    let thresholds: Vec<delivery_exceptions::Model> = sqlx::query_as(
        "SELECT * FROM delivery_exceptions WHERE status = 'open' AND threshold_kind IS NOT NULL ORDER BY id",
    )
    .fetch_all(crate::db::pool(ctx))
    .await?;
    let live: Vec<escalations::Model> = sqlx::query_as(
        "SELECT * FROM escalations
         WHERE deleted_at IS NULL AND status IN ('open', 'acknowledged')
         ORDER BY id",
    )
    .fetch_all(crate::db::pool(ctx))
    .await?;
    let mut wanted: Vec<Uuid> = thresholds.iter().map(|t| t.plan_pid).collect();
    wanted.extend(live.iter().map(|e| e.plan_pid));
    wanted.sort();
    wanted.dedup();
    let readable = super::plan_access::readable_plans(ctx, caller, &wanted).await;
    let missing: Vec<Uuid> = wanted
        .iter()
        .copied()
        .filter(|p| readable.contains(p) && !names.contains_key(p))
        .collect();
    if !missing.is_empty() {
        for (pid, name) in sqlx::query_as::<_, (Uuid, String)>(
            "SELECT pid, name FROM plans WHERE pid = ANY($1) AND deleted_at IS NULL",
        )
        .bind(missing)
        .fetch_all(crate::db::pool(ctx))
        .await?
        {
            names.insert(pid, name);
        }
    }
    for t in thresholds {
        if let (true, Some(name)) = (readable.contains(&t.plan_pid), names.get(&t.plan_pid)) {
            items.push(Item {
                kind: Kind::Threshold,
                plan_pid: t.plan_pid,
                plan_name: name.clone(),
                summary: format!(
                    "{} threshold crossed; decide by {}",
                    t.threshold_kind.as_deref().unwrap_or("?"),
                    t.decide_by
                        .map_or_else(|| "(no date)".to_string(), |d| d.to_string())
                ),
                severity: 1,
            });
        }
    }
    for e in live {
        if let (true, Some(name)) = (readable.contains(&e.plan_pid), names.get(&e.plan_pid)) {
            let overdue = crate::escalations::is_overdue(&e.status, e.respond_by, today);
            items.push(Item {
                kind: Kind::Escalation,
                plan_pid: e.plan_pid,
                plan_name: name.clone(),
                summary: format!(
                    "escalation \"{}\" is {}{}",
                    e.title,
                    e.status,
                    if overdue { " and overdue" } else { "" }
                ),
                severity: if overdue { 0 } else { 2 },
            });
        }
    }
    let mut digest = rules::build(items, today);
    digest.plans_not_measured = plans_not_measured;
    Ok(digest)
}

/// `GET /api/exceptions/digest` — the weekly digest as the caller would see it: every red or amber tolerance, every open threshold exception and every live escalation on a plan they can read, worst first, with counts over all of them and the message a recipient would be sent.
#[debug_handler]
async fn get_digest(State(ctx): State<AppContext>, caller: MaybeAuthUser) -> Result<Response> {
    let digest = gather(&ctx, &caller).await?;
    format::json(json!({ "digest": digest, "message": rules::message(&digest) }))
}

/// Monday of the week `today` falls in.
fn week_start(today: Date) -> Option<Date> {
    today.minus_days(i64::from(today.weekday().num_days_from_monday()))
}

/// What a run of [`send_weekly`] did.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Sent {
    /// Notifications created.
    pub sent: usize,
    /// Recipients skipped because they already had this week's.
    pub already: usize,
    /// Recipients skipped because their entry is not a `person:` or `worker:` reference with a user id.
    pub unaddressable: usize,
    /// Recipients whose notification could not be written; a later run sends it.
    pub failed: usize,
}

impl Sent {
    /// Why a run is not a good one: somebody named was not told. `None` when each was sent it, had it already or has
    /// turned it off, and when nobody is named ([`nobody_named`]). Counts only, as this goes to the run record and the
    /// log, and an entry may be a person's address.
    #[must_use]
    pub fn shortfall(&self) -> Option<String> {
        (self.unaddressable > 0 || self.failed > 0).then(|| {
            format!(
                "{} sent, {} already had it, {} not addressable (not a person: or worker: reference with a user id), \
                 {} could not be sent",
                self.sent, self.already, self.unaddressable, self.failed
            )
        })
    }
}

/// What a run with no recipient configured says for itself: nobody was to be told, so it is not a failure.
#[must_use]
pub fn nobody_named() -> String {
    format!("no recipients: {RECIPIENTS_ENV} names nobody")
}

/// Send the digest of the week `on` is in to each configured recipient who has not had one since that week began. A run
/// that is tried again names the day of its first run, so one that failed on a Sunday is not a new week's on Monday. One
/// recipient's failure does not keep the others from theirs; it is counted, and that recipient still has not had it.
///
/// # Errors
///
/// When a database statement fails.
pub async fn send_weekly(ctx: &AppContext, recipients: &[String], on: Date) -> Result<Sent> {
    let mut out = Sent::default();
    if recipients.is_empty() {
        return Ok(out);
    }
    let digest = gather(ctx, &super::tolerances::system_caller()).await?;
    let message = rules::message(&digest);
    let monday = week_start(on).ok_or_else(|| Error::string("no such week"))?;
    for who in recipients {
        if crate::notification_prefs::recipient_sub(who).is_none() {
            out.unaddressable += 1;
            continue;
        }
        match tell(ctx, who, monday, &message).await {
            Ok(Told::Now) => out.sent += 1,
            Ok(Told::Before) => out.already += 1,
            Ok(Told::OptedOut) => {}
            Err(error) => {
                out.failed += 1;
                tracing::warn!(%error, "a recipient's exceptions digest could not be written");
            }
        }
    }
    Ok(out)
}

/// What [`tell`] found or did.
enum Told {
    /// The digest was written.
    Now,
    /// The recipient has had one since the week began.
    Before,
    /// The recipient does not want it.
    OptedOut,
}

/// Write one recipient's digest and its deliveries, together or not at all, unless they have had one since `monday`. One
/// sender at a time for a recipient, from the look to the write, so the scheduler and a cron task at one moment send one.
async fn tell(ctx: &AppContext, who: &str, monday: Date, message: &str) -> Result<Told> {
    let mut tx = crate::db::begin(ctx).await?;
    super::advisory_lock_on(&mut tx, KIND, who).await?;
    let last: Option<crate::datetime::Timestamp> = sqlx::query_scalar(
        "SELECT max(created_at) FROM notifications WHERE recipient_ref = $1 AND kind = $2",
    )
    .bind(who)
    .bind(KIND)
    .fetch_one(tx.conn())
    .await?;
    let zone = crate::tz::today_zone();
    if last.is_some_and(|at| crate::tz::deployment_today_at(at, zone) >= monday) {
        return Ok(Told::Before);
    }
    let written = crate::models::capabilities::notify_whole(
        &mut tx,
        who,
        "portfolio",
        Uuid::nil(),
        KIND,
        message,
    )
    .await?;
    tx.commit().await?;
    Ok(if written.is_some() {
        Told::Now
    } else {
        Told::OptedOut
    })
}

/// The recipients named in [`RECIPIENTS_ENV`].
#[must_use]
pub fn recipients() -> Vec<String> {
    std::env::var(RECIPIENTS_ENV)
        .unwrap_or_default()
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

/// The routes.
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/exceptions/digest", get(get_digest))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_week_starts_on_monday() {
        let monday = Date::from_ymd_opt(2026, 10, 26).unwrap();
        assert_eq!(week_start(monday), Some(monday));
        let sunday = Date::from_ymd_opt(2026, 11, 1).unwrap();
        assert_eq!(week_start(sunday), Some(monday));
    }
}
