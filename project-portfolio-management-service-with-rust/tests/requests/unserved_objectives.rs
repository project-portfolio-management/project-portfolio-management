//! Objectives that no work serves (OF-7 step 1).

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use serde_json::{Value, json};
use serial_test::serial;

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn objectives_without_live_work_are_listed_with_their_reason() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let post = async |path: &str, body: Value| -> Value {
            let answer = request.post(path).json(&body).await;
            assert_eq!(answer.status_code(), 200, "{path}: {}", answer.text());
            answer.json()
        };
        let read = async |query: &str| -> Value {
            let answer = request
                .get(&format!("/api/executive/unserved-objectives{query}"))
                .await;
            assert_eq!(answer.status_code(), 200, "{}", answer.text());
            answer.json()
        };
        let live = post("/api/plans", json!({ "name": "Live" })).await;
        let closed = post("/api/plans", json!({ "name": "Closed" })).await;
        let gone = post("/api/plans", json!({ "name": "Gone" })).await;
        for (title, period, plans) in [
            ("Served", "2026-H2", vec![&live, &closed]),
            ("Once served", "2026-H2", vec![&closed]),
            ("Never served", "2026-H2", vec![]),
            ("Served by a deleted plan", "2027-H1", vec![&gone]),
        ] {
            let o = post(
                "/api/objectives",
                json!({ "title": title, "period": period }),
            )
            .await;
            for plan in plans {
                post(
                    &format!("/api/plans/{}/objectives", plan["pid"].as_str().unwrap()),
                    json!({ "objective_pid": o["pid"], "weight": 3 }),
                )
                .await;
            }
        }
        sqlx::query("UPDATE plans SET active = FALSE WHERE name = 'Closed'")
            .execute(db)
            .await
            .unwrap();
        sqlx::query("UPDATE plans SET deleted_at = now() WHERE name = 'Gone'")
            .execute(db)
            .await
            .unwrap();

        let all = read("").await;
        let states: Vec<(&str, &str)> = all["objectives"]
            .as_array()
            .unwrap()
            .iter()
            .map(|o| (o["title"].as_str().unwrap(), o["state"].as_str().unwrap()))
            .collect();
        assert_eq!(
            states,
            [
                ("Once served", "only_closed_plans"),
                ("Never served", "no_plan"),
                ("Served by a deleted plan", "no_plan"),
            ]
        );
        assert_eq!(all["objectives"][0]["closed_plans"][0]["plan"], "Closed");
        assert_eq!(
            all["counts"],
            json!({ "objectives": 4, "served": 1, "no_plan": 2, "only_closed_plans": 1 })
        );
        assert!(all["derivation"].as_str().unwrap().contains("not closed"));

        let later = read("?period=2027-H1").await;
        assert_eq!(later["period"], "2027-H1");
        assert_eq!(later["counts"]["objectives"], 1, "{later}");
        assert_eq!(read("?period=none").await["objectives"], json!([]));
    })
    .await;
}
