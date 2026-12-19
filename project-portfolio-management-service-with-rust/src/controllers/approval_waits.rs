//! How long approvals wait, and where (OF-4 step 1). Rules in [`crate::approvals`].
//!
//! `GET /api/approval-waits` reads the approval requests (PL-1) and the processes they belong to (PL-2): what is
//! waiting now and on which step, how many approval steps each process has, and the usual wait of those decided.
//!
//! Every step names one person, so a wait must not be traceable to them (OF-P4). A figure needs `MIN_GROUP_PEOPLE`
//! different people, each counted once; the period is whole months and not the caller's to choose, as a narrow one
//! would show one decision; the steps of a process are shown only when every one of them qualifies, as the one left
//! out could be had by subtraction; and a `usual_days` that is withheld looks the same as one that does not exist. The
//! title of a step is shown as it was written.

use std::collections::BTreeMap;

use crate::datetime::Date;
use crate::prelude::*;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::approvals as rules;
use crate::auth::{AuthUser, MaybeAuthUser};
use crate::models::_entities::DateTimeWithTimeZone;

/// Most waiting requests in one answer; `waiting_total` counts them all.
const MAX_LISTED: usize = 500;

/// The route.
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/approval-waits", get(waits))
}

/// One request, with the plan its subject belongs to and the process it is a step of.
#[derive(Debug, sqlx::FromRow)]
struct Request {
    /// The request.
    pid: Uuid,
    /// What kind of record is to be approved.
    subject_kind: String,
    /// The record.
    subject_pid: Uuid,
    /// The plan the record belongs to; none for a record of no plan.
    plan_pid: Option<Uuid>,
    /// When it was asked.
    created_at: DateTimeWithTimeZone,
    /// When it was decided; none while it waits.
    decided_at: Option<DateTimeWithTimeZone>,
    /// Who decided it. Counted, never shown.
    decided_by: Option<String>,
    /// For a step of a process, the process.
    process_pid: Option<Uuid>,
    /// For a step of a process, its place.
    process_step: Option<i32>,
    /// For a step of a process, its title.
    step: Option<String>,
}

/// The pending requests and those decided in about the period, on records that still exist. The plan of each is found
/// as `discussion::resolve_subject` finds it.
async fn requests(ctx: &AppContext, from: Date, to: Date) -> Result<Vec<Request>> {
    Ok(sqlx::query_as(
        concat!(
        "SELECT a.pid, a.subject_kind, a.subject_pid, s.plan_pid, a.created_at, a.decided_at, a.decided_by,
                e.process_pid, a.process_step, CASE WHEN e.pid IS NOT NULL THEN a.message END AS step
         FROM approval_requests a
         JOIN LATERAL (
",
        super::approvals::subject_plan!(),
        "         ) s ON TRUE
         LEFT JOIN process_executions e ON e.pid = a.process_execution_pid
         WHERE a.status = 'pending'
            OR (a.status IN ('approved', 'rejected') AND a.decided_by IS NOT NULL
                AND a.decided_at >= $1::date - 1 AND a.decided_at < $2::date + 2)
         ORDER BY a.created_at, a.id",
    ),
    )
    .bind(from)
    .bind(to)
    .fetch_all(crate::db::pool(ctx))
    .await?)
}

/// The days each decided request waited, and who decided it.
type Facts<'a> = Vec<(i32, &'a str)>;

/// The requests, sorted into what is measured and what still waits.
#[derive(Debug, Default)]
struct Sorted<'a> {
    /// Decided in the period as a step of a process: by process, then by the step's title.
    steps: BTreeMap<Uuid, BTreeMap<&'a str, Facts<'a>>>,
    /// Decided in the period outside a process: by the kind of record asked about.
    one_off: BTreeMap<&'a str, Facts<'a>>,
    /// Still open.
    waiting: Vec<&'a Request>,
}

/// The day of an instant in a time zone.
fn day(at: DateTimeWithTimeZone, zone: crate::tz::Tz) -> Date {
    crate::tz::local_today(at.into(), zone)
}

/// Sorts the requests; one decided outside the period is dropped. A day is a day in `zone`.
fn sort(rows: &[Request], (from, to): (Date, Date), zone: crate::tz::Tz) -> Sorted<'_> {
    let mut out = Sorted::default();
    for r in rows {
        let (Some(decided_at), Some(by)) = (r.decided_at, r.decided_by.as_deref()) else {
            out.waiting.push(r);
            continue;
        };
        let decided_on = day(decided_at, zone);
        if decided_on < from || decided_on > to {
            continue;
        }
        let waited = (decided_on - day(r.created_at, zone)).num_days().max(0);
        let fact = (i32::try_from(waited).unwrap_or(i32::MAX), by);
        match r.process_pid {
            Some(process) => out
                .steps
                .entry(process)
                .or_default()
                .entry(r.step.as_deref().unwrap_or_default())
                .or_default()
                .push(fact),
            None => out.one_off.entry(&r.subject_kind).or_default().push(fact),
        }
    }
    out
}

/// The usual wait over a process, and of each of its steps: the steps only when every one that has decisions may be
/// shown. Null is withheld, or none decided; which of the two is not said.
fn process_waits(
    steps: Option<&BTreeMap<&str, Facts<'_>>>,
    min_people: usize,
) -> (Option<i64>, Option<Value>) {
    let Some(steps) = steps else {
        return (None, None);
    };
    let all: Facts<'_> = steps.values().flatten().copied().collect();
    let each: Option<Vec<Value>> = steps
        .iter()
        .map(|(step, facts)| {
            rules::usual_wait(facts, min_people)
                .map(|days| json!({ "step": step, "usual_days": days }))
        })
        .collect();
    (rules::usual_wait(&all, min_people), each.map(Value::from))
}

/// `GET /api/approval-waits` — how long approvals wait and where, over the records you can read.
#[debug_handler]
async fn waits(State(ctx): State<AppContext>, AuthUser(claims): AuthUser) -> Result<Response> {
    let caller = MaybeAuthUser(Some(claims));
    let today = crate::tz::deployment_today();
    let period = rules::wait_period(today).ok_or_else(|| Error::string("no period for today"))?;
    let mut rows = requests(&ctx, period.0, period.1).await?;
    // Records of plans the caller cannot read are left out without a trace.
    let mut plans: Vec<Uuid> = rows.iter().filter_map(|r| r.plan_pid).collect();
    plans.sort();
    plans.dedup();
    let readable = super::plan_access::readable_plans(&ctx, &caller, &plans).await;
    rows.retain(|r| r.plan_pid.is_none_or(|p| readable.contains(&p)));

    let sorted = sort(&rows, period, crate::tz::today_zone());
    let mut pids: Vec<Uuid> = sorted
        .waiting
        .iter()
        .filter_map(|r| r.process_pid)
        .collect();
    pids.extend(sorted.steps.keys());
    let processes: Vec<(Uuid, String, i32, i64)> = sqlx::query_as(
        "SELECT p.pid, p.name, p.current_version,
                (SELECT COUNT(*) FROM json_array_elements(v.steps) s WHERE s ->> 'kind' = 'approve')
         FROM processes p JOIN process_versions v ON v.process_pid = p.pid AND v.version = p.current_version
         WHERE p.pid = ANY($1) ORDER BY p.name, p.id",
    )
    .bind(&pids)
    .fetch_all(crate::db::pool(&ctx))
    .await?;

    let min_people = crate::effort::min_group_people();
    let processes: Vec<Value> = processes
        .iter()
        .filter_map(|(pid, name, version, approval_steps)| {
            let (usual, steps) = process_waits(sorted.steps.get(pid), min_people);
            // One with nothing open and no figure is left out: to list it would say that too few people decided.
            (usual.is_some() || sorted.waiting.iter().any(|r| r.process_pid == Some(*pid))).then(|| json!({ "process_pid": pid, "process": name, "version": version, "approval_steps": approval_steps,
                "usual_days": usual, "steps": steps }))
        })
        .collect();
    let one_off: Vec<Value> = sorted
        .one_off
        .iter()
        .filter_map(|(kind, facts)| {
            rules::usual_wait(facts, min_people)
                .map(|days| json!({ "subject_kind": kind, "usual_days": days }))
        })
        .collect();
    let waiting: Vec<Value> = sorted
        .waiting
        .iter()
        .take(MAX_LISTED)
        .map(|r| {
            let asked_on = day(r.created_at, crate::tz::today_zone());
            json!({ "pid": r.pid, "subject_kind": r.subject_kind, "subject_pid": r.subject_pid, "plan_pid": r.plan_pid,
                "process_pid": r.process_pid, "step_index": r.process_step, "step": r.step,
                "asked_on": asked_on, "days_so_far": (today - asked_on).num_days().max(0) })
        })
        .collect();
    format::json(json!({
        "period": { "from": period.0, "to": period.1 },
        "days": "calendar",
        "min_people": min_people,
        "waiting": waiting,
        "waiting_total": sorted.waiting.len(),
        "processes": processes,
        "one_off": one_off,
        "note": "waiting is as of now, oldest first; a request still open has no wait yet, not one of zero, and is in no figure. usual_days is over the requests decided in the period, the twelve whole months before this one, which cannot be changed. It is the median of the medians of the people who decided, in whole days, and is given only where at least min_people of them did. Where there is none, too few people decided or nothing was decided, and which of the two is not said. The steps of a process, by their titles, are given only when all that have decisions qualify. processes has those with a request that is open or with a usual_days; approval_steps counts the current version's. A withdrawn request is not counted. There is no target and no ranking.",
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::datetime::{OffsetDateTime, Timestamp};

    // A month ends at midnight where the deployment is, not at midnight UTC: here eleven hours before it.
    #[test]
    fn a_period_ends_at_midnight_in_the_zone() {
        let auckland: crate::tz::Tz = "Pacific/Auckland".parse().expect("a zone");
        let period = (
            Date::from_ymd_opt(2026, 11, 1).expect("a date"),
            Date::from_ymd_opt(2026, 11, 30).expect("a date"),
        );
        let decided = |d, h, min| {
            let at = |d| {
                let at = Timestamp::with_ymd_and_hms(2026, 11, d, h, min, 0).unwrap();
                OffsetDateTime::from(at)
            };
            Request {
                pid: Uuid::nil(),
                subject_kind: "idea".into(),
                subject_pid: Uuid::nil(),
                plan_pid: None,
                created_at: at(d - 1),
                decided_at: Some(at(d)),
                decided_by: Some("a".into()),
                process_pid: None,
                process_step: None,
                step: None,
            }
        };
        let waited = |row: Request, zone| -> Vec<i32> {
            let rows = [row];
            let sorted = sort(&rows, period, zone);
            sorted.one_off.values().flatten().map(|f| f.0).collect()
        };
        assert_eq!(waited(decided(30, 10, 59), auckland), [1]);
        assert!(waited(decided(30, 11, 0), auckland).is_empty());
        assert_eq!(waited(decided(30, 11, 0), crate::tz::Tz::UTC), [1]);
    }
}
