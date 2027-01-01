//! Request-level integration tests over the `/api/plans`
//! endpoints (spec §6 / §9), in the request-test style
//! (`axa-test`, as in the authentication-service sibling).
//!
//! These boot the app against the `test` environment, which needs a
//! reachable PostgreSQL (`DB_URL`). They are `#[ignore]`d so the default `cargo test`
//! stays green on a database-less machine. Run them with:
//!
//! ```sh
//! DB_URL=postgres://postgres:postgres@localhost:5432/project_portfolio_management_test \
//!   cargo test -- --ignored
//! ```
//!
//! The blank-name → `422` contract is additionally pinned un-gated by the
//! DB-free unit tests in `src/controllers/plans.rs`.

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use serde_json::{Value, json};
use serial_test::serial;

/// A minimal valid project payload (the body *is* `Plan`; all fields
/// but `kind` and `name` default).
fn apollo_project() -> Value {
    json!({
        "kind": "Project",
        "name": "Apollo platform migration",
        "code": "PROJ-2026",
        "owner_org_id": "organization:9a2f",
        "goals": [{ "title": "Cut p95 latency" }],
        "keywords": ["infra"],
        "identifiers": [{ "scheme": "JiraProjectKey", "value": "APOLLO" }]
    })
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
// Pins the create happy path: `POST /api/plans` returns 200, echoes
// the name, and mints a UUID pid; the row is then fetchable.
async fn can_create_and_fetch_a_project() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let response = request.post("/api/plans").json(&apollo_project()).await;
        assert_eq!(response.status_code(), 200, "create should succeed");
        let body: Value = response.json();
        assert_eq!(body["name"], "Apollo platform migration");
        let pid = body["pid"]
            .as_str()
            .expect("pid in create response")
            .to_string();
        uuid::Uuid::parse_str(&pid).expect("pid should be a UUID");

        let fetched = request.get(&format!("/api/plans/{pid}")).await;
        assert_eq!(fetched.status_code(), 200);
        assert_eq!(fetched.json::<Value>()["name"], "Apollo platform migration");
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL"]
// Pins the validation contract: a blank name is `422`.
async fn create_rejects_blank_name() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let body = json!({ "kind": "Project", "name": "  " });
        let response = request.post("/api/plans").json(&body).await;
        assert_eq!(response.status_code(), 422);
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL"]
// Pins the unified model: `kind` is an optional label, so any kind (or
// none) is accepted — no collection cross-check.
async fn create_accepts_any_optional_kind() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        // A kind label is optional and free — accepted.
        let with_kind = json!({ "kind": "Product", "name": "Apollo" });
        assert_eq!(
            request
                .post("/api/plans")
                .json(&with_kind)
                .await
                .status_code(),
            200
        );
        // No kind at all is also accepted.
        let no_kind = json!({ "name": "Zephyr" });
        assert_eq!(
            request
                .post("/api/plans")
                .json(&no_kind)
                .await
                .status_code(),
            200
        );
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL"]
// Pins the containment cycle guard: pointing a plan's `parent_ref` at
// itself is rejected `422`.
async fn self_parent_is_rejected() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let created = request
            .post("/api/plans")
            .json(&json!({ "name": "Root" }))
            .await;
        assert_eq!(created.status_code(), 200);
        let pid = created.json::<Value>()["pid"].as_str().unwrap().to_string();
        // Update it to be its own parent → cycle → 422.
        let body = json!({ "name": "Root", "parent_ref": pid });
        let response = request.put(&format!("/api/plans/{pid}")).json(&body).await;
        assert_eq!(response.status_code(), 422);
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL"]
// Pins the unknown-pid contract on GET.
async fn unknown_pid_is_404() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let pid = uuid::Uuid::new_v4();
        let response = request.get(&format!("/api/plans/{pid}")).await;
        assert_eq!(response.status_code(), 404);
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL"]
// Pins within-collection duplicate detection: a stored project with a
// shared Jira key is returned by check-duplicates (score 1.0).
async fn check_duplicates_finds_a_deterministic_twin() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let created = request.post("/api/plans").json(&apollo_project()).await;
        assert_eq!(created.status_code(), 200);

        let query = json!({
            "kind": "Project",
            "name": "Apollo migration",
            "identifiers": [{ "scheme": "JiraProjectKey", "value": "apollo" }]
        });
        let dup = request
            .post("/api/plans/check-duplicates")
            .json(&query)
            .await;
        assert_eq!(dup.status_code(), 200);
        let hits: Value = dup.json();
        assert!(
            hits.as_array().is_some_and(|a| !a.is_empty()),
            "expected a hit"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL"]
// Pins that `/whoami` is `401` without a bearer token.
async fn whoami_requires_a_token() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let response = request.get("/api/plans/whoami").await;
        assert_eq!(response.status_code(), 401);
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL"]
// Pins paging on the plan collection reads: signed next links walk every
// plan once, there is no total, a bad limit, cursor or offset is refused,
// and a cursor cannot be carried from the list to a search.
async fn list_and_search_are_paginated() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        for i in 0..5 {
            request
                .post("/api/plans?force=true")
                .json(&json!({"name": format!("Paging Plan {i}")}))
                .await
                .assert_status_ok();
        }
        super::assert_pages(&request, "/api/plans", 5).await;
        // Search pages the same way.
        let (hits, pages) = super::walk(&request, "/api/plans/search?q=Paging&limit=2").await;
        assert_eq!((hits.len(), pages), (5, 3));
        // A cursor from the plan list does not read a search.
        let first = request.get("/api/plans?limit=2").await;
        let next = super::next_page(&first).expect("a next page");
        let cursor = next.split_once("cursor=").expect("cursor").1;
        assert_eq!(
            request
                .get(&format!(
                    "/api/plans/search?q=Paging&limit=2&cursor={cursor}"
                ))
                .await
                .status_code(),
            422
        );
    })
    .await;
}

/// Plans the caller may not see neither shorten a page nor end the list early (FR-46, axa-cursor-pagination 0.1.4's
/// `fill`): a page reads on past them, every visible plan is reached once, and every page but the last is full. Before,
/// a page dropped its hidden rows after the read, so it came back short, saying how many were hidden, and lost its
/// next link when the extra row that showed more was one of them.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL"]
async fn hidden_plans_do_not_shorten_a_page_or_end_the_list() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        if let Some(engine) = project_portfolio_management::search::engine() {
            engine.clear().expect("clear the search index");
        }
        let mut pids = Vec::new();
        for i in 0..9 {
            let created = request
                .post("/api/plans?force=true")
                .json(&json!({"name": format!("Filled Plan {i}")}))
                .await;
            pids.push(created.json::<Value>()["pid"].as_str().expect("pid").to_string());
        }
        // Two of every three are private with no members, so the anonymous caller sees plans 0, 3 and 6.
        for pid in pids.iter().enumerate().filter(|(i, _)| i % 3 != 0).map(|(_, pid)| pid) {
            sqlx::query(
                "INSERT INTO plan_access_settings (pid, plan_pid, private, members, created_at, updated_at)
                 VALUES (gen_random_uuid(), $1::uuid, true, '[]', now(), now())",
            )
            .bind(pid)
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .expect("make the plan private");
        }
        let first = request.get("/api/plans?limit=2").await;
        assert_eq!(first.json::<Value>().as_array().expect("array").len(), 2, "a full first page");
        let (rows, pages) = super::walk(&request, "/api/plans?limit=2").await;
        let names: Vec<&str> = rows.iter().filter_map(|r| r["name"].as_str()).collect();
        assert_eq!(names, ["Filled Plan 6", "Filled Plan 3", "Filled Plan 0"], "newest first, each once");
        assert_eq!(pages, 2);
        let (hits, pages) = super::walk(&request, "/api/plans/search?q=Filled&limit=2").await;
        let mut found: Vec<&str> = hits.iter().filter_map(|r| r["name"].as_str()).collect();
        found.sort_unstable();
        assert_eq!(found, ["Filled Plan 0", "Filled Plan 3", "Filled Plan 6"]);
        assert_eq!(pages, 2);
    })
    .await;
}

/// Tantivy search reaches the fields an `ILIKE` over `name` never could
/// — the goal a plan is trying to achieve, the owner org, an
/// identifier — tolerates a typo when asked to, and a `?kind=` filter
/// narrows without being required.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL"]
async fn search_reaches_secondary_fields_tolerates_typos_and_filters_by_kind() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        // The index is shared by every test in this process and keeps a plan's entry after the next test
        // truncates the database. Many tests create a plan named "Apollo"; their stale entries crowd a fuzzy
        // page and made this test fail on the restore drill. Start from an empty index.
        if let Some(engine) = project_portfolio_management::search::engine() {
            engine.clear().expect("clear the search index");
        }
        let created = request.post("/api/plans").json(&apollo_project()).await;
        assert_eq!(created.status_code(), 200);

        let hits = |body: Value| body.as_array().map_or_default(Vec::len);

        // The defining attribute of a plan is what it is trying to
        // achieve, and it is now searchable, alongside the identifier.
        for q in ["Cut%20p95%20latency", "APOLLO"] {
            let response = request.get(&format!("/api/plans/search?q={q}")).await;
            assert_eq!(response.status_code(), 200);
            assert_eq!(hits(response.json()), 1, "query {q}");
        }

        // A typo misses on exact retrieval and lands on fuzzy.
        assert_eq!(
            hits(request.get("/api/plans/search?q=Apoll").await.json()),
            0
        );
        assert_eq!(
            hits(
                request
                    .get("/api/plans/search?q=Apoll&fuzzy=true")
                    .await
                    .json()
            ),
            1,
            "fuzzy must tolerate a dropped letter"
        );

        // `?kind=project` matches (case-insensitively); `?kind=program`
        // finds nothing — an opt-in narrowing, not a gate.
        assert_eq!(
            hits(
                request
                    .get("/api/plans/search?q=Apollo&kind=Project")
                    .await
                    .json()
            ),
            1
        );
        assert_eq!(
            hits(
                request
                    .get("/api/plans/search?q=Apollo&kind=program")
                    .await
                    .json()
            ),
            0
        );

        // A soft-deleted plan leaves the index.
        let pid = created.json::<Value>()["pid"].as_str().unwrap().to_string();
        request.delete(&format!("/api/plans/{pid}")).await;
        assert_eq!(
            hits(request.get("/api/plans/search?q=Apollo").await.json()),
            0,
            "a deleted plan must stop being a hit"
        );
    })
    .await;
}

/// The search-blocked candidate detector reaches a plan whose name is
/// wholly different but whose identifier matches, and does not care that
/// the query and the stored plan carry different `kind` labels — the
/// matcher is kind-agnostic, so blocking must not silently reintroduce
/// the boundary the data model removed.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL"]
async fn check_duplicates_blocks_on_identifier_alone_and_ignores_kind() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let created = request
            .post("/api/plans")
            .json(&json!({
                "kind": "Program",
                "name": "Wholly Unrelated Plan",
                "identifiers": [{ "scheme": "JiraProjectKey", "value": "APOLLO" }]
            }))
            .await;
        assert_eq!(created.status_code(), 200);

        let response = request
            .post("/api/plans/check-duplicates")
            .json(&json!({
                "kind": "Project",
                "name": "Apollo platform migration",
                "identifiers": [{ "scheme": "JiraProjectKey", "value": "APOLLO" }]
            }))
            .await;
        assert_eq!(response.status_code(), 200);
        let hits: Value = response.json();
        let created_body: Value = created.json();
        let pid = created_body["pid"].as_str().unwrap();
        assert!(
            hits.as_array().unwrap().iter().any(|h| h["pid"] == pid),
            "the identifier-only, differently-kinded match must be found via blocking: {hits}"
        );
    })
    .await;
}

/// The always-masked view drops `lead_ref` and redacts the owner org
/// fields regardless of caller (enforcement is off in this suite, so
/// no ABAC decision is in play); the descriptive shell — name, code —
/// is untouched. The export envelope wraps the same content and
/// declares `masked: false` when enforcement is off, since there is no
/// obligation to honour.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL"]
async fn masked_view_and_export_are_served() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let mut project = apollo_project();
        project["owner_org_id"] = json!("organization:9a2f");
        project["lead_ref"] = json!("person:0c4f1e2a-0000-4000-8000-000000000000");
        let created: Value = request.post("/api/plans").json(&project).await.json();
        let pid = created["pid"].as_str().unwrap().to_string();

        let masked: Value = request
            .get(&format!("/api/plans/{pid}/masked"))
            .await
            .json();
        assert_eq!(masked["name"], "Apollo platform migration");
        assert_eq!(masked["code"], "PROJ-2026");
        assert!(masked["lead_ref"].is_null());
        assert_ne!(masked["owner_org_id"], "organization:9a2f");

        let export: Value = request
            .get(&format!("/api/plans/{pid}/export"))
            .await
            .json();
        assert_eq!(export["entity"], "plan");
        assert_eq!(export["pid"], pid);
        assert_eq!(export["masked"], false, "no ABAC decision, no obligation");
        assert_eq!(export["record"]["owner_org_id"], "organization:9a2f");
    })
    .await;
}

/// `GET /{pid}/masked` and `/export` are `404` for an unknown pid, same
/// as the ordinary `GET /{pid}`.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL"]
async fn masked_view_and_export_are_404_for_unknown_pid() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let pid = "00000000-0000-4000-8000-000000000000";
        assert_eq!(
            request
                .get(&format!("/api/plans/{pid}/masked"))
                .await
                .status_code(),
            404
        );
        assert_eq!(
            request
                .get(&format!("/api/plans/{pid}/export"))
                .await
                .status_code(),
            404
        );
    })
    .await;
}

/// AU-73: a plan merged into its own parent leaves the parent as it was; it does not become its own parent.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL"]
async fn a_child_merges_into_its_parent_without_a_loop() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let make = async |body: Value| {
            let created: Value = request.post("/api/plans").json(&body).await.json();
            created["pid"].as_str().expect("pid").to_string()
        };
        let parent = make(json!({ "name": "Whole programme" })).await;
        let child = make(json!({ "name": "Part of it", "parent_ref": parent })).await;
        let merged = request
            .post("/api/plans/merge")
            .json(&json!({ "main_pid": parent, "duplicate_pid": child }))
            .await;
        assert_eq!(merged.status_code(), 200, "{}", merged.text());
        let read: Value = request.get(&format!("/api/plans/{parent}")).await.json();
        assert_eq!(read["parent_ref"], Value::Null, "{read}");
        assert_eq!(
            request
                .get(&format!("/api/plans/{child}"))
                .await
                .status_code(),
            404
        );
    })
    .await;
}

/// AU-59: a merge whose union breaks a cap is refused, and neither plan changes.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL"]
async fn a_merge_past_a_list_cap_is_refused_and_changes_nothing() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let words = |prefix: &str| (0..150).map(|i| format!("{prefix}{i}")).collect::<Vec<_>>();
        let mut pids = Vec::new();
        for prefix in ["kept", "folded"] {
            let created = request
                .post("/api/plans")
                .json(&json!({ "name": format!("Cap {prefix}"), "keywords": words(prefix) }))
                .await;
            assert_eq!(created.status_code(), 200, "{}", created.text());
            pids.push(
                created.json::<Value>()["pid"]
                    .as_str()
                    .expect("pid")
                    .to_string(),
            );
        }
        let merged = request
            .post("/api/plans/merge")
            .json(&json!({ "main_pid": pids[0], "duplicate_pid": pids[1] }))
            .await;
        assert_eq!(merged.status_code(), 422, "{}", merged.text());
        assert!(
            merged.text().contains("keywords: exceeds 256 entries"),
            "{}",
            merged.text()
        );
        for pid in &pids {
            let read = request.get(&format!("/api/plans/{pid}")).await;
            assert_eq!(read.status_code(), 200, "{}", read.text());
            assert_eq!(
                read.json::<Value>()["keywords"].as_array().map(Vec::len),
                Some(150)
            );
        }
    })
    .await;
}

/// AU-45: match and check-duplicates refuse what create refuses, saying where it is.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL"]
async fn matching_validates_its_body_as_create_does() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let good = json!({ "name": "Apollo platform migration" });
        let too_many = json!({ "name": "Apollo", "alternate_names": vec!["x"; 100_000] });
        for bad in [json!({ "name": " " }), too_many] {
            let create = request.post("/api/plans").json(&bad).await;
            assert_eq!(create.status_code(), 422);

            let dup = request.post("/api/plans/check-duplicates").json(&bad).await;
            assert_eq!(dup.status_code(), 422, "{}", dup.text());

            for (body, place) in [
                (json!({ "query": bad, "candidates": [good] }), "query: "),
                (
                    json!({ "query": good, "candidates": [good, bad] }),
                    "candidates[1]: ",
                ),
            ] {
                let matched = request.post("/api/plans/match").json(&body).await;
                assert_eq!(matched.status_code(), 422, "{place}");
                assert!(matched.text().contains(place), "{}", matched.text());
            }
        }
        // The count is bounded too.
        let crowd = json!({ "query": good, "candidates": vec![good.clone(); 1001] });
        let matched = request.post("/api/plans/match").json(&crowd).await;
        assert_eq!(matched.status_code(), 422, "{}", matched.text());

        let fine = request
            .post("/api/plans/match")
            .json(&json!({ "query": good, "candidates": [good] }))
            .await;
        assert_eq!(fine.status_code(), 200, "{}", fine.text());
    })
    .await;
}

/// AU-82: a survivor that was under the duplicate takes the duplicate's own parent, not none; and a duplicate whose
/// parent is below the survivor leaves the survivor where it was, not a refused loop.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL"]
async fn a_merge_keeps_the_survivor_out_of_a_loop_and_in_the_tree() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let make = async |body: Value| {
            let created: Value = request
                .post("/api/plans?force=true")
                .json(&body)
                .await
                .json();
            created["pid"].as_str().expect("pid").to_string()
        };
        let merge = async |main: &str, duplicate: &str| {
            request
                .post("/api/plans/merge")
                .json(&json!({ "main_pid": main, "duplicate_pid": duplicate }))
                .await
        };
        // The survivor sat under the duplicate, which sat under a grandparent: it moves up to the grandparent.
        let grand = make(json!({ "name": "Grandparent unit" })).await;
        let dup = make(json!({ "name": "Duplicate unit", "parent_ref": grand })).await;
        let main = make(json!({ "name": "Survivor unit", "parent_ref": dup })).await;
        let r = merge(&main, &dup).await;
        assert_eq!(r.status_code(), 200, "{}", r.text());
        let read: Value = request.get(&format!("/api/plans/{main}")).await.json();
        assert_eq!(read["parent_ref"], json!(grand), "{read}");

        // The duplicate sat under a plan that is below the survivor: the survivor keeps its place.
        let top = make(json!({ "name": "Survivor two" })).await;
        let below = make(json!({ "name": "Below it", "parent_ref": top })).await;
        let dup2 = make(json!({ "name": "Duplicate two", "parent_ref": below })).await;
        let r = merge(&top, &dup2).await;
        assert_eq!(r.status_code(), 200, "{}", r.text());
        let read: Value = request.get(&format!("/api/plans/{top}")).await.json();
        assert_eq!(read["parent_ref"], Value::Null, "{read}");
    })
    .await;
}

/// AU-80: the merge record is part of the merge. When it cannot be written, the merge is refused and nothing changes.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL"]
async fn a_merge_whose_record_cannot_be_written_is_refused() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let make = async |body: Value| {
            let created: Value = request
                .post("/api/plans?force=true")
                .json(&body)
                .await
                .json();
            created["pid"].as_str().expect("pid").to_string()
        };
        let main = make(json!({ "name": "Record survivor" })).await;
        let duplicate = make(json!({ "name": "Record duplicate" })).await;
        sqlx::raw_sql("ALTER TABLE merge_records RENAME TO merge_records_au80")
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .expect("rename");
        let refused = request
            .post("/api/plans/merge")
            .json(&json!({ "main_pid": main, "duplicate_pid": duplicate }))
            .await;
        sqlx::raw_sql("ALTER TABLE merge_records_au80 RENAME TO merge_records")
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .expect("rename back");
        assert!(!refused.status_code().is_success(), "{}", refused.text());
        assert_eq!(
            request
                .get(&format!("/api/plans/{duplicate}"))
                .await
                .status_code(),
            200,
            "the duplicate is still there"
        );
    })
    .await;
}

/// Self-merge checks parsed UUIDs so differently cased/formatted forms return 422 rather than 404.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL"]
async fn self_merge_with_uppercase_uuid_returns_422() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let created: Value = request
            .post("/api/plans")
            .json(&json!({ "name": "Case check" }))
            .await
            .json();
        let pid = created["pid"].as_str().expect("pid");
        let resp = request
            .post("/api/plans/merge")
            .json(&json!({
                "main_pid": pid.to_ascii_lowercase(),
                "duplicate_pid": pid.to_ascii_uppercase(),
            }))
            .await;
        assert_eq!(resp.status_code(), 422, "{}", resp.text());
    })
    .await;
}

/// Goals mutations lock FOR UPDATE before reading ETag/If-Match, so stale tags return 412 and concurrent adds keep both goals.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL"]
async fn goals_locking_preserves_concurrent_adds_and_enforces_if_match() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let created: Value = request
            .post("/api/plans")
            .json(&json!({ "name": "Goal Lock Plan", "goals": [{ "title": "First" }] }))
            .await
            .json();
        let pid = created["pid"].as_str().expect("pid");
        let list = request.get(&format!("/api/plans/{pid}/goals")).await;
        let etag = list
            .headers()
            .get("etag")
            .expect("etag")
            .to_str()
            .expect("str")
            .to_string();

        // A concurrent add changes the list and shifts the ETag.
        request
            .post(&format!("/api/plans/{pid}/goals"))
            .json(&json!({ "title": "Second" }))
            .await
            .assert_status_ok();

        let stale_put = request
            .put(&format!("/api/plans/{pid}/goals/0"))
            .add_header("If-Match", etag.as_str())
            .json(&json!({ "title": "Overwrite" }))
            .await;
        assert_eq!(stale_put.status_code(), 412, "{}", stale_put.text());

        let stale_del = request
            .delete(&format!("/api/plans/{pid}/goals/0"))
            .add_header("If-Match", etag.as_str())
            .await;
        assert_eq!(stale_del.status_code(), 412, "{}", stale_del.text());

        let after: Value = request.get(&format!("/api/plans/{pid}/goals")).await.json();
        assert_eq!(after.as_array().map(Vec::len), Some(2), "{after}");
    })
    .await;
}

/// A plan read gives a tag; a `PUT` that sends an older one is a `412` and writes nothing, whether a colleague edited the
/// plan or moved it (RE-43). Without `If-Match` the write goes ahead, as before.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL"]
async fn a_plan_changed_since_it_was_read_is_not_overwritten() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let mut pids = Vec::new();
        for name in ["Tagged plan", "Its new parent", "Its last parent"] {
            let made: Value = request
                .post("/api/plans")
                .json(&json!({ "name": name }))
                .await
                .json();
            pids.push(made["pid"].as_str().expect("pid").to_string());
        }
        let path = format!("/api/plans/{}", pids[0]);
        let read = || async {
            let got = request.get(&path).await;
            let tag = got.headers().get("etag").expect("a tag").clone();
            (tag.to_str().expect("text").to_string(), got.json::<Value>())
        };
        let put = |tag: Option<String>, body: Value| {
            let mut sent = request.put(&path).json(&body);
            if let Some(tag) = tag {
                sent = sent.add_header("If-Match", tag.as_str());
            }
            async move { sent.await.status_code().as_u16() }
        };

        let (first, mine) = read().await;
        assert_eq!(read().await.0, first, "an unchanged plan keeps its tag");

        // A colleague edits it, then moves it; each time the earlier tag is refused and nothing is written.
        let mut theirs = mine.clone();
        theirs["code"] = json!("THEIRS");
        assert_eq!(put(None, theirs.clone()).await, 200);
        let (second, _) = read().await;
        assert_eq!(put(Some(first), mine.clone()).await, 412);
        assert_eq!(read().await.1["code"], "THEIRS");

        let mut moved = theirs.clone();
        moved["parent_ref"] = json!(pids[1]);
        assert_eq!(put(Some(second.clone()), moved).await, 200);
        assert_eq!(put(Some(second), theirs).await, 412);
        assert_eq!(read().await.1["parent_ref"], json!(pids[1]));

        // Moved away from a parent the caller cannot see: still "changed since", not "no such parent".
        sqlx::query("INSERT INTO plan_access_settings (pid, plan_pid, private, members, created_at, updated_at) VALUES (gen_random_uuid(), $1::uuid, true, '[]', now(), now())")
            .bind(&pids[1])
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .expect("hide the parent");
        let (held, under_hidden) = read().await;
        let mut moved = under_hidden.clone();
        moved["parent_ref"] = json!(pids[2]);
        assert_eq!(put(None, moved).await, 200);
        assert_eq!(put(Some(held), under_hidden).await, 412);
        assert_eq!(read().await.1["parent_ref"], json!(pids[2]));

        // The tag in hand, and no tag at all, both write.
        let (third, mut latest) = read().await;
        latest["code"] = json!("MINE");
        assert_eq!(put(Some(third), latest).await, 200);
        let mut plain = mine;
        plain["code"] = json!("PLAIN");
        assert_eq!(put(None, plain).await, 200);
        assert_eq!(read().await.1["code"], "PLAIN");
    })
    .await;
}

/// A lead that is no reference is refused, where an erasure could not find the person, and one stored before that stays
/// until it is changed (AU-123).
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_lead_that_is_no_reference_is_refused() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let body = |name: &str, lead: &str| json!({ "kind": "Project", "name": name, "lead_ref": lead });
        let refused = request.post("/api/plans").json(&body("Led", "Ada Smith")).await;
        assert_eq!(refused.status_code(), 422);
        assert!(refused.text().contains("lead_ref: must be person:<id>"), "{}", refused.text());
        assert!(!refused.text().contains("Ada"), "the name is not repeated: {}", refused.text());
        let made = request.post("/api/plans").json(&body("Led", "worker:3f2c6b7e-0000-4000-8000-000000000007")).await;
        made.assert_status_ok();
        let pid = made.json::<Value>()["pid"].as_str().expect("pid").to_string();
        let url = format!("/api/plans/{pid}");
        sqlx::query("UPDATE plans SET data = jsonb_set(data::jsonb, '{lead_ref}', '\"Ada Smith\"') WHERE pid = $1::uuid")
            .bind(&pid)
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .expect("an old lead");
        let put = async |name: &str, lead: &str| {
            request.put(&url).json(&body(name, lead)).await.status_code().as_u16()
        };
        assert_eq!(put("Renamed", "Ada Smith").await, 200, "an edit of something else");
        assert_eq!(put("Renamed", "Ada Jones").await, 422);
        assert_eq!(put("Renamed", "person:ada@example.com").await, 422, "an address is no id");
        let row = json!({ "kind": "Project", "name": "Imported", "lead_ref": "ada@example.com" });
        let sent = request.post("/api/plans/import?format=jsonl&on_keyless=create").text(row.to_string()).await;
        assert!(sent.status_code().is_success(), "{}", sent.text());
        let job = sent.json::<Value>()["job_id"].as_str().expect("job").to_string();
        let errors = request.get(&format!("/api/plans/bulk-jobs/{job}/errors")).await.text();
        assert!(errors.contains("lead_ref: must be person:<id>"), "{errors}");
        assert_eq!(put("Mended", "person:3f2c6b7e-0000-4000-8000-000000000007").await, 200);
        assert_eq!(put("Mended", "Ada Smith").await, 422);
    })
    .await;
}

/// A plan date that nothing can read is refused, and one stored before that stays until it is changed (AU-29).
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_plan_date_nothing_can_read_is_refused() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let body = |name: &str, date: &str| json!({ "kind": "Project", "name": name, "target_date": date });
        let refused = request.post("/api/plans").json(&body("Dated", "2026-Q3")).await;
        assert_eq!(refused.status_code(), 422);
        assert!(refused.text().contains("target_date: must be a date"), "{}", refused.text());
        let made = request.post("/api/plans").json(&body("Dated", "2026-09")).await;
        made.assert_status_ok();
        let pid = made.json::<Value>()["pid"].as_str().expect("pid").to_string();
        let url = format!("/api/plans/{pid}");

        // As the service stored it once.
        sqlx::query("UPDATE plans SET data = jsonb_set(data::jsonb, '{target_date}', '\"2026-Q3\"') WHERE pid = $1::uuid")
            .bind(&pid)
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .expect("an old date");
        let put = async |name: &str, date: &str| {
            request.put(&url).json(&body(name, date)).await.status_code().as_u16()
        };
        assert_eq!(put("Renamed", "2026-Q3").await, 200, "an edit of something else");
        assert_eq!(put("Renamed", "2026-Q4").await, 422);
        let goal = request.post(&format!("{url}/goals")).json(&json!({ "title": "Open" })).await;
        goal.assert_status_ok();

        // An import follows the same rule, row by row, and names the column.
        let rows = [
            json!({ "pid": pid, "kind": "Project", "name": "Imported", "target_date": "2026-Q3" }),
            json!({ "pid": pid, "kind": "Project", "name": "Imported", "target_date": "autumn" }),
            json!({ "kind": "Project", "name": "New one", "target_date": "autumn" }),
        ];
        let file = rows.map(|r| r.to_string()).join("\n");
        let sent = request.post("/api/plans/import?format=jsonl&on_keyless=create").text(file).await;
        assert!(sent.status_code().is_success(), "{}", sent.text());
        let job = sent.json::<Value>()["job_id"].as_str().expect("job").to_string();
        let done: Value = request.get(&format!("/api/plans/import/{job}")).await.json();
        let counts = &done["counts"];
        assert_eq!(
            (&counts["updated"], &counts["created"], &counts["failed"]),
            (&json!(1), &json!(0), &json!(2)),
            "{done}"
        );
        let errors = request.get(&format!("/api/plans/bulk-jobs/{job}/errors")).await.text();
        assert_eq!(errors.matches("target_date: must be a date").count(), 2, "{errors}");

        // Once mended it is held to the rule.
        assert_eq!(put("Mended", "2026-09-30").await, 200);
        assert_eq!(put("Mended", "2026-Q3").await, 422);
    })
    .await;
}

/// FR-11a (audit 2026-12-26 #07): `POST /api/plans` detects visible likely duplicates in real time,
/// returns `409 Conflict` with `{ error, code: "duplicate_detected", detail, candidates }` without
/// inserting a second row, and allows deliberate near-duplicates only when `?force=true` is passed.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn create_detects_visible_duplicates_and_respects_force() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        // First create succeeds.
        let first = request
            .post("/api/plans")
            .add_header("idempotency-key", "fr11a-first")
            .json(&apollo_project())
            .await;
        assert_eq!(first.status_code(), 200, "{}", first.text());
        let first_pid = first.json::<Value>()["pid"]
            .as_str()
            .expect("pid")
            .to_string();

        // Deterministic twin under a fresh idempotency key returns 409 RFC 9457 problem+json
        // with candidate list and writes no second row.
        let twin_body = json!({
            "kind": "Program",
            "name": "Apollo migration",
            "identifiers": [{ "scheme": "JiraProjectKey", "value": "apollo" }]
        });
        let dup = request
            .post("/api/plans")
            .add_header("idempotency-key", "fr11a-twin")
            .json(&twin_body)
            .await;
        assert_eq!(dup.status_code(), 409, "{}", dup.text());
        assert_eq!(
            dup.header("content-type"),
            "application/problem+json",
            "409 conflict must use RFC 9457 problem+json"
        );
        let conflict: Value = dup.json();
        assert_eq!(conflict["error"], "duplicate_detected", "{conflict}");
        assert_eq!(conflict["code"], "duplicate_detected", "{conflict}");
        assert_eq!(conflict["status"], 409, "{conflict}");
        assert!(conflict["detail"].is_string(), "{conflict}");
        let candidates = conflict["candidates"].as_array().expect("candidates");
        assert_eq!(candidates.len(), 1, "{conflict}");
        assert_eq!(candidates[0]["pid"], first_pid, "{conflict}");

        // Explicit ?force=false still returns 409; invalid ?force=maybe returns 400.
        let explicit_false = request
            .post("/api/plans?force=false")
            .json(&twin_body)
            .await;
        assert_eq!(
            explicit_false.status_code(),
            409,
            "{}",
            explicit_false.text()
        );
        let bad_force = request
            .post("/api/plans?force=maybe")
            .json(&twin_body)
            .await;
        assert_eq!(bad_force.status_code(), 400, "{}", bad_force.text());

        let list_before_force: Value = request.get("/api/plans").await.json();
        assert_eq!(
            list_before_force.as_array().expect("list").len(),
            1,
            "409 must not insert a second row: {list_before_force}"
        );

        // A 409 refusal releases the idempotency key (BR-1), so retrying with ?force=true
        // under the same Idempotency-Key succeeds rather than answering 422 idempotency_key_reused.
        let forced = request
            .post("/api/plans?force=true")
            .add_header("idempotency-key", "fr11a-twin")
            .json(&twin_body)
            .await;
        assert_eq!(forced.status_code(), 200, "{}", forced.text());
        let list_after_force: Value = request.get("/api/plans").await.json();
        assert_eq!(
            list_after_force.as_array().expect("list").len(),
            2,
            "force=true must create the second row: {list_after_force}"
        );
    })
    .await;
}

/// FR-11a privacy and lifecycle boundary: a private plan the caller cannot see and a soft-deleted
/// plan must never trigger `409 duplicate_detected` on `POST /api/plans`.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn create_duplicate_check_ignores_private_and_soft_deleted_plans() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        // 1. Private plan with no members is invisible to the anonymous caller -> no 409 leak.
        let secret_body = json!({
            "kind": "Project",
            "name": "Phoenix Confidential Transition",
            "identifiers": [{ "scheme": "JiraProjectKey", "value": "PHX" }]
        });
        let created = request.post("/api/plans").json(&secret_body).await;
        assert_eq!(created.status_code(), 200, "{}", created.text());
        let secret_pid = created.json::<Value>()["pid"]
            .as_str()
            .expect("pid")
            .to_string();
        sqlx::query(
            "INSERT INTO plan_access_settings (pid, plan_pid, private, members, created_at, updated_at)
             VALUES (gen_random_uuid(), $1::uuid, true, '[]', now(), now())",
        )
        .bind(&secret_pid)
        .execute(project_portfolio_management::db::pool(&ctx))
        .await
        .expect("mark plan private");

        let twin_of_private = request.post("/api/plans").json(&secret_body).await;
        assert_eq!(
            twin_of_private.status_code(),
            200,
            "private plan must not leak via 409: {}",
            twin_of_private.text()
        );

        // 2. Soft-deleted plan is no longer live -> recreating its name/identifier must succeed.
        let gone_body = json!({
            "kind": "Project",
            "name": "Sunset Legacy Ledger",
            "identifiers": [{ "scheme": "JiraProjectKey", "value": "SUNSET" }]
        });
        let gone = request.post("/api/plans").json(&gone_body).await;
        assert_eq!(gone.status_code(), 200, "{}", gone.text());
        let gone_pid = gone.json::<Value>()["pid"]
            .as_str()
            .expect("pid")
            .to_string();
        request
            .delete(&format!("/api/plans/{gone_pid}"))
            .await
            .assert_status_ok();

        let recreated = request.post("/api/plans").json(&gone_body).await;
        assert_eq!(
            recreated.status_code(),
            200,
            "soft-deleted plan must not trigger 409: {}",
            recreated.text()
        );
    })
    .await;
}
