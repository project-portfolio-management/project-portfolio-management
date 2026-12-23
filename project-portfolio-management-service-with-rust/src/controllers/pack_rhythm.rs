//! The monthly rhythm of the director pack (DP-12): **a schedule drafts, the portfolio office reviews, a
//! person issues, and subscribers are told with a link.**
//!
//! * The schedule only ever drafts. It has no way to issue: the issue route needs a person's token
//!   (`access=admin` or `directorpack=issuer`), and a pack the schedule drafted needs a review first.
//! * It drafts the month that just ended, with the cut-off at that month's last day, so what it drafts
//!   covers its whole period. A draft made earlier (by hand, with an earlier cut-off) is marked **stale**.
//! * The sweep claims a due schedule ([`crate::work_attempts`]) and moves its next date in the transaction that stores the
//!   draft, so a ticker and a cron cannot draft twice, a missed run drafts once, and a run that fails is tried
//!   again (five attempts; AU-138).
//! * A notice carries the period, the audience, the version and a link. It never carries the body.

use super::refuse;
use crate::datetime::{Date, Timestamp};
use crate::prelude::*;
use axum::http::StatusCode;
use serde::Deserialize;
use uuid::Uuid;

use super::director_packs::{
    NewDraft, any_of_period, body_of, caller_audiences, caller_power, find, insert_draft_on, need,
};
use super::unprocessable_entity as unprocessable;
use crate::auth::MaybeAuthUser;
use crate::director_pack::{self as rules, Power};
use crate::models::_entities::{
    director_pack_schedules as schedules, director_pack_subscriptions as subs,
    director_packs as packs,
};
use crate::work_attempts;

/// One schedule by pid, if there is one.
async fn find_schedule(ctx: &AppContext, pid: Uuid) -> Result<Option<schedules::Model>> {
    Ok(
        sqlx::query_as("SELECT * FROM director_pack_schedules WHERE pid = $1 LIMIT 1")
            .bind(pid)
            .fetch_optional(crate::db::pool(ctx))
            .await?,
    )
}
use crate::models::audit_logs::Model as AuditModel;

/// The routes.
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/director-pack-schedules", get(list_schedules))
        .add("/director-pack-schedules", post(create_schedule))
        .add("/director-pack-schedules/sweep", post(sweep))
        .add("/director-pack-schedules/{pid}", put(update_schedule))
        .add("/director-packs/{pid}/review", post(review))
        .add("/director-pack-subscriptions", get(list_subscriptions))
        .add("/director-pack-subscriptions", put(set_subscription))
}

/// JSON view of a director-pack schedule row, including its next run date and the outcome of its last run.
fn schedule_json(s: &schedules::Model) -> serde_json::Value {
    serde_json::json!({
        "pid": s.pid, "audience": s.audience, "day_of_month": s.day_of_month,
        "next_run_date": s.next_run_date, "enabled": s.enabled,
        "last_run_on": s.last_run_on, "last_result": s.last_result,
    })
}

/// Request body creating a monthly director-pack schedule.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct NewSchedule {
    /// Audience the drafted pack is for; must be a known audience or `org:<pid>` of an active organization.
    audience: String,
    /// Day of the month the schedule runs on; see `first_run` for how the next date is chosen.
    day_of_month: i32,
}

/// The first run date strictly after `today`, on `day` of a month (the same rule the report schedules use).
fn first_run(day: i32, today: Date) -> Option<Date> {
    let anchor = Date::from_ymd_opt(today.year(), today.month(), u32::try_from(day).ok()?)?;
    crate::report_schedules::next_after("monthly", anchor, today)
        .filter(|d| *d > today)
        .map(|d| {
            // next_after is strictly after `today`; if this month's day is still ahead it is this month.
            if anchor > today { anchor } else { d }
        })
}

/// `POST /api/director-pack-schedules` — draft the pack for an audience on a day of each month.
#[debug_handler]
async fn create_schedule(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Json(b): Json<NewSchedule>,
) -> Result<Response> {
    let actor = need(&caller, Power::Editor)?;
    if !super::organizations::audience_valid(&ctx, &b.audience).await? {
        return Err(unprocessable(&format!(
            "audience must be one of {:?}, or org:<pid> of an active organization",
            rules::AUDIENCES
        )));
    }
    if !(1..=28).contains(&b.day_of_month) {
        return Err(unprocessable(
            "day_of_month must be 1 to 28, so that every month has it",
        ));
    }
    let today = crate::tz::deployment_today();
    let next = first_run(b.day_of_month, today).ok_or_else(|| unprocessable("no such day"))?;
    // The row and its audit row in one transaction (before SQ-1 batch 4 they were two statements on the pool).
    let mut tx = crate::db::begin(&ctx).await?;
    let row: schedules::Model = sqlx::query_as(
        "INSERT INTO director_pack_schedules (pid, audience, day_of_month, next_run_date, enabled, created_by)
         VALUES ($1, $2, $3, $4, TRUE, $5)
         RETURNING *",
    )
    .bind(Uuid::new_v4())
    .bind(&b.audience)
    .bind(b.day_of_month)
    .bind(next)
    .bind(&actor)
    .fetch_one(tx.conn())
    .await
    .map_err(|e| {
        if e.to_string().contains("dps_one_per_audience") {
            refuse(
                StatusCode::CONFLICT,
                "conflict",
                "that audience already has a schedule; change it instead",
            )
        } else {
            e.into()
        }
    })?;
    AuditModel::record_on(
        tx.conn(),
        row.pid,
        "director_pack_schedule_created",
        Some(&actor),
        Some(serde_json::json!({ "audience": b.audience, "day_of_month": b.day_of_month })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(schedule_json(&row))
}

/// `GET /api/director-pack-schedules`.
#[debug_handler]
async fn list_schedules(State(ctx): State<AppContext>, caller: MaybeAuthUser) -> Result<Response> {
    need(&caller, Power::Editor)?;
    let rows: Vec<schedules::Model> =
        sqlx::query_as("SELECT * FROM director_pack_schedules ORDER BY audience")
            .fetch_all(crate::db::pool(&ctx))
            .await?;
    format::json(
        serde_json::json!({ "schedules": rows.iter().map(schedule_json).collect::<Vec<_>>() }),
    )
}

/// Request body changing a schedule; absent fields are left as they are.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct UpdateSchedule {
    /// Switch the schedule on or off.
    #[serde(default)]
    enabled: Option<bool>,
    /// Move the schedule to a different day of the month.
    #[serde(default)]
    day_of_month: Option<i32>,
}

/// `PUT /api/director-pack-schedules/{pid}` — switch it off or on, or move its day.
#[debug_handler]
async fn update_schedule(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<Uuid>,
    Json(b): Json<UpdateSchedule>,
) -> Result<Response> {
    let actor = need(&caller, Power::Editor)?;
    let row = find_schedule(&ctx, pid).await?.ok_or(Error::NotFound)?;
    // Only the fields given are written; with none, the row is read back unchanged (as the empty update did before
    // SQ-1).
    let mut q = sqlx::QueryBuilder::<sqlx::Postgres>::new("UPDATE director_pack_schedules SET ");
    let mut set = q.separated(", ");
    let mut any = false;
    if let Some(e) = b.enabled {
        set.push("enabled = ").push_bind_unseparated(e);
        any = true;
    }
    if let Some(d) = b.day_of_month {
        if !(1..=28).contains(&d) {
            return Err(unprocessable(
                "day_of_month must be 1 to 28, so that every month has it",
            ));
        }
        let next = first_run(d, crate::tz::deployment_today())
            .ok_or_else(|| unprocessable("no such day"))?;
        set.push("day_of_month = ").push_bind_unseparated(d);
        set.push("next_run_date = ").push_bind_unseparated(next);
        any = true;
    }
    q.push(" WHERE id = ")
        .push_bind(row.id)
        .push(" RETURNING *");
    // The change and its audit row in one transaction (before SQ-1 batch 4 they were two statements on the pool).
    let mut tx = crate::db::begin(&ctx).await?;
    let row: schedules::Model = if any {
        q.build_query_as().fetch_one(tx.conn()).await?
    } else {
        sqlx::query_as("SELECT * FROM director_pack_schedules WHERE id = $1 LIMIT 1")
            .bind(row.id)
            .fetch_one(tx.conn())
            .await?
    };
    AuditModel::record_on(
        tx.conn(),
        row.pid,
        "director_pack_schedule_updated",
        Some(&actor),
        None,
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(schedule_json(&row))
}

/// What a sweep did.
#[derive(Debug, Default)]
pub struct Swept {
    /// The drafts made.
    pub drafted: Vec<Uuid>,
    /// Schedules that were due but had nothing to draft (the pack for that month already exists).
    pub skipped: usize,
    /// Schedules whose draft failed; each is tried again, up to [`crate::work_attempts::MAX_ATTEMPTS`].
    pub failed: usize,
}

/// Draft, for every due schedule, the pack for the month that just ended. **Never issues.** A draft that fails leaves
/// its schedule due and is tried again; after the last attempt the schedule moves to its next month and says so.
///
/// # Errors
///
/// When a database statement outside a draft fails.
pub async fn run_due(ctx: &AppContext, today: Date) -> Result<Swept> {
    let due: Vec<schedules::Model> = sqlx::query_as(
        "SELECT * FROM director_pack_schedules WHERE enabled = TRUE AND next_run_date <= $1 ORDER BY id",
    )
    .bind(today)
    .fetch_all(crate::db::pool(ctx))
    .await?;
    let mut out = Swept::default();
    for s in due {
        // No first run and no date 28 days on (past the last date a `Date` holds): the schedule is left as it is.
        let Some(next) = first_run(s.day_of_month, today).or_else(|| today.plus_days(28)) else {
            continue;
        };
        let run = Run {
            schedule: &s,
            today,
            next,
            period: rules::previous_period(today),
            item: work_attempts::Item {
                work: work_attempts::Work::DirectorPack,
                subject: s.pid,
                due: s.next_run_date,
            },
        };
        let Some(attempt) = work_attempts::claim(ctx, run.item).await? else {
            continue;
        };
        let result = if attempt > work_attempts::MAX_ATTEMPTS {
            Err(work_attempts::stopped())
        } else {
            draft_scheduled(ctx, &run).await
        };
        match result {
            Ok(Drafted::Pack(p)) => out.drafted.push(p),
            Ok(Drafted::Exists) => out.skipped += 1,
            Ok(Drafted::Moved) => {}
            Err(e) => {
                out.failed += 1;
                let period = &run.period;
                tracing::warn!(audience = %s.audience, period, attempt, error = %e, "a scheduled director pack was not drafted");
                match work_attempts::failed(ctx, run.item, attempt).await? {
                    work_attempts::After::Again => {
                        sqlx::query(
                            "UPDATE director_pack_schedules SET last_result = $1 WHERE pid = $2",
                        )
                        .bind(format!("failed {period}: {e}; it will be tried again"))
                        .bind(s.pid)
                        .execute(crate::db::pool(ctx))
                        .await?;
                    }
                    work_attempts::After::GiveUp => give_up(ctx, &run, &e.to_string()).await?,
                    work_attempts::After::Taken => {}
                }
            }
        }
    }
    Ok(out)
}

/// One due schedule and what its run would write.
struct Run<'a> {
    /// The schedule as read.
    schedule: &'a schedules::Model,
    /// The day of the sweep.
    today: Date,
    /// The schedule's next date once this run is done.
    next: Date,
    /// The period to draft.
    period: String,
    /// The work claimed.
    item: work_attempts::Item,
}

/// How a scheduled draft ended.
enum Drafted {
    /// A new pack.
    Pack(Uuid),
    /// The period already had a pack for the audience.
    Exists,
    /// Another sweep, or a person who changed the schedule, moved its date first: nothing was written.
    Moved,
}

/// Move the schedule to its next date with the result, if it still has the date this run read. `false` otherwise.
async fn move_on(tx: &mut crate::db::Tx, run: &Run<'_>, result: &str) -> Result<bool> {
    let moved = sqlx::query(
        "UPDATE director_pack_schedules SET next_run_date = $1, last_run_on = $2, last_result = $3
         WHERE pid = $4 AND next_run_date = $5 AND enabled = TRUE",
    )
    .bind(run.next)
    .bind(run.today)
    .bind(result)
    .bind(run.schedule.pid)
    .bind(run.schedule.next_run_date)
    .execute(tx.conn())
    .await?;
    work_attempts::done(tx, run.item).await?;
    Ok(moved.rows_affected() == 1)
}

/// This run's draft is finished, and another sweeper has given the period up meanwhile, for whatever reason: put the
/// result in the place of that one. Only a sweep writes `last_run_on`, and the run before this one was before this one's
/// date, so a day from that date on says that a sweep closed this run. `false` when none did (a person changed the
/// schedule), or when the period has a pack by now.
async fn take_back(tx: &mut crate::db::Tx, run: &Run<'_>, result: &str) -> Result<bool> {
    let given_up = sqlx::query(
        "UPDATE director_pack_schedules SET last_result = $1
         WHERE pid = $2 AND enabled = TRUE AND audience = $3 AND last_run_on >= $4
           AND NOT EXISTS (SELECT 1 FROM director_packs WHERE period = $5 AND audience = $3)",
    )
    .bind(result)
    .bind(run.schedule.pid)
    .bind(&run.schedule.audience)
    .bind(run.schedule.next_run_date)
    .bind(&run.period)
    .execute(tx.conn())
    .await?;
    Ok(given_up.rows_affected() == 1)
}

/// What a schedule says of a period it gave up on.
fn gave_up(period: &str, why: &str) -> String {
    format!(
        "failed {period}: {why}; given up after {} attempts",
        work_attempts::MAX_ATTEMPTS
    )
}

/// Draft the pack for the run's period unless one already exists. The cut-off is the last second of the period, in the deployment's time zone, so the draft covers it all; the origin is `scheduled` so it needs a review before issue. The pack, its origin and the schedule's next date are one transaction.
async fn draft_scheduled(ctx: &AppContext, run: &Run<'_>) -> Result<Drafted> {
    let (period, audience) = (run.period.as_str(), run.schedule.audience.as_str());
    if any_of_period(ctx, period, audience).await?.is_some() {
        let mut tx = crate::db::begin(ctx).await?;
        let result = format!("skipped {period}: a pack for it already exists");
        let moved = move_on(&mut tx, run, &result).await?;
        tx.commit().await?;
        return Ok(if moved {
            Drafted::Exists
        } else {
            Drafted::Moved
        });
    }
    let end = rules::period_end(period).ok_or_else(|| Error::string("bad period"))?;
    let cut_off = crate::tz::end_of_day(end, crate::tz::today_zone())
        .ok_or_else(|| Error::string("bad cut-off"))?;
    let new = NewDraft {
        actor: "schedule",
        period,
        audience,
        version: 1,
        supersedes: None,
        cut_off,
        note: None,
        origin: "scheduled",
        event: "director_pack_drafted_by_schedule",
    };
    let (pid, body) = body_of(ctx, &new).await?;
    let mut tx = crate::db::begin(ctx).await?;
    let result = format!("drafted {period}");
    let keep = move_on(&mut tx, run, &result).await? || take_back(&mut tx, run, &result).await?;
    if keep {
        insert_draft_on(&mut tx, &new, pid, body).await?;
    }
    tx.commit().await?;
    Ok(if keep {
        Drafted::Pack(pid)
    } else {
        Drafted::Moved
    })
}

/// The last attempt failed: the schedule moves to its next month and says why there is no pack for this one.
async fn give_up(ctx: &AppContext, run: &Run<'_>, why: &str) -> Result<()> {
    let mut tx = crate::db::begin(ctx).await?;
    let period = &run.period;
    if move_on(&mut tx, run, &gave_up(period, why)).await? {
        AuditModel::record_on(
            tx.conn(),
            run.schedule.pid,
            "director_pack_schedule_failed",
            Some("schedule"),
            Some(serde_json::json!({ "period": period, "audience": run.schedule.audience, "error": why })),
        )
        .await
        .map_err(super::audit_failed)?;
    }
    tx.commit().await?;
    Ok(())
}

/// `POST /api/director-pack-schedules/sweep` — run what is due now (a deployment can drive this from cron
/// instead of the ticker). It drafts; it never issues.
#[debug_handler]
async fn sweep(State(ctx): State<AppContext>, caller: MaybeAuthUser) -> Result<Response> {
    need(&caller, Power::Editor)?;
    let r = run_due(&ctx, crate::tz::deployment_today()).await?;
    format::json(
        serde_json::json!({ "drafted": r.drafted, "skipped": r.skipped, "failed": r.failed, "issued": 0 }),
    )
}

/// `POST /api/director-packs/{pid}/review` — the portfolio office has looked over this draft. Needed before a
/// pack the schedule drafted can be issued. Drafts only; once.
#[debug_handler]
async fn review(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
) -> Result<Response> {
    let actor = need(&caller, Power::Editor)?;
    let row = find(&ctx, &pid).await?;
    if row.status != "draft" {
        return Err(refuse(
            StatusCode::CONFLICT,
            "conflict",
            "only a draft is reviewed; an issued pack is frozen",
        ));
    }
    // The review and its audit row in one transaction (before SQ-1 batch 4 they were two statements on the pool).
    let mut tx = crate::db::begin(&ctx).await?;
    let done = sqlx::query(
        "UPDATE director_packs SET reviewed_by = $1, reviewed_at = $2
         WHERE pid = $3 AND status = 'draft' AND reviewed_at IS NULL",
    )
    .bind(&actor)
    .bind(Timestamp::now())
    .bind(row.pid)
    .execute(tx.conn())
    .await?;
    if done.rows_affected() == 0 {
        return Err(refuse(
            StatusCode::CONFLICT,
            "conflict",
            "this draft has already been reviewed",
        ));
    }
    AuditModel::record_on(
        tx.conn(),
        row.pid,
        "director_pack_reviewed",
        Some(&actor),
        None,
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(serde_json::json!({ "pid": row.pid, "reviewed": true }))
}

/// Request body subscribing or unsubscribing a person to an audience notice.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct SubscribeBody {
    /// Audience the subscription applies to.
    audience: String,
    /// True to subscribe, false to unsubscribe.
    subscribed: bool,
    /// An editor may subscribe someone else (a partner reader cannot subscribe themselves).
    #[serde(default)]
    person: Option<String>,
}

/// `PUT /api/director-pack-subscriptions` — be told, with a link, when a pack for an audience is issued.
#[debug_handler]
async fn set_subscription(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Json(b): Json<SubscribeBody>,
) -> Result<Response> {
    if !super::organizations::audience_valid(&ctx, &b.audience).await? {
        return Err(unprocessable(&format!(
            "audience must be one of {:?}, or org:<pid> of an active organization",
            rules::AUDIENCES
        )));
    }
    let power = caller_power(&caller);
    let who = if let Some(p) = &b.person {
        {
            if power < Some(Power::Editor) {
                return Err(refuse(
                    StatusCode::FORBIDDEN,
                    "forbidden",
                    "subscribing someone else needs directorpack=editor or issuer",
                ));
            }
            let p = p.trim();
            if p.is_empty() {
                return Err(unprocessable("person must not be empty"));
            }
            if p.contains(':') {
                p.to_string()
            } else {
                format!("person:{p}")
            }
        }
    } else {
        {
            let me = caller
                .actor()
                .ok_or_else(|| unprocessable("sign in to subscribe"))?;
            if power.is_none() && !caller_audiences(&caller).iter().any(|a| a == &b.audience) {
                return Err(refuse(
                    StatusCode::FORBIDDEN,
                    "forbidden",
                    "you can subscribe to the audiences whose packs you may read",
                ));
            }
            format!("person:{me}")
        }
    };
    let existing: Option<i64> = sqlx::query_scalar(
        "SELECT id FROM director_pack_subscriptions
         WHERE audience = $1 AND lower(person_ref) = lower($2)
         LIMIT 1",
    )
    .bind(&b.audience)
    .bind(&who)
    .fetch_optional(crate::db::pool(&ctx))
    .await?;
    // The change and its audit row in one transaction (before SQ-1 batch 4 they were two statements on the pool).
    let mut tx = crate::db::begin(&ctx).await?;
    match (existing, b.subscribed) {
        (None, true) => {
            sqlx::query(
                "INSERT INTO director_pack_subscriptions (pid, audience, person_ref)
                 VALUES ($1, $2, $3)
                 RETURNING id",
            )
            .bind(Uuid::new_v4())
            .bind(&b.audience)
            .bind(&who)
            .fetch_one(tx.conn())
            .await?;
        }
        (Some(id), false) => {
            sqlx::query("DELETE FROM director_pack_subscriptions WHERE id = $1")
                .bind(id)
                .execute(tx.conn())
                .await?;
        }
        _ => {}
    }
    AuditModel::record_on(
        tx.conn(),
        Uuid::nil(),
        "director_pack_subscription_set",
        caller.actor(),
        Some(serde_json::json!({ "audience": b.audience, "subscribed": b.subscribed })),
    )
    .await
    .map_err(super::audit_failed)?;
    tx.commit().await?;
    format::json(serde_json::json!({ "audience": b.audience, "subscribed": b.subscribed }))
}

/// `GET /api/director-pack-subscriptions` — your own.
#[debug_handler]
async fn list_subscriptions(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
) -> Result<Response> {
    let me = caller.actor().map(|a| format!("person:{a}"));
    let rows: Vec<subs::Model> =
        sqlx::query_as("SELECT * FROM director_pack_subscriptions ORDER BY audience")
            .fetch_all(crate::db::pool(&ctx))
            .await?;
    let mine: Vec<&str> = rows
        .iter()
        .filter(|r| {
            me.as_deref()
                .is_some_and(|m| m.eq_ignore_ascii_case(&r.person_ref))
        })
        .map(|r| r.audience.as_str())
        .collect();
    format::json(serde_json::json!({ "subscribed_to": mine }))
}

/// Tell each subscriber of the pack's audience that it has been issued: its period, audience and version
/// and a link. **Never the body.**
///
/// # Errors
///
/// When a database read fails; a notice that cannot be made for one person is skipped.
pub(crate) async fn notify_issued(ctx: &AppContext, pack: &packs::Model) -> Result<usize> {
    let rows: Vec<subs::Model> =
        sqlx::query_as("SELECT * FROM director_pack_subscriptions WHERE audience = $1")
            .bind(&pack.audience)
            .fetch_all(crate::db::pool(ctx))
            .await?;
    let message = format!(
        "The {} director pack for {} (version {}) has been issued. Open it: /director-packs/{}",
        pack.period, pack.audience, pack.version, pack.pid
    );
    let mut told = 0;
    for r in rows {
        if crate::models::capabilities::notify_on(
            &mut crate::db::pool(ctx),
            &r.person_ref,
            "director_pack",
            pack.pid,
            "director_pack_issued",
            &message,
        )
        .await
        .ok()
        .flatten()
        .is_some()
        {
            told += 1;
        }
    }
    Ok(told)
}
