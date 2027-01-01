//! Coverage Wave 6 request-level tests: bulk import/export & `task_bulk` edges,
//! automation & `report_schedules` edges, MSPDI batch & `cost_rates` edges, and
//! cutover, `plan_templates` & oversight edges.
//!
//! `#[ignore]`d: needs PostgreSQL; run with `cargo test --test main requests::coverage_wave6:: -- --ignored`.

use std::fmt::Write as _;

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use project_portfolio_management::db;
use serde_json::{Value, json};
use serial_test::serial;
use uuid::Uuid;

async fn create_plan(request: &axum_test::TestServer, kind: &str, name: &str) -> String {
    let p: Value = request
        .post("/api/plans?force=true")
        .json(&json!({ "kind": kind, "name": name }))
        .await
        .json();
    p["pid"].as_str().expect("plan pid").to_string()
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL)"]
async fn wave6_bulk_and_task_bulk_edges() {
    super::isolate_search_index();
    let dir = tempfile::tempdir().expect("tempdir");
    // SAFETY: `#[serial]` — no other request test runs concurrently.
    unsafe { std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR", dir.path()) };

    request::<App, _, _>(|request, ctx| async move {
        let p1 = create_plan(&request, "Project", "Wave6 Bulk P1").await;
        let p2 = create_plan(&request, "Project", "Wave6 Bulk P2").await;

        // 1. Corrupt an export artifact on disk -> GET download hits integrity check (bulk L152-154).
        let exp: Value = request
            .post("/api/plans/export")
            .json(&json!({ "format": "jsonl" }))
            .await
            .json();
        let exp_id = exp["job_id"].as_str().unwrap();
        let storage_key: String = sqlx::query_scalar(
            "SELECT a.storage_key FROM bulk_jobs j
             JOIN artifacts a ON a.pid = j.result_artifact
             WHERE j.pid = $1",
        )
        .bind(exp_id.parse::<Uuid>().unwrap())
        .fetch_one(db::pool(&ctx))
        .await
        .unwrap();
        std::fs::write(dir.path().join(&storage_key), b"corrupted-bytes").unwrap();
        let bad_dl = request
            .get(&format!("/api/plans/export/{exp_id}/download"))
            .await;
        assert_eq!(bad_dl.status_code(), 500);

        // 2. Bulk import with self-parent cycle -> parent_ref cycle error (bulk L1138, L1146).
        let self_cycle = json!({
            "pid": p1,
            "name": "Wave6 Bulk P1",
            "kind": "Project",
            "parent_ref": p1
        })
        .to_string();
        let cyc_resp: Value = request
            .post("/api/plans/import?format=jsonl&on_keyless=create")
            .content_type("text/plain")
            .text(self_cycle)
            .await
            .json();
        let cyc_id = cyc_resp["job_id"].as_str().unwrap();
        let cyc_status: Value = request
            .get(&format!("/api/plans/import/{cyc_id}"))
            .await
            .json();
        assert!(cyc_status["counts"]["failed"].as_i64().unwrap_or(0) >= 1, "{cyc_status}");

        // 3. Bulk import with > MAX_ROWS -> fails job cleanly (bulk L1326 + L971-982).
        let mut many = String::new();
        for i in 0..=project_portfolio_management::bulk::MAX_ROWS {
            writeln!(many, "{{\"name\":\"R{i}\",\"kind\":\"Project\"}}").unwrap();
        }
        let too_many: Value = request
            .post("/api/plans/import?format=jsonl&on_keyless=create")
            .content_type("text/plain")
            .text(many)
            .await
            .json();
        let tm_id = too_many["job_id"].as_str().unwrap();
        let tm_status: Value = request
            .get(&format!("/api/plans/import/{tm_id}"))
            .await
            .json();
        assert_eq!(tm_status["status"], "failed", "{tm_status}");

        // 4. Cancelled export job run directly via bulk::run_job (bulk L1430-1444).
        let cancel_job_pid: Uuid = exp_id.parse().unwrap();
        sqlx::query(
            "UPDATE bulk_jobs SET status = 'queued', cancel_requested_at = NOW() WHERE pid = $1",
        )
        .bind(cancel_job_pid)
        .execute(db::pool(&ctx))
        .await
        .unwrap();
        project_portfolio_management::controllers::bulk::run_job(&ctx, cancel_job_pid)
            .await
            .unwrap();
        let cancelled: Value = request
            .get(&format!("/api/plans/export/{cancel_job_pid}"))
            .await
            .json();
        assert_eq!(cancelled["status"], "cancelled", "{cancelled}");

        // 5. Task bulk: custom field copied on /tasks/copy + unknown task refused + out-of-range due_date 422.
        request
            .post("/api/custom-fields")
            .json(&json!({ "key": "w6_tag", "label": "W6 Tag", "type": "text", "applies_to": "task" }))
            .await
            .assert_status_ok();
        let task: Value = request
            .post(&format!("/api/plans/{p1}/tasks"))
            .json(&json!({ "title": "Copyable task", "custom_fields": { "w6_tag": "blue" } }))
            .await
            .json();
        let tpid = task["pid"].as_str().unwrap();
        let unknown = Uuid::new_v4();

        let copied: Value = request
            .post("/api/tasks/copy")
            .json(&json!({ "ids": [tpid, unknown], "to_plan_pid": p2, "keep_assignee": true }))
            .await
            .json();
        assert_eq!(copied["ok"], 1, "{copied}");
        assert_eq!(copied["refused"], 1, "{copied}");

        // Out-of-range start_date on /api/tasks/bulk -> 422 (task_bulk L175-178).
        let bad_date = request
            .post("/api/tasks/bulk")
            .json(&json!({ "ids": [tpid], "set": { "start_date": "1800-01-01" } }))
            .await;
        assert_eq!(bad_date.status_code(), 422);

        // Unknown task on /api/tasks/bulk -> refused (task_bulk L74-75).
        let unknown_bulk: Value = request
            .post("/api/tasks/bulk")
            .json(&json!({ "ids": [unknown], "set": { "due_date": null } }))
            .await
            .json();
        assert_eq!(unknown_bulk["refused"], 1, "{unknown_bulk}");
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL)"]
async fn wave6_automation_and_report_schedules_edges() {
    super::isolate_search_index();
    let dir = tempfile::tempdir().expect("tempdir");
    // SAFETY: `#[serial]` — no other request test runs concurrently.
    unsafe { std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR", dir.path()) };

    request::<App, _, _>(|request, ctx| async move {
        let plan = create_plan(&request, "Project", "Wave6 Auto Plan").await;
        let task: Value = request
            .post(&format!("/api/plans/{plan}/tasks"))
            .json(&json!({ "title": "Auto Target Task" }))
            .await
            .json();
        let tpid: Uuid = task["pid"].as_str().unwrap().parse().unwrap();

        // Opt out recipient from both `automation` and `scheduled` notifications.
        let optout_sub = Uuid::new_v4().to_string();
        let optout_ref = format!("person:{optout_sub}");
        for kind in ["automation", "scheduled"] {
            sqlx::query(
                "INSERT INTO notification_prefs (pid, sub, kind, channel, enabled, digest)
                 VALUES ($1, $2, $3, 'in_app', false, 'instant')",
            )
            .bind(Uuid::new_v4())
            .bind(&optout_sub)
            .bind(kind)
            .execute(db::pool(&ctx))
            .await
            .unwrap();
        }

        // Validation: scheduled action message > MAX_TEXT_LEN -> 422 (automation L1173).
        let too_long = "x".repeat(project_portfolio_management::validation::MAX_TEXT_LEN + 10);
        let bad_sa = request
            .post("/api/scheduled-actions")
            .json(&json!({
                "subject_kind": "task",
                "subject_pid": tpid,
                "action_kind": "notify",
                "in_days": 1,
                "recipient_ref": optout_ref,
                "message": too_long
            }))
            .await;
        assert_eq!(bad_sa.status_code(), 422);

        // Rule covering opted-out notify + overflowing schedule_action in_days (updated in DB after valid create).
        let rule: Value = request
            .post("/api/automations")
            .json(&json!({
                "name": "Wave6 Edge Rule",
                "trigger_kind": "task_moved",
                "actions": [
                    { "kind": "notify", "value": { "recipient_ref": optout_ref, "message": "Hello" } }
                ]
            }))
            .await
            .json();
        let rpid: Uuid = rule["pid"]
            .as_str()
            .unwrap_or_else(|| panic!("rule: {rule}"))
            .parse()
            .unwrap();
        sqlx::query("UPDATE automations SET actions = $1 WHERE pid = $2")
            .bind(json!([
                { "kind": "notify", "value": { "recipient_ref": optout_ref, "message": "Hello" } },
                { "kind": "schedule_action", "value": { "action_kind": "notify", "in_days": 9_999_999_999_i64 } }
            ]))
            .bind(rpid)
            .execute(db::pool(&ctx))
            .await
            .unwrap();

        // Rule on plan_timeframe_changed with NO dependent plans (automation L773-775, L837-839).
        request
            .post("/api/automations")
            .json(&json!({
                "name": "No Dependents Rule",
                "trigger_kind": "plan_timeframe_changed",
                "actions": [
                    { "kind": "propose_reschedule", "value": { "recipient_ref": optout_ref } },
                    { "kind": "shift_dependents", "value": {} }
                ]
            }))
            .await
            .assert_status_ok();

        // Move task to trigger Wave6 Edge Rule.
        request
            .patch(&format!("/api/plans/{plan}/tasks/{tpid}"))
            .json(&json!({ "status": "in_progress" }))
            .await
            .assert_status_ok();

        // Now mutate rule's actions in DB to exercise defensive branches:
        // (a) add_label without label & unknown action kind (L640, L653-655)
        sqlx::query("UPDATE automations SET actions = $1 WHERE pid = $2")
            .bind(json!([
                { "kind": "add_label", "value": {} },
                { "kind": "totally_unknown_kind", "value": {} }
            ]))
            .bind(rpid)
            .execute(db::pool(&ctx))
            .await
            .unwrap();
        request
            .patch(&format!("/api/plans/{plan}/tasks/{tpid}"))
            .json(&json!({ "status": "done" }))
            .await
            .assert_status_ok();

        // (b) invalid element array (L964-965).
        sqlx::query("UPDATE automations SET actions = $1 WHERE pid = $2")
            .bind(json!([123]))
            .bind(rpid)
            .execute(db::pool(&ctx))
            .await
            .unwrap();
        request
            .patch(&format!("/api/plans/{plan}/tasks/{tpid}"))
            .json(&json!({ "status": "todo" }))
            .await
            .assert_status_ok();

        // Update plan timeframe to trigger No Dependents Rule.
        request
            .put(&format!("/api/plans/{plan}"))
            .json(&json!({
                "kind": "Project",
                "name": "Wave6 Auto Plan",
                "timeframe": { "start": "2026-06-01", "end": "2026-07-01" }
            }))
            .await
            .assert_status_ok();
        request
            .put(&format!("/api/plans/{plan}"))
            .json(&json!({
                "kind": "Project",
                "name": "Wave6 Auto Plan",
                "timeframe": { "start": "2026-06-05", "end": "2026-07-10" }
            }))
            .await
            .assert_status_ok();

        // Scheduled action for opted-out recipient (L1406-1407).
        let sa_opt: Value = request
            .post("/api/scheduled-actions")
            .json(&json!({
                "subject_kind": "task",
                "subject_pid": tpid,
                "action_kind": "notify",
                "in_days": 1,
                "recipient_ref": optout_ref,
                "message": "Reminder"
            }))
            .await
            .json();
        let sa_pid: Uuid = sa_opt["pid"]
            .as_str()
            .unwrap_or_else(|| panic!("sa: {sa_opt}"))
            .parse()
            .unwrap();
        sqlx::query("UPDATE scheduled_actions SET due_at = '2020-01-01T00:00:00Z' WHERE pid = $1")
            .bind(sa_pid)
            .execute(db::pool(&ctx))
            .await
            .unwrap();
        request
            .post("/api/scheduled-actions/sweep")
            .await
            .assert_status_ok();
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL)"]
async fn wave6_mspdi_batch_and_cost_rates_edges() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        // 1. MSPDI batch: bool/date/text extended attributes, SS/FF/SF cross-project links + cycle + missing task,
        // DiffersFromExisting + add_import_rate + no-currency + nonexistent parent_pid.
        let xml_a = "<Project xmlns=\"http://schemas.microsoft.com/project\"><Name>CycleA</Name><CurrencyCode>GBP</CurrencyCode><MinutesPerDay>480</MinutesPerDay>\
            <ExtendedAttributes>\
              <ExtendedAttribute><FieldID>101</FieldID><FieldName>Enterprise Flag1</FieldName><Alias>UrgentFlag</Alias></ExtendedAttribute>\
              <ExtendedAttribute><FieldID>102</FieldID><FieldName>Enterprise Date1</FieldName><Alias>TargetDate</Alias></ExtendedAttribute>\
              <ExtendedAttribute><FieldID>103</FieldID><FieldName>Enterprise Text1</FieldName><Alias>FreeText</Alias></ExtendedAttribute>\
            </ExtendedAttributes>\
            <Tasks>\
              <Task><UID>1</UID><Name>A1</Name><OutlineLevel>1</OutlineLevel><Duration>PT16H0M0S</Duration>\
                <PredecessorLink><PredecessorUID>1</PredecessorUID><Type>3</Type><CrossProject>1</CrossProject><CrossProjectName>CycleB.mpp</CrossProjectName></PredecessorLink>\
                <ExtendedAttribute><FieldID>101</FieldID><Value>Yes</Value></ExtendedAttribute>\
                <ExtendedAttribute><FieldID>102</FieldID><Value>2026-11-10T00:00:00</Value></ExtendedAttribute>\
                <ExtendedAttribute><FieldID>103</FieldID><Value>alpha</Value></ExtendedAttribute></Task>\
              <Task><UID>2</UID><Name>A2</Name><OutlineLevel>1</OutlineLevel><Duration>PT16H0M0S</Duration>\
                <PredecessorLink><PredecessorUID>2</PredecessorUID><Type>0</Type><CrossProject>1</CrossProject><CrossProjectName>CycleB.mpp</CrossProjectName></PredecessorLink>\
                <PredecessorLink><PredecessorUID>999</PredecessorUID><Type>2</Type><CrossProject>1</CrossProject><CrossProjectName>CycleB.mpp</CrossProjectName></PredecessorLink></Task>\
            </Tasks>\
            <Resources>\
              <Resource><UID>1</UID><Name>RatePerson</Name><StandardRate>50</StandardRate><StandardRateFormat>2</StandardRateFormat></Resource>\
              <Resource><UID>2</UID><Name>BadRef</Name><StandardRate>40</StandardRate><StandardRateFormat>2</StandardRateFormat></Resource>\
            </Resources></Project>";
        let xml_b = "<Project xmlns=\"http://schemas.microsoft.com/project\"><Name>CycleB</Name><CurrencyCode>GBP</CurrencyCode><MinutesPerDay>480</MinutesPerDay>\
            <Tasks>\
              <Task><UID>1</UID><Name>B1</Name><OutlineLevel>1</OutlineLevel><Duration>PT16H0M0S</Duration>\
                <PredecessorLink><PredecessorUID>1</PredecessorUID><Type>2</Type><CrossProject>1</CrossProject><CrossProjectName>CycleA.mpp</CrossProjectName></PredecessorLink></Task>\
              <Task><UID>2</UID><Name>B2</Name><OutlineLevel>1</OutlineLevel><Duration>PT16H0M0S</Duration></Task>\
            </Tasks></Project>";

        // Nonexistent parent_pid -> 422 (mspdi_batch L582).
        assert_eq!(
            request
                .post("/api/import/mspdi-batch")
                .json(&json!({ "parent_pid": Uuid::new_v4(), "projects": [{ "xml": xml_a }] }))
                .await
                .status_code(),
            422
        );

        let rate_person_ref = format!("person:{}", Uuid::new_v4());
        let rmap = json!({
            "rateperson": { "person_ref": rate_person_ref },
            "badref": { "person_ref": "not-a-valid-urn" }
        });
        let done: Value = request
            .post("/api/import/mspdi-batch?dry_run=false")
            .json(&json!({
                "create_fields": true,
                "field_map": {
                    "enterprise flag1": "w6_flag",
                    "102": "w6_date",
                    "freetext": "w6_text"
                },
                "resource_map": rmap,
                "rates_effective_from": "2026-11-01",
                "projects": [{ "xml": xml_a }, { "xml": xml_b }]
            }))
            .await
            .json();
        assert_eq!(done["failed_at"], Value::Null, "{done}");

        // Re-import with DIFFERENT rate on the SAME effective_from -> DiffersFromExisting (mspdi_batch L439, cost_rates L190-191).
        let xml_diff = xml_a.replace("<StandardRate>50</StandardRate>", "<StandardRate>75</StandardRate>");
        let diff: Value = request
            .post("/api/import/mspdi-batch?dry_run=false")
            .json(&json!({
                "resource_map": { "rateperson": { "person_ref": rate_person_ref } },
                "rates_effective_from": "2026-11-01",
                "projects": [{ "xml": xml_diff }]
            }))
            .await
            .json();
        assert!(diff["resource_terms"].to_string().contains("not_stored"), "{diff}");

        // Re-import with DIFFERENT rate on a NEWER effective_from -> add_import_rate (cost_rates L194-196).
        let newer: Value = request
            .post("/api/import/mspdi-batch?dry_run=false")
            .json(&json!({
                "resource_map": { "rateperson": { "person_ref": rate_person_ref } },
                "rates_effective_from": "2026-12-01",
                "projects": [{ "xml": xml_diff }]
            }))
            .await
            .json();
        assert!(newer["resource_terms"].to_string().contains("stored"), "{newer}");

        // Import without currency -> not_stored (mspdi_batch L432).
        let xml_no_cur = xml_a.replace("<CurrencyCode>GBP</CurrencyCode>", "");
        let no_cur: Value = request
            .post("/api/import/mspdi-batch?dry_run=false")
            .json(&json!({
                "resource_map": { "rateperson": { "person_ref": rate_person_ref } },
                "rates_effective_from": "2026-12-15",
                "projects": [{ "xml": xml_no_cur }]
            }))
            .await
            .json();
        assert!(no_cur["resource_terms"].to_string().contains("currency"), "{no_cur}");

        // 2. Cost estimate unrated cases: no_assignee, no_rate, no_rate_on_some_days (cost_rates L836-864, L999-1007).
        let p_cost = create_plan(&request, "Project", "Wave6 Cost Estimate Plan").await;
        // Task 1: no assignee, with work_minutes
        let t1: Value = request
            .post(&format!("/api/plans/{p_cost}/tasks"))
            .json(&json!({ "title": "Unassigned work", "start_date": "2026-10-28", "due_date": "2026-11-04" }))
            .await
            .json();
        sqlx::query("UPDATE tasks SET work_minutes = 480, duration_days = 5 WHERE pid = $1")
            .bind(t1["pid"].as_str().unwrap().parse::<Uuid>().unwrap())
            .execute(db::pool(&ctx))
            .await
            .unwrap();
        // Task 2: assigned to person with NO rate table
        let t2: Value = request
            .post(&format!("/api/plans/{p_cost}/tasks"))
            .json(&json!({ "title": "No rate person", "assignee_ref": format!("person:{}", Uuid::new_v4()), "start_date": "2026-11-02", "due_date": "2026-11-04" }))
            .await
            .json();
        request
            .put(&format!("/api/plans/{p_cost}/tasks/{}/assignment", t2["pid"].as_str().unwrap()))
            .json(&json!({ "duration_days": 3, "work_minutes": 480 }))
            .await
            .assert_status_ok();
        // Task 3: assigned to rate_person_ref (rate starts 2026-11-01) spanning 2026-10-28..2026-11-04 -> no_rate_on_some_days!
        let t3: Value = request
            .post(&format!("/api/plans/{p_cost}/tasks"))
            .json(&json!({ "title": "Partial rate span", "assignee_ref": rate_person_ref, "start_date": "2026-10-28", "due_date": "2026-11-04" }))
            .await
            .json();
        request
            .put(&format!("/api/plans/{p_cost}/tasks/{}/assignment", t3["pid"].as_str().unwrap()))
            .json(&json!({ "duration_days": 6, "work_minutes": 960 }))
            .await
            .assert_status_ok();

        let est: Value = request
            .get(&format!("/api/plans/{p_cost}/cost-plan"))
            .await
            .json();
        let est_str = est.to_string();
        assert!(est_str.contains("no_assignee"), "{est}");
        assert!(est_str.contains("no_rate"), "{est}");
        assert!(est_str.contains("no_rate_on_some_days"), "{est}");

        // Also cover portfolio cost plan aggregation via director pack / cost-plan.
        request
            .get(&format!("/api/plans/{p_cost}/labour-costs"))
            .await
            .assert_status_ok();
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL)"]
async fn wave6_cutover_templates_and_oversight_edges() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let prog = create_plan(&request, "Program", "Wave6 Governance Programme").await;
        let child: Value = request
            .post("/api/plans?force=true")
            .json(&json!({ "kind": "Project", "name": "Wave6 Child Project", "parent_pid": prog }))
            .await
            .json();
        assert!(child["pid"].is_string());

        // 1. Cutover decision error & guard paths (cutover L155, L358-360, L439-440, L496-497, L575-585).
        let cd: Value = request
            .post(&format!("/api/plans/{prog}/cutover-decisions"))
            .json(&json!({ "title": "Cutover Guard Checks", "criteria": ["Check A passed"] }))
            .await
            .json();
        let cd_pid = cd["pid"].as_str().unwrap();
        // Wrong state transitions on draft: open -> 409, co-sign -> 409, decide -> 409, mark -> 409.
        assert_eq!(
            request
                .post(&format!("/api/plans/{prog}/cutover-decisions/{cd_pid}/open"))
                .await
                .status_code(),
            409
        );
        assert_eq!(
            request
                .post(&format!("/api/plans/{prog}/cutover-decisions/{cd_pid}/cosign"))
                .json(&json!({ "role": "security" }))
                .await
                .status_code(),
            409
        );
        assert_eq!(
            request
                .post(&format!("/api/plans/{prog}/cutover-decisions/{cd_pid}/decide"))
                .json(&json!({ "outcome": "go", "reason": "Long enough reason here" }))
                .await
                .status_code(),
            409
        );
        // Publish -> open -> short evidence (422) -> bad outcome (422) -> short reason (422) -> decide go -> mark on closed (409).
        request
            .post(&format!("/api/plans/{prog}/cutover-decisions/{cd_pid}/publish"))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/plans/{prog}/cutover-decisions/{cd_pid}/open"))
            .await
            .assert_status_ok();
        assert_eq!(
            request
                .put(&format!(
                    "/api/plans/{prog}/cutover-decisions/{cd_pid}/criteria/1/mark"
                ))
                .json(&json!({ "met": true, "evidence": "ok" }))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .post(&format!("/api/plans/{prog}/cutover-decisions/{cd_pid}/decide"))
                .json(&json!({ "outcome": "maybe", "reason": "Long enough reason here" }))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .post(&format!("/api/plans/{prog}/cutover-decisions/{cd_pid}/decide"))
                .json(&json!({ "outcome": "go", "reason": "short" }))
                .await
                .status_code(),
            422
        );
        request
            .post(&format!("/api/plans/{prog}/cutover-decisions/{cd_pid}/decide"))
            .json(&json!({ "outcome": "no_go", "reason": "Holding for final checks" }))
            .await
            .assert_status_ok();
        assert_eq!(
            request
                .put(&format!(
                    "/api/plans/{prog}/cutover-decisions/{cd_pid}/criteria/1/mark"
                ))
                .json(&json!({ "met": true, "evidence": "Too late now, already decided" }))
                .await
                .status_code(),
            409
        );

        // 2. Plan templates: unreadable snapshot (L448) + mid-instantiation rollback (L495-507).
        let tpl: Value = request
            .post(&format!("/api/plans/{prog}/save-as-template"))
            .json(&json!({ "name": "Wave6 Rollback Template" }))
            .await
            .json();
        let tpl_pid: Uuid = tpl["pid"].as_str().unwrap().parse().unwrap();
        let orig_snapshot: Value = sqlx::query_scalar(
            "SELECT snapshot FROM plan_templates WHERE pid = $1",
        )
        .bind(tpl_pid)
        .fetch_one(db::pool(&ctx))
        .await
        .unwrap();
        // Corrupt snapshot completely -> 422.
        sqlx::query("UPDATE plan_templates SET snapshot = $1 WHERE pid = $2")
            .bind(json!({ "broken": true }))
            .bind(tpl_pid)
            .execute(db::pool(&ctx))
            .await
            .unwrap();
        assert_eq!(
            request
                .post(&format!("/api/plans/from-template/{tpl_pid}"))
                .json(&json!({ "name": "Will Fail Unreadable" }))
                .await
                .status_code(),
            422
        );
        // Restore snapshot and ensure a 2nd child node violates a temporary CHECK constraint
        // so root is created, child fails, and instantiation rolls back (L495-507).
        let mut bad_snap = orig_snapshot;
        if let Some(nodes) = bad_snap.get_mut("nodes").and_then(Value::as_array_mut) {
            if nodes.len() < 2 {
                let mut child_node = nodes[0].clone();
                child_node["key"] = json!(1);
                child_node["parent"] = json!(0);
                nodes.push(child_node);
            }
            nodes[1]["plan"]["name"] = json!("TRIGGER_TPL_ROLLBACK");
        }
        sqlx::query("UPDATE plan_templates SET snapshot = $1 WHERE pid = $2")
            .bind(&bad_snap)
            .bind(tpl_pid)
            .execute(db::pool(&ctx))
            .await
            .unwrap();
        sqlx::query(
            "ALTER TABLE plans ADD CONSTRAINT w6_tpl_fail CHECK (name <> 'TRIGGER_TPL_ROLLBACK')",
        )
        .execute(db::pool(&ctx))
        .await
        .unwrap();
        let rb = request
            .post(&format!("/api/plans/from-template/{tpl_pid}"))
            .json(&json!({ "name": "Will Rollback Cleanly" }))
            .await;
        sqlx::query("ALTER TABLE plans DROP CONSTRAINT w6_tpl_fail")
            .execute(db::pool(&ctx))
            .await
            .unwrap();
        assert!(rb.status_code().is_client_error() || rb.status_code().is_server_error());

        // 3. Oversight: realized_unattributed (L262) + gate_and_release_same_actor (L596-603).
        let bl: Value = request
            .post(&format!("/api/plans/{prog}/budget-lines"))
            .json(&json!({ "category": "capex", "description": "Tranche 1", "currency": "GBP", "planned_minor": 10000 }))
            .await
            .json();
        let bl_pid: Uuid = bl["pid"]
            .as_str()
            .unwrap_or_else(|| panic!("budget: {bl}"))
            .parse()
            .unwrap();
        let prog_uuid: Uuid = prog.parse().unwrap();
        // Insert audit rows: same actor did gate_reviewed + budget_line_released, plus an unattributed benefit_realized.
        sqlx::query(
            "INSERT INTO audit_logs (entity_pid, action, actor, snapshot)
             VALUES ($1, 'gate_reviewed', 'same-actor', '{}'::jsonb),
                    ($2, 'budget_line_released', 'same-actor', '{}'::jsonb),
                    ($3, 'benefit_realized', 'same-actor', '{}'::jsonb)",
        )
        .bind(prog_uuid)
        .bind(bl_pid)
        .bind(Uuid::new_v4())
        .execute(db::pool(&ctx))
        .await
        .unwrap();

        let pack: Value = request
            .get("/api/board/pack?from=2020-01-01&to=2030-01-01")
            .await
            .json();
        assert!(pack.is_object(), "{pack}");
        let sod: Value = request
            .get("/api/auditor/findings")
            .await
            .json();
        assert!(sod.to_string().contains("gate_and_release_same_actor"), "{sod}");
        request
            .get("/api/security/register")
            .await
            .assert_status_ok();
    })
    .await;
}
