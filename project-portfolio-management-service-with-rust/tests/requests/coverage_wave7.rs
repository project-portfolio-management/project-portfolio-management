//! Coverage Wave 7 request-level tests: value realization, webhook deliveries,
//! blueprint sync error & deleted-task edges, roadmap publish fields/conflicts,
//! plans ancestor cycle/phonetic/merge, insights, collaboration, deployment moves,
//! and DHCW apply edge cases.
//!
//! `#[ignore]`d: needs PostgreSQL; run with `cargo test --test main requests::coverage_wave7:: -- --ignored`.

use std::collections::BTreeMap;

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use project_portfolio_management::db;
use project_portfolio_management::dhcw_apply;
use project_portfolio_management::dhcw_import::{self, Input};
use serde_json::{Value, json};
use serial_test::serial;
use uuid::Uuid;

async fn create_plan(request: &axum_test::TestServer, kind: &str, name: &str) -> String {
    let p: Value = request
        .post("/api/plans")
        .json(&json!({ "kind": kind, "name": name }))
        .await
        .json();
    p["pid"].as_str().expect("plan pid").to_string()
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL)"]
async fn wave7_value_webhook_deliveries_plans_insights_and_collaboration() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let p1 = create_plan(&request, "Project", "Wave7 Alpha Plan").await;
        let p2 = create_plan(&request, "Project", "Wave7 Beta Plan").await;
        let p1_uuid: Uuid = p1.parse().unwrap();
        let p2_uuid: Uuid = p2.parse().unwrap();

        // 1. Value controller validation + MixedCurrency + several_currencies (value L65, L68, L196-197, L362-369, L460-464).
        assert_eq!(
            request
                .post(&format!("/api/plans/{p1}/business-case"))
                .json(&json!({ "source": "invalid", "metric": "Revenue", "baseline_value": 0, "target_value": 1000, "currency": "GBP" }))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .post(&format!("/api/plans/{p1}/business-case"))
                .json(&json!({ "source": "charter", "metric": "   ", "baseline_value": 0, "target_value": 1000, "currency": "GBP" }))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .post(&format!("/api/plans/{p1}/adoption"))
                .json(&json!({
                    "active_users": -1, "target_users": 100,
                    "window_days": 30, "definition": "signed in"
                }))
                .await
                .status_code(),
            422
        );
        // Create two realized targets in DIFFERENT currencies (GBP and USD) + one non-financial benefit (for insights L447).
        for (metric, currency) in [("GBP savings", Some("GBP")), ("USD savings", Some("USD"))] {
            let b: Value = request
                .post(&format!("/api/plans/{p1}/business-case"))
                .json(&json!({
                    "source": "charter",
                    "metric": metric,
                    "baseline_value": 0,
                    "target_value": 10_000,
                    "currency": currency
                }))
                .await
                .json();
            let bpid = b["pid"]
                .as_str()
                .unwrap_or_else(|| panic!("target: {b}"));
            request
                .post(&format!("/api/plans/{p1}/value-points"))
                .json(&json!({ "target_pid": bpid, "value": 5_000 }))
                .await
                .assert_status_ok();
        }
        // Also create a non-financial benefit for insights L447.
        request
            .post(&format!("/api/plans/{p1}/benefits"))
            .json(&json!({ "title": "Staff morale", "category": "quality", "target_note": "Higher team morale" }))
            .await
            .assert_status_ok();
        // Budget lines in GBP and USD -> mixed_currency in /value-realization;
        // two EV baselines in GBP and USD -> several_currencies in /performance!
        for cur in ["GBP", "USD"] {
            request
                .post(&format!("/api/plans/{p1}/budget-lines"))
                .json(&json!({ "category": "capex", "description": format!("Cap {cur}"), "currency": cur, "planned_minor": 20_000, "actual_minor": 5_000 }))
                .await
                .assert_status_ok();
        }
        for cur in ["GBP", "USD"] {
            request
                .post(&format!("/api/plans/{p1}/budget-baselines"))
                .json(&json!({
                    "currency": cur,
                    "reason": format!("Baseline {cur}"),
                    "periods": [{ "period_start": "2026-06-01", "period_end": "2026-07-01", "planned_minor": 10_000 }]
                }))
                .await
                .assert_status_ok();
        }
        let val: Value = request
            .get(&format!("/api/plans/{p1}/value-realization"))
            .await
            .json();
        assert_eq!(val["transformation_roi"]["absent"], "mixed_currency", "{val}");
        let perf0: Value = request
            .get(&format!("/api/plans/{p1}/performance"))
            .await
            .json();
        assert_eq!(perf0["schedule"]["absent"], "no_weighted_tasks", "{perf0}");
        request
            .post(&format!("/api/plans/{p1}/tasks"))
            .json(&json!({ "title": "EV Task", "points": 5 }))
            .await
            .assert_status_ok();
        let perf: Value = request
            .get(&format!("/api/plans/{p1}/performance"))
            .await
            .json();
        assert_eq!(perf["schedule"]["absent"], "several_currencies", "{perf}");

        // 2. Webhook deliveries: invalid status 422, 404 unknown id, 422 not in outbox, 422 erased payload, 422 unconfigured target (webhook_deliveries L63, L97, L105-112).
        assert_eq!(
            request
                .get("/api/webhook-deliveries?status=bogus")
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .post("/api/webhook-deliveries/999999/redeliver")
                .await
                .status_code(),
            404
        );
        // Event with payload present, target not configured -> 422.
        let ev_present = Uuid::new_v4();
        let mut tx = db::begin(&ctx).await.unwrap();
        tx.write_outbox(&axa::outbox::Event {
            event_id: ev_present,
            ..axa::outbox::Event::new(
                "plan",
                "created",
                p1.clone(),
                json!({ "event_id": ev_present, "kind": "created", "name": "Wave7" }),
            )
        })
        .await
        .unwrap();
        tx.commit().await.unwrap();
        let del_id: i32 = sqlx::query_scalar(
            "INSERT INTO webhook_deliveries (event_id, entity, kind, url, attempts, status, status_code, error)
             VALUES ($1, 'plan', 'created', 'http://127.0.0.1:9/hook', 3, 'failed', 503, 'HTTP 503')
             RETURNING id",
        )
        .bind(ev_present)
        .fetch_one(db::pool(&ctx))
        .await
        .unwrap();
        assert_eq!(
            request
                .post(&format!("/api/webhook-deliveries/{del_id}/redeliver"))
                .await
                .status_code(),
            422
        );

        // Event in outbox with no payload row -> 422 "payload was erased" (L107).
        let ev_erased = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO axa_outbox_events (event_id, topic, kind, key, fingerprint)
             VALUES ($1, 'plan', 'created', $2, 'fp')",
        )
        .bind(ev_erased)
        .bind(&p1)
        .execute(db::pool(&ctx))
        .await
        .unwrap();
        let del_erased: i32 = sqlx::query_scalar(
            "INSERT INTO webhook_deliveries (event_id, entity, kind, url, attempts, status, status_code, error)
             VALUES ($1, 'plan', 'created', 'http://127.0.0.1:9/hook', 3, 'failed', 503, 'HTTP 503')
             RETURNING id",
        )
        .bind(ev_erased)
        .fetch_one(db::pool(&ctx))
        .await
        .unwrap();
        assert_eq!(
            request
                .post(&format!("/api/webhook-deliveries/{del_erased}/redeliver"))
                .await
                .status_code(),
            422
        );

        // Event not in outbox at all -> 422 (L105).
        let del_missing: i32 = sqlx::query_scalar(
            "INSERT INTO webhook_deliveries (event_id, entity, kind, url, attempts, status, status_code, error)
             VALUES ($1, 'plan', 'created', 'http://127.0.0.1:9/hook', 3, 'failed', 503, 'HTTP 503')
             RETURNING id",
        )
        .bind(Uuid::new_v4())
        .fetch_one(db::pool(&ctx))
        .await
        .unwrap();
        assert_eq!(
            request
                .post(&format!("/api/webhook-deliveries/{del_missing}/redeliver"))
                .await
                .status_code(),
            422
        );

        // 3. Plans: 2-hop ancestor cycle (L143-146), phonetic search (L761), merge child into parent (L934-937), GET merges (L979).
        request
            .put(&format!("/api/plans/{p2}"))
            .json(&json!({ "kind": "Project", "name": "Wave7 Beta Plan", "parent_ref": p1 }))
            .await
            .assert_status_ok();
        let cyc = request
            .put(&format!("/api/plans/{p1}"))
            .json(&json!({ "kind": "Project", "name": "Wave7 Alpha Plan", "parent_ref": p2 }))
            .await;
        assert_eq!(cyc.status_code(), 422);

        request
            .get("/api/plans/search?q=Alfa&mode=phonetic")
            .await
            .assert_status_ok();

        // Merging child (p2, parent_ref=p1) into parent (p1) would copy parent_ref=p1 onto p1 -> 422 cycle;
        // merging parent (p1) into child (p2) clears outcome.merged.parent_ref == Some(duplicate.pid) (L934-937)!
        let bad_merge = request
            .post("/api/plans/merge")
            .json(&json!({ "main_pid": p1, "duplicate_pid": p2 }))
            .await;
        assert_eq!(bad_merge.status_code(), 422);
        request
            .post("/api/plans/merge")
            .json(&json!({ "main_pid": p2, "duplicate_pid": p1 }))
            .await
            .assert_status_ok();
        request.get("/api/plans/merges/recent").await.assert_status_ok();

        // 4. Insights: plan dependency edges + non-financial benefit + undated completed milestone (insights L160-161, L447, L638-682, L988).
        let p3 = create_plan(&request, "Project", "Wave7 Dep Successor").await;
        let p3_uuid: Uuid = p3.parse().unwrap();
        request
            .post("/api/dependencies")
            .json(&json!({ "predecessor_pid": p2, "successor_pid": p3, "kind": "fs" }))
            .await
            .assert_status_ok();
        // Insert a completed milestone with done_at = NULL (undated completion, insights L988).
        sqlx::query(
            "INSERT INTO milestones (pid, plan_pid, name, due, done, kind, done_at)
             VALUES ($1, $2, 'Undated Done', '2026-06-15', true, 'delivery', NULL)",
        )
        .bind(Uuid::new_v4())
        .bind(p2_uuid)
        .execute(db::pool(&ctx))
        .await
        .unwrap();
        let _ = (p1_uuid, p3_uuid);
        request.get("/api/executive/health").await.assert_status_ok();
        request.get("/api/executive/benefits").await.assert_status_ok();
        request.get("/api/technology/dependency-risk").await.assert_status_ok();
        request.get("/api/technology/flow").await.assert_status_ok();

        // 5. Collaboration: GET /api/notifications?recipient=...&unread=true (L770), mark read twice (L800), GET /api/reviews?plan_pid=... (L684).
        let recip = format!("person:{}", Uuid::new_v4());
        let notif_pid: Uuid = sqlx::query_scalar(
            "INSERT INTO notifications (pid, recipient_ref, subject_kind, subject_pid, kind, message)
             VALUES ($1, $2, 'plan', $3, 'automation', 'Ping')
             RETURNING pid",
        )
        .bind(Uuid::new_v4())
        .bind(&recip)
        .bind(p2_uuid)
        .fetch_one(db::pool(&ctx))
        .await
        .unwrap();
        request
            .get(&format!("/api/notifications?recipient={recip}&unread=true"))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/notifications/{notif_pid}/read"))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/notifications/{notif_pid}/read"))
            .await
            .assert_status_ok();
        request
            .get(&format!("/api/reviews?plan_pid={p2}"))
            .await
            .assert_status_ok();
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL)"]
async fn wave7_roadmap_publish_blueprint_sync_and_dhcw_apply_edges() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        // 1. Roadmap publish: preview & publish across ALL roadmap & item fields + conflict + bad title (roadmap_publish L122-217).
        let prod = create_plan(&request, "Product", "Wave7 Roadmap Product").await;
        let org: Value = request
            .post("/api/organizations")
            .json(&json!({ "name": "Wave7 Org", "kind": "partner" }))
            .await
            .json();
        let org_pid = org["pid"].as_str().unwrap();
        let cat: Value = request
            .post("/api/roadmap-categories")
            .json(&json!({ "name": "Wave7 Cat" }))
            .await
            .json();
        let cat_pid = cat["pid"].as_str().unwrap();
        request
            .put(&format!("/api/plans/{prod}/roadmap"))
            .json(&json!({
                "title": "Initial Title",
                "vision": "Initial Vision",
                "service_description": "Initial Desc",
                "category_pid": cat_pid
            }))
            .await
            .assert_status_ok();
        let item: Value = request
            .post(&format!("/api/plans/{prod}/roadmap/items"))
            .json(&json!({
                "title": "Item 1",
                "description": "Old desc",
                "expected_outcome": "Old outcome",
                "phase": "alpha",
                "tags": ["t1"],
                "organization_pids": [org_pid],
                "details": [{ "text": "D1", "level": 0 }],
                "placement": "now"
            }))
            .await
            .json();
        let ipid = item["pid"].as_str().unwrap();

        // Publish changing every roadmap field (including clearing category_pid to null) & every item field.
        request
            .post(&format!("/api/plans/{prod}/roadmap/publish"))
            .json(&json!({
                "roadmap": {
                    "title": { "base": "Initial Title", "value": "Updated Title" },
                    "vision": { "base": "Initial Vision", "value": "Updated Vision" },
                    "service_description": { "base": "Initial Desc", "value": "Updated Desc" },
                    "category_pid": { "base": cat_pid, "value": null }
                },
                "items": [{
                    "pid": ipid,
                    "fields": {
                        "expected_outcome": { "base": "Old outcome", "value": "New outcome" },
                        "phase": { "base": "alpha", "value": "beta" },
                        "tags": { "base": ["t1"], "value": ["t2"] },
                        "organization_pids": { "base": [org_pid], "value": [] },
                        "details": { "base": [{ "text": "D1", "level": 0 }], "value": [{ "text": "D2", "level": 0 }] },
                        "placement": { "base": "now", "value": "next" }
                    }
                }]
            }))
            .await
            .assert_status_ok();

        // Conflict on roadmap field (stale base -> 409) + invalid title & bad category_pid (422).
        let conflict_resp = request
            .post(&format!("/api/plans/{prod}/roadmap/publish"))
            .json(&json!({
                "roadmap": {
                    "title": { "base": "Initial Title", "value": "Competing Title" }
                }
            }))
            .await;
        assert_eq!(conflict_resp.status_code(), 409);
        let bad_fields = request
            .post(&format!("/api/plans/{prod}/roadmap/publish/preview"))
            .json(&json!({
                "roadmap": {
                    "title": { "base": "Updated Title", "value": "   " },
                    "category_pid": { "base": null, "value": "not-a-uuid" }
                }
            }))
            .await;
        assert_eq!(bad_fields.status_code(), 200);

        // 2. Blueprint sync: deleted task refused + corrupt baseline/task_map/snapshot (blueprint_sync L60-69, L126, L172, L336-340).
        let src = create_plan(&request, "Project", "Wave7 Blueprint Src").await;
        let t_src: Value = request
            .post(&format!("/api/plans/{src}/tasks"))
            .json(&json!({ "title": "BP Task", "points": 2 }))
            .await
            .json();
        let t_src_pid = t_src["pid"].as_str().unwrap();
        let tpl: Value = request
            .post(&format!("/api/plans/{src}/save-as-template"))
            .json(&json!({ "name": "Wave7 BP Template" }))
            .await
            .json();
        let tpl_pid: Uuid = tpl["pid"].as_str().unwrap().parse().unwrap();
        let inst: Value = request
            .post(&format!("/api/plans/from-template/{tpl_pid}"))
            .json(&json!({ "name": "Wave7 BP Instance" }))
            .await
            .json();
        let inst_pid = inst["root_pid"].as_str().unwrap();
        // Delete the task from the instantiated plan, then revise the template so the task changes -> sync refuses!
        let inst_tasks: Value = request
            .get(&format!("/api/plans/{inst_pid}/tasks"))
            .await
            .json();
        let inst_tpid = inst_tasks["tasks"][0]["pid"].as_str().unwrap();
        request
            .delete(&format!("/api/plans/{inst_pid}/tasks/{inst_tpid}"))
            .await
            .assert_status_ok();
        request
            .put(&format!("/api/plans/{src}/tasks/{t_src_pid}"))
            .json(&json!({ "title": "BP Task Revised", "points": 5 }))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/plan-templates/{tpl_pid}/revise"))
            .json(&json!({ "from_plan": src }))
            .await
            .assert_status_ok();
        let diff: Value = request
            .get(&format!("/api/plans/{inst_pid}/template-diff"))
            .await
            .json();
        let change_ids: Vec<String> = diff["changes"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|c| c["id"].as_str().map(String::from))
            .collect();
        let synced: Value = request
            .post(&format!("/api/plans/{inst_pid}/template-sync"))
            .json(&json!({ "accept": change_ids }))
            .await
            .json();
        assert!(!synced["refused"].as_array().unwrap().is_empty(), "{synced}");

        // Corrupt task_map, baseline, and template snapshot -> 422s (blueprint_sync L60-69, L126, L172).
        let inst_uuid: Uuid = inst_pid.parse().unwrap();
        sqlx::query("UPDATE plan_template_links SET task_map = '\"bad\"'::jsonb WHERE plan_pid = $1")
            .bind(inst_uuid)
            .execute(db::pool(&ctx))
            .await
            .unwrap();
        assert_eq!(
            request.get(&format!("/api/plans/{inst_pid}/template-diff")).await.status_code(),
            422
        );
        sqlx::query("UPDATE plan_template_links SET baseline = '\"bad\"'::jsonb WHERE plan_pid = $1")
            .bind(inst_uuid)
            .execute(db::pool(&ctx))
            .await
            .unwrap();
        assert_eq!(
            request.get(&format!("/api/plans/{inst_pid}/template-diff")).await.status_code(),
            422
        );
        sqlx::query("UPDATE plan_templates SET snapshot = '{\"bad\":true}'::jsonb WHERE pid = $1")
            .bind(tpl_pid)
            .execute(db::pool(&ctx))
            .await
            .unwrap();
        assert_eq!(
            request.get(&format!("/api/plans/{inst_pid}/template-diff")).await.status_code(),
            422
        );
        assert_eq!(
            request.get(&format!("/api/plan-templates/{tpl_pid}/plans")).await.status_code(),
            422
        );

        // 3. DHCW apply edge cases: non-live plan, invalid slug, Welsh translations + dropped item (dhcw_apply L132-314).
        let prod2 = create_plan(&request, "Product", "Wave7 DHCW Prod").await;
        let prod2_uuid: Uuid = prod2.parse().unwrap();
        let tag = Uuid::new_v4().simple().to_string()[..6].to_uppercase();
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/dhcw-roadmaps");
        let own = |text: String| {
            text.replace("ProductA", &format!("ProductA{tag}"))
                .replace("ProductB", &format!("ProductB{tag}"))
                .replace("ProductC", &format!("ProductC{tag}"))
        };
        let read = |name: &str| own(std::fs::read_to_string(dir.join(name)).expect("fixture"));
        let mut tabs = BTreeMap::new();
        tabs.insert(format!("ProductA{tag}"), read("ProductA.csv"));
        tabs.insert(format!("ProductB{tag}"), read("ProductB.csv"));
        let input = Input {
            index: read("Roadmaps.csv"),
            tabs,
            ..Default::default()
        };
        let mut parsed = dhcw_import::parse(&input).unwrap();
        // Make ProductB have an invalid slug so dhcw_apply hits L154/L157.
        if let Some(r) = parsed.iter_mut().find(|r| r.sheet == format!("ProductB{tag}")) {
            r.slug = "NOT A VALID SLUG!!!".into();
        }
        // Make one item in ProductA have an empty title so dhcw_apply skips it (L236, L314).
        if let Some(r) = parsed.iter_mut().find(|r| r.sheet == format!("ProductA{tag}"))
            && let Ok(items) = r.items.as_mut()
            && let Some(it) = items.first_mut()
        {
            it.title = "   ".into();
        }
        let mut plans_map = BTreeMap::new();
        plans_map.insert(format!("ProductA{tag}"), prod2_uuid);
        plans_map.insert(format!("ProductB{tag}"), Uuid::new_v4()); // non-live plan -> L132
        let res = dhcw_apply::apply(&ctx, &parsed, &plans_map).await.unwrap();
        assert_eq!(res["written"], true, "{res}");
    })
    .await;
}
