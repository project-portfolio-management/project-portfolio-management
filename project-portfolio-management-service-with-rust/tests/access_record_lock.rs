//! Recording access and confirming it (AG-26) wait for one lock per plan, so a grant revoked at that moment is not confirmed.
//!
//! Its **own process** (`own_process!`): it needs a pool of more than one connection.
//!
//! `#[ignore]`d — needs PostgreSQL via `DB_URL`. Run with `cargo test --test main access_record_lock:: -- --ignored`.

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use serde_json::{Value, json};

#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main access_record_lock:: -- --ignored`"]
async fn recording_access_and_confirming_it_wait_for_one_lock() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read this variable yet.
    unsafe {
        std::env::set_var("DB_MAX_CONNECTIONS", "8");
    }
    request::<App, _, _>(|request, ctx| async move {
        let plan: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Soyuz" }))
            .await
            .json();
        let p = plan["pid"].as_str().unwrap().to_string();
        let record = format!("/api/plans/{p}/access-records");
        let who = "person:3f2c6b7e-0000-4000-8000-00000000000a";
        let confirmation = json!({ "plan_pid": p, "person_ref": who, "access": "repo write" });
        for (url, body) in [
            (record.as_str(), json!({ "person_ref": who, "access": "repo write", "action": "granted" })),
            ("/api/access-review/confirmations", confirmation),
        ] {
            let mut holder = project_portfolio_management::db::begin(&ctx)
                .await
                .expect("begin");
            sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
                .bind(format!("access_review:{p}"))
                .execute(holder.conn())
                .await
                .expect("lock");
            // Lets go once the request waits, or after five seconds in which it did not.
            let release = async {
                let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
                let mut waiting = 0_i64;
                while waiting == 0 && std::time::Instant::now() < deadline {
                    waiting = sqlx::query_scalar(
                        "SELECT COUNT(*) FROM pg_locks WHERE locktype = 'advisory' AND NOT granted
                           AND database = (SELECT oid FROM pg_database WHERE datname = current_database())",
                    )
                    .fetch_one(holder.conn())
                    .await
                    .expect("pg_locks");
                }
                holder.commit().await.expect("commit");
                waiting
            };
            let send = async { request.post(url).json(&body).await };
            let (waiting, answer) = tokio::join!(release, send);
            answer.assert_status_ok();
            assert_eq!(waiting, 1, "{url} did not wait for the lock");
        }
    })
    .await;
}
