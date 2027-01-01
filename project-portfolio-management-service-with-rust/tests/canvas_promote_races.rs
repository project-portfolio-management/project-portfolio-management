//! A canvas item is promoted once (AU-258): of two promotions that both read it unpromoted, one writes and the other
//! leaves nothing behind.
//!
//! Its **own process** (`own_process!`): it sets a pool of more than one connection.
//!
//! `#[ignore]`d — needs PostgreSQL via `DB_URL`. Run with `cargo test --test main canvas_promote_races:: -- --ignored`.

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use serde_json::{Value, json};

/// Wait until `count` sessions of this database wait for a lock; `false` if they never do.
async fn waiting_for_a_lock(ctx: &axa::AppContext, count: i64) -> bool {
    let db = project_portfolio_management::db::pool(ctx);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while std::time::Instant::now() < deadline {
        let waiting: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM pg_stat_activity
             WHERE datname = current_database() AND wait_event_type = 'Lock'",
        )
        .fetch_one(db)
        .await
        .expect("activity");
        if waiting >= count {
            return true;
        }
    }
    false
}

/// Run `first` and then `second` while the item's row is held, so that both have read it before either writes it;
/// then make `change` to the row, if any, and let it go.
async fn both<A, B>(
    ctx: &axa::AppContext,
    item: &str,
    change: &'static str,
    first: impl Future<Output = A>,
    second: impl Future<Output = B>,
) -> (A, B) {
    let mut holder = project_portfolio_management::db::begin(ctx)
        .await
        .expect("begin");
    sqlx::query("SELECT id FROM canvas_items WHERE pid = $1::uuid FOR UPDATE")
        .bind(item)
        .execute(holder.conn())
        .await
        .expect("hold");
    let second = async {
        assert!(waiting_for_a_lock(ctx, 1).await, "the first request waits");
        second.await
    };
    let release = async {
        let waited = waiting_for_a_lock(ctx, 2).await;
        if !change.is_empty() {
            sqlx::query(change)
                .bind(item)
                .execute(holder.conn())
                .await
                .expect("change");
        }
        holder.commit().await.expect("commit");
        assert!(waited, "both requests wait");
    };
    let (first, second, ()) = tokio::join!(first, second, release);
    (first, second)
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main canvas_promote_races:: -- --ignored`"]
async fn a_canvas_item_is_promoted_once() {
    axa_test::own_process!();
    // SAFETY: `own_process!` runs this test alone in its process; nothing has read this variable yet.
    unsafe { std::env::set_var("DB_MAX_CONNECTIONS", "8") };
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        // A risk needs a plan, so the canvas has one.
        let plan: Value = request
            .post("/api/plans")
            .json(&json!({ "name": "Races" }))
            .await
            .json();
        let canvas: Value = request
            .post("/api/canvases")
            .json(&json!({ "template": "swot", "title": "Races", "plan_pid": plan["pid"] }))
            .await
            .json();
        let canvas = canvas["pid"].as_str().expect("pid").to_string();
        let item = async |body: &str| {
            let created: Value = request
                .post(&format!("/api/canvases/{canvas}/items"))
                .json(&json!({ "box": "strengths", "body": body }))
                .await
                .json();
            created["pid"].as_str().expect("pid").to_string()
        };
        let promote = |item: &str, target: &str| {
            request
                .post(&format!("/api/canvases/{canvas}/items/{item}/promote"))
                .json(&json!({ "target": target, "probability": 2, "impact": 3 }))
        };
        // Ideas, objectives and risks made from `title`, and the promotions the item's audit trail records.
        let made = async |title: &str, item: &str| -> (i64, i64) {
            sqlx::query_as(
                "SELECT (SELECT COUNT(*) FROM ideas WHERE title = $1)
                          + (SELECT COUNT(*) FROM objectives WHERE title = $1)
                          + (SELECT COUNT(*) FROM risks WHERE title = $1),
                        (SELECT COUNT(*) FROM audit_logs
                          WHERE entity_pid = $2::uuid AND action = 'canvas_item_promoted')",
            )
            .bind(title)
            .bind(item)
            .fetch_one(db)
            .await
            .expect("counts")
        };

        let twice = item("Promoted twice at once").await;
        let (first, second) = both(
            &ctx,
            &twice,
            "",
            async { promote(&twice, "idea").await },
            async { promote(&twice, "objective").await },
        )
        .await;
        let twice = (
            first.status_code().as_u16(),
            second.status_code().as_u16(),
            made("Promoted twice at once", &twice).await,
        );

        // Deleted after both had read it: neither makes anything of it.
        let gone = item("Deleted while promoted").await;
        let (first, second) = both(
            &ctx,
            &gone,
            "UPDATE canvas_items SET deleted_at = now() WHERE pid = $1::uuid",
            async { promote(&gone, "idea").await },
            async { promote(&gone, "idea").await },
        )
        .await;
        let gone = (
            first.status_code().as_u16(),
            second.status_code().as_u16(),
            made("Deleted while promoted", &gone).await,
        );

        let risk = item("Made a risk twice").await;
        let (first, second) = both(
            &ctx,
            &risk,
            "",
            async { promote(&risk, "risk").await },
            async { promote(&risk, "risk").await },
        )
        .await;
        let risk = (
            first.status_code().as_u16(),
            second.status_code().as_u16(),
            made("Made a risk twice", &risk).await,
        );

        assert_eq!(
            (twice, gone, risk),
            ((200, 409, (1, 1)), (409, 409, (0, 0)), (200, 409, (1, 1)))
        );
    })
    .await;
}
