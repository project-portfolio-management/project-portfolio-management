//! Request tests for the collaboration / automation / prioritization
//! capabilities: collaborative review end-to-end, assignee management,
//! workflow automation firing on a board move, the set-and-forget
//! sweep, the Smart Score breakdown, and bird's-eye lifecycle
//! visibility.
//!
//! `#[ignore]`d: needs PostgreSQL; run with `cargo test -- --ignored`.

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use serde_json::{Value, json};
use serial_test::serial;

/// Create a plan through the API and return its pid.
macro_rules! create_plan {
    ($request:expr, $name:expr) => {{
        let created: Value = $request
            .post("/api/plans")
            .json(&json!({ "name": $name }))
            .await
            .json();
        created["pid"]
            .as_str()
            .or_else(|| created["plan"]["pid"].as_str())
            .expect("plan pid")
            .to_string()
    }};
}

/// A person `EntityRef` URN.
fn person(uuid: &str) -> String {
    format!("person:{uuid}")
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// Collaborative review end-to-end: delegate to two experts (one
// external), one declines, one accepts and submits — and the consensus
// reports the outstanding invitation rather than declaring agreement.
async fn collaborative_review_delegates_and_aggregates_honestly() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let plan_pid = create_plan!(request, "Reviewable plan");
        let expert_a = person("11111111-1111-1111-1111-111111111111");
        let expert_b = person("22222222-2222-2222-2222-222222222222");
        let expert_c = person("33333333-3333-3333-3333-333333333333");

        let invite = |reviewer: String, scope: &str| {
            let scope = scope.to_string();
            let plan_pid = plan_pid.clone();
            let request = &request;
            async move {
                request
                    .post("/api/reviews")
                    .json(&json!({
                        "subject_kind": "plan",
                        "subject_pid": plan_pid,
                        "reviewer_ref": reviewer,
                        "reviewer_scope": scope,
                        "expertise": "clinical safety",
                    }))
                    .await
            }
        };
        for body in [
            json!({ "subject_kind": "unknown", "subject_pid": plan_pid, "reviewer_ref": expert_a }),
            json!({ "subject_kind": "plan", "subject_pid": plan_pid, "reviewer_ref": expert_a, "reviewer_scope": "planetary" }),
            json!({ "subject_kind": "plan", "subject_pid": plan_pid, "reviewer_ref": expert_a, "expertise": "x".repeat(1025) }),
        ] {
            assert_eq!(request.post("/api/reviews").json(&body).await.status_code(), 422, "{body}");
        }
        let first: Value = invite(expert_a.clone(), "internal").await.json();
        let second: Value = invite(expert_b.clone(), "external").await.json();
        let third: Value = invite(expert_c.clone(), "internal").await.json();
        assert_eq!(first["status"], "invited");
        assert_eq!(second["reviewer_scope"], "external");

        // A duplicate live invitation for the same expert is refused.
        assert_eq!(
            invite(expert_a.clone(), "internal").await.status_code(),
            422,
            "the same expert must not be invited twice at once"
        );

        // An unaccepted invitation cannot submit a verdict.
        let a_pid = first["pid"].as_str().expect("pid");
        assert_eq!(
            request
                .post(&format!("/api/reviews/{a_pid}/submit"))
                .json(&json!({ "recommendation": "advance" }))
                .await
                .status_code(),
            422,
            "an unanswered invitation must not become evidence"
        );

        // A accepts and submits; B declines; C is left outstanding.
        request
            .post(&format!("/api/reviews/{a_pid}/respond"))
            .json(&json!({ "response": "accept" }))
            .await
            .assert_status_ok();
        assert_eq!(
            request
                .post(&format!("/api/reviews/{a_pid}/submit"))
                .json(&json!({ "score": 101, "comment": "x".repeat(1025) }))
                .await
                .status_code(),
            422
        );
        request
            .post(&format!("/api/reviews/{a_pid}/submit"))
            .json(&json!({ "score": 80, "recommendation": "advance", "comment": "Solid" }))
            .await
            .assert_status_ok();
        let b_pid = second["pid"].as_str().expect("pid");
        request
            .post(&format!("/api/reviews/{b_pid}/respond"))
            .json(&json!({ "response": "decline" }))
            .await
            .assert_status_ok();
        let consensus: Value = request
            .get(&format!(
                "/api/reviews/consensus?subject_kind=plan&subject_pid={plan_pid}"
            ))
            .await
            .json();
        assert_eq!(consensus["submitted"], 1);
        assert_eq!(consensus["declined"], 1);
        assert_eq!(consensus["outstanding"], 1);
        assert_eq!(
            consensus["complete"], false,
            "one expert still owes a verdict"
        );
        assert_eq!(consensus["mean_score"], 80.0);
        assert_eq!(
            consensus["majority"], "advance",
            "1 of 1 submitted verdicts is a strict majority"
        );

        // The reviewer was told they had been asked.
        let inbox: Value = request
            .get(&format!("/api/notifications?recipient={expert_a}"))
            .await
            .json();
        assert!(
            inbox.as_array().is_some_and(|rows| !rows.is_empty()),
            "the invited expert has an in-app notification"
        );
        let filtered: Value = request
            .get(&format!("/api/reviews?subject_kind=plan&reviewer_ref={expert_a}&status=submitted"))
            .await
            .json();
        assert_eq!(filtered.as_array().map(Vec::len), Some(1));

        assert_eq!(
            request.delete(&format!("/api/reviews/{a_pid}")).await.status_code(),
            422,
            "a submitted verdict is an immutable record"
        );
        let c_pid = third["pid"].as_str().expect("pid");
        request.delete(&format!("/api/reviews/{c_pid}")).await.assert_status_ok();
        assert_eq!(request.delete(&format!("/api/reviews/{c_pid}")).await.status_code(), 404);
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// Pins pagination (agents/share/restful.md) on the two collaboration
// list endpoints — the delegation list (`GET /api/reviews`) and one
// inbox (`GET /api/notifications`): signed next links walk every row
// once, there is no total, and a bad limit, cursor or offset is refused.
// Mirrors `/api/plans`'s pagination
// test (`tests/requests/plans.rs`).
async fn collaboration_lists_are_paginated() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let reviewer = person("77777777-7777-7777-7777-777777777777");

        // Five plans, each delegated to the same reviewer: five live
        // `reviews` rows, and five `review_invited` notifications land
        // in that reviewer's inbox as a side effect.
        for i in 0..5 {
            let plan_pid = create_plan!(request, format!("Delegation roster plan {i}"));
            request
                .post("/api/reviews")
                .json(&json!({
                    "subject_kind": "plan",
                    "subject_pid": plan_pid,
                    "reviewer_ref": reviewer,
                }))
                .await
                .assert_status_ok();
        }

        super::assert_pages(&request, "/api/reviews", 5).await;
        super::assert_pages(
            &request,
            &format!("/api/notifications?recipient={reviewer}"),
            5,
        )
        .await;
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// A rule configured once fires when the task crosses the board, logs
// what it did, and a rule scoped to another plan stays out of it.
async fn workflow_automation_fires_on_a_board_move_and_logs_the_run() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let plan_pid = create_plan!(request, "Automated board");
        let other_pid = create_plan!(request, "Someone else's board");
        let assignee = person("44444444-4444-4444-4444-444444444444");

        // Rule 1: anything entering `in_review` is assigned to the lead.
        let rule: Value = request
            .post("/api/automations")
            .json(&json!({
                "plan_pid": plan_pid,
                "name": "Route reviews to the lead",
                "trigger_kind": "task_moved",
                "to_status": "in_review",
                "actions": [
                    { "kind": "assign", "value": { "assignee_ref": assignee } },
                ],
            }))
            .await
            .json();
        assert_eq!(rule["enabled"], true);

        // Rule 2: the same trigger on a different plan must not fire.
        request
            .post("/api/automations")
            .json(&json!({
                "plan_pid": other_pid,
                "name": "Other board only",
                "trigger_kind": "task_moved",
                "to_status": "in_review",
                "actions": [
                    { "kind": "add_label", "value": { "label": "should-not-appear" } },
                ],
            }))
            .await
            .assert_status_ok();

        // A malformed action is refused at write time.
        assert_eq!(
            request
                .post("/api/automations")
                .json(&json!({
                    "name": "Bad rule",
                    "trigger_kind": "task_moved",
                    "actions": [
                        { "kind": "assign", "value": { "assignee_ref": "just-a-name" } },
                    ],
                }))
                .await
                .status_code(),
            422
        );

        // An empty actions array is refused too — it could never do
        // anything.
        assert_eq!(
            request
                .post("/api/automations")
                .json(&json!({
                    "name": "No actions",
                    "trigger_kind": "task_moved",
                    "actions": [],
                }))
                .await
                .status_code(),
            422
        );

        let task: Value = request
            .post(&format!("/api/plans/{plan_pid}/tasks"))
            .json(&json!({ "title": "Draft the thing" }))
            .await
            .json();
        let task_pid = task["pid"].as_str().expect("task pid").to_string();

        // Moving into a column with no rule changes nothing automatic.
        request
            .patch(&format!("/api/plans/{plan_pid}/tasks/{task_pid}"))
            .json(&json!({ "status": "in_progress" }))
            .await
            .assert_status_ok();
        let quiet: Value = request.get("/api/automations/runs").await.json();
        assert_eq!(
            quiet.as_array().map(Vec::len),
            Some(0),
            "no rule matched that move"
        );

        // Moving into `in_review` fires the rule.
        request
            .patch(&format!("/api/plans/{plan_pid}/tasks/{task_pid}"))
            .json(&json!({ "status": "in_review" }))
            .await
            .assert_status_ok();
        let moved: Value = request
            .get(&format!("/api/plans/{plan_pid}/tasks"))
            .await
            .json();
        // `GET /tasks` answers `{ "tasks": [...], "counts": {...} }`, not a
        // bare array — indexing it with `[0]` yielded `Null`, so this
        // assertion failed while the automation had in fact run: the rule
        // logged an `applied` run and the row really did carry the
        // assignee.
        assert_eq!(
            moved["tasks"][0]["assignee_ref"], assignee,
            "the automation assigned the task"
        );

        let runs: Value = request.get("/api/automations/runs").await.json();
        let rows = runs.as_array().expect("runs");
        assert_eq!(rows.len(), 1, "exactly one rule matched: {rows:?}");
        assert_eq!(rows[0]["outcome"], "applied");
        assert_eq!(rows[0]["automation_pid"], rule["pid"]);

        // The other plan's rule never touched this plan's payload.
        let plan: Value = request.get(&format!("/api/plans/{plan_pid}")).await.json();
        let tags = plan["tags"].as_array().cloned().unwrap_or_default();
        assert!(
            !tags.iter().any(|t| t == "should-not-appear"),
            "a plan-scoped rule must not fire on another plan: {tags:?}"
        );

        // Disabling stops it firing again.
        let rule_pid = rule["pid"].as_str().expect("pid");
        request
            .post(&format!("/api/automations/{rule_pid}/disable"))
            .await
            .assert_status_ok();
        request
            .patch(&format!("/api/plans/{plan_pid}/tasks/{task_pid}"))
            .json(&json!({ "status": "todo" }))
            .await
            .assert_status_ok();
        request
            .patch(&format!("/api/plans/{plan_pid}/tasks/{task_pid}"))
            .json(&json!({ "status": "in_review" }))
            .await
            .assert_status_ok();
        let after: Value = request.get("/api/automations/runs").await.json();
        assert_eq!(
            after.as_array().map(Vec::len),
            Some(1),
            "a disabled rule adds no runs"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// FR-32: a rule with more than one action applies every one of them, in
// the array's declared order, and logs each action's own outcome
// separately — one action skipping (the plan already carries the
// label) does not stop the next one from applying.
async fn a_multi_action_rule_applies_every_action_in_order_and_logs_each_outcome() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let plan_pid = create_plan!(request, "Multi-action board");
        let assignee = person("66666666-6666-6666-6666-666666666666");

        // The plan already carries this label, so the add_label action
        // (declared first) will skip — the assign action (declared
        // second) must still apply.
        request
            .put(&format!("/api/plans/{plan_pid}"))
            .json(&json!({ "name": "Multi-action board", "tags": ["already-tagged"] }))
            .await
            .assert_status_ok();

        let rule: Value = request
            .post("/api/automations")
            .json(&json!({
                "plan_pid": plan_pid,
                "name": "Label then assign",
                "trigger_kind": "task_moved",
                "to_status": "in_review",
                "actions": [
                    { "kind": "add_label", "value": { "label": "already-tagged" } },
                    { "kind": "assign", "value": { "assignee_ref": assignee } },
                ],
            }))
            .await
            .json();
        let rule_pid = rule["pid"].as_str().expect("pid").to_string();

        let task: Value = request
            .post(&format!("/api/plans/{plan_pid}/tasks"))
            .json(&json!({ "title": "Needs both actions" }))
            .await
            .json();
        let task_pid = task["pid"].as_str().expect("task pid").to_string();

        request
            .patch(&format!("/api/plans/{plan_pid}/tasks/{task_pid}"))
            .json(&json!({ "status": "in_review" }))
            .await
            .assert_status_ok();

        // The second action applied despite the first one skipping.
        let moved: Value = request
            .get(&format!("/api/plans/{plan_pid}/tasks"))
            .await
            .json();
        assert_eq!(
            moved["tasks"][0]["assignee_ref"], assignee,
            "the second action (assign) must still apply after the first skipped"
        );

        // Both actions logged their own outcome, in declared order.
        let runs: Value = request
            .get(&format!("/api/automations/runs?automation={rule_pid}"))
            .await
            .json();
        let mut rows = runs.as_array().cloned().expect("runs");
        assert_eq!(rows.len(), 2, "one row per action: {rows:?}");
        rows.sort_by_key(|r| r["action_index"].as_i64().unwrap_or(-1));
        assert_eq!(rows[0]["action_index"], 0);
        assert_eq!(rows[0]["outcome"], "skipped", "already carried the label");
        assert_eq!(rows[1]["action_index"], 1);
        assert_eq!(rows[1]["outcome"], "applied", "the assign action");
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// AU-72: the label action does not take a plan past the tags an edit accepts; the run says it failed.
async fn add_label_stops_at_the_most_tags_a_plan_holds() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let plan_pid = create_plan!(request, "Full of tags");
        let tags: Vec<String> = (0..256).map(|i| format!("t{i}")).collect();
        request
            .put(&format!("/api/plans/{plan_pid}"))
            .json(&json!({ "name": "Full of tags", "tags": tags }))
            .await
            .assert_status_ok();
        let rule: Value = request
            .post("/api/automations")
            .json(&json!({
                "plan_pid": plan_pid, "name": "One more", "trigger_kind": "task_moved", "to_status": "in_review",
                "actions": [{ "kind": "add_label", "value": { "label": "one-more" } }],
            }))
            .await
            .json();
        let rule_pid = rule["pid"].as_str().expect("pid");
        let task: Value = request
            .post(&format!("/api/plans/{plan_pid}/tasks"))
            .json(&json!({ "title": "Move me" }))
            .await
            .json();
        request
            .patch(&format!("/api/plans/{plan_pid}/tasks/{}", task["pid"].as_str().expect("task")))
            .json(&json!({ "status": "in_review" }))
            .await
            .assert_status_ok();
        let plan: Value = request.get(&format!("/api/plans/{plan_pid}")).await.json();
        assert_eq!(plan["tags"].as_array().map(Vec::len), Some(256));
        let runs: Value = request.get(&format!("/api/automations/runs?automation={rule_pid}")).await.json();
        assert_eq!(runs[0]["outcome"], "failed", "{runs}");
        assert!(runs[0].to_string().contains("256 tags or more"), "{runs}");
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// Exercise the remaining action kinds together, and the operator lifecycle
// and filters around their rule. The action order is observable in the run log.
async fn automation_status_notify_schedule_filters_enable_and_delete_round_trip() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let plan_pid = create_plan!(request, "Every automation action");
        let assignee = person("12121212-1212-1212-1212-121212121212");
        let recipient = person("34343434-3434-3434-3434-343434343434");
        let rule: Value = request
            .post("/api/automations")
            .json(&json!({
                "plan_pid": plan_pid,
                "name": "Apply every action",
                "trigger_kind": "task_moved",
                "to_status": "in_review",
                "actions": [
                    {"kind":"assign", "value":{"assignee_ref":assignee}},
                    {"kind":"set_task_status", "value":{"status":"done"}},
                    {"kind":"notify", "value":{"recipient_ref":recipient}},
                    {"kind":"schedule_action", "value":{"action_kind":"expire_review", "in_days":1}},
                    {"kind":"add_label", "value":{"label":"fully-automated"}}
                ]
            }))
            .await
            .json();
        let rule_pid = rule["pid"].as_str().unwrap().to_string();

        // Optional list filters are real query clauses, and enabling is a
        // separately audited transition from disabling.
        for query in [
            format!("plan={plan_pid}"),
            "trigger=task_moved".to_string(),
            "enabled=true".to_string(),
        ] {
            let rows: Value = request.get(&format!("/api/automations?{query}")).await.json();
            assert_eq!(rows.as_array().map(Vec::len), Some(1), "{query}");
        }
        request
            .post(&format!("/api/automations/{rule_pid}/disable"))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/automations/{rule_pid}/enable"))
            .await
            .assert_status_ok();

        let task: Value = request
            .post(&format!("/api/plans/{plan_pid}/tasks"))
            .json(&json!({"title":"Run every action"}))
            .await
            .json();
        let task_pid = task["pid"].as_str().unwrap().to_string();
        request
            .patch(&format!("/api/plans/{plan_pid}/tasks/{task_pid}"))
            .json(&json!({"status":"in_review"}))
            .await
            .assert_status_ok();

        let task_rows: Value = request
            .get(&format!("/api/plans/{plan_pid}/tasks"))
            .await
            .json();
        assert_eq!(task_rows["tasks"][0]["status"], "done");
        assert_eq!(task_rows["tasks"][0]["assignee_ref"], assignee);
        let plan: Value = request.get(&format!("/api/plans/{plan_pid}")).await.json();
        assert!(plan["tags"].as_array().unwrap().iter().any(|v| v == "fully-automated"));
        assert_eq!(
            sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM notifications WHERE recipient_ref = $1")
                .bind(&recipient)
                .fetch_one(project_portfolio_management::db::pool(&ctx))
                .await
                .unwrap(),
            1
        );
        assert_eq!(
            sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM scheduled_actions WHERE source_automation_pid = $1")
                .bind(rule_pid.parse::<uuid::Uuid>().unwrap())
                .fetch_one(project_portfolio_management::db::pool(&ctx))
                .await
                .unwrap(),
            1
        );

        for query in [
            format!("automation={rule_pid}"),
            format!("subject={task_pid}"),
            "outcome=applied".to_string(),
        ] {
            let rows: Value = request.get(&format!("/api/automations/runs?{query}")).await.json();
            assert_eq!(rows.as_array().map(Vec::len), Some(5), "{query}");
        }

        request
            .delete(&format!("/api/automations/{rule_pid}"))
            .await
            .assert_status_ok();
        let active: Value = request.get("/api/automations").await.json();
        assert!(active.as_array().unwrap().is_empty());

        // A write made before action validation existed is ignored wholesale:
        // invalid array entries leave no partial run behind. The database
        // itself refuses a non-array value.
        let stale: Value = request
            .post("/api/automations")
            .json(&json!({
                "plan_pid": plan_pid,
                "name":"Stale stored rule",
                "trigger_kind":"task_moved",
                "to_status":"todo",
                "actions":[{"kind":"add_label", "value":{"label":"never"}}]
            }))
            .await
            .json();
        let stale_pid: uuid::Uuid = stale["pid"].as_str().unwrap().parse().unwrap();
        for actions in [
            json!([{"value":{"label":"missing-kind"}}]),
            json!([{"kind":"retired", "value":{}}]),
        ] {
            sqlx::query("UPDATE automations SET actions = $1 WHERE pid = $2")
                .bind(actions)
                .bind(stale_pid)
                .execute(project_portfolio_management::db::pool(&ctx))
                .await
                .unwrap();
            request
                .patch(&format!("/api/plans/{plan_pid}/tasks/{task_pid}"))
                .json(&json!({"status":"todo"}))
                .await
                .assert_status_ok();
            request
                .patch(&format!("/api/plans/{plan_pid}/tasks/{task_pid}"))
                .json(&json!({"status":"done"}))
                .await
                .assert_status_ok();
        }
        assert_eq!(
            sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM automation_runs WHERE automation_pid = $1")
                .bind(stale_pid)
                .fetch_one(project_portfolio_management::db::pool(&ctx))
                .await
                .unwrap(),
            0
        );
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// FR-32: "a date arriving" — a `milestone_due` rule fires once a
// milestone's due date has passed, and the sweep is exactly-once: a
// second sweep over the same still-overdue milestone does not refire
// the rule.
async fn a_milestone_due_rule_fires_once_the_date_arrives_and_never_again() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let plan_pid = create_plan!(request, "Milestone-triggered board");
        let recipient = person("77777777-7777-7777-7777-777777777777");

        let milestone: Value = request
            .post(&format!("/api/plans/{plan_pid}/milestones"))
            .json(&json!({ "name": "Beta freeze", "due": "2020-01-01" }))
            .await
            .json();
        let milestone_pid = milestone["pid"]
            .as_str()
            .expect("milestone pid")
            .to_string();

        // A milestone due in the far future must not fire.
        let future_milestone: Value = request
            .post(&format!("/api/plans/{plan_pid}/milestones"))
            .json(&json!({ "name": "Not yet", "due": "2099-01-01" }))
            .await
            .json();
        let future_pid = future_milestone["pid"]
            .as_str()
            .expect("future milestone pid")
            .to_string();

        let rule: Value = request
            .post("/api/automations")
            .json(&json!({
                "plan_pid": plan_pid,
                "name": "Notify on milestone due",
                "trigger_kind": "milestone_due",
                "actions": [
                    { "kind": "notify", "value": { "recipient_ref": recipient } },
                ],
            }))
            .await
            .json();
        let rule_pid = rule["pid"].as_str().expect("pid").to_string();

        let first: Value = request
            .post("/api/automations/milestones/sweep")
            .await
            .json();
        assert_eq!(
            first["fired"], 1,
            "exactly the one overdue milestone: {first:?}"
        );
        assert_eq!(first["already_claimed"], 0);

        let runs: Value = request
            .get(&format!("/api/automations/runs?automation={rule_pid}"))
            .await
            .json();
        let rows = runs.as_array().cloned().expect("runs");
        assert_eq!(rows.len(), 1, "one run for the one overdue milestone");
        assert_eq!(rows[0]["subject_pid"], milestone_pid);
        assert_eq!(rows[0]["outcome"], "applied");

        // A second sweep claims nothing new: the pair already fired.
        let second: Value = request
            .post("/api/automations/milestones/sweep")
            .await
            .json();
        assert_eq!(second["fired"], 0, "already fired for this milestone");
        assert_eq!(second["already_claimed"], 1);
        // AU-227: moving the deadline into the future and back does not renew a lifetime claim.
        let milestone_url = format!("/api/plans/{plan_pid}/milestones/{milestone_pid}");
        for (due, claimed) in [("2099-02-01", 0), ("2020-02-01", 1)] {
            let changed: Value = request
                .put(&milestone_url)
                .json(&json!({ "due": due }))
                .await
                .json();
            assert_eq!(changed["due"], due);
            let sweep: Value = request
                .post("/api/automations/milestones/sweep")
                .await
                .json();
            assert_eq!(sweep["fired"], 0, "{sweep}");
            assert_eq!(sweep["already_claimed"], claimed, "{sweep}");
        }
        let after: Value = request
            .get(&format!("/api/automations/runs?automation={rule_pid}"))
            .await
            .json();
        assert_eq!(
            after.as_array().map(Vec::len),
            Some(1),
            "still exactly one run, not two"
        );

        // The far-future milestone never appears in any run.
        let none = rows.iter().any(|r| r["subject_pid"] == future_pid);
        assert!(!none, "a not-yet-due milestone must not fire");
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// T-28g: shifting a plan's end proposes the same delta on a direct
// finish-start successor, via a notification that moves nothing.
async fn plan_timeframe_changed_proposes_a_shift_via_notification() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let predecessor: Value = request
            .post("/api/plans")
            .json(&json!({ "name": "Predecessor", "target_date": "2026-02-01" }))
            .await
            .json();
        let predecessor_pid = predecessor["pid"].as_str().expect("pid").to_string();
        let successor: Value = request
            .post("/api/plans")
            .json(&json!({ "name": "Successor", "start_date": "2026-02-05", "target_date": "2026-02-20" }))
            .await
            .json();
        let successor_pid = successor["pid"].as_str().expect("pid").to_string();

        request
            .post("/api/dependencies")
            .json(&json!({ "predecessor_pid": predecessor_pid, "successor_pid": successor_pid }))
            .await
            .assert_status_ok();

        let recipient = person("55555555-5555-5555-5555-555555555555");
        request
            .post("/api/automations")
            .json(&json!({
                "plan_pid": predecessor_pid,
                "name": "Propose downstream reschedule",
                "trigger_kind": "plan_timeframe_changed",
                "actions": [
                    { "kind": "propose_reschedule", "value": { "recipient_ref": recipient } },
                ],
            }))
            .await
            .assert_status_ok();

        // Shift the predecessor's end by 5 calendar days.
        request
            .put(&format!("/api/plans/{predecessor_pid}"))
            .json(&json!({ "name": "Predecessor", "target_date": "2026-02-06" }))
            .await
            .assert_status_ok();

        let notifications: Value = request
            .get(&format!("/api/notifications?recipient={recipient}"))
            .await
            .json();
        let rows = notifications["notifications"]
            .as_array()
            .or_else(|| notifications.as_array())
            .cloned()
            .expect("notifications");
        assert_eq!(rows.len(), 1, "one proposal notification: {rows:?}");

        // Nothing moved — this is a proposal, not an application.
        let successor_after: Value = request
            .get(&format!("/api/plans/{successor_pid}"))
            .await
            .json();
        assert_eq!(successor_after["target_date"], "2026-02-20");
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// T-28g: shift_dependents actually applies the proposed shift, and
// does not cascade — the successor's own move never re-fires a rule
// watching plan_timeframe_changed.
async fn shift_dependents_applies_the_shift_without_cascading() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let predecessor: Value = request
            .post("/api/plans")
            .json(&json!({ "name": "Predecessor2", "target_date": "2026-03-01" }))
            .await
            .json();
        let predecessor_pid = predecessor["pid"].as_str().expect("pid").to_string();
        let successor: Value = request
            .post("/api/plans")
            .json(&json!({ "name": "Successor2", "start_date": "2026-03-05", "target_date": "2026-03-20" }))
            .await
            .json();
        let successor_pid = successor["pid"].as_str().expect("pid").to_string();

        request
            .post("/api/dependencies")
            .json(&json!({ "predecessor_pid": predecessor_pid, "successor_pid": successor_pid }))
            .await
            .assert_status_ok();

        let rule: Value = request
            .post("/api/automations")
            .json(&json!({
                "plan_pid": predecessor_pid,
                "name": "Apply downstream reschedule",
                "trigger_kind": "plan_timeframe_changed",
                "actions": [
                    { "kind": "shift_dependents", "value": {} },
                ],
            }))
            .await
            .json();
        let rule_pid = rule["pid"].as_str().expect("pid").to_string();

        // A second rule, scoped to the *successor*, would fire on
        // plan_timeframe_changed too — proving whether shift_dependents
        // re-enters the engine.
        let watchdog: Value = request
            .post("/api/automations")
            .json(&json!({
                "plan_pid": successor_pid,
                "name": "Would-be cascade watchdog",
                "trigger_kind": "plan_timeframe_changed",
                "actions": [
                    { "kind": "add_label", "value": { "label": "cascaded" } },
                ],
            }))
            .await
            .json();
        let watchdog_pid = watchdog["pid"].as_str().expect("pid").to_string();

        // Shift the predecessor's end by 5 calendar days.
        request
            .put(&format!("/api/plans/{predecessor_pid}"))
            .json(&json!({ "name": "Predecessor2", "target_date": "2026-03-06" }))
            .await
            .assert_status_ok();

        let successor_after: Value = request
            .get(&format!("/api/plans/{successor_pid}"))
            .await
            .json();
        assert_eq!(
            successor_after["target_date"], "2026-03-25",
            "the successor's own end shifted by the same 5 calendar days"
        );
        assert_eq!(successor_after["start_date"], "2026-03-10");

        // Two rows for this one firing: the generic per-action summary
        // (subject = the predecessor that triggered) and the
        // per-successor detail act_shift_dependents logs itself
        // (subject = the successor actually moved).
        let runs: Value = request
            .get(&format!("/api/automations/runs?automation={rule_pid}"))
            .await
            .json();
        let rows = runs.as_array().cloned().expect("runs");
        assert_eq!(rows.len(), 2, "the per-action summary plus the per-successor detail: {rows:?}");

        let successor_runs: Value = request
            .get(&format!(
                "/api/automations/runs?automation={rule_pid}&subject={successor_pid}"
            ))
            .await
            .json();
        let successor_rows = successor_runs.as_array().cloned().expect("runs");
        assert_eq!(successor_rows.len(), 1, "one run logged for the successor moved");
        assert_eq!(successor_rows[0]["subject_pid"], successor_pid);
        assert_eq!(successor_rows[0]["outcome"], "applied");

        // The watchdog must never have fired — no cascade.
        let watchdog_runs: Value = request
            .get(&format!("/api/automations/runs?automation={watchdog_pid}"))
            .await
            .json();
        assert_eq!(
            watchdog_runs.as_array().map(Vec::len),
            Some(0),
            "shift_dependents must not re-enter the engine"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// AU-74: a successor's date the shift cannot read (a month, a year) is left as it is, and a successor with no date
// it can read is not written or reported as moved.
async fn shift_dependents_keeps_the_dates_it_cannot_read() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let make = async |body: Value| {
            let created: Value = request.post("/api/plans").json(&body).await.json();
            created["pid"].as_str().expect("pid").to_string()
        };
        let predecessor = make(json!({ "name": "Partial predecessor", "target_date": "2026-03-01" })).await;
        let half = make(json!({ "name": "Half dated", "start_date": "2026-05", "target_date": "2026-06-20" })).await;
        let none = make(json!({ "name": "Not dated", "start_date": "2026-05", "target_date": "2027" })).await;
        for successor in [&half, &none] {
            request
                .post("/api/dependencies")
                .json(&json!({ "predecessor_pid": predecessor, "successor_pid": successor }))
                .await
                .assert_status_ok();
        }
        let rule: Value = request
            .post("/api/automations")
            .json(&json!({
                "plan_pid": predecessor, "name": "Shift partial", "trigger_kind": "plan_timeframe_changed",
                "actions": [{ "kind": "shift_dependents", "value": {} }],
            }))
            .await
            .json();
        request
            .put(&format!("/api/plans/{predecessor}"))
            .json(&json!({ "name": "Partial predecessor", "target_date": "2026-03-06" }))
            .await
            .assert_status_ok();

        let read: Value = request.get(&format!("/api/plans/{half}")).await.json();
        assert_eq!((&read["start_date"], &read["target_date"]), (&json!("2026-05"), &json!("2026-06-25")));
        let read: Value = request.get(&format!("/api/plans/{none}")).await.json();
        assert_eq!((&read["start_date"], &read["target_date"]), (&json!("2026-05"), &json!("2027")));
        let rule_pid = rule["pid"].as_str().expect("pid");
        let runs: Value = request.get(&format!("/api/automations/runs?automation={rule_pid}&subject={none}")).await.json();
        assert_eq!(runs.as_array().map(Vec::len), Some(0), "not moved: {runs}");
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// T-28g: rescheduling a milestone's due date fires
// milestone_due_changed — the write path that did not exist before
// this task.
async fn rescheduling_a_milestone_fires_milestone_due_changed() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let plan_pid = create_plan!(request, "Milestone reschedule board");
        let milestone: Value = request
            .post(&format!("/api/plans/{plan_pid}/milestones"))
            .json(&json!({ "name": "Code freeze", "due": "2026-04-01" }))
            .await
            .json();
        let milestone_pid = milestone["pid"].as_str().expect("pid").to_string();

        let rule: Value = request
            .post("/api/automations")
            .json(&json!({
                "plan_pid": plan_pid,
                "name": "Flag rescheduled milestones",
                "trigger_kind": "milestone_due_changed",
                "actions": [
                    { "kind": "add_label", "value": { "label": "rescheduled" } },
                ],
            }))
            .await
            .json();
        let rule_pid = rule["pid"].as_str().expect("pid").to_string();

        let rescheduled: Value = request
            .put(&format!("/api/plans/{plan_pid}/milestones/{milestone_pid}"))
            .json(&json!({ "due": "2026-04-15" }))
            .await
            .json();
        assert_eq!(rescheduled["due"], "2026-04-15");

        let runs: Value = request
            .get(&format!("/api/automations/runs?automation={rule_pid}"))
            .await
            .json();
        let rows = runs.as_array().cloned().expect("runs");
        assert_eq!(rows.len(), 1, "one firing for the one reschedule");
        assert_eq!(rows[0]["subject_pid"], milestone_pid);
        assert_eq!(rows[0]["outcome"], "applied");

        let plan: Value = request.get(&format!("/api/plans/{plan_pid}")).await.json();
        let tags = plan["tags"].as_array().cloned().unwrap_or_default();
        assert!(
            tags.iter().any(|t| t == "rescheduled"),
            "the label action applied: {tags:?}"
        );

        // Completing the milestone (an unrelated write) must not fire
        // the reschedule trigger again.
        request
            .post(&format!(
                "/api/plans/{plan_pid}/milestones/{milestone_pid}/complete"
            ))
            .await
            .assert_status_ok();
        let after: Value = request
            .get(&format!("/api/automations/runs?automation={rule_pid}"))
            .await
            .json();
        assert_eq!(
            after.as_array().map(Vec::len),
            Some(1),
            "completing is not rescheduling"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// Set and forget: a deadline in the future is not fired by a sweep, and
// a cancelled one never fires at all.
async fn scheduled_actions_only_fire_when_due_and_only_once() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let plan_pid = create_plan!(request, "Deadline plan");
        let recipient = person("55555555-5555-5555-5555-555555555555");

        let future: Value = request
            .post("/api/scheduled-actions")
            .json(&json!({
                "subject_kind": "plan",
                "subject_pid": plan_pid,
                "action_kind": "notify",
                "in_days": 30,
                "recipient_ref": recipient,
                "message": "Gate review due",
            }))
            .await
            .json();
        assert_eq!(future["status"], "pending");

        // A notify with nowhere to send it is refused.
        assert_eq!(
            request
                .post("/api/scheduled-actions")
                .json(&json!({
                    "subject_kind": "plan",
                    "subject_pid": plan_pid,
                    "action_kind": "notify",
                    "in_days": 5,
                }))
                .await
                .status_code(),
            422
        );
        // So is a horizon beyond the cap.
        assert_eq!(
            request
                .post("/api/scheduled-actions")
                .json(&json!({
                    "subject_kind": "plan",
                    "subject_pid": plan_pid,
                    "action_kind": "expire_review",
                    "in_days": 4000,
                }))
                .await
                .status_code(),
            422
        );

        // Nothing is due yet.
        let swept: Value = request.post("/api/scheduled-actions/sweep").await.json();
        assert_eq!(swept["fired"], 0, "a future deadline must not fire early");
        let queue: Value = request
            .get("/api/scheduled-actions?status=pending")
            .await
            .json();
        assert_eq!(queue.as_array().map(Vec::len), Some(1));

        // Cancelling removes it from the queue; cancelling twice refuses.
        let pid = future["pid"].as_str().expect("pid");
        request
            .delete(&format!("/api/scheduled-actions/{pid}"))
            .await
            .assert_status_ok();
        assert_eq!(
            request
                .delete(&format!("/api/scheduled-actions/{pid}"))
                .await
                .status_code(),
            404,
            "a cancelled action is gone"
        );
        let after: Value = request.post("/api/scheduled-actions/sweep").await.json();
        assert_eq!(after["fired"], 0, "a cancelled deadline never fires");
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// Pin the due-time executor's outcomes, including malformed rows left by an
// older binary: the sweep records each refusal and continues with the rest.
async fn due_scheduled_actions_record_notify_expiry_and_malformed_outcomes() {
    use project_portfolio_management::models::capabilities::{NewScheduledAction, schedule_on};

    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let plan_pid: uuid::Uuid = create_plan!(request, "Due action plan").parse().unwrap();
        let due_at: project_portfolio_management::datetime::OffsetDateTime =
            (project_portfolio_management::datetime::Timestamp::now()
                .checked_sub_signed(project_portfolio_management::datetime::Duration::days(1))
                .unwrap())
            .into();
        let cases = [
            (
                "notify",
                json!({"recipient_ref":"person:scheduled-recipient", "message":"Due now"}),
                "notified",
            ),
            ("notify", json!({}), "failed: no recipient_ref"),
            ("expire_review", json!({}), "expired 0 review(s)"),
            (
                "retired_action_kind",
                json!({}),
                "failed: unknown action_kind",
            ),
        ];
        let mut pids = Vec::new();
        for (kind, payload, _) in &cases {
            let row = schedule_on(
                &mut project_portfolio_management::db::pool(&ctx),
                NewScheduledAction {
                    subject_kind: "plan".to_string(),
                    subject_pid: plan_pid,
                    action_kind: (*kind).to_string(),
                    payload: payload.clone(),
                    due_at,
                    source_automation_pid: None,
                    created_by: Some("coverage-operator".to_string()),
                },
            )
            .await
            .unwrap();
            pids.push(row.pid);
        }

        assert_eq!(
            project_portfolio_management::controllers::automation::sweep_due(&ctx)
                .await
                .unwrap(),
            (4, 0, false)
        );
        for ((_, _, expected), pid) in cases.iter().zip(&pids) {
            let outcome: String =
                sqlx::query_scalar("SELECT outcome FROM scheduled_actions WHERE pid = $1")
                    .bind(pid)
                    .fetch_one(project_portfolio_management::db::pool(&ctx))
                    .await
                    .unwrap();
            assert!(outcome.starts_with(expected), "{pid}: {outcome}");
        }
        assert_eq!(
            request
                .delete(&format!("/api/scheduled-actions/{}", pids[0]))
                .await
                .status_code(),
            422,
            "an already-fired action cannot be cancelled"
        );
        assert_eq!(
            project_portfolio_management::controllers::automation::sweep_due(&ctx)
                .await
                .unwrap(),
            (0, 0, false),
            "fired rows are never selected again"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// Pins pagination (agents/share/restful.md) on the three automation
// list endpoints — configured rules, their run log, and the deadline
// queue: signed next links walk every row once, there is no total, and
// a bad limit, cursor or offset is refused. The deadline queue's soonest-first order must hold under
// paging — a page must be a contiguous slice of the sorted order, not
// a reshuffled one. Mirrors `/api/plans`'s pagination test
// (`tests/requests/plans.rs`).
async fn automation_lists_are_paginated() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let plan_pid = create_plan!(request, "Automation ruleset board");

        // Five automations, all scoped to this plan and all matching the
        // same trigger, so one board move fires every one of them.
        for i in 0..5 {
            request
                .post("/api/automations")
                .json(&json!({
                    "plan_pid": plan_pid,
                    "name": format!("Rule {i}"),
                    "trigger_kind": "task_moved",
                    "to_status": "in_review",
                    "actions": [
                        { "kind": "add_label", "value": { "label": format!("paging-label-{i}") } },
                    ],
                }))
                .await
                .assert_status_ok();
        }

        super::assert_pages(&request, "/api/automations", 5).await;

        // Firing every rule at once populates the run log.
        let task: Value = request
            .post(&format!("/api/plans/{plan_pid}/tasks"))
            .json(&json!({ "title": "Trigger the rules" }))
            .await
            .json();
        let task_pid = task["pid"].as_str().expect("task pid").to_string();
        request
            .patch(&format!("/api/plans/{plan_pid}/tasks/{task_pid}"))
            .json(&json!({ "status": "in_review" }))
            .await
            .assert_status_ok();

        super::assert_pages(&request, "/api/automations/runs", 5).await;

        // Five deadlines at different horizons; the queue must page
        // through them soonest-first.
        for days in [10, 5, 20, 1, 15] {
            request
                .post("/api/scheduled-actions")
                .json(&json!({
                    "subject_kind": "plan",
                    "subject_pid": plan_pid,
                    "action_kind": "expire_review",
                    "in_days": days,
                }))
                .await
                .assert_status_ok();
        }

        let full: Value = request.get("/api/scheduled-actions?limit=10").await.json();
        let full_rows = full.as_array().expect("rows");
        assert_eq!(full_rows.len(), 5);
        let due_ats: Vec<&str> = full_rows
            .iter()
            .map(|r| r["due_at"].as_str().expect("due_at"))
            .collect();
        let mut sorted = due_ats.clone();
        sorted.sort_unstable();
        assert_eq!(due_ats, sorted, "the unpaginated queue is soonest-first");

        // Paged two at a time, the queue is the same soonest-first order.
        super::assert_pages(&request, "/api/scheduled-actions", 5).await;
        let (paged, _) = super::walk(&request, "/api/scheduled-actions?limit=2").await;
        assert_eq!(&paged, full_rows, "the pages keep the soonest-first order");
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// The destructive maintenance command is deliberately exercised only against
// the throwaway database each request test boots. It must empty application
// rows and recreate the append-only outbox record so the database remains usable.
async fn db_truncate_empties_the_service_and_recreates_the_outbox() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let plan_pid = create_plan!(request, "Disposable truncate check");
        let duplicate_pid = create_plan!(request, "Disposable duplicate");
        project_portfolio_management::models::merge_records::Model::record_on(
            project_portfolio_management::db::pool(&ctx),
            plan_pid.parse().unwrap(),
            duplicate_pid.parse().unwrap(),
            Some("coverage drill"),
            Some("operator"),
            Some(json!({"name":"Disposable duplicate"})),
        )
        .await
        .expect("record a merge before truncating");
        assert_eq!(
            project_portfolio_management::models::merge_records::Model::recent(&ctx, 1)
                .await
                .unwrap()
                .len(),
            1
        );
        let mut tx = project_portfolio_management::db::begin(&ctx).await.unwrap();
        let envelope = project_portfolio_management::streaming::Envelope {
            event_id: uuid::Uuid::new_v4(),
            schema_version: project_portfolio_management::streaming::SCHEMA_VERSION,
            entity: project_portfolio_management::streaming::ENTITY,
            kind: project_portfolio_management::streaming::EventKind::Updated,
            pid: plan_pid.clone(),
            seq: 99,
            actor: Some("operator".into()),
            name: "Disposable truncate check".into(),
        };
        project_portfolio_management::models::event_outbox::write(&mut tx, &envelope)
            .await
            .unwrap();
        tx.commit().await.unwrap();
        let events = project_portfolio_management::models::event_outbox::recent(&ctx, 10)
            .await
            .unwrap();
        assert!(events.iter().any(|event| event.seq == 99));
        App::truncate(&ctx)
            .await
            .expect("truncate the throwaway database");

        assert_eq!(
            request
                .get(&format!("/api/plans/{plan_pid}"))
                .await
                .status_code(),
            404
        );
        let plans: Value = request.get("/api/plans").await.json();
        assert_eq!(plans.as_array().map(Vec::len), Some(0));
        // A write after truncation proves the outbox tables were recreated and
        // all foreign-key deletion ordering left the schema operational.
        let replacement = create_plan!(request, "After truncate");
        assert!(!replacement.is_empty());
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// Assignee management: assign, see the workload (including unassigned),
// then unassign.
async fn assignee_workload_shows_the_open_pile_including_unassigned() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let plan_pid = create_plan!(request, "Staffed plan");
        let worker = person("66666666-6666-6666-6666-666666666666");
        let mut pids = Vec::new();
        for title in ["One", "Two"] {
            let task: Value = request
                .post(&format!("/api/plans/{plan_pid}/tasks"))
                .json(&json!({ "title": title }))
                .await
                .json();
            pids.push(task["pid"].as_str().expect("pid").to_string());
        }
        request
            .post(&format!("/api/plans/{plan_pid}/tasks/{}/assign", pids[0]))
            .json(&json!({ "assignee_ref": worker }))
            .await
            .assert_status_ok();

        let load: Value = request.get("/api/assignees/workload").await.json();
        let rows = load["assignees"].as_array().expect("assignees");
        assert_eq!(rows.len(), 2, "the assignee and the unassigned pile");
        assert!(
            rows.iter().any(|r| r["assignee_ref"] == "unassigned"),
            "unassigned work is surfaced: {rows:?}"
        );

        // A bad reference is refused; null unassigns.
        assert_eq!(
            request
                .post(&format!("/api/plans/{plan_pid}/tasks/{}/assign", pids[0]))
                .json(&json!({ "assignee_ref": "jo" }))
                .await
                .status_code(),
            422
        );
        let unassigned: Value = request
            .post(&format!("/api/plans/{plan_pid}/tasks/{}/assign", pids[0]))
            .json(&json!({ "assignee_ref": null }))
            .await
            .json();
        assert!(unassigned["assignee_ref"].is_null());
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// The Smart Score explains itself: a plan with no evidence scores null
// (not zero), and evidence moves the score and shrinks `missing`.
async fn smart_score_explains_itself_and_never_fakes_evidence() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let plan_pid = create_plan!(request, "Scored plan");
        let scored: Value = request
            .get(&format!("/api/plans/{plan_pid}/smart-score"))
            .await
            .json();
        let score = &scored["smart_score"];
        // A brand-new plan has exactly one piece of evidence: momentum.
        assert_eq!(score["band"], "high", "just-updated plans have momentum");
        assert!(
            score["missing"]
                .as_array()
                .expect("missing")
                .iter()
                .any(|m| m == "roi"),
            "the absent evidence is named: {score:?}"
        );
        assert!(
            score["coverage"].as_f64().expect("coverage") < 1.0,
            "thin evidence is disclosed"
        );

        // Add an expert verdict; the review component appears.
        let expert = person("77777777-7777-7777-7777-777777777777");
        let review: Value = request
            .post("/api/reviews")
            .json(&json!({
                "subject_kind": "plan", "subject_pid": plan_pid, "reviewer_ref": expert,
            }))
            .await
            .json();
        let review_pid = review["pid"].as_str().expect("pid");
        request
            .post(&format!("/api/reviews/{review_pid}/respond"))
            .json(&json!({ "response": "accept" }))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/reviews/{review_pid}/submit"))
            .json(&json!({ "score": 90, "recommendation": "advance" }))
            .await
            .assert_status_ok();

        let rescored: Value = request
            .get(&format!("/api/plans/{plan_pid}/smart-score"))
            .await
            .json();
        let components = rescored["smart_score"]["components"]
            .as_array()
            .expect("components");
        assert!(
            components.iter().any(|c| c["name"] == "expert_review"),
            "the verdict became evidence: {components:?}"
        );
        assert!(
            rescored["smart_score"]["coverage"]
                .as_f64()
                .expect("coverage")
                > scored["smart_score"]["coverage"]
                    .as_f64()
                    .expect("coverage"),
            "coverage grew with the evidence"
        );

        // The ranked queue includes it and carries the band.
        let ranked: Value = request.get("/api/prioritization").await.json();
        let plans = ranked["plans"].as_array().expect("plans");
        assert!(plans.iter().any(|p| p["pid"] == plan_pid.as_str()));
        assert!(plans[0]["band"].is_string());
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// Bird's-eye visibility: every phase is reported, and a plan's
// readiness names each blocker instead of just saying "not ready".
async fn lifecycle_reports_every_phase_and_names_each_blocker() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let plan_pid = create_plan!(request, "Lifecycle plan");
        let funnel: Value = request.get("/api/lifecycle").await.json();
        let phases = funnel["phases"].as_array().expect("phases");
        assert_eq!(phases.len(), 6, "every phase appears, even at zero");
        assert!(
            phases
                .iter()
                .any(|p| p["phase"] == "in_delivery" && p["live"] == 1),
            "the new plan is in delivery: {phases:?}"
        );

        // A clean plan is ready for its first gate.
        let clean: Value = request
            .get(&format!("/api/plans/{plan_pid}/lifecycle"))
            .await
            .json();
        assert_eq!(clean["readiness"]["ready"], true);
        assert_eq!(clean["readiness"]["next_gate"], "g0_concept");

        // Block it: an outstanding review and a blocked task.
        let expert = person("88888888-8888-8888-8888-888888888888");
        request
            .post("/api/reviews")
            .json(&json!({
                "subject_kind": "plan", "subject_pid": plan_pid, "reviewer_ref": expert,
            }))
            .await
            .assert_status_ok();
        let task: Value = request
            .post(&format!("/api/plans/{plan_pid}/tasks"))
            .json(&json!({ "title": "Stuck" }))
            .await
            .json();
        let task_pid = task["pid"].as_str().expect("pid");
        request
            .patch(&format!("/api/plans/{plan_pid}/tasks/{task_pid}"))
            .json(&json!({ "status": "blocked" }))
            .await
            .assert_status_ok();

        let blocked: Value = request
            .get(&format!("/api/plans/{plan_pid}/lifecycle"))
            .await
            .json();
        assert_eq!(blocked["readiness"]["ready"], false);
        let blockers = blocked["readiness"]["blockers"]
            .as_array()
            .expect("blockers");
        assert!(
            blockers.iter().any(|b| b == "reviews_answered"),
            "{blockers:?}"
        );
        assert!(
            blockers.iter().any(|b| b == "nothing_blocked"),
            "{blockers:?}"
        );
        assert_eq!(
            blocked["readiness"]["checks"].as_array().map(Vec::len),
            Some(5),
            "every check is reported, passing or not"
        );
    })
    .await;
}

/// AU-76: a label an automation adds is an edit like any other: it writes an `updated` audit row.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_label_added_by_a_rule_is_audited_as_an_update() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let plan_pid = create_plan!(request, "Labelled by a rule");
        request
            .post("/api/automations")
            .json(&json!({
                "plan_pid": plan_pid, "name": "Label it", "trigger_kind": "task_moved", "to_status": "in_review",
                "actions": [{ "kind": "add_label", "value": { "label": "auto-labelled" } }],
            }))
            .await
            .assert_status_success();
        let task: Value = request
            .post(&format!("/api/plans/{plan_pid}/tasks"))
            .json(&json!({ "title": "Move me" }))
            .await
            .json();
        request
            .patch(&format!("/api/plans/{plan_pid}/tasks/{}", task["pid"].as_str().expect("task")))
            .json(&json!({ "status": "in_review" }))
            .await
            .assert_status_ok();
        let plan: Value = request.get(&format!("/api/plans/{plan_pid}")).await.json();
        assert_eq!(plan["tags"], json!(["auto-labelled"]), "{plan}");
        let audit: Value = request.get(&format!("/api/plans/{plan_pid}/audit")).await.json();
        assert!(audit.to_string().contains("\"updated\""), "no updated row: {audit}");
    })
    .await;
}
