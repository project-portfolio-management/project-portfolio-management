//! Meetings request test (NC-14): plan a meeting with an agenda linked to the plan's records, hold it with minutes
//! and outcomes, print it as a PDF, and see a held meeting refuse a second record.
//!
//! `#[ignore]`d: needs PostgreSQL; run with `cargo test -- --ignored`.

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use serde_json::{Value, json};
use serial_test::serial;

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_meeting_is_planned_held_linked_and_printed_and_a_held_one_is_a_record() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let plan: Value = request.post("/api/plans").json(&json!({ "kind": "Project", "name": "Gate programme" })).await.json();
        let plan = plan["pid"].as_str().unwrap().to_string();
        let other: Value = request.post("/api/plans").json(&json!({ "kind": "Project", "name": "Other programme" })).await.json();
        let other = other["pid"].as_str().unwrap().to_string();
        let task: Value = request
            .post(&format!("/api/plans/{plan}/tasks"))
            .json(&json!({ "title": "Re-plan" }))
            .await
            .json();
        let task = task["pid"].as_str().unwrap().to_string();
        let foreign: Value = request
            .post(&format!("/api/plans/{other}/tasks"))
            .json(&json!({ "title": "Not ours" }))
            .await
            .json();
        let foreign = foreign["pid"].as_str().unwrap().to_string();

        // ---- planned, with an agenda that points at the plan's own task
        let planned: Value = request
            .post(&format!("/api/plans/{plan}/meetings"))
            .json(&json!({
                "title": "Gate 2 review", "scheduled_on": "2026-11-02",
                "agenda": [
                    { "text": "Is the schedule still right?", "link": { "kind": "task", "pid": task } },
                    { "text": "Open risks" }
                ]
            }))
            .await
            .json();
        let mid = planned["pid"].as_str().unwrap().to_string();
        assert_eq!(planned["status"], "planned");

        // ---- a link to another plan's record, a bad kind and a missing title are refused
        for body in [
            json!({ "title": "X", "scheduled_on": "2026-11-02", "agenda": [{ "text": "t", "link": { "kind": "task", "pid": foreign } }] }),
            json!({ "title": "X", "scheduled_on": "2026-11-02", "agenda": [{ "text": "t", "link": { "kind": "plan", "pid": task } }] }),
            json!({ "title": " ", "scheduled_on": "2026-11-02" }),
        ] {
            assert_eq!(request.post(&format!("/api/plans/{plan}/meetings")).json(&body).await.status_code(), 422, "{body}");
        }

        // ---- the agenda reads back with the linked record named
        let got: Value = request.get(&format!("/api/plans/{plan}/meetings/{mid}")).await.json();
        assert_eq!(got["agenda"][0]["link"]["name"], "Re-plan");
        assert!(got["minutes"].is_null() && got["outcomes"].as_array().unwrap().is_empty());
        // A meeting is read under its own plan only.
        assert_eq!(request.get(&format!("/api/plans/{other}/meetings/{mid}")).await.status_code(), 404);

        // ---- held: minutes are required; outcomes link too
        let no_minutes = request
            .post(&format!("/api/plans/{plan}/meetings/{mid}/held"))
            .json(&json!({ "minutes": "" }))
            .await;
        assert_eq!(no_minutes.status_code(), 422);
        let held = json!({
            "minutes": "We reviewed the schedule.\nIt slips two weeks.",
            "held_on": "2026-11-03",
            "outcomes": [
                { "kind": "decision", "text": "Accept the slip", "link": { "kind": "task", "pid": task } },
                { "kind": "action", "text": "Tell the sponsor" }
            ]
        });
        let done: Value = request.post(&format!("/api/plans/{plan}/meetings/{mid}/held")).json(&held).await.json();
        assert_eq!(done["status"], "held");
        let got: Value = request.get(&format!("/api/plans/{plan}/meetings/{mid}")).await.json();
        assert_eq!(got["held_on"], "2026-11-03");
        assert_eq!(got["outcomes"][0]["kind"], "decision");
        assert_eq!(got["outcomes"].as_array().unwrap().len(), 2);

        // ---- a held meeting is a record: not held again, not cancelled
        assert_eq!(request.post(&format!("/api/plans/{plan}/meetings/{mid}/held")).json(&held).await.status_code(), 409);
        assert_eq!(request.post(&format!("/api/plans/{plan}/meetings/{mid}/cancel")).await.status_code(), 409);

        // ---- the PDF carries what the JSON shows, and two renders are identical
        let pdf = request.get(&format!("/api/plans/{plan}/meetings/{mid}/pdf")).await;
        pdf.assert_status_ok();
        assert_eq!(pdf.header("content-type"), "application/pdf");
        let bytes = pdf.as_bytes().to_vec();
        assert!(bytes.starts_with(b"%PDF"));
        let text = project_portfolio_management::pdf::text_of(&bytes);
        for want in ["Is the schedule still right?", "about task: Re-plan", "It slips two weeks.", "[decision] Accept the slip", "Held on: 2026-11-03"] {
            assert!(text.contains(want), "{want} missing from {text}");
        }
        let again = request.get(&format!("/api/plans/{plan}/meetings/{mid}/pdf")).await;
        assert_eq!(again.as_bytes().to_vec(), bytes);

        // ---- a second meeting is cancelled; the list is newest first
        let second: Value = request
            .post(&format!("/api/plans/{plan}/meetings"))
            .json(&json!({ "title": "Retro", "scheduled_on": "2026-12-01" }))
            .await
            .json();
        let second = second["pid"].as_str().unwrap().to_string();
        request.post(&format!("/api/plans/{plan}/meetings/{second}/cancel")).await.assert_status_ok();
        let list: Value = request.get(&format!("/api/plans/{plan}/meetings")).await.json();
        let titles: Vec<&str> = list.as_array().unwrap().iter().map(|m| m["title"].as_str().unwrap()).collect();
        assert_eq!(titles, ["Retro", "Gate 2 review"]);
        assert_eq!(list[0]["status"], "cancelled");
    })
    .await;
}

/// OF-12: forums on meetings, five-part decision papers, and follow-through reports
/// (items without conclusion, open actions, and items considered across multiple forums).
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn forums_five_part_papers_and_follow_through_reports() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let plan: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Forum Follow-Through Plan" }))
            .await
            .json();
        let pid = plan["pid"].as_str().expect("plan pid").to_string();
        let t_open = request
            .post(&format!("/api/plans/{pid}/tasks"))
            .json(&json!({ "title": "Unresolved dependency" }))
            .await
            .json::<Value>()["pid"]
            .as_str()
            .expect("task pid")
            .to_string();
        let t_decided = request
            .post(&format!("/api/plans/{pid}/tasks"))
            .json(&json!({ "title": "Decided workstream" }))
            .await
            .json::<Value>()["pid"]
            .as_str()
            .expect("task pid")
            .to_string();

        let m1: Value = request
            .post(&format!("/api/plans/{pid}/meetings"))
            .json(&json!({
                "title": "Board #1",
                "forum": "Programme Board",
                "scheduled_on": "2026-11-10",
                "agenda": [
                    { "text": "Review unresolved dependency", "link": { "kind": "task", "pid": t_open } },
                    { "text": "Decide workstream", "link": { "kind": "task", "pid": t_decided } }
                ]
            }))
            .await
            .json();
        assert_eq!(m1["forum"], "Programme Board");
        let m1_pid = m1["pid"].as_str().expect("m1 pid").to_string();

        let paper_body = json!({
            "title": "Dependency funding paper",
            "decision_wanted": "Approve contingency spend",
            "options": "Option A: fund now; Option B: defer 1 quarter",
            "exposure": "Up to 6 weeks critical-path delay",
            "evidence_confidence": "medium",
            "if_nothing_decided": "Vendor slot expires on 30 November",
            "link": { "kind": "task", "pid": t_open }
        });
        let paper: Value = request
            .post(&format!("/api/plans/{pid}/meetings/{m1_pid}/papers"))
            .json(&paper_body)
            .await
            .json();
        assert_eq!(paper["evidence_confidence"], "medium");
        assert_eq!(paper["link"]["name"], "Unresolved dependency");

        request
            .post(&format!("/api/plans/{pid}/meetings/{m1_pid}/held"))
            .json(&json!({
                "minutes": "Discussed both items.",
                "held_on": "2026-11-10",
                "outcomes": [
                    { "kind": "decision", "text": "Proceed with workstream", "link": { "kind": "task", "pid": t_decided } },
                    { "kind": "action", "text": "Bring updated vendor quote", "link": { "kind": "task", "pid": t_open } }
                ]
            }))
            .await
            .assert_status_ok();

        // Second forum raises the same task; a cancelled third forum is excluded.
        request
            .post(&format!("/api/plans/{pid}/meetings"))
            .json(&json!({
                "title": "Architecture Review",
                "forum": "Design Authority",
                "scheduled_on": "2026-11-17",
                "agenda": [{ "text": "Re-examine dependency", "link": { "kind": "task", "pid": t_open } }]
            }))
            .await
            .assert_status_ok();
        let cancelled: Value = request
            .post(&format!("/api/plans/{pid}/meetings"))
            .json(&json!({
                "title": "Cancelled Board",
                "forum": "Risk Committee",
                "scheduled_on": "2026-11-18",
                "agenda": [{ "text": "Never met", "link": { "kind": "task", "pid": t_open } }]
            }))
            .await
            .json();
        let c_pid = cancelled["pid"].as_str().expect("c_pid");
        request
            .post(&format!("/api/plans/{pid}/meetings/{c_pid}/cancel"))
            .await
            .assert_status_ok();
        assert_eq!(
            request
                .post(&format!("/api/plans/{pid}/meetings/{c_pid}/papers"))
                .json(&paper_body)
                .await
                .status_code(),
            409
        );

        let ft: Value = request
            .get(&format!("/api/plans/{pid}/meetings/follow-through"))
            .await
            .json();
        assert_eq!(ft["reads_paper_text"], false);
        assert_eq!(ft["counts"]["items_without_conclusion"], 1, "{ft}");
        assert_eq!(ft["items_without_conclusion"][0]["sources"], json!(["agenda", "paper"]));
        assert_eq!(ft["counts"]["open_actions"], 1, "{ft}");
        assert_eq!(ft["counts"]["items_in_multiple_forums"], 1, "{ft}");
        assert_eq!(
            ft["items_in_multiple_forums"][0]["forums"],
            json!(["Design Authority", "Programme Board"])
        );

        // Completing the linked task closes the open action in follow-through.
        request
            .patch(&format!("/api/plans/{pid}/tasks/{t_open}"))
            .json(&json!({ "status": "done" }))
            .await
            .assert_status_ok();
        let after_done: Value = request
            .get(&format!("/api/meetings/follow-through?plan={pid}&forum=Programme%20Board"))
            .await
            .json();
        assert_eq!(after_done["counts"]["open_actions"], 0, "{after_done}");
        assert_eq!(
            request
                .get("/api/meetings/follow-through?forum=%20%20")
                .await
                .status_code(),
            422
        );
    })
    .await;
}

/// OF-12 guards: 25-paper cap, cross-plan isolation, DB immutability triggers, RG-6 pseudonymisation,
/// and retention purge on `meeting_papers`.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn meeting_paper_guards_caps_triggers_and_erasure() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let plan_a: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Paper Guard Alpha" }))
            .await
            .json();
        let pid_a = plan_a["pid"].as_str().expect("pid_a").to_string();
        let plan_b: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Paper Guard Beta" }))
            .await
            .json();
        let pid_b = plan_b["pid"].as_str().expect("pid_b").to_string();
        let task_b = request
            .post(&format!("/api/plans/{pid_b}/tasks"))
            .json(&json!({ "title": "Foreign task" }))
            .await
            .json::<Value>()["pid"]
            .as_str()
            .expect("task_b")
            .to_string();

        let mtg: Value = request
            .post(&format!("/api/plans/{pid_a}/meetings"))
            .json(&json!({ "title": "Cap test", "scheduled_on": "2026-11-20" }))
            .await
            .json();
        let mid = mtg["pid"].as_str().expect("mid").to_string();

        let make_paper = |n: usize| {
            json!({
                "title": format!("Paper {n}"),
                "decision_wanted": "Approve",
                "options": "A or B",
                "exposure": "Low",
                "evidence_confidence": "high",
                "if_nothing_decided": "Status quo"
            })
        };

        // Cross-plan link is refused (422), and cross-plan meeting path returns 404.
        let mut cross_link = make_paper(0);
        cross_link["link"] = json!({ "kind": "task", "pid": task_b });
        assert_eq!(
            request
                .post(&format!("/api/plans/{pid_a}/meetings/{mid}/papers"))
                .json(&cross_link)
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .get(&format!("/api/plans/{pid_b}/meetings/{mid}/papers"))
                .await
                .status_code(),
            404
        );

        // 25 papers succeed; the 26th is refused (422).
        let mut first_pid = String::new();
        for i in 1..=25 {
            let r = request
                .post(&format!("/api/plans/{pid_a}/meetings/{mid}/papers"))
                .json(&make_paper(i))
                .await;
            assert_eq!(r.status_code(), 200, "paper {i}: {}", r.text());
            if i == 1 {
                first_pid = r.json::<Value>()["pid"].as_str().expect("pid").to_string();
            }
        }
        assert_eq!(
            request
                .post(&format!("/api/plans/{pid_a}/meetings/{mid}/papers"))
                .json(&make_paper(26))
                .await
                .status_code(),
            422
        );

        // DB triggers block edits and deletes outside RG-6 / retention purge, and enforce plan_pid consistency.
        let db = project_portfolio_management::db::pool(&ctx);
        assert!(
            sqlx::query("UPDATE meeting_papers SET options = 'Tampered' WHERE pid = $1::uuid")
                .bind(&first_pid)
                .execute(db)
                .await
                .is_err()
        );
        assert!(
            sqlx::query("DELETE FROM meeting_papers WHERE pid = $1::uuid")
                .bind(&first_pid)
                .execute(db)
                .await
                .is_err()
        );

        // RG-6 pseudonymisation allows updating submitted_by only, still blocking options.
        let mut ptx = project_portfolio_management::db::begin(&ctx)
            .await
            .expect("begin");
        sqlx::query("SET LOCAL ppm.audit_pseudonymise = 'on'")
            .execute(ptx.conn())
            .await
            .expect("set pseudonymise");
        sqlx::query("UPDATE meeting_papers SET submitted_by = 'erased:1' WHERE pid = $1::uuid")
            .bind(&first_pid)
            .execute(ptx.conn())
            .await
            .expect("pseudonymise submitted_by");
        sqlx::query("SAVEPOINT sp")
            .execute(ptx.conn())
            .await
            .expect("savepoint");
        assert!(
            sqlx::query("UPDATE meeting_papers SET options = 'Tampered' WHERE pid = $1::uuid")
                .bind(&first_pid)
                .execute(ptx.conn())
                .await
                .is_err()
        );
        sqlx::query("ROLLBACK TO SAVEPOINT sp")
            .execute(ptx.conn())
            .await
            .expect("rollback to savepoint");
        ptx.commit().await.expect("commit");
        let erased: Option<String> =
            sqlx::query_scalar("SELECT submitted_by FROM meeting_papers WHERE pid = $1::uuid")
                .bind(&first_pid)
                .fetch_one(db)
                .await
                .expect("read erased submitted_by");
        assert_eq!(erased.as_deref(), Some("erased:1"));

        // Retention purge allows DELETE.
        let mut rtx = project_portfolio_management::db::begin(&ctx)
            .await
            .expect("begin");
        sqlx::query("SET LOCAL ppm.retention_purge = 'on'")
            .execute(rtx.conn())
            .await
            .expect("set retention_purge");
        sqlx::query("DELETE FROM meeting_papers WHERE pid = $1::uuid")
            .bind(&first_pid)
            .execute(rtx.conn())
            .await
            .expect("retention purge delete");
        rtx.commit().await.expect("commit");
    })
    .await;
}
