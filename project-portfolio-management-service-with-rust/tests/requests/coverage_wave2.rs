//! Targeted DB request tests for uncovered branches in the largest service controllers:
//! MSPDI single/batch import, Jira/Asana tracker import, start control, strategy scenarios &
//! benefits, resource leveling, programme gates, bulk review/sweep, automation edge cases,
//! and plan model/datetime Postgres text decoding.
//!
//! `#[ignore]`d: needs PostgreSQL; run with `cargo test -- --ignored`.

use axa_test::prelude::*;
use axum::body::Bytes;
use project_portfolio_management::app::App;
use serde_json::{Value, json};
use serial_test::serial;
use sqlx::{Executor, Row};
use std::fmt::Write;
use uuid::Uuid;

async fn create_plan(request: &axum_test::TestServer, kind: &str, name: &str) -> String {
    let created: Value = request
        .post("/api/plans")
        .json(&json!({ "kind": kind, "name": name }))
        .await
        .json();
    created["pid"].as_str().expect("plan pid").to_string()
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn mspdi_import_covers_non_utf8_workflows_constraints_cycles_and_calendars() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let p = create_plan(&request, "Project", "MSPDI Edge Plan").await;

        // Non-UTF8 upload -> 422.
        let bad = request
            .post(&format!("/api/plans/{p}/import/mspdi"))
            .bytes(Bytes::from_static(&[0xff, 0xfe]))
            .await;
        assert_eq!(bad.status_code(), 422);
        // AU-152: numbers too large to compute with.
        for (project, task) in [
            ("", format!("<Duration>PT{}H0M0S</Duration>", i64::MAX)),
            ("<MinutesPerDay>9223372036854775807</MinutesPerDay>", "<Duration>PT8H0M0S</Duration>".to_string()),
        ] {
            let xml = format!("<Project>{project}<Tasks><Task><UID>1</UID><Name>T</Name>{task}</Task></Tasks></Project>");
            let bad = request.post(&format!("/api/plans/{p}/import/mspdi")).text(xml).await;
            assert_eq!(bad.status_code(), 422, "{}", bad.text());
        }

        // Restricted workflow with only an initial state -> notes for restricted moves, no active, no done.
        super::seed_task_workflow(
            &ctx,
            &p,
            "Locked",
            json!([{ "key": "open", "label": "Open", "category": "todo", "is_initial": true, "is_terminal": false }]),
            json!([]),
        )
        .await;

        let long_title = "T".repeat(2100);
        // > MAX_HOLIDAYS (366) calendar exceptions to trigger truncation note.
        let mut ex = String::new();
        let mut day = project_portfolio_management::datetime::Date::from_ymd_opt(2026, 1, 1).unwrap();
        for _ in 0..380 {
            let s = day.format("%Y-%m-%d").to_string();
            write!(
                ex,
                "<Exception><EnteredByOccurrences>0</EnteredByOccurrences><TimePeriod>\
                 <FromDate>{s}T00:00:00</FromDate><ToDate>{s}T23:59:59</ToDate></TimePeriod></Exception>"
            )
            .unwrap();
            day = day.succ_opt().unwrap();
        }
        let xml = format!(
            "<Project xmlns=\"http://schemas.microsoft.com/project\"><Name>Edges</Name>\
             <MinutesPerDay>480</MinutesPerDay><CalendarUID>1</CalendarUID>\
             <Calendars><Calendar><UID>1</UID><Name>Std</Name><IsBaseCalendar>1</IsBaseCalendar>\
             <WeekDays>\
               <WeekDay><DayType>1</DayType><DayWorking>0</DayWorking></WeekDay>\
               <WeekDay><DayType>2</DayType><DayWorking>1</DayWorking></WeekDay>\
               <WeekDay><DayType>3</DayType><DayWorking>1</DayWorking></WeekDay>\
               <WeekDay><DayType>4</DayType><DayWorking>1</DayWorking></WeekDay>\
               <WeekDay><DayType>5</DayType><DayWorking>1</DayWorking></WeekDay>\
               <WeekDay><DayType>6</DayType><DayWorking>1</DayWorking></WeekDay>\
               <WeekDay><DayType>7</DayType><DayWorking>0</DayWorking></WeekDay>\
             </WeekDays><Exceptions>{ex}</Exceptions></Calendar></Calendars>\
             <Tasks>\
               <Task><UID>1</UID><Name>{long_title}</Name><OutlineLevel>1</OutlineLevel><PercentComplete>50</PercentComplete><Start>2026-11-02T08:00:00</Start><Duration>PT8H0M0S</Duration><ConstraintType>1</ConstraintType></Task>\
               <Task><UID>2</UID><Name>MFO</Name><OutlineLevel>1</OutlineLevel><PercentComplete>100</PercentComplete><Start>2026-11-03T08:00:00</Start><Duration>PT8H0M0S</Duration><ConstraintType>3</ConstraintType><ConstraintDate>2026-11-10T08:00:00</ConstraintDate><PredecessorLink><PredecessorUID>3</PredecessorUID><Type>2</Type></PredecessorLink></Task>\
               <Task><UID>3</UID><Name>SNET</Name><OutlineLevel>1</OutlineLevel><Start>2026-11-04T08:00:00</Start><Duration>PT8H0M0S</Duration><ConstraintType>4</ConstraintType><ConstraintDate>2026-11-12T08:00:00</ConstraintDate><PredecessorLink><PredecessorUID>2</PredecessorUID><Type>1</Type></PredecessorLink></Task>\
               <Task><UID>4</UID><Name>SNLT</Name><OutlineLevel>1</OutlineLevel><Start>2026-11-05T08:00:00</Start><Duration>PT8H0M0S</Duration><ConstraintType>5</ConstraintType><ConstraintDate>2026-11-15T08:00:00</ConstraintDate></Task>\
               <Task><UID>5</UID><Name>FNET</Name><OutlineLevel>1</OutlineLevel><Start>2026-11-06T08:00:00</Start><Duration>PT8H0M0S</Duration><ConstraintType>6</ConstraintType><ConstraintDate>2026-11-18T08:00:00</ConstraintDate></Task>\
               <Task><UID>6</UID><Name>FNLT</Name><OutlineLevel>1</OutlineLevel><Start>2026-11-09T08:00:00</Start><Duration>PT8H0M0S</Duration><ConstraintType>7</ConstraintType><ConstraintDate>2026-11-20T08:00:00</ConstraintDate></Task>\
               <Task><UID>7</UID><Name>BadDates</Name><OutlineLevel>1</OutlineLevel><Start>1800-01-01T08:00:00</Start><Duration>PT8H0M0S</Duration><ConstraintType>4</ConstraintType><ConstraintDate>1800-01-02T08:00:00</ConstraintDate><PredecessorLink><PredecessorUID>999</PredecessorUID><Type>1</Type></PredecessorLink></Task>\
             </Tasks></Project>"
        );
        let first: Value = request
            .post(&format!("/api/plans/{p}/import/mspdi?dry_run=false"))
            .bytes(Bytes::from(xml.clone()))
            .await
            .json();
        let notes = first["unmapped"].to_string();
        assert!(notes.contains("no active state"), "{notes}");
        assert!(notes.contains("no done state"), "{notes}");
        assert!(notes.contains("truncated"), "{notes}");
        assert!(notes.contains("as-late-as-possible"), "{notes}");
        assert!(notes.contains("close a cycle"), "{notes}");

        // Second import onto same plan: plan already has a calendar -> note recorded.
        let second: Value = request
            .post(&format!("/api/plans/{p}/import/mspdi?dry_run=true"))
            .bytes(Bytes::from(xml))
            .await
            .json();
        assert!(
            second["unmapped"]
                .to_string()
                .contains("already has a calendar"),
            "{second}"
        );

        // No-business-days calendar + restricted workflow transitions on a fresh plan.
        let p2 = create_plan(&request, "Project", "NoWorkDays Plan").await;
        super::seed_task_workflow(
            &ctx,
            &p2,
            "Restricted",
            json!([
                { "key": "open", "label": "Open", "category": "todo", "is_initial": true, "is_terminal": false },
                { "key": "doing", "label": "Doing", "category": "active", "is_initial": false, "is_terminal": false }
            ]),
            json!([{ "from": "open", "to": "doing" }]),
        )
        .await;
        let bad_cal = "<Project xmlns=\"http://schemas.microsoft.com/project\"><Name>NWD</Name><CalendarUID>1</CalendarUID>\
            <Calendars><Calendar><UID>1</UID><Name>None</Name><IsBaseCalendar>1</IsBaseCalendar><WeekDays>\
            <WeekDay><DayType>1</DayType><DayWorking>0</DayWorking></WeekDay>\
            <WeekDay><DayType>2</DayType><DayWorking>0</DayWorking></WeekDay>\
            <WeekDay><DayType>3</DayType><DayWorking>0</DayWorking></WeekDay>\
            <WeekDay><DayType>4</DayType><DayWorking>0</DayWorking></WeekDay>\
            <WeekDay><DayType>5</DayType><DayWorking>0</DayWorking></WeekDay>\
            <WeekDay><DayType>6</DayType><DayWorking>0</DayWorking></WeekDay>\
            <WeekDay><DayType>7</DayType><DayWorking>0</DayWorking></WeekDay>\
            </WeekDays></Calendar></Calendars><Tasks><Task><UID>1</UID><Name>One</Name><OutlineLevel>1</OutlineLevel></Task></Tasks></Project>";
        let r2: Value = request
            .post(&format!("/api/plans/{p2}/import/mspdi?dry_run=false"))
            .bytes(Bytes::from(bad_cal))
            .await
            .json();
        assert!(
            r2["unmapped"]
                .to_string()
                .contains("could not be imported"),
            "{r2}"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn tracker_import_covers_restricted_workflow_out_of_range_due_reimport_and_cycle() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let p = create_plan(&request, "Project", "Tracker Edge Plan").await;
        super::seed_task_workflow(
            &ctx,
            &p,
            "Locked",
            json!([{ "key": "open", "label": "Open", "category": "todo", "is_initial": true, "is_terminal": false }]),
            json!([]),
        )
        .await;

        let csv1 = "Issue key,Summary,Status,Due date,Outward issue link (Blocks)\n\
                    PRJ-1,First task,In Progress,1800-01-01,PRJ-2\n\
                    PRJ-2,Second task,Done,2026-12-01,PRJ-1\n";
        let first: Value = request
            .post(&format!("/api/plans/{p}/import/jira?dry_run=false"))
            .bytes(Bytes::from(csv1))
            .await
            .json();
        let notes = first["unmapped"].to_string();
        assert!(notes.contains("no active state"), "{notes}");
        assert!(notes.contains("no done state"), "{notes}");
        assert!(notes.contains("due date is out of range"), "{notes}");
        assert!(notes.contains("close a cycle"), "{notes}");

        // Restricted transitions workflow on a second plan triggers "restricts moves".
        let p_rest = create_plan(&request, "Project", "Tracker Restricted Plan").await;
        super::seed_task_workflow(
            &ctx,
            &p_rest,
            "Restricted",
            json!([
                { "key": "open", "label": "Open", "category": "todo", "is_initial": true, "is_terminal": false },
                { "key": "doing", "label": "Doing", "category": "active", "is_initial": false, "is_terminal": false }
            ]),
            json!([{ "from": "open", "to": "doing" }]),
        )
        .await;
        let rest_resp: Value = request
            .post(&format!("/api/plans/{p_rest}/import/jira?dry_run=true"))
            .bytes(Bytes::from(csv1))
            .await
            .json();
        assert!(
            rest_resp["unmapped"].to_string().contains("restricts moves"),
            "{rest_resp}"
        );

        // Re-import updates the existing tasks.
        let csv2 = "Issue key,Summary,Status,Due date,Outward issue link (Blocks)\n\
                    PRJ-1,First task updated,In Progress,2026-11-30,\n\
                    PRJ-2,Second task updated,Done,2026-12-05,\n";
        let second: Value = request
            .post(&format!("/api/plans/{p}/import/jira?dry_run=false"))
            .bytes(Bytes::from(csv2))
            .await
            .json();
        assert_eq!(second["tasks_updated"], 2, "{second}");
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn start_control_and_programme_gates_cover_child_tree_rollups_and_bottleneck_months() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let prog = create_plan(&request, "Program", "Care Programme").await;
        let child: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Care Ward", "parent_ref": prog }))
            .await
            .json();
        let child_pid = child["pid"].as_str().unwrap().to_string();

        // Skill pool + low capacity commitment + firm allocation on child exceeding capacity.
        let pool: Value = request
            .post("/api/skill-pools")
            .json(&json!({ "name": "Clinical Nursing", "roles": ["nurse"], "skills": ["ward"] }))
            .await
            .json();
        let pool_pid = pool["pid"].as_str().unwrap().to_string();

        let today = project_portfolio_management::tz::deployment_today();
        let month_str = today.format("%Y-%m").to_string();
        let start_str = today.format("%Y-%m-01").to_string();
        let end_date = project_portfolio_management::capacity_heatmap::add_months(
            today.with_day(1).unwrap_or(today),
            3,
        );
        let end_str = end_date.format("%Y-%m-%d").to_string();

        // Commitment on non-Program -> 422; bad delivered_fte -> 422.
        assert_eq!(
            request
                .put("/api/capacity-commitments")
                .json(&json!({
                    "plan_pid": child_pid,
                    "pool_pid": pool_pid,
                    "kind": "supply",
                    "month": month_str,
                    "committed_fte": 0.5,
                    "organization": "Ward Trust"
                }))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .put("/api/capacity-commitments")
                .json(&json!({
                    "plan_pid": prog,
                    "pool_pid": pool_pid,
                    "kind": "supply",
                    "month": month_str,
                    "committed_fte": 0.5,
                    "delivered_fte": -1.0,
                    "organization": "Ward Trust"
                }))
                .await
                .status_code(),
            422
        );
        request
            .put("/api/capacity-commitments")
            .json(&json!({
                "plan_pid": prog,
                "pool_pid": pool_pid,
                "kind": "supply",
                "month": month_str,
                "committed_fte": 0.5,
                "organization": "Ward Trust",
                "note": "  committed  "
            }))
            .await
            .assert_status_ok();

        // Allocation on child plan + budget line + benefit so both start-control and programme-gates roll up child tree.
        let nurse = format!("person:{}", Uuid::new_v4());
        request
            .post(&format!("/api/plans/{child_pid}/allocations"))
            .json(&json!({
                "person_ref": nurse,
                "role": "nurse",
                "percent": 100,
                "start_date": start_str,
                "end_date": end_str
            }))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/plans/{child_pid}/budget-lines"))
            .json(&json!({ "category": "capex", "description": "Staffing", "currency": "GBP", "planned_minor": 100_000 }))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/plans/{child_pid}/benefits"))
            .json(&json!({
                "title": "Faster discharge",
                "category": "cost_saving",
                "currency": "GBP",
                "target_minor": 250_000
            }))
            .await
            .assert_status_ok();

        let check: Value = request
            .get(&format!("/api/plans/{prog}/start-check"))
            .await
            .json();
        assert!(check.to_string().contains("Clinical Nursing"), "{check}");

        let status: Value = request
            .get(&format!("/api/plans/{prog}/programme-status"))
            .await
            .json();
        assert_eq!(status["status"], "active", "{status}");
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn strategy_covers_proposal_scenario_evaluation_budget_cap_and_benefit_realization() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let p = create_plan(&request, "Project", "Strategy Plan").await;
        let other = create_plan(&request, "Project", "Other Plan").await;

        let prop: Value = request
            .post("/api/proposals")
            .json(&json!({
                "title": "New Radiology",
                "kind_target": "Project",
                "currency": "GBP",
                "requested_minor": 75_000
            }))
            .await
            .json();
        let prop_pid = prop["pid"].as_str().unwrap().to_string();

        // Unknown proposal -> 422.
        assert_eq!(
            request
                .post("/api/scenarios")
                .json(&json!({ "name": "Bad", "proposal_pids": [Uuid::new_v4()] }))
                .await
                .status_code(),
            422
        );
        // Generate scenario with budget_cap_minor but no currency -> 422.
        assert_eq!(
            request
                .post("/api/scenarios/generate")
                .json(&json!({ "name": "NoCurr", "budget_cap_minor": 10_000 }))
                .await
                .status_code(),
            422
        );

        // Scenario with proposal member -> evaluate runs proposal_member_fact.
        let sc: Value = request
            .post("/api/scenarios")
            .json(&json!({
                "name": "With Proposal",
                "plan_pids": [p],
                "proposal_pids": [prop_pid],
                "budget_cap_minor": 100_000,
                "currency": "GBP"
            }))
            .await
            .json();
        let sc_pid = sc["pid"].as_str().unwrap();
        let eval: Value = request
            .get(&format!("/api/scenarios/{sc_pid}/evaluate"))
            .await
            .json();
        assert!(eval.to_string().contains(&prop_pid), "{eval}");

        // Benefit realization with note + wrong-plan 404 + status-only (no amount_minor).
        let ben: Value = request
            .post(&format!("/api/plans/{p}/benefits"))
            .json(&json!({
                "title": "Reduced wait",
                "category": "cost_saving",
                "currency": "GBP",
                "target_minor": 50_000
            }))
            .await
            .json();
        let ben_pid = ben["pid"].as_str().unwrap();
        assert_eq!(
            request
                .post(&format!("/api/plans/{other}/benefits/{ben_pid}/realize"))
                .json(&json!({ "amount_minor": 1000 }))
                .await
                .status_code(),
            404
        );
        assert_eq!(
            request
                .post(&format!("/api/plans/{p}/benefits/{ben_pid}/realize"))
                .json(&json!({ "status": "bogus" }))
                .await
                .status_code(),
            422
        );
        let realized: Value = request
            .post(&format!("/api/plans/{p}/benefits/{ben_pid}/realize"))
            .json(&json!({ "note": "Q1 audit", "status": "on_track" }))
            .await
            .json();
        assert_eq!(realized["realized_note"], "Q1 audit", "{realized}");
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn leveling_covers_invalid_load_background_allocations_and_apply_refusals() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let p1 = create_plan(&request, "Project", "Level Plan 1").await;
        let p2 = create_plan(&request, "Project", "Level Plan 2").await;

        assert_eq!(
            request
                .get(&format!("/api/plans/{p1}/leveling?load_percent=0"))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .get(&format!("/api/plans/{p1}/leveling?load_percent=101"))
                .await
                .status_code(),
            422
        );

        // Availability range + background allocation on p2 + overlapping tasks on p1.
        let ada = format!("person:{}", Uuid::new_v4());
        request
            .post("/api/availability")
            .json(&json!({
                "person_ref": ada,
                "from": "2026-11-02",
                "to": "2026-11-10",
                "max_percent": 50
            }))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/plans/{p2}/allocations"))
            .json(&json!({
                "person_ref": ada,
                "percent": 50,
                "start_date": "2026-11-02",
                "end_date": "2026-11-10"
            }))
            .await
            .assert_status_ok();
        let t1: Value = request
            .post(&format!("/api/plans/{p1}/tasks"))
            .json(&json!({
                "title": "T1",
                "start_date": "2026-11-02",
                "duration_days": 4,
                "assignee_ref": ada
            }))
            .await
            .json();
        let t1_pid = t1["pid"].as_str().unwrap().to_string();
        let _t2: Value = request
            .post(&format!("/api/plans/{p1}/tasks"))
            .json(&json!({
                "title": "T2",
                "start_date": "2026-11-02",
                "duration_days": 4,
                "assignee_ref": ada
            }))
            .await
            .json();

        let proposal: Value = request
            .get(&format!("/api/plans/{p1}/leveling?allow_critical=true"))
            .await
            .json();
        let (mv_pid, mv_start) = proposal["moves"]
            .as_array()
            .and_then(|a| a.first())
            .map_or_else(
                || (t1_pid.clone(), "2026-11-09".to_string()),
                |m| {
                    (
                        m["pid"].as_str().unwrap().to_string(),
                        m["to_start"].as_str().unwrap().to_string(),
                    )
                },
            );

        // Apply refusals: empty moves, long reason, duplicate task_pid.
        assert_eq!(
            request
                .post(&format!("/api/plans/{p1}/leveling/apply"))
                .json(&json!({ "confirm": true, "moves": [] }))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .post(&format!("/api/plans/{p1}/leveling/apply"))
                .json(&json!({
                    "confirm": true,
                    "reason": "x".repeat(501),
                    "moves": [{ "task_pid": mv_pid, "start_date": mv_start }]
                }))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .post(&format!("/api/plans/{p1}/leveling/apply"))
                .json(&json!({
                    "confirm": true,
                    "allow_critical": true,
                    "moves": [
                        { "task_pid": mv_pid, "start_date": mv_start },
                        { "task_pid": mv_pid, "start_date": mv_start }
                    ]
                }))
                .await
                .status_code(),
            422
        );
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn mspdi_batch_covers_bool_date_fields_links_rates_fixed_costs_and_bad_parent() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        for body in [
            json!({ "key": "is_urgent", "label": "Urgent", "type": "bool", "applies_to": "task" }),
            json!({ "key": "review_on", "label": "Review", "type": "date", "applies_to": "task" }),
            json!({ "key": "score_num", "label": "Score", "type": "integer", "applies_to": "task" }),
        ] {
            request
                .post("/api/custom-fields")
                .json(&body)
                .await
                .assert_status_ok();
        }
        // Invalid parent_pid -> 422.
        assert_eq!(
            request
                .post("/api/import/mspdi-batch")
                .json(&json!({ "parent_pid": Uuid::new_v4(), "projects": [] }))
                .await
                .status_code(),
            422
        );

        // No <Name>, no CurrencyCode, bool/date/invalid number custom fields, SS/FF/SF/cycle/missing links,
        // unmapped resource with StandardRate, and FixedCost without currency.
        let xml = "<Project xmlns=\"http://schemas.microsoft.com/project\"><MinutesPerDay>480</MinutesPerDay>\
            <ExtendedAttributes>\
              <ExtendedAttribute><FieldID>111</FieldID><FieldName>Flag1</FieldName><Alias>Urgent</Alias></ExtendedAttribute>\
              <ExtendedAttribute><FieldID>222</FieldID><FieldName>Date1</FieldName><Alias>Review</Alias></ExtendedAttribute>\
              <ExtendedAttribute><FieldID>333</FieldID><FieldName>Number1</FieldName><Alias>Score</Alias></ExtendedAttribute>\
            </ExtendedAttributes>\
            <Tasks>\
              <Task><UID>1</UID><Name>A</Name><OutlineLevel>1</OutlineLevel><Start>2026-11-02T08:00:00</Start><Duration>PT8H0M0S</Duration><FixedCost>500</FixedCost>\
                <ExtendedAttribute><FieldID>111</FieldID><Value>yes</Value></ExtendedAttribute>\
                <ExtendedAttribute><FieldID>222</FieldID><Value>2026-11-15T00:00:00</Value></ExtendedAttribute>\
                <ExtendedAttribute><FieldID>333</FieldID><Value>not-a-number</Value></ExtendedAttribute>\
                <PredecessorLink><PredecessorUID>2</PredecessorUID><Type>0</Type></PredecessorLink>\
                <PredecessorLink><PredecessorUID>99</PredecessorUID><Type>1</Type></PredecessorLink></Task>\
              <Task><UID>2</UID><Name>B</Name><OutlineLevel>1</OutlineLevel><Start>2026-11-03T08:00:00</Start><Duration>PT8H0M0S</Duration>\
                <PredecessorLink><PredecessorUID>1</PredecessorUID><Type>3</Type></PredecessorLink></Task>\
              <Task><UID>3</UID><Name>C</Name><OutlineLevel>1</OutlineLevel><Start>2026-11-04T08:00:00</Start><Duration>PT8H0M0S</Duration>\
                <PredecessorLink><PredecessorUID>2</PredecessorUID><Type>2</Type></PredecessorLink></Task>\
            </Tasks>\
            <Resources><Resource><UID>1</UID><Name>Unmapped Dev</Name><StandardRate>100</StandardRate></Resource></Resources>\
            <Assignments><Assignment><TaskUID>1</TaskUID><ResourceUID>1</ResourceUID></Assignment></Assignments></Project>";

        let res: Value = request
            .post("/api/import/mspdi-batch?dry_run=false")
            .json(&json!({
                "field_map": { "urgent": "is_urgent", "review": "review_on", "score": "score_num" },
                "projects": [{ "xml": xml }]
            }))
            .await
            .json();
        assert_eq!(res["projects"][0]["project"], "Project 1", "{res}");
        assert_eq!(res["projects"][0]["costs"]["stored"], 0, "{res}");
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn bulk_reject_sweep_automation_edges_plan_model_and_datetime_text_decode() {
    super::isolate_search_index();
    let dir = tempfile::tempdir().expect("tempdir");
    // SAFETY: `#[serial]` — nothing else runs while this is set.
    unsafe { std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR", dir.path()) };
    request::<App, _, _>(|request, ctx| async move {
        // 1. Bulk review-queue reject + stale running job sweep requeue.
        let p = create_plan(&request, "Project", "Dup Target Plan").await;
        let _ = request
            .post("/api/plans/import?format=jsonl&on_keyless=review")
            .content_type("text/plain")
            .bytes(Bytes::from(
                json!({ "name": "Dup Target Plan", "kind": "Project" }).to_string(),
            ))
            .await;
        let queue: Value = request.get("/api/plans/review-queue").await.json();
        if let Some(first) = queue.as_array().and_then(|a| a.first()) {
            let qpid = first["pid"].as_str().unwrap();
            let rejected: Value = request
                .post(&format!("/api/plans/review-queue/{qpid}/reject"))
                .await
                .json();
            assert_eq!(rejected["status"], "rejected", "{rejected}");
        }
        // Create a real export job, backdate it as a stale 'running' job, and verify run_sweep requeues it.
        let exp: Value = request
            .post("/api/plans/export")
            .json(&json!({ "format": "jsonl" }))
            .await
            .json();
        let stale_pid = Uuid::parse_str(exp["job_id"].as_str().unwrap()).unwrap();
        let old = project_portfolio_management::datetime::OffsetDateTime::from(
            project_portfolio_management::datetime::Timestamp::from_timestamp(
                project_portfolio_management::datetime::Timestamp::now().timestamp() - 5 * 3600,
                0,
            )
            .unwrap(),
        );
        sqlx::query("UPDATE bulk_jobs SET status = 'running', updated_at = $1 WHERE pid = $2")
            .bind(old)
            .bind(stale_pid)
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .unwrap();
        let swept = project_portfolio_management::controllers::bulk::run_sweep(&ctx)
            .await
            .unwrap();
        assert!(swept["jobs_requeued"].as_u64().unwrap_or(0) >= 1, "{swept}");

        // 2. Automation edges: overlong scheduled message -> 422; rule with no dependent plans; milestone sweep.
        assert_eq!(
            request
                .post("/api/scheduled-actions")
                .json(&json!({
                    "plan_pid": p,
                    "run_at": "2099-01-01T00:00:00Z",
                    "action_kind": "notify",
                    "action_value": { "recipient_ref": "person:a", "message": "m".repeat(2100) }
                }))
                .await
                .status_code(),
            422
        );
        let child: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Child Plan", "parent_ref": p }))
            .await
            .json();
        let child_pid = Uuid::parse_str(child["pid"].as_str().unwrap()).unwrap();

        // 3. PlanModel::list_children, ancestor_pids_on, search_paged.
        let kids = project_portfolio_management::models::plans::Model::list_children(&ctx, &p, 10)
            .await
            .unwrap();
        assert_eq!(kids.len(), 1);
        let mut tx = project_portfolio_management::db::begin(&ctx).await.unwrap();
        let anc = project_portfolio_management::models::plans::Model::ancestor_pids_on(
            &mut tx, child_pid,
        )
        .await
        .unwrap();
        tx.commit().await.unwrap();
        assert_eq!(anc, vec![Uuid::parse_str(&p).unwrap()]);
        let hits =
            project_portfolio_management::models::plans::Model::search_paged(&ctx, "Child", 10, 0)
                .await
                .unwrap();
        assert!(!hits.is_empty());

        // 4. Datetime Postgres text-protocol decoding (simple query -> PgValueFormat::Text).
        let rows = project_portfolio_management::db::pool(&ctx)
            .fetch_all(
                "SELECT '2026-06-15 12:34:56+00'::timestamptz AS ts, '2026-06-15'::date AS d",
            )
            .await
            .unwrap();
        let ts: project_portfolio_management::datetime::OffsetDateTime =
            rows[0].try_get("ts").unwrap();
        let d: project_portfolio_management::datetime::Date = rows[0].try_get("d").unwrap();
        assert_eq!(d.to_string(), "2026-06-15");
        assert_eq!(ts.to_utc().format("%Y-%m-%d").to_string(), "2026-06-15");
    })
    .await;
}

/// AU-255: setting a commitment again must not erase a delivered figure or a note that the request leaves
/// out, and `null` (or a blank note) is how a person removes one on purpose.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn saving_a_commitment_again_keeps_the_delivered_figure_and_note_it_leaves_out() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let prog = create_plan(&request, "Program", "Care Programme").await;
        let pool: Value = request
            .post("/api/skill-pools")
            .json(&json!({ "name": "Kept Figures", "roles": ["kept-figures"] }))
            .await
            .json();
        let pool_pid = pool["pid"].as_str().expect("pool pid").to_string();
        let base = json!({ "pool_pid": pool_pid, "plan_pid": prog, "kind": "supply", "month": "2027-03", "committed_fte": 2.0 });
        let save = |extra: Value| {
            let request = &request;
            let mut body = base.clone();
            body.as_object_mut()
                .expect("object")
                .extend(extra.as_object().expect("object").clone());
            async move {
                let r = request.put("/api/capacity-commitments").json(&body).await;
                r.assert_status_ok();
                let saved: Value = r.json();
                let listed: Value = request.get("/api/capacity-commitments").await.json();
                let row = listed["commitments"]
                    .as_array()
                    .expect("commitments")
                    .iter()
                    .find(|c| c["pid"] == saved["pid"])
                    .expect("listed")
                    .clone();
                assert_eq!(
                    (&row["delivered_fte"], &row["note"]),
                    (&saved["delivered_fte"], &saved["note"])
                );
                (saved["delivered_fte"].clone(), saved["note"].clone())
            }
        };

        // The first save of a commitment has nothing to keep.
        assert_eq!(save(json!({})).await, (Value::Null, Value::Null));
        let both = (json!(0.75), json!("agreed"));
        assert_eq!(save(json!({ "delivered_fte": 0.75, "note": "agreed" })).await, both);
        // Left out: both are kept.
        assert_eq!(save(json!({})).await, both);
        // One given, the other kept.
        assert_eq!(save(json!({ "delivered_fte": 1.0 })).await, (json!(1.0), json!("agreed")));
        assert_eq!(save(json!({ "note": "revised" })).await, (json!(1.0), json!("revised")));
        // `null` removes on purpose, one at a time.
        assert_eq!(save(json!({ "delivered_fte": null })).await, (Value::Null, json!("revised")));
        assert_eq!(save(json!({ "note": null })).await, (Value::Null, Value::Null));
        // A blank note removes it too.
        assert_eq!(save(json!({ "note": "again" })).await, (Value::Null, json!("again")));
        assert_eq!(save(json!({ "note": "  " })).await, (Value::Null, Value::Null));
    })
    .await;
}
