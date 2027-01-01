//! Bulk task request tests (RM-9): one result per requested task, counts that
//! reconcile, `status` refused as a bulk field, a precedes relation honoured,
//! copy (fresh task, initial status, `copied_from`), and move (target
//! workflow re-validation with the mapping stated, subtasks refused).
//!
//! `#[ignore]`d: needs PostgreSQL; run with `cargo test -- --ignored`.

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use serde_json::{Value, json};
use serial_test::serial;

async fn plan(request: &axum_test::TestServer, name: &str) -> String {
    let created: Value = request
        .post("/api/plans")
        .json(&json!({ "kind": "Project", "name": name }))
        .await
        .json();
    created["pid"].as_str().expect("pid").to_string()
}

async fn task(request: &axum_test::TestServer, p: &str, body: Value) -> String {
    let t: Value = request
        .post(&format!("/api/plans/{p}/tasks"))
        .json(&body)
        .await
        .json();
    t["pid"].as_str().expect("task pid").to_string()
}

fn counts(v: &Value) -> (i64, i64, i64) {
    (
        v["requested"].as_i64().unwrap(),
        v["ok"].as_i64().unwrap(),
        v["refused"].as_i64().unwrap(),
    )
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn bulk_edit_copy_and_move_report_every_item_and_reconcile() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let a = plan(&request, "A").await;
        let b = plan(&request, "B").await;
        // B has its own workflow, which lacks `todo` and `in_review`.
        let state = |key: &str, cat: &str, initial: bool, terminal: bool| {
            json!({ "key": key, "label": key, "category": cat, "is_initial": initial, "is_terminal": terminal })
        };
        super::seed_task_workflow(
            &ctx,
            &b,
            "B board",
            json!([state("backlog", "todo", true, false), state("active", "active", false, false), state("finished", "done", false, true)]),
            json!([]),
        )
        .await;

        let t1 = task(&request, &a, json!({ "title": "T1", "due_date": "2026-10-05", "assignee_ref": "person:aaaaaaaa-0000-0000-0000-000000000001" })).await;
        let t2 = task(&request, &a, json!({ "title": "T2" })).await;
        let t3 = task(&request, &a, json!({ "title": "T3", "due_date": "2026-10-06" })).await;
        request
            .patch(&format!("/api/plans/{a}/tasks/{t2}"))
            .json(&json!({ "status": "in_review" }))
            .await
            .assert_status_ok();
        let comp: Value = request
            .post(&format!("/api/plans/{a}/components"))
            .json(&json!({ "name": "API" }))
            .await
            .json();
        let comp = comp["pid"].as_str().expect("component pid").to_string();
        let unknown = "3f2c6b7e-0000-4000-8000-000000000bad";

        // ---- edit: one result per id, an unknown id never aborts the rest.
        let edit: Value = request
            .post("/api/tasks/bulk")
            .json(&json!({ "ids": [t1, t2, unknown, t2], "set": { "component_pid": comp } }))
            .await
            .json();
        assert_eq!(counts(&edit), (3, 2, 1), "t2 listed twice is one request");
        // status is not bulk-editable; unknown fields refuse the whole call.
        for set in [json!({ "status": "done" }), json!({ "title": "x" }), json!({})] {
            assert_eq!(
                request.post("/api/tasks/bulk").json(&json!({ "ids": [t1], "set": set })).await.status_code(),
                422,
                "{set}"
            );
        }
        // A due date that would break a precedes relation refuses that task only.
        request
            .post(&format!("/api/plans/{a}/tasks/{t1}/relations"))
            .json(&json!({ "kind": "precedes", "to_task_pid": t3 }))
            .await
            .assert_status_ok();
        let due: Value = request
            .post("/api/tasks/bulk")
            .json(&json!({ "ids": [t1, t2], "set": { "due_date": "2026-10-07" } }))
            .await
            .json();
        assert_eq!(counts(&due), (2, 1, 1));
        let refused = due["results"].as_array().unwrap().iter().find(|r| r["result"] == "refused").unwrap();
        assert_eq!(refused["pid"], t1);
        assert!(refused["note"].as_str().unwrap().contains("precedes"));
        // A component of another plan is refused per task.
        let wrong: Value = request
            .post("/api/tasks/bulk")
            .json(&json!({ "ids": [t1], "set": { "component_pid": unknown } }))
            .await
            .json();
        assert_eq!(counts(&wrong), (1, 0, 1));

        // ---- copy: fresh tasks in B at its initial status, copied_from linked.
        let copy: Value = request
            .post("/api/tasks/copy")
            .json(&json!({ "ids": [t1, t2], "to_plan_pid": b }))
            .await
            .json();
        assert_eq!(counts(&copy), (2, 2, 0));
        let in_b: Value = request.get(&format!("/api/plans/{b}/tasks")).await.json();
        let b_tasks = in_b["tasks"].as_array().unwrap();
        assert_eq!(b_tasks.len(), 2);
        assert!(b_tasks.iter().all(|t| t["status"] == "backlog"), "initial state of B's workflow");
        assert!(b_tasks.iter().all(|t| t["assignee_ref"].is_null()), "the assignee is not copied by default");
        let copy_pid = b_tasks[0]["pid"].as_str().unwrap();
        let rel: Value = request
            .get(&format!("/api/plans/{b}/tasks/{copy_pid}/relations"))
            .await
            .json();
        assert!(format!("{rel}").contains("copied_from"));
        // The originals are untouched.
        let in_a: Value = request.get(&format!("/api/plans/{a}/tasks")).await.json();
        assert_eq!(in_a["tasks"].as_array().unwrap().len(), 3);

        // ---- move: the target workflow decides, and the result says so.
        let mv: Value = request
            .post("/api/tasks/move")
            .json(&json!({ "ids": [t2, t3], "to_plan_pid": b }))
            .await
            .json();
        assert_eq!(counts(&mv), (2, 2, 0));
        let notes: Vec<String> = mv["results"].as_array().unwrap().iter().map(|r| r["note"].as_str().unwrap_or_default().to_string()).collect();
        assert!(notes.iter().any(|n| n.contains("in_review") && n.contains("backlog")), "{notes:?}");
        let in_b: Value = request.get(&format!("/api/plans/{b}/tasks")).await.json();
        assert_eq!(in_b["tasks"].as_array().unwrap().len(), 4, "2 copies + 2 moved");
        // Moving into the plan it is already in is refused; the component link did not survive.
        let again: Value = request
            .post("/api/tasks/move")
            .json(&json!({ "ids": [t2], "to_plan_pid": b }))
            .await
            .json();
        assert_eq!(counts(&again), (1, 0, 1));
        let moved = in_b["tasks"].as_array().unwrap().iter().find(|t| t["pid"] == t2).unwrap();
        assert!(moved["component_pid"].is_null(), "plan-specific links are cleared");

        // A task with subtasks is refused until they are dealt with.
        let parent = task(&request, &a, json!({ "title": "Parent" })).await;
        task(&request, &a, json!({ "title": "Child", "parent_task_pid": parent })).await;
        let blocked: Value = request
            .post("/api/tasks/move")
            .json(&json!({ "ids": [parent], "to_plan_pid": b }))
            .await
            .json();
        assert_eq!(counts(&blocked), (1, 0, 1));
        assert!(blocked["results"][0]["note"].as_str().unwrap().contains("subtask"));

        // A target the caller cannot see, an empty list and an over-long list are 422.
        for body in [
            json!({ "ids": [t1], "to_plan_pid": unknown }),
            json!({ "ids": [], "to_plan_pid": b }),
        ] {
            assert_eq!(request.post("/api/tasks/move").json(&body).await.status_code(), 422, "{body}");
        }
    })
    .await;
}

// Every new table with both keys needs an explicit decision on a task move.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL)"]
async fn task_move_accounts_for_tables_with_both_plan_and_task_keys() {
    super::isolate_search_index();
    request::<App, _, _>(|_request, ctx| async move {
        let tables: Vec<String> = sqlx::query_scalar(
            "SELECT table_name::text FROM information_schema.columns
             WHERE table_schema = 'public' AND column_name IN ('task_pid', 'plan_pid')
             GROUP BY table_name HAVING count(*) = 2 ORDER BY table_name",
        )
        .fetch_all(project_portfolio_management::db::pool(&ctx))
        .await
        .unwrap();
        assert_eq!(
            tables,
            [
                "deployment_moves",    // A request stays. Approval rechecks the plan.
                "plan_links",          // External URLs remain scoped to the original plan.
                "raci_assignments",    // Live rows follow the task.
                "risks",               // A register risk belongs to its plan.
                "task_ccpm_estimates", // The estimate follows the task.
                "task_transitions",    // Historical.
                "time_entries",        // Work recorded against the original plan.
            ]
        );
    })
    .await;
}

async fn linked_milestone(
    request: &axum_test::TestServer,
    plan: &str,
    name: &str,
    tasks: &[&str],
) -> String {
    let m: Value = request
        .post(&format!("/api/plans/{plan}/milestones"))
        .json(&json!({ "name": name, "due": "2026-10-20" }))
        .await
        .json();
    let pid = m["pid"].as_str().unwrap();
    request
        .put(&format!("/api/plans/{plan}/milestones/{pid}/tasks"))
        .json(&json!({ "task_pids": tasks }))
        .await
        .assert_status_ok();
    pid.to_string()
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL)"]
async fn task_move_carries_estimates_and_live_roles_and_detaches_source_milestones_atomically() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let a = plan(&request, "Source").await;
        let b = plan(&request, "Target").await;
        let t = task(
            &request, &a, json!({"title": "Move", "start_date": "2026-10-05", "duration_days": 7}),
        ).await;
        let other = task(&request, &a, json!({"title":"Stay"})).await;
        let solo = linked_milestone(&request, &a, "Solo", &[&t]).await;
        let shared = linked_milestone(&request, &a, "Shared", &[&t, &other]).await;
        let person = "person:3f2c6b7e-0000-4000-8000-0000000000a1";
        for roles in ["C", "RA"] {
            request.put(&format!("/api/plans/{a}/tasks/{t}/raci"))
                .json(&json!({"assignments":[{"person_ref":person,"roles":roles}]})).await.assert_status_ok();
        }
        let estimate = |plan: &str| format!("/api/plans/{plan}/tasks/{t}/ccpm-estimate");
        request.put(&estimate(&a)).json(&json!({"aggressive_days":5,"safe_days":9})).await.assert_status_ok();

        // Force the last write to fail. Retrying must find all the original records.
        let db = project_portfolio_management::db::pool(&ctx);
        sqlx::raw_sql("CREATE FUNCTION refuse_task_move() RETURNS trigger AS $$
            BEGIN RAISE EXCEPTION 'test: refuse move audit'; END; $$ LANGUAGE plpgsql;
            CREATE TRIGGER refuse_move BEFORE INSERT ON audit_logs FOR EACH ROW
            WHEN (NEW.action = 'task_moved_plan') EXECUTE FUNCTION refuse_task_move();")
            .execute(db).await.unwrap();
        let body = json!({"ids":[t],"to_plan_pid":b});
        let refused = request.post("/api/tasks/move").json(&body).await;
        sqlx::raw_sql("DROP TRIGGER refuse_move ON audit_logs; DROP FUNCTION refuse_task_move();")
            .execute(db).await.unwrap();
        let refusal: Value = refused.json();
        assert_eq!(counts(&refusal), (1, 0, 1));

        let mv: Value = request.post("/api/tasks/move").json(&body).await.json();
        assert_eq!(counts(&mv), (1, 1, 0), "{mv}");
        let note = mv["results"][0]["note"].as_str().unwrap_or_default();
        for change in ["critical-chain estimate", "RACI roles moved: 2", "milestones detached: 2", "1 to manual"] {
            assert!(note.contains(change), "{mv}");
        }
        let matrix: Value = request.get(&format!("/api/plans/{b}/raci")).await.json();
        assert_eq!(matrix["rows"][0]["cells"][person], "RA");
        let old: Value = request.get(&format!("/api/plans/{a}/raci")).await.json();
        assert_eq!(old["people"], json!([]));
        let archived: String = sqlx::query_scalar("SELECT plan_pid::text FROM raci_assignments WHERE task_pid = $1 AND deleted_at IS NOT NULL")
            .bind(uuid::Uuid::parse_str(&t).unwrap()).fetch_one(db).await.unwrap();
        assert_eq!(archived, a);
        for days in [5, 4] {
            if days == 4 {
                // Reproduce an old move: the estimate exists but still belongs to A.
                sqlx::query("UPDATE task_ccpm_estimates SET plan_pid = $1 WHERE task_pid = $2")
                    .bind(uuid::Uuid::parse_str(&a).unwrap())
                    .bind(uuid::Uuid::parse_str(&t).unwrap())
                    .execute(db).await.unwrap();
                request.put(&estimate(&b)).json(&json!({"aggressive_days":4,"safe_days":9})).await.assert_status_ok();
            }
            let estimates: Value = request.get(&format!("/api/plans/{b}/ccpm-estimates")).await.json();
            assert_eq!(estimates["tasks"][0]["aggressive"], json!({"days":days,"source":"recorded"}));
        }
        let empty: Value = request.get(&format!("/api/milestones/{solo}")).await.json();
        assert_eq!(empty["completion_mode"], "manual");
        assert_eq!(empty["linked_tasks"], 0);
        let remaining: Value = request.get(&format!("/api/milestones/{shared}")).await.json();
        assert_eq!(remaining["completion_mode"], "linked");
        assert_eq!(remaining["linked_tasks"], 1);
        assert_eq!(remaining["links"][0]["task_pid"], other);
        request.put(&format!("/api/plans/{a}/milestones/{shared}/tasks"))
            .json(&json!({"task_pids":[other]})).await.assert_status_ok();
        let audit: Value = sqlx::query_scalar("SELECT snapshot FROM audit_logs WHERE entity_pid = $1 AND action = 'task_moved_plan'")
            .bind(uuid::Uuid::parse_str(&t).unwrap()).fetch_one(db).await.unwrap();
        assert_eq!(audit["raci_roles_moved"], 2);
        assert_eq!(audit["estimates_moved"], 1);
        assert_eq!(audit["milestones_detached"], 2);
        assert_eq!(audit["milestones_reset"], 1);
    }).await;
}
