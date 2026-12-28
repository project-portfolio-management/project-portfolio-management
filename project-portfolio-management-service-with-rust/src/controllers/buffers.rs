//! Project, feeding and resource buffers (CC-3): `GET /api/plans/{pid}/critical-chain-buffers`. The rules are
//! [`crate::buffers`]; the schedule is [`crate::controllers::critical_chain`]'s, built with every task at its
//! aggressive estimate (CC-2) where it has one. Changes nothing.
//!
//! A buffer is a size in business days and a place on the chain, never a date a task is held to. A buffer
//! that would push the chain is reported, not absorbed. Resource buffers are readiness alerts, not time.

use std::collections::{BTreeSet, HashMap};

use crate::prelude::*;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::auth::MaybeAuthUser;
use crate::buffers;
use crate::critical_chain::{self, Outcome};

/// Explanation returned with every buffer answer: it is advice only and states how buffers are sized and which links are followed.
const NOTE: &str = "This is advice; nothing has been changed. Tasks are scheduled at their aggressive estimates where they have one (the others keep their likely duration and are listed; a milestone needs none), levelled for people's time as for the critical chain. Each buffer is sized from the safety removed from its tasks (safe minus aggressive) by the rule printed, in business days of the plan's calendar. The room before a feeding buffer's join is the days the last task can slip, on days its person works, before the link that joins them pushes the chain, its kind and its lag counted. A feeding buffer that would push the critical chain is flagged with the days, not absorbed. Resource buffers are alerts that a person must be ready, not time. Only finish-to-start dependencies are followed as chain links.";

/// Days of warning for resource buffers from `PROJECT_PORTFOLIO_MANAGEMENT_RESOURCE_BUFFER_DAYS` (0 to 30, default 2). The flag is true when the setting was present but unusable, so the default was used.
fn resource_lead_days() -> (i64, bool) {
    match std::env::var("PROJECT_PORTFOLIO_MANAGEMENT_RESOURCE_BUFFER_DAYS") {
        Err(_) => (2, false),
        Ok(v) => match v.trim().parse::<i64>() {
            Ok(d) if (0..=30).contains(&d) => (d, false),
            _ => (2, true),
        },
    }
}

/// `GET /api/plans/{pid}/critical-chain-buffers`
#[debug_handler]
async fn show(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    Path(pid): Path<String>,
) -> Result<Response> {
    let plan = super::governance::find_item(&ctx, &pid).await?;
    format::json(build(&ctx, &caller, plan.pid).await?.0)
}

/// The answer, and (when there are buffers) the plan to freeze: the chain, the buffers and the planned
/// finishes, with no person in it.
#[expect(clippy::too_many_lines)]
pub(crate) async fn build(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
    plan: Uuid,
) -> Result<(Value, Option<Value>)> {
    let c = super::leveling::compute_with(ctx, plan, true, 100, true).await?;
    let (_, nodes, levelled) = super::critical_chain::schedules(&c)?;
    let net = &c.net;
    let (rule, rule_unusable) = buffers::configured_rule();
    let (lead, lead_unusable) = resource_lead_days();
    let (est_rule, est_unusable) = crate::ccpm_estimates::configured_rule();
    let mut out = json!({
        "advisory": true,
        "truncated": c.proposal.truncated,
        "calendar": net.cal_source,
        "buffer_rule": rule.name(), "buffer_rule_setting_unusable": rule_unusable,
        "estimate_rule": est_rule.name(), "estimate_rule_setting_unusable": est_unusable,
        "resource_buffer_lead_days": lead, "resource_buffer_setting_unusable": lead_unusable,
        "note": NOTE,
    });
    let chain = match critical_chain::find(
        &nodes,
        &net.edges,
        &levelled,
        &c.people,
        &net.plan_cal,
        &net.own,
    ) {
        Outcome::NoCriticalChain { reason } => {
            out["state"] = json!("no_buffers");
            out["reason"] = json!(reason);
            return Ok((out, None));
        }
        Outcome::Chain(ch) => ch,
    };
    let own: Vec<Uuid> = net.rows.iter().map(|t| t.pid).collect();
    let safety = |pid: &Uuid| c.estimates.get(pid)?.safety_days();
    let titled = |p: &Uuid| json!({ "pid": p, "title": c.titles.get(p) });
    let using_likely: Vec<Value> = own
        .iter()
        .filter(|p| {
            c.estimates.get(*p).is_some_and(|r| {
                r.aggressive.is_none()
                    && !matches!(
                        r.state,
                        crate::ccpm_estimates::State::Milestone
                            | crate::ccpm_estimates::State::NoDuration
                    )
            })
        })
        .map(titled)
        .collect();
    out["scheduled_at_likely_duration"] = json!(using_likely);

    let chain_pids: Vec<Uuid> = chain.tasks.iter().map(|t| t.pid).collect();
    let missing: Vec<Value> = chain_pids
        .iter()
        .filter(|p| safety(p).is_none())
        .map(titled)
        .collect();
    if !missing.is_empty() {
        out["state"] = json!("no_buffers");
        out["reason"] = json!("estimates_missing");
        out["chain_tasks_missing_estimates"] = json!(missing);
        return Ok((out, None));
    }
    let when: HashMap<Uuid, &crate::cpm::NodeResult> =
        levelled.nodes.iter().map(|n| (n.pid, n)).collect();
    let cal = &net.plan_cal;
    let Some(last) = chain_pids.last().and_then(|pid| when.get(pid)).copied() else {
        out["state"] = json!("no_buffers");
        out["reason"] = json!("chain_not_scheduled");
        return Ok((out, None));
    };
    let project_days = buffers::size(
        rule,
        &chain_pids.iter().filter_map(&safety).collect::<Vec<_>>(),
    );
    out["state"] = json!("buffers");
    out["chain_days_at_aggressive"] = json!(chain.chain_days);
    out["crosses_paths"] = json!(chain.crosses_paths);
    out["chain"] = json!(chain_pids.iter().map(titled).collect::<Vec<_>>());
    // RCA-INT-4: a buffer too long to count is refused, never answered as a saturated date.
    let finish_with_buffer = buffers::finish_with_buffer(cal, last.early_finish, project_days)
        .ok_or_else(|| {
            Error::Message("the project buffer is too long to count in business days".to_string())
        })?;
    out["project_buffer"] = json!({
        "days": project_days,
        "safety_removed_days": chain_pids.iter().filter_map(&safety).sum::<i64>(),
        "chain_finish": last.early_finish,
        "finish_with_buffer": finish_with_buffer,
    });

    let aggressive: HashMap<Uuid, i64> = nodes
        .iter()
        .map(|n| (n.pid, n.duration.unwrap_or(0)))
        .collect();
    let feeders = buffers::feeding_chains(&chain_pids, &own, &net.edges, &aggressive);
    let mut feeding = Vec::new();
    for f in &feeders {
        let gaps: Vec<Value> = f
            .tasks
            .iter()
            .filter(|t| safety(t).is_none())
            .map(&titled)
            .collect();
        let mut v = json!({
            "joins": titled(&f.joins),
            "tasks": f.tasks.iter().map(&titled).collect::<Vec<_>>(),
            "duration_days": f.duration_days,
        });
        if gaps.is_empty() {
            let days = buffers::size(
                rule,
                &f.tasks.iter().filter_map(&safety).collect::<Vec<_>>(),
            );
            let room = f
                .tasks
                .last()
                .and_then(|t| nodes.iter().find(|n| n.pid == *t).zip(when.get(t)))
                .zip(when.get(&f.joins))
                .map_or(0, |((node, last), join)| {
                    f.room((node, last), join, cal, &net.own)
                });
            v["buffer_days"] = json!(days);
            v["room_before_join_days"] = json!(room.max(0));
            v["would_push_chain"] = json!(days > room);
            v["push_days"] = json!((days - room).max(0));
        } else {
            v["buffer_days"] = Value::Null;
            v["reason"] = json!("estimates_missing");
            v["tasks_missing_estimates"] = json!(gaps);
        }
        feeding.push(v);
    }
    out["feeding_buffers"] = json!(feeding);

    let task = |p: &Uuid| json!({ "pid": p, "title": c.titles.get(p), "days": aggressive.get(p) });
    let doc = json!({
        "truncated": c.proposal.truncated,
        "version": 1, "calendar": net.cal_source, "buffer_rule": rule.name(),
        "project": {
            "key": "project", "days": project_days,
            "tasks": chain_pids.iter().map(&task).collect::<Vec<_>>(),
            "planned_finish": last.early_finish,
        },
        "feeding": feeders.iter().zip(&feeding).map(|(f, v)| json!({
            "key": format!("feeding:{}:{}", f.joins, f.tasks[0]),
            "joins": titled(&f.joins),
            "tasks": f.tasks.iter().map(&task).collect::<Vec<_>>(),
            "days": v["buffer_days"],
            "planned_finish": f.tasks.last().and_then(|t| when.get(t)).map(|r| r.early_finish),
        })).collect::<Vec<_>>(),
    });

    let people: BTreeSet<&str> = chain_pids
        .iter()
        .filter_map(|p| c.people.get(p))
        .map(String::as_str)
        .collect();
    let label: HashMap<&str, String> = people
        .iter()
        .enumerate()
        .map(|(i, p)| (*p, format!("person-{}", i + 1)))
        .collect();
    let alerts: Vec<Value> = chain_pids
        .iter()
        .filter_map(|p| {
            let person = c.people.get(p)?;
            let r = when.get(p)?;
            let mut v = json!({
                "task": titled(p), "starts": r.early_start,
                "alert_on": cal.date_of(r.es_index - lead),
                "person": label[person.as_str()],
            });
            if super::availability::may_manage_person(caller, person) {
                v["person_ref"] = json!(person);
            } else {
                v["person_ref"] = Value::Null;
                v["masked"] = json!(true);
            }
            Some(v)
        })
        .collect();
    out["resource_buffers"] = json!(alerts);
    Ok((out, Some(doc)))
}

/// The buffer routes.
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api")
        .add("/plans/{pid}/critical-chain-buffers", get(show))
}
