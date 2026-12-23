//! What a request decides holds when it writes (AU-134, AU-174): each case makes a change that is not committed yet,
//! starts a request that must take it into account, and commits the change once the request waits for it.
//!
//! Its **own process** (`own_process!`): it needs a pool of more than one connection.
//!
//! `#[ignore]`d — needs PostgreSQL via `DB_URL`. Run with `cargo test --test main decided_once:: -- --ignored`.

use crate::reparent_lock::release;
use axa_test::prelude::*;
use axum::body::Bytes;
use project_portfolio_management::app::App;
use project_portfolio_management::db::{self, Tx};
use serde_json::{Value, json};

/// Run `sql`, with `binds`, in a transaction that stays open.
async fn uncommitted(ctx: &axa::AppContext, steps: &[(&'static str, &[&str])]) -> Tx {
    let mut holder = db::begin(ctx).await.expect("begin");
    for (sql, binds) in steps {
        let mut statement = sqlx::query(*sql);
        for bind in *binds {
            statement = statement.bind(*bind);
        }
        statement.execute(holder.conn()).await.expect("change");
    }
    holder
}

/// The `pid` of what a request makes.
async fn made(request: &axa_test::TestServer, url: &str, body: Value) -> String {
    let answer = request.post(url).json(&body).await;
    answer.assert_status_ok();
    answer.json::<Value>()["pid"].as_str().expect("pid").into()
}

async fn count(ctx: &axa::AppContext, sql: &'static str, bind: &str) -> i64 {
    sqlx::query_scalar(sql)
        .bind(bind)
        .fetch_one(db::pool(ctx))
        .await
        .expect("count")
}

/// AU-174: two imports of one file at the same moment make each plan once. A row with a key changes the plan the other
/// import made; a row without one is held for review.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main decided_once:: -- --ignored`"]
async fn two_imports_of_one_file_make_each_plan_once() {
    axa_test::own_process!();
    let dir = tempfile::tempdir().expect("tempdir");
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read these variables yet.
    unsafe {
        std::env::set_var("DB_MAX_CONNECTIONS", "8");
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR", dir.path());
    }
    request::<App, _, _>(|request, ctx| async move {
        for (row, outcome) in [
            (
                json!({ "name": "Imported twice, with a key", "kind": "Project",
                        "identifiers": [{ "scheme": "JiraProjectKey", "value": "TWICE" }] }),
                "unchanged",
            ),
            (
                json!({ "name": "Imported twice, without a key", "kind": "Project" }),
                "queued_for_review",
            ),
        ] {
            let name = row["name"].as_str().expect("name").to_string();
            // What the other import does until it commits.
            let holder = uncommitted(
                &ctx,
                &[
                    ("SELECT pg_advisory_xact_lock(hashtext('plan-import:all'))", &[]),
                    (
                        "INSERT INTO plans (pid, kind, name, data) VALUES (gen_random_uuid(), 'Project', $1, $2::jsonb)",
                        &[&name, &row.to_string()],
                    ),
                ],
            )
            .await;
            let import = request
                .post("/api/plans/import?format=jsonl&on_keyless=review")
                .content_type("text/plain")
                .bytes(Bytes::from(row.to_string()));
            let (queued, waited) = release(holder, async move { import.await }).await;
            assert_eq!(
                count(&ctx, "SELECT COUNT(*) FROM plans WHERE name = $1", &name).await,
                1,
                "{name}"
            );
            assert!(waited, "{}", queued.text());
            let id = queued.json::<Value>()["job_id"].as_str().expect("job").to_string();
            let job: Value = request.get(&format!("/api/plans/import/{id}")).await.json();
            assert_eq!(
                count(
                    &ctx,
                    match outcome {
                        "unchanged" => "SELECT COUNT(*) FROM bulk_job_rows WHERE job_pid = $1::uuid AND outcome IN ('unchanged', 'updated')",
                        _ => "SELECT COUNT(*) FROM bulk_job_rows WHERE job_pid = $1::uuid AND outcome = 'queued_for_review'",
                    },
                    &id
                )
                .await,
                1,
                "{job}"
            );
        }
    })
    .await;
}

/// AU-174: of two bookings of one person made firm at the same moment, the second counts the first.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main decided_once:: -- --ignored`"]
async fn two_bookings_made_firm_at_once_do_not_pass_the_capacity_check_together() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read this variable yet.
    unsafe { std::env::set_var("DB_MAX_CONNECTIONS", "8") };
    request::<App, _, _>(|request, ctx| async move {
        let plan = made(
            &request,
            "/api/plans",
            json!({ "kind": "Project", "name": "Booked" }),
        )
        .await;
        let url = format!("/api/plans/{plan}/allocations");
        for (n, placeholder) in [(1, false), (2, true)] {
            let person = format!("person:0c4f1e2a-0000-4000-8000-00000000000{n}");
            let first = made(
                &request,
                &url,
                json!({ "person_ref": person, "percent": 60, "booking": "proposed",
                "start_date": "2026-10-05", "end_date": "2026-10-09" }),
            )
            .await;
            let mut second =
                json!({ "percent": 60, "start_date": "2026-10-05", "end_date": "2026-10-09" });
            if placeholder {
                second["placeholder"] = json!(true);
                second["role"] = json!("engineer");
            } else {
                second["person_ref"] = json!(person);
                second["booking"] = json!("proposed");
            }
            let second = made(&request, &url, second).await;
            let holder = uncommitted(
                &ctx,
                &[
                    (
                        "SELECT pg_advisory_xact_lock(hashtext('availability:' || $1))",
                        &[&person],
                    ),
                    (
                        "UPDATE allocations SET booking = 'committed' WHERE pid = $1::uuid",
                        &[&first],
                    ),
                ],
            )
            .await;
            let firm = async {
                if placeholder {
                    request
                        .post(&format!("{url}/{second}/resolve"))
                        .json(&json!({ "person_ref": person }))
                        .await
                } else {
                    request.post(&format!("{url}/{second}/commit")).await
                }
            };
            let (answer, _) = release(holder, firm).await;
            assert_eq!(answer.status_code(), 409, "{}", answer.text());
            assert!(answer.text().contains("over_capacity"), "{}", answer.text());
        }

        // A booking removed meanwhile is not made firm.
        let gone = made(
            &request,
            &url,
            json!({ "person_ref": "person:0c4f1e2a-0000-4000-8000-000000000003",
            "percent": 10, "booking": "proposed" }),
        )
        .await;
        let holder = uncommitted(
            &ctx,
            &[(
                "UPDATE allocations SET deleted_at = now() WHERE pid = $1::uuid",
                &[&gone],
            )],
        )
        .await;
        let (answer, waited) = release(holder, async {
            request.post(&format!("{url}/{gone}/commit")).await
        })
        .await;
        assert!(waited);
        assert_eq!(answer.status_code(), 404, "{}", answer.text());
    })
    .await;
}
