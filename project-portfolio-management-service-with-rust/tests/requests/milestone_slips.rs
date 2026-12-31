//! Milestones that slip repeatedly (OF-8): which are listed, what counts, and what the answer says of its rule.

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use serde_json::{Value, json};
use serial_test::serial;
use uuid::Uuid;

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn milestones_moved_later_twice_are_listed_with_their_rule() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let plan = async |name: &str| -> Uuid {
            let made: Value = request.post("/api/plans").json(&json!({ "name": name })).await.json();
            Uuid::parse_str(made["pid"].as_str().unwrap()).unwrap()
        };
        // A milestone due on the first date, then moved to each of the others.
        let milestone = async |plan: Uuid, name: &str, due: &[&str]| {
            let made: Value = request
                .post(&format!("/api/plans/{plan}/milestones"))
                .json(&json!({ "name": name, "due": due[0] }))
                .await
                .json();
            for to in &due[1..] {
                request
                    .put(&format!("/api/plans/{plan}/milestones/{}", made["pid"].as_str().unwrap()))
                    .json(&json!({ "due": to, "reason": format!("to {to}") }))
                    .await
                    .assert_status_ok();
            }
        };
        let slips = async |query: &str| -> Value {
            let answer = request.get(&format!("/api/milestone-slips{query}")).await;
            assert_eq!(answer.status_code(), 200, "{}", answer.text());
            answer.json()
        };
        let (late, safe) = (plan("Slips").await, plan("Delayed for safety").await);
        milestone(late, "Twice", &["2027-01-10", "2027-02-10", "2027-01-31", "2027-03-01"]).await;
        milestone(late, "Once", &["2027-01-10", "2027-02-10"]).await;
        milestone(late, "Never", &["2027-01-10"]).await;
        milestone(late, "Earlier", &["2027-03-10", "2027-02-10", "2027-01-10"]).await;
        milestone(safe, "Cutover", &["2027-01-10", "2027-02-10", "2027-03-10"]).await;
        sqlx::query(
            "INSERT INTO schedule_baselines (pid, plan_pid, version, reason, task_count)
             SELECT gen_random_uuid(), $1, v, 'test', 0 FROM generate_series(1, 3) v",
        )
        .bind(late)
        .execute(db)
        .await
        .unwrap();

        let of_plan = slips(&format!("?plan={late}")).await;
        let listed = of_plan["milestones"].as_array().unwrap();
        assert_eq!(listed.len(), 1, "{of_plan}");
        let twice = &listed[0];
        assert_eq!(twice["name"], "Twice");
        assert_eq!(twice["original_due"], "2027-01-10");
        assert_eq!(twice["due"], "2027-03-01");
        assert_eq!(twice["net_days"], 50);
        assert_eq!(twice["later_moves"], 2);
        let counted: Vec<&str> = twice["moves"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| m["counted_as"].as_str().unwrap())
            .collect();
        assert_eq!(counted, ["later", "not_later", "later"]);
        assert_eq!(twice["moves"][0]["reason"], "to 2027-02-10");
        assert!(twice["moves"][0].get("actor").is_none(), "no person is named");
        assert_eq!(of_plan["plans"][0]["rebaselines"], 2, "{of_plan}");
        assert_eq!(of_plan["rule"]["later_moves_at_least"], 2);
        assert_eq!(of_plan["rule"]["days"], "calendar");
        assert_eq!(of_plan["truncated"], false);

        // Counted until the plan's cutover is delayed for safety; then shown as that, and not listed.
        let before = slips(&format!("?plan={safe}")).await;
        assert_eq!(before["milestones"].as_array().unwrap().len(), 1, "{before}");
        assert_eq!(before["plans"][0]["rebaselines"], Value::Null, "never baselined is not zero");
        sqlx::query(
            "INSERT INTO cutover_decisions (pid, plan_pid, title, version, status, outcome, decided_on, decision_reason)
             VALUES (gen_random_uuid(), $1, 'Go-live', 1, 'decided', 'delay_for_safety', (now() AT TIME ZONE 'UTC')::date, 'The rollback was not rehearsed')",
        )
        .bind(safe)
        .execute(db)
        .await
        .unwrap();
        let after = slips(&format!("?plan={safe}")).await;
        assert_eq!(after["milestones"], json!([]), "{after}");

        // The period is of the days the moves were recorded, and is in the answer.
        let past = slips(&format!("?plan={late}&to=2020-01-01")).await;
        assert_eq!(past["milestones"], json!([]));
        assert_eq!(past["period"], json!({ "from": null, "to": "2020-01-01" }));
        let bad = request.get("/api/milestone-slips?from=2027-02-01&to=2027-01-01").await;
        assert_eq!(bad.status_code(), 422);

        // An achieved milestone has nothing left to re-plan: through its tasks, or marked by hand.
        let task: Value = request
            .post(&format!("/api/plans/{late}/tasks"))
            .json(&json!({ "title": "All there is to do" }))
            .await
            .json();
        sqlx::query(
            "WITH m AS (UPDATE milestones SET completion_mode = 'linked' WHERE plan_pid = $1 AND name = 'Twice' RETURNING pid)
             INSERT INTO milestone_tasks (pid, milestone_pid, task_pid) SELECT gen_random_uuid(), pid, $2::uuid FROM m",
        )
        .bind(late)
        .bind(task["pid"].as_str())
        .execute(db)
        .await
        .unwrap();
        for (status, shown) in [("todo", 1), ("done", 0)] {
            sqlx::query("UPDATE tasks SET status = $1 WHERE pid = $2::uuid")
                .bind(status)
                .bind(task["pid"].as_str())
                .execute(db)
                .await
                .unwrap();
            let linked = slips(&format!("?plan={late}")).await;
            assert_eq!(linked["milestones"].as_array().unwrap().len(), shown, "{status}");
        }
        // More milestones waiting for tasks are more rows, not more statements (AU-118).
        let url = format!("/api/milestone-slips?plan={late}");
        let one = super::scale::statements_of(&request.get(&url).await);
        for name in ["A", "B", "C"] {
            milestone(late, name, &["2027-01-10", "2027-02-10", "2027-03-10"]).await;
        }
        sqlx::query(
            "WITH m AS (UPDATE milestones SET completion_mode = 'linked' WHERE plan_pid = $1 AND name IN ('A', 'B', 'C') RETURNING pid, name)
             INSERT INTO milestone_tasks (pid, milestone_pid, task_pid)
             SELECT gen_random_uuid(), pid, CASE WHEN name = 'A' THEN gen_random_uuid() ELSE $2::uuid END FROM m",
        )
        .bind(late)
        .bind(task["pid"].as_str())
        .execute(db)
        .await
        .unwrap();
        let more = request.get(&url).await;
        assert_eq!(super::scale::statements_of(&more), one);
        let names: Vec<Value> = more.json::<Value>()["milestones"].as_array().unwrap().iter().map(|m| m["name"].clone()).collect();
        assert_eq!(names, ["A"], "its task is gone, so it is not achieved");
        sqlx::query("DELETE FROM milestones WHERE plan_pid = $1 AND name IN ('A', 'B', 'C')")
            .bind(late)
            .execute(db)
            .await
            .unwrap();
        sqlx::query("UPDATE milestones SET completion_mode = 'manual' WHERE plan_pid = $1")
            .bind(late)
            .execute(db)
            .await
            .unwrap();
        sqlx::query("UPDATE milestones SET done = TRUE, done_at = now() WHERE plan_pid = $1 AND name = 'Twice'")
            .bind(late)
            .execute(db)
            .await
            .unwrap();
        assert_eq!(slips(&format!("?plan={late}")).await["milestones"], json!([]));
    })
    .await;
}

/// OF-6: milestone accountable owner, post status, authority declaration, authority findings,
/// and alphabetically sorted non-ranked owner-role load.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn milestone_ownership_authority_findings_and_role_load() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let plan_a: Value = request
            .post("/api/plans")
            .json(&json!({ "name": "Alpha delivery" }))
            .await
            .json();
        let pid_a = plan_a["pid"].as_str().unwrap().to_string();
        let plan_b: Value = request
            .post("/api/plans")
            .json(&json!({ "name": "Beta delivery" }))
            .await
            .json();
        let pid_b = plan_b["pid"].as_str().unwrap().to_string();

        // Invalid ownership on create is 422.
        let bad_urn = request
            .post(&format!("/api/plans/{pid_a}/milestones"))
            .json(&json!({ "name": "Bad URN", "due": "2027-04-01", "owner_ref": "alice@example.com" }))
            .await;
        assert_eq!(bad_urn.status_code(), 422, "{}", bad_urn.text());
        let missing_why = request
            .post(&format!("/api/plans/{pid_a}/milestones"))
            .json(&json!({ "name": "No why", "due": "2027-04-01", "authority_held": "no" }))
            .await;
        assert_eq!(missing_why.status_code(), 422, "{}", missing_why.text());

        // Create milestones covering every authority and owner_status state plus no owner_role.
        let owner_u = "person:11111111-1111-4111-8111-111111111111";
        let m_no: Value = request
            .post(&format!("/api/plans/{pid_a}/milestones"))
            .json(&json!({
                "name": "Cutover readiness",
                "due": "2027-04-10",
                "owner_ref": owner_u,
                "owner_role": "Service Manager",
                "owner_status": "interim",
                "authority_held": "no",
                "authority_missing": "Change board sign-off"
            }))
            .await
            .json();
        let m_no_pid = m_no["pid"].as_str().unwrap().to_string();

        let m_part: Value = request
            .post(&format!("/api/plans/{pid_a}/milestones"))
            .json(&json!({
                "name": "Data migration",
                "due": "2027-04-20",
                "owner_role": "Architect",
                "owner_status": "vacant",
                "authority_held": "in_part",
                "authority_missing": "Supplier access"
            }))
            .await
            .json();
        let m_part_pid = m_part["pid"].as_str().unwrap().to_string();

        let m_default: Value = request
            .post(&format!("/api/plans/{pid_a}/milestones"))
            .json(&json!({ "name": "Unasked gate", "due": "2027-04-30" }))
            .await
            .json();
        let m_default_pid = m_default["pid"].as_str().unwrap().to_string();

        let m_yes: Value = request
            .post(&format!("/api/plans/{pid_b}/milestones"))
            .json(&json!({
                "name": "Launch",
                "due": "2027-05-01",
                "owner_role": "Architect",
                "owner_status": "confirmed",
                "authority_held": "yes"
            }))
            .await
            .json();
        let m_yes_pid = m_yes["pid"].as_str().unwrap().to_string();

        // Cross-plan ownership update is 404.
        let wrong_plan = request
            .put(&format!("/api/plans/{pid_a}/milestones/{m_yes_pid}/ownership"))
            .json(&json!({ "owner_status": "interim" }))
            .await;
        assert_eq!(wrong_plan.status_code(), 404);

        // GET /api/plans/{pid}/milestones and GET /api/milestones/{pid} expose the ownership fields.
        let plan_list: Value = request
            .get(&format!("/api/plans/{pid_a}/milestones"))
            .await
            .json();
        let first = &plan_list.as_array().unwrap()[0];
        assert_eq!(first["pid"], m_no_pid);
        assert_eq!(first["owner_ref"], owner_u);
        assert_eq!(first["owner_role"], "Service Manager");
        assert_eq!(first["owner_status"], "interim");
        assert_eq!(first["authority_held"], "no");
        assert_eq!(first["authority_missing"], "Change board sign-off");

        let one: Value = request
            .get(&format!("/api/milestones/{m_default_pid}"))
            .await
            .json();
        assert_eq!(one["owner_status"], "confirmed");
        assert_eq!(one["authority_held"], "not_asked");
        assert_eq!(one["owner_role"], Value::Null);

        // Authority findings list only open `no` milestones, omit `owner_ref` (OF-P4), and count unknowns separately (OF-P2).
        let findings: Value = request
            .get("/api/milestones/authority-findings")
            .await
            .json();
        assert_eq!(findings["counts"]["open_milestones"], 4);
        assert_eq!(findings["counts"]["findings"], 1);
        assert_eq!(findings["counts"]["in_part"], 1);
        assert_eq!(findings["counts"]["yes"], 1);
        assert_eq!(findings["counts"]["not_asked"], 1);
        assert_eq!(findings["counts"]["by_owner_status"]["interim"], 1);
        assert_eq!(findings["counts"]["by_owner_status"]["vacant"], 1);
        assert_eq!(findings["counts"]["by_owner_status"]["confirmed"], 2);
        assert_eq!(findings["truncated"], false);
        let listed = findings["findings"].as_array().unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0]["pid"], m_no_pid);
        assert_eq!(listed[0]["authority_missing"], "Change board sign-off");
        assert!(listed[0].get("owner_ref").is_none(), "OF-P4: no person id in authority findings");

        // Owner-role load is alphabetical by role (Architect before Service Manager), never ranked, and counts without_owner_role separately.
        let load: Value = request
            .get("/api/milestones/owner-role-load")
            .await
            .json();
        assert_eq!(load["total_open_milestones"], 4);
        assert_eq!(load["without_owner_role"], 1);
        assert_eq!(load["recommendations_included"], false);
        assert_eq!(load["rule"]["ranked"], false);
        let roles = load["roles"].as_array().unwrap();
        assert_eq!(roles.len(), 2);
        assert_eq!(roles[0]["owner_role"], "Architect");
        assert_eq!(roles[0]["open_milestones"], 2);
        assert_eq!(roles[0]["by_owner_status"]["confirmed"], 1);
        assert_eq!(roles[0]["by_owner_status"]["vacant"], 1);
        assert_eq!(roles[0]["by_authority"]["yes"], 1);
        assert_eq!(roles[0]["by_authority"]["in_part"], 1);
        assert_eq!(roles[1]["owner_role"], "Service Manager");
        assert_eq!(roles[1]["open_milestones"], 1);
        assert_eq!(roles[1]["by_authority"]["no"], 1);
        assert!(!load.to_string().contains(owner_u), "OF-P4: no person id in role load");

        // PUT /ownership preserves omitted fields, clears on explicit null, and auto-clears authority_missing when switching to yes.
        let bad_yes = request
            .put(&format!("/api/plans/{pid_a}/milestones/{m_no_pid}/ownership"))
            .json(&json!({ "authority_held": "yes", "authority_missing": "still there" }))
            .await;
        assert_eq!(bad_yes.status_code(), 422, "{}", bad_yes.text());

        // Explicit null on non-nullable enum fields is refused with 422 (no silent no-op).
        assert_eq!(
            request
                .put(&format!("/api/plans/{pid_a}/milestones/{m_no_pid}/ownership"))
                .json(&json!({ "owner_status": null }))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .put(&format!("/api/plans/{pid_a}/milestones/{m_no_pid}/ownership"))
                .json(&json!({ "authority_held": null }))
                .await
                .status_code(),
            422
        );

        let updated: Value = request
            .put(&format!("/api/plans/{pid_a}/milestones/{m_no_pid}/ownership"))
            .json(&json!({ "owner_ref": null, "owner_status": "confirmed", "authority_held": "yes" }))
            .await
            .json();
        assert_eq!(updated["owner_ref"], Value::Null);
        assert_eq!(updated["owner_role"], "Service Manager", "omitted owner_role preserved");
        assert_eq!(updated["owner_status"], "confirmed");
        assert_eq!(updated["authority_held"], "yes");
        assert_eq!(updated["authority_missing"], Value::Null, "auto-cleared on switch to yes");

        // Clearing owner_role via explicit null moves milestone into without_owner_role.
        let cleared_role: Value = request
            .put(&format!("/api/plans/{pid_a}/milestones/{m_no_pid}/ownership"))
            .json(&json!({ "owner_role": null }))
            .await
            .json();
        assert_eq!(cleared_role["owner_role"], Value::Null);
        let plan_a_load: Value = request
            .get(&format!("/api/milestones/owner-role-load?plan={pid_a}"))
            .await
            .json();
        assert_eq!(plan_a_load["total_open_milestones"], 3);
        assert_eq!(plan_a_load["without_owner_role"], 2);
        assert_eq!(plan_a_load["roles"].as_array().unwrap().len(), 1);
        assert_eq!(plan_a_load["roles"][0]["owner_role"], "Architect");

        // Linked milestone whose tasks are all done leaves authority findings and role load.
        let m_linked: Value = request
            .post(&format!("/api/plans/{pid_a}/milestones"))
            .json(&json!({
                "name": "Linked promise",
                "due": "2027-04-05",
                "owner_role": "QA Lead",
                "authority_held": "no",
                "authority_missing": "Test env sign-off"
            }))
            .await
            .json();
        let m_linked_pid = m_linked["pid"].as_str().unwrap().to_string();
        let t_done: Value = request
            .post(&format!("/api/plans/{pid_a}/tasks"))
            .json(&json!({ "title": "Finish linked work" }))
            .await
            .json();
        let t_done_pid = t_done["pid"].as_str().unwrap().to_string();
        request
            .put(&format!("/api/plans/{pid_a}/milestones/{m_linked_pid}/tasks"))
            .json(&json!({ "task_pids": [t_done_pid], "completion_mode": "linked" }))
            .await
            .assert_status_ok();
        let linked_open: Value = request
            .get(&format!("/api/milestones/authority-findings?plan={pid_a}"))
            .await
            .json();
        assert_eq!(linked_open["counts"]["findings"], 1);
        request
            .patch(&format!("/api/plans/{pid_a}/tasks/{t_done_pid}"))
            .json(&json!({ "status": "done" }))
            .await
            .assert_status_ok();
        let linked_done: Value = request
            .get(&format!("/api/milestones/authority-findings?plan={pid_a}"))
            .await
            .json();
        assert_eq!(linked_done["counts"]["findings"], 0);
        let load_after_linked: Value = request
            .get(&format!("/api/milestones/owner-role-load?plan={pid_a}"))
            .await
            .json();
        assert!(
            !load_after_linked["roles"]
                .as_array()
                .unwrap()
                .iter()
                .any(|r| r["owner_role"] == "QA Lead"),
            "achieved linked milestone leaves role load"
        );

        // Audit row recorded for ownership changes (2 updates on m_no_pid).
        let audit_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM audit_logs WHERE entity_pid = $1::uuid AND action = 'milestone_ownership_updated'",
        )
        .bind(&m_no_pid)
        .fetch_one(project_portfolio_management::db::pool(&ctx))
        .await
        .unwrap();
        assert_eq!(audit_count, 2);

        // Once authority is yes, findings drop to 0; completing a milestone removes it from role load too.
        let after_yes: Value = request
            .get(&format!("/api/milestones/authority-findings?plan={pid_a}"))
            .await
            .json();
        assert_eq!(after_yes["counts"]["findings"], 0);
        assert_eq!(after_yes["counts"]["yes"], 1);

        // Set m_part to `no`, verify finding appears, then complete it and verify it leaves findings and load.
        request
            .put(&format!("/api/plans/{pid_a}/milestones/{m_part_pid}/ownership"))
            .json(&json!({ "authority_held": "no" }))
            .await
            .assert_status_ok();
        let before_done: Value = request
            .get(&format!("/api/milestones/authority-findings?plan={pid_a}"))
            .await
            .json();
        assert_eq!(before_done["counts"]["findings"], 1);
        request
            .post(&format!("/api/plans/{pid_a}/milestones/{m_part_pid}/complete"))
            .await
            .assert_status_ok();
        let after_done: Value = request
            .get(&format!("/api/milestones/authority-findings?plan={pid_a}"))
            .await
            .json();
        assert_eq!(after_done["counts"]["findings"], 0);
        assert_eq!(after_done["counts"]["open_milestones"], 2);
    })
    .await;
}
