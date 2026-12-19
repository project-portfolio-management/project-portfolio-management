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
