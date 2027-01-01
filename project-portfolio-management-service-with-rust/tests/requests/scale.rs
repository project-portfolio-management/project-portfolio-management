//! T-28d: capacity-at-scale regression guard. Seeds a materially large
//! roster (60 plans, allocations across 40 shared people) and proves
//! `GET /capacity`, `GET /capacity/utilization`, and `GET /at-a-glance`
//! each run a **bounded** number of SQL statements — counted exactly by
//! [`project_portfolio_management::query_count`], which sees every
//! statement the app runs (each goes through `db::Counted`), not timed
//! (timing is noisy under load; a statement count is exact and
//! deterministic).
//!
//! It used to count the ORM driver's tracing spans only, which went
//! blind as the routes' statements moved to sqlx (SQ-1): a route whose
//! last ORM statement moved counted zero.
//!
//! `#[ignore]`d: needs PostgreSQL; run with `cargo test -- --ignored`.

use std::future::Future;

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use serde_json::{Value, json};
use serial_test::serial;

/// Run `f`, returning its response plus the number of statements that request itself ran (OA-1), from the header a
/// debug build answers with: a statement the rest of the process runs meanwhile (a ticker, a spawned write) is not
/// counted, as it once was and made this flaky.
async fn count_queries<F, Fut>(f: F) -> (axum_test::TestResponse, u64)
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = axum_test::TestResponse>,
{
    let response = f().await;
    let statements = statements_of(&response);
    (response, statements)
}

/// The statement count a debug build answers a request with.
pub(super) fn statements_of(response: &axum_test::TestResponse) -> u64 {
    response
        .maybe_header(project_portfolio_management::db::STATEMENT_COUNT_HEADER)
        .and_then(|v| v.to_str().ok()?.parse().ok())
        .expect("a debug build answers with the statement count")
}

/// Create one plan and one allocation for it; returns the plan pid.
async fn seed_one(request: &axum_test::TestServer, name: &str, person: &str) -> String {
    let created: Value = request
        .post("/api/plans?force=true")
        .json(&json!({ "kind": "Project", "name": name }))
        .await
        .json();
    let pid = created["pid"].as_str().expect("pid").to_string();
    request
        .post(&format!("/api/plans/{pid}/allocations"))
        .json(&json!({ "person_ref": person, "percent": 20 }))
        .await
        .assert_status_ok();
    pid
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// T-28d: query count for /capacity, /capacity/utilization, and
// /at-a-glance is identical at a small roster and at the full 60-plan
// / 40-person scale — proof the request-path queries are bulk reads,
// not a per-row fan-out that would grow with plan count.
async fn capacity_views_do_not_fan_out_with_scale() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let people: Vec<String> = (0..40)
            .map(|_| format!("worker:{}", uuid::Uuid::new_v4()))
            .collect();

        // A small roster first (5 plans): the baseline query count.
        let mut plan_pids = Vec::new();
        for i in 0..5 {
            plan_pids
                .push(seed_one(&request, &format!("Scale {i}"), &people[i % people.len()]).await);
        }

        let (_, capacity_small) =
            count_queries(|| async { request.get("/api/capacity").await }).await;
        let (_, utilization_small) =
            count_queries(|| async { request.get("/api/capacity/utilization?by=person").await })
                .await;
        let (_, glance_small) =
            count_queries(|| async { request.get("/api/at-a-glance").await }).await;
        assert!(
            capacity_small > 0,
            "the layer observed real /capacity queries"
        );
        assert!(
            utilization_small > 0,
            "the layer observed real /capacity/utilization queries"
        );
        assert!(
            glance_small > 0,
            "the layer observed real /at-a-glance queries"
        );

        // Scale up to 60 plans across the same 40 shared people.
        for i in 5..60 {
            plan_pids
                .push(seed_one(&request, &format!("Scale {i}"), &people[i % people.len()]).await);
        }
        assert_eq!(plan_pids.len(), 60);

        let (capacity_body, capacity_large) =
            count_queries(|| async { request.get("/api/capacity").await }).await;
        let (_, utilization_large) =
            count_queries(|| async { request.get("/api/capacity/utilization?by=person").await })
                .await;
        let (_, glance_large) =
            count_queries(|| async { request.get("/api/at-a-glance").await }).await;

        let capacity_json: Value = capacity_body.json();
        assert_eq!(
            capacity_json["people"].as_array().expect("people").len(),
            40,
            "all 40 shared people appear, each over multiple plans"
        );
        assert_eq!(
            capacity_small, capacity_large,
            "GET /capacity's query count must not grow with plan count \
             (was {capacity_small} at 5 plans, {capacity_large} at 60)"
        );
        assert_eq!(
            utilization_small, utilization_large,
            "GET /capacity/utilization's query count must not grow with plan count \
             (was {utilization_small} at 5 plans, {utilization_large} at 60)"
        );
        assert_eq!(
            glance_small, glance_large,
            "GET /at-a-glance's query count must not grow with plan count \
             (was {glance_small} at 5 plans, {glance_large} at 60)"
        );
    })
    .await;
}

/// A programme with a project beneath it, the project holding a budget line and a baseline; returns the programme.
async fn seed_programme(request: &axum_test::TestServer, i: usize) -> String {
    let created = |body: Value| async move {
        let v: Value = request
            .post("/api/plans?force=true")
            .json(&body)
            .await
            .json();
        v["pid"].as_str().expect("pid").to_string()
    };
    let programme =
        created(json!({ "kind": "Program", "name": format!("Money programme {i}") })).await;
    let project = created(
        json!({ "kind": "Project", "name": format!("Money project {i}"), "parent_ref": programme }),
    )
    .await;
    request
        .post(&format!("/api/plans/{project}/budget-lines"))
        .json(&json!({ "category": "capex", "description": "Build", "currency": "GBP", "planned_minor": 1_000_i64,
                        "period_start": "2026-05-01", "period_end": "2026-06-30" }))
        .await
        .assert_status_ok();
    request
        .post(&format!("/api/plans/{project}/budget-baselines"))
        .json(&json!({ "currency": "GBP", "periods": [
            { "period_start": "2099-01-01", "period_end": "2099-12-31", "planned_minor": 5_000 } ] }))
        .await
        .assert_status_ok();
    programme
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// RG-18: GET /portfolio-money read each plan's forecast with its own statements, three or four per plan beneath every
// programme, and was the one slow aggregate under load. Its statements must not grow with the number of
// programmes, and each programme's whole-life forecast must equal the rollup route's for that programme.
async fn portfolio_money_does_not_fan_out_with_programmes() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let mut programmes = Vec::new();
        for i in 0..3 {
            programmes.push(seed_programme(&request, i).await);
        }
        let (_, small) =
            count_queries(|| async { request.get("/api/portfolio-money?fy=2026").await }).await;
        for i in 3..18 {
            programmes.push(seed_programme(&request, i).await);
        }
        let (body, large) =
            count_queries(|| async { request.get("/api/portfolio-money?fy=2026").await }).await;
        assert!(small > 0, "the layer observed real queries");
        assert_eq!(
            small, large,
            "GET /portfolio-money's query count must not grow with programme count \
             (was {small} at 3 programmes, {large} at 18)"
        );
        let money: Value = body.json();
        for pid in &programmes {
            let shown = money["programmes"]
                .as_array()
                .unwrap()
                .iter()
                .find(|p| p["plan_pid"] == pid.as_str())
                .expect("every programme is listed");
            let rollup: Value = request
                .get(&format!("/api/financials/forecast?plan={pid}"))
                .await
                .json();
            assert_eq!(
                shown["whole_life_forecast"]["rows"], rollup["rollup"]["rows"],
                "the programme's forecast is the rollup's"
            );
            assert!(
                !shown["whole_life_forecast"]["rows"]
                    .as_array()
                    .unwrap()
                    .is_empty(),
                "the baseline and line give a GBP forecast: {shown}"
            );
        }
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// AU-136: control coverage ran one statement for each control and one for each reading nobody had accepted.
async fn control_coverage_does_not_grow_with_controls_or_readings() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let created: Value = request
            .post("/api/plans?force=true")
            .json(&json!({ "kind": "Project", "name": "Controlled" }))
            .await
            .json();
        let plan = created["pid"].as_str().expect("pid").to_string();
        let more = async |controls: i32| {
            // Of each control's four readings the newest failed and has an action, one failed and has none (its action
            // was deleted), one failed and is accepted, and the oldest passed.
            sqlx::query(
                "WITH made AS (
                     INSERT INTO controls (pid, plan_pid, name, timing, metric, target_value, comparator, source_kind, cadence_days)
                     SELECT gen_random_uuid(), $1::uuid, 'C' || n, 'feedback', 'schedule_slip', 0, 'at_most', 'manual', 7
                     FROM generate_series(1, $2) n RETURNING pid
                 ), read AS (
                     INSERT INTO control_readings (pid, control_pid, observed_at, value, verdict, method, accepted_at)
                     SELECT gen_random_uuid(), made.pid, now() - make_interval(days => 10 * k),
                            k, CASE k WHEN 4 THEN 'pass' ELSE 'fail' END, 'test', CASE k WHEN 3 THEN now() END
                     FROM made, generate_series(1, 4) k RETURNING pid, value
                 )
                 INSERT INTO control_actions (pid, reading_pid, kind, description, deleted_at)
                 SELECT gen_random_uuid(), pid, 'correct', 'Do', CASE value WHEN 2 THEN now() END
                 FROM read WHERE value IN (1, 2)",
            )
            .bind(&plan)
            .bind(controls)
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .unwrap();
        };
        let paths = [
            format!("/api/plans/{plan}/controls/coverage"),
            "/api/controls/coverage".to_string(),
        ];
        let mut counts = Vec::new();
        for (added, controls) in [(1, 1), (19, 20)] {
            more(added).await;
            for path in &paths {
                let (response, count) = count_queries(|| async { request.get(path).await }).await;
                let body: Value = response.json();
                let found = &body["coverage"];
                assert_eq!(found["unanswered_failures"], controls, "{path}: {body}");
                assert_eq!(found["overdue"], controls, "the newest is ten days old: {body}");
                assert_eq!(found["pass_rate_basis_points"], 2_500, "{body}");
                counts.push(count);
            }
        }
        assert_eq!(counts[..2], counts[2..], "one control, then twenty");
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// AU-136: an import read every plan for each row. The plans are made and dropped in one transaction.
async fn an_import_finds_the_plan_of_a_row_by_an_index() {
    use project_portfolio_management::controllers::bulk;
    use sqlx::Row;
    super::isolate_search_index();
    request::<App, _, _>(|_request, ctx| async move {
        let mut tx = project_portfolio_management::db::begin(&ctx).await.unwrap();
        sqlx::raw_sql(
            "INSERT INTO plans (pid, name, data)
             SELECT gen_random_uuid(), 'Programme ' || n, jsonb_build_object(
                 'name', 'Programme ' || n, 'code', 'P-' || n % 2000, 'owner_org_id', 'organization:' || n / 2000,
                 'description', repeat(md5(n::text), 20),
                 'identifiers', jsonb_build_array(jsonb_build_object('scheme', 'Isin', 'value', n::text)))
             FROM generate_series(1, 20000) n;
             ANALYZE plans;",
        )
        .execute(tx.conn())
        .await
        .unwrap();
        for (sql, index) in [
            (bulk::BY_IDENTIFIER, "plans_identifiers"),
            (bulk::BY_OWNER_AND_CODE, "plans_code"),
            (bulk::BY_NAME, "plans_name"),
        ] {
            // The plan that is kept for a statement sent many times, which does not know the value.
            let explain = sqlx::AssertSqlSafe(format!("EXPLAIN (GENERIC_PLAN) {sql}"));
            let lines: Vec<String> = sqlx::raw_sql(explain)
                .fetch_all(tx.conn())
                .await
                .unwrap()
                .iter()
                .map(|line| line.get(0))
                .collect();
            assert!(lines.join("\n").contains(index), "{index}: {lines:#?}");
        }
    })
    .await;
}
