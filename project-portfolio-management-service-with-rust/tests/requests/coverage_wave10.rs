//! Wave 10 request-level coverage tests targeting remaining clean reachable branches across
//! `plans`, `collaboration`, `governance`, `frameworks`, `kpis`, `cost_risk`,
//! `public_roadmaps`, `task_relations`, and `cpm`.

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use project_portfolio_management::db;
use serde_json::{Value, json};
use serial_test::serial;
use uuid::Uuid;

async fn create_plan(request: &TestServer, kind: &str, name: &str) -> String {
    let body: Value = request
        .post("/api/plans?force=true")
        .json(&json!({ "kind": kind, "name": name }))
        .await
        .json();
    body["pid"].as_str().unwrap().to_string()
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL)"]
async fn wave10_plans_collab_governance_frameworks_kpis_cost_risk_roadmaps_and_relations() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        // 1. Plans: parent cycle detection (plans.rs L143-146) + phonetic search (L761).
        let plan_a = create_plan(&request, "Program", "Wave10 Parent Alpha").await;
        let plan_b: Value = request
            .post("/api/plans?force=true")
            .json(&json!({
                "kind": "Project",
                "name": "Wave10 Child Beta",
                "parent_ref": plan_a
            }))
            .await
            .json();
        let plan_b_pid = plan_b["pid"].as_str().unwrap();
        assert_eq!(
            request
                .put(&format!("/api/plans/{plan_a}"))
                .json(&json!({ "kind": "Program", "name": "Wave10 Parent Alpha", "parent_ref": plan_b_pid }))
                .await
                .status_code(),
            422
        );
        request
            .get("/api/plans/search?q=Wave10&phonetic=true")
            .await
            .assert_status_ok();

        // 2. Collaboration: subject_exists idea/proposal/unknown (collaboration.rs L53-56) + workload ?plan= (L684).
        for kind in ["idea", "proposal", "bogus_kind"] {
            let resp = request
                .post("/api/reviews")
                .json(&json!({
                    "subject_kind": kind,
                    "subject_pid": Uuid::new_v4(),
                    "reviewer_ref": "person:rev1"
                }))
                .await;
            assert!(
                matches!(resp.status_code().as_u16(), 404 | 422),
                "review on {kind}: {}",
                resp.status_code()
            );
        }
        request
            .get(&format!("/api/assignees/workload?plan={plan_a}"))
            .await
            .assert_status_ok();

        // 3. Governance: intake forecast param checks (L625-636), gate-review bad approver_ref (L814-817),
        //    risk validations (L941-959), risk scores wrong plan 404 (L1058), budget line release without gate (L1453-1455).
        assert_eq!(
            request.get("/api/proposals/forecast?period_days=0").await.status_code(),
            422
        );
        assert_eq!(
            request.get("/api/proposals/forecast?history_periods=0").await.status_code(),
            422
        );
        assert_eq!(
            request.get("/api/proposals/forecast?trials=0").await.status_code(),
            422
        );
        assert_eq!(
            request
                .post(&format!("/api/plans/{plan_a}/gate-reviews"))
                .json(&json!({ "gate": "discovery", "decision": "approve", "approver_ref": "not-a-urn" }))
                .await
                .status_code(),
            422
        );
        let long_reason = "r".repeat(501);
        assert_eq!(
            request
                .post(&format!("/api/plans/{plan_a}/risks"))
                .json(&json!({
                    "title": "   ",
                    "probability": 3,
                    "impact": 3,
                    "reason": long_reason,
                    "owner_ref": "not-a-urn"
                }))
                .await
                .status_code(),
            422
        );
        let risk: Value = request
            .post(&format!("/api/plans/{plan_a}/risks"))
            .json(&json!({ "title": "Wave10 Risk", "probability": 3, "impact": 3 }))
            .await
            .json();
        let risk_pid = risk["pid"].as_str().unwrap();
        assert_eq!(
            request
                .get(&format!("/api/plans/{plan_b_pid}/risks/{risk_pid}/scores"))
                .await
                .status_code(),
            404
        );
        let bl: Value = request
            .post(&format!("/api/plans/{plan_a}/budget-lines"))
            .json(&json!({
                "category": "capex",
                "description": "Unconditional line",
                "planned_minor": 10000,
                "currency": "GBP"
            }))
            .await
            .json();
        let bl_pid = bl["pid"].as_str().unwrap();
        assert_eq!(
            request
                .post(&format!("/api/plans/{plan_a}/budget-lines/{bl_pid}/release"))
                .await
                .status_code(),
            422
        );

        // 4. Frameworks: non-object (L51), missing name (L54), trimmed description (L61-62),
        //    duplicate name on update (L385), and deleted followed record (L700).
        assert_eq!(
            request
                .post("/api/ways-of-working")
                .json(&json!([]))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .post("/api/ways-of-working")
                .json(&json!({}))
                .await
                .status_code(),
            422
        );
        let fw1: Value = request
            .post("/api/ways-of-working")
            .json(&json!({
                "name": "Wave10 WoW One",
                "description": "  trimmed desc  ",
                "methodology": "scrum"
            }))
            .await
            .json();
        let fw1_pid = fw1["pid"].as_str().unwrap();
        let fw2: Value = request
            .post("/api/ways-of-working")
            .json(&json!({
                "name": "Wave10 WoW Two",
                "methodology": "scrum"
            }))
            .await
            .json();
        let fw2_pid = fw2["pid"].as_str().unwrap();
        assert_eq!(
            request
                .put(&format!("/api/ways-of-working/{fw2_pid}"))
                .json(&json!({
                    "name": "Wave10 WoW One",
                    "methodology": "scrum"
                }))
                .await
                .status_code(),
            409
        );
        request
            .put(&format!("/api/plans/{plan_a}/ways-of-working"))
            .json(&json!({ "framework_pid": fw1_pid }))
            .await
            .assert_status_ok();
        // Soft-delete fw1 directly to hit deleted followed record branch (L700).
        sqlx::query("UPDATE frameworks SET deleted_at = NOW() WHERE pid = $1")
            .bind(fw1_pid.parse::<Uuid>().unwrap())
            .execute(db::pool(&ctx))
            .await
            .unwrap();
        let eff: Value = request
            .get(&format!("/api/plans/{plan_a}/ways-of-working"))
            .await
            .json();
        assert!(eff["reason"].as_str().is_some(), "{eff}");

        // 5. KPIs: field validations (L34-43), missing objective_pid on create & update (L49-57, L186-188, L374-376),
        //    and amber status sort rank (L289).
        let long_unit = "u".repeat(41);
        assert_eq!(
            request
                .post("/api/kpis")
                .json(&json!({
                    "name": "  ",
                    "unit": long_unit,
                    "cadence": "yearly",
                    "owner_ref": "not-a-urn",
                    "direction": "higher_better",
                    "target_value": 100,
                    "red_value": 50,
                    "objective_pid": Uuid::new_v4()
                }))
                .await
                .status_code(),
            422
        );
        let kpi: Value = request
            .post("/api/kpis")
            .json(&json!({
                "name": "Wave10 Amber KPI",
                "direction": "higher_better",
                "target_value": 100,
                "red_value": 50
            }))
            .await
            .json();
        let kpi_pid = kpi["pid"].as_str().unwrap();
        assert_eq!(
            request
                .put(&format!("/api/kpis/{kpi_pid}"))
                .json(&json!({
                    "name": "Wave10 Amber KPI",
                    "target_value": 100,
                    "red_value": 50,
                    "objective_pid": Uuid::new_v4()
                }))
                .await
                .status_code(),
            422
        );
        request
            .post(&format!("/api/kpis/{kpi_pid}/readings"))
            .json(&json!({ "value": 75, "recorded_on": "2026-06-01" }))
            .await
            .assert_status_ok();
        request.get("/api/kpis").await.assert_status_ok();

        // 6. Cost risk: invalid 3-letter currency (L155-158), empty cost impact (L149), closed & no_budget_in_currency
        //    skip reasons (L283, L287), joint-risk NoLines (L638) & NothingScheduled (L646-648).
        assert_eq!(
            request
                .put(&format!("/api/plans/{plan_a}/risks/{risk_pid}/cost-impact"))
                .json(&json!({ "cost_impact_minor": 5000, "cost_currency": "NOPE", "probability_percent": 50 }))
                .await
                .status_code(),
            422
        );
        request
            .put(&format!("/api/plans/{plan_a}/risks/{risk_pid}/cost-impact"))
            .json(&json!({}))
            .await
            .assert_status_ok();
        request
            .put(&format!("/api/plans/{plan_a}/risks/{risk_pid}/cost-impact"))
            .json(&json!({ "cost_impact_minor": 5000, "cost_currency": "JPY", "probability_percent": 50 }))
            .await
            .assert_status_ok();
        let closed_risk: Value = request
            .post(&format!("/api/plans/{plan_a}/risks"))
            .json(&json!({ "title": "Wave10 Closed Risk", "probability": 2, "impact": 2 }))
            .await
            .json();
        let closed_pid = closed_risk["pid"].as_str().unwrap();
        request
            .put(&format!("/api/plans/{plan_a}/risks/{closed_pid}/cost-impact"))
            .json(&json!({ "cost_impact_minor": 5000, "cost_currency": "GBP", "probability_percent": 50 }))
            .await
            .assert_status_ok();
        sqlx::query("UPDATE risks SET status = 'closed' WHERE pid = $1")
            .bind(closed_pid.parse::<Uuid>().unwrap())
            .execute(db::pool(&ctx))
            .await
            .unwrap();
        request
            .get(&format!("/api/plans/{plan_a}/cost-risk"))
            .await
            .assert_status_ok();
        // Joint risk: JPY has no budget lines (NoLines, L638); GBP has budget line but no scheduled tasks (NothingScheduled, L646-648).
        assert_eq!(
            request
                .get(&format!("/api/plans/{plan_a}/joint-risk?currency=JPY"))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .get(&format!("/api/plans/{plan_a}/joint-risk?currency=GBP"))
                .await
                .status_code(),
            422
        );

        // 7. Public roadmaps: >ORGANIZATIONS_MAX (L432-435) and clearing a translation removes lang (L837).
        let prod_plan = create_plan(&request, "Product", "Wave10 Product Roadmap Plan").await;
        request
            .put(&format!("/api/plans/{prod_plan}/roadmap"))
            .json(&json!({ "title": "Wave10 Roadmap", "vision": "Clear", "enabled": false }))
            .await
            .assert_status_ok();
        let too_many_orgs: Vec<Uuid> = (0..51).map(|_| Uuid::new_v4()).collect();
        assert_eq!(
            request
                .post(&format!("/api/plans/{prod_plan}/roadmap/items"))
                .json(&json!({
                    "title": "Org limit item",
                    "placement": "now",
                    "organization_pids": too_many_orgs
                }))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .put(&format!("/api/plans/{prod_plan}/roadmap/translations/cy"))
                .json(&json!({ "bogus_field": "x" }))
                .await
                .status_code(),
            422
        );
        request
            .put(&format!("/api/plans/{prod_plan}/roadmap/translations/cy"))
            .json(&json!({ "title": "Teitl" }))
            .await
            .assert_status_ok();
        request
            .put(&format!("/api/plans/{prod_plan}/roadmap/translations/cy"))
            .json(&json!({ "title": "" }))
            .await
            .assert_status_ok();

        // 8. Task relations: wrong-plan 404s (L256, L334, L397) + soft-deleted target task skipped (L353).
        let t1: Value = request
            .post(&format!("/api/plans/{plan_a}/tasks"))
            .json(&json!({ "title": "Rel T1" }))
            .await
            .json();
        let t2: Value = request
            .post(&format!("/api/plans/{plan_a}/tasks"))
            .json(&json!({ "title": "Rel T2" }))
            .await
            .json();
        let t1_pid = t1["pid"].as_str().unwrap();
        let t2_pid = t2["pid"].as_str().unwrap();
        assert_eq!(
            request
                .post(&format!("/api/plans/{plan_b_pid}/tasks/{t1_pid}/relations"))
                .json(&json!({ "kind": "related", "to_task_pid": t2_pid }))
                .await
                .status_code(),
            404
        );
        assert_eq!(
            request
                .get(&format!("/api/plans/{plan_b_pid}/tasks/{t1_pid}/relations"))
                .await
                .status_code(),
            404
        );
        let rel: Value = request
            .post(&format!("/api/plans/{plan_a}/tasks/{t1_pid}/relations"))
            .json(&json!({ "kind": "related", "to_task_pid": t2_pid }))
            .await
            .json();
        let rel_pid = rel["pid"].as_str().unwrap();
        assert_eq!(
            request
                .delete(&format!(
                    "/api/plans/{plan_b_pid}/tasks/{t1_pid}/relations/{rel_pid}"
                ))
                .await
                .status_code(),
            404
        );
        // Soft-delete t2, then list t1's relations (hits L353).
        sqlx::query("UPDATE tasks SET deleted_at = NOW() WHERE pid = $1")
            .bind(t2_pid.parse::<Uuid>().unwrap())
            .execute(db::pool(&ctx))
            .await
            .unwrap();
        request
            .get(&format!("/api/plans/{plan_a}/tasks/{t1_pid}/relations"))
            .await
            .assert_status_ok();
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL)"]
async fn wave11_critical_chain_export_digest_categories_oversight_insights_and_batch() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        // 1. Critical chain cycle 422 (critical_chain.rs L29-37, L56).
        let cp = create_plan(&request, "Project", "Wave11 Cycle CC").await;
        let ta: Value = request
            .post(&format!("/api/plans/{cp}/tasks"))
            .json(&json!({ "title": "CC A", "start_date": "2026-06-01", "duration_days": 3 }))
            .await
            .json();
        let tb: Value = request
            .post(&format!("/api/plans/{cp}/tasks"))
            .json(&json!({ "title": "CC B", "start_date": "2026-06-01", "duration_days": 3 }))
            .await
            .json();
        let ta_u: Uuid = ta["pid"].as_str().unwrap().parse().unwrap();
        let tb_u: Uuid = tb["pid"].as_str().unwrap().parse().unwrap();
        for (pred, succ) in [(ta_u, tb_u), (tb_u, ta_u)] {
            sqlx::query(
                "INSERT INTO task_relations (pid, from_task_pid, to_task_pid, kind, deleted_at)
                 VALUES ($1, $2, $3, 'precedes', NULL)",
            )
            .bind(Uuid::new_v4())
            .bind(pred)
            .bind(succ)
            .execute(db::pool(&ctx))
            .await
            .unwrap();
        }
        assert_eq!(
            request
                .get(&format!("/api/plans/{cp}/critical-chain"))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .get(&format!("/api/plans/{cp}/critical-chain-buffers"))
                .await
                .status_code(),
            422
        );

        // 2. Exceptions digest: amber cost tolerance (L42) + escalation-only plan name lookup (L97-104).
        let amber_p = create_plan(&request, "Project", "Wave11 Amber Tolerance").await;
        let bl: Value = request
            .post(&format!("/api/plans/{amber_p}/budget-lines"))
            .json(&json!({
                "category": "capex",
                "description": "Amber budget",
                "currency": "GBP",
                "planned_minor": 10000
            }))
            .await
            .json();
        let bl_pid = bl["pid"].as_str().unwrap();
        request
            .post(&format!("/api/plans/{amber_p}/budget-lines/{bl_pid}/actual"))
            .json(&json!({ "amount_minor": 16000 }))
            .await
            .assert_status_ok();
        request
            .put(&format!("/api/plans/{amber_p}/tolerances/cost"))
            .json(&json!({ "limit": 10000, "amber_from_percent": 50 }))
            .await
            .assert_status_ok();
        let esc_only = create_plan(&request, "Project", "Wave11 Escalation Only").await;
        request
            .post(&format!("/api/plans/{esc_only}/escalations"))
            .json(&json!({ "title": "Need decision", "reason_kind": "decision" }))
            .await
            .assert_status_ok();
        request.get("/api/exceptions/digest").await.assert_status_ok();

        // 3. MSPDI export: precedes relation exported as Fs (L220) + >MAX_TASKS 413 (L126-136).
        let exp_p = create_plan(&request, "Project", "Wave11 MSPDI Export").await;
        let et1: Value = request
            .post(&format!("/api/plans/{exp_p}/tasks"))
            .json(&json!({ "title": "Exp 1", "start_date": "2026-06-01", "duration_days": 2 }))
            .await
            .json();
        let et2: Value = request
            .post(&format!("/api/plans/{exp_p}/tasks"))
            .json(&json!({ "title": "Exp 2", "start_date": "2026-06-05", "duration_days": 2 }))
            .await
            .json();
        request
            .post(&format!(
                "/api/plans/{exp_p}/tasks/{}/relations",
                et1["pid"].as_str().unwrap()
            ))
            .json(&json!({ "kind": "precedes", "to_task_pid": et2["pid"].as_str().unwrap() }))
            .await
            .assert_status_ok();
        request
            .get(&format!("/api/plans/{exp_p}/export/mspdi"))
            .await
            .assert_status_ok();
        let huge_p = create_plan(&request, "Project", "Wave11 Huge MSPDI").await;
        sqlx::query(
            "INSERT INTO tasks (pid, plan_pid, title, status)
             SELECT gen_random_uuid(), $1, 'T' || g, 'todo'
             FROM generate_series(1, 5001) AS g",
        )
        .bind(huge_p.parse::<Uuid>().unwrap())
        .execute(db::pool(&ctx))
        .await
        .unwrap();
        assert_eq!(
            request
                .get(&format!("/api/plans/{huge_p}/export/mspdi"))
                .await
                .status_code(),
            413
        );
        // Clean up the 5001 synthetic tasks so subsequent queries stay fast.
        sqlx::query("DELETE FROM tasks WHERE plan_pid = $1")
            .bind(huge_p.parse::<Uuid>().unwrap())
            .execute(db::pool(&ctx))
            .await
            .unwrap();

        // 4. Roadmap categories: duplicate create 409 (L78), invalid update 422 (L162), duplicate update 409 (L174).
        let cat1: Value = request
            .post("/api/roadmap-categories")
            .json(&json!({ "name": "Wave11 Cat A" }))
            .await
            .json();
        let _ = cat1["pid"].as_str().unwrap();
        assert_eq!(
            request
                .post("/api/roadmap-categories")
                .json(&json!({ "name": "Wave11 Cat A" }))
                .await
                .status_code(),
            409
        );
        let cat2: Value = request
            .post("/api/roadmap-categories")
            .json(&json!({ "name": "Wave11 Cat B" }))
            .await
            .json();
        let cat2_pid = cat2["pid"].as_str().unwrap();
        assert_eq!(
            request
                .put(&format!("/api/roadmap-categories/{cat2_pid}"))
                .json(&json!({ "name": "   " }))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .put(&format!("/api/roadmap-categories/{cat2_pid}"))
                .json(&json!({ "name": "Wave11 Cat A" }))
                .await
                .status_code(),
            409
        );

        // 5. Insights & oversight: cross-plan dependency + late-stage plan without security risk + flex target_date.
        let p_late: Value = request
            .post("/api/plans?force=true")
            .json(&json!({
                "kind": "Project",
                "name": "Wave11 Late Stage Plan",
                "target_date": "2026-09"
            }))
            .await
            .json();
        let p_late_pid = p_late["pid"].as_str().unwrap();
        sqlx::query("UPDATE plans SET stage = 'g3_delivery' WHERE pid = $1")
            .bind(p_late_pid.parse::<Uuid>().unwrap())
            .execute(db::pool(&ctx))
            .await
            .unwrap();
        request
            .post("/api/dependencies")
            .json(&json!({
                "predecessor_pid": p_late_pid,
                "successor_pid": exp_p,
                "kind": "fs"
            }))
            .await
            .assert_status_ok();
        request.get("/api/executive/health").await.assert_status_ok();
        request
            .get("/api/technology/dependency-risk")
            .await
            .assert_status_ok();
        request.get("/api/security/register").await.assert_status_ok();
        request.get("/api/board/pack").await.assert_status_ok();

        // 6. MSPDI batch: custom fields (bool, date, text) + SF link + skipped link to missing task (mspdi_batch.rs L90, L135-137, L246, L330-334, L359).
        for (key, label, kind) in [
            ("w11_flag", "W11 Flag", "bool"),
            ("w11_date", "W11 Date", "date"),
            ("w11_note", "W11 Note", "text"),
        ] {
            request
                .post("/api/custom-fields")
                .json(&json!({
                    "applies_to": "task",
                    "key": key,
                    "label": label,
                    "type": kind
                }))
                .await
                .assert_status_ok();
        }
        let batch_xml = r#"<Project xmlns="http://schemas.microsoft.com/project">
  <Name>Wave11 Batch</Name>
  <MinutesPerDay>480</MinutesPerDay>
  <ExtendedAttributes>
    <ExtendedAttribute><FieldID>188743731</FieldID><FieldName>Text1</FieldName><Alias>W11 Flag</Alias></ExtendedAttribute>
    <ExtendedAttribute><FieldID>188743734</FieldID><FieldName>Text2</FieldName><Alias>W11 Date</Alias></ExtendedAttribute>
    <ExtendedAttribute><FieldID>188743737</FieldID><FieldName>Text3</FieldName><Alias>W11 Note</Alias></ExtendedAttribute>
  </ExtendedAttributes>
  <Tasks>
    <Task><UID>0</UID><ID>0</ID><Name>Root</Name><Summary>1</Summary></Task>
    <Task><UID>1</UID><ID>1</ID><Name>First Task</Name><Duration>PT16H0M0S</Duration><Start>2026-06-01T08:00:00</Start>
      <ExtendedAttribute><FieldID>188743731</FieldID><Value>true</Value></ExtendedAttribute>
      <ExtendedAttribute><FieldID>188743734</FieldID><Value>2026-06-15T00:00:00</Value></ExtendedAttribute>
      <ExtendedAttribute><FieldID>188743737</FieldID><Value>hello</Value></ExtendedAttribute>
    </Task>
    <Task><UID>2</UID><ID>2</ID><Name>Second Task</Name><Duration>PT16H0M0S</Duration><Start>2026-06-03T08:00:00</Start>
      <PredecessorLink><PredecessorUID>1</PredecessorUID><Type>2</Type></PredecessorLink>
    </Task>
  </Tasks>
</Project>"#;
        let batch_p = create_plan(&request, "Project", "Wave11 Batch Target").await;
        request
            .post("/api/import/mspdi-batch?dry_run=false")
            .json(&json!({
                "projects": [{ "plan_pid": batch_p, "xml": batch_xml }],
                "field_map": {
                    "W11 Flag": "w11_flag",
                    "W11 Date": "w11_date",
                    "W11 Note": "w11_note"
                }
            }))
            .await
            .assert_status_ok();

        // 7. Tolerances cycle, unscheduled, no budget baseline, and amber/unmeasured board sort (tolerances.rs L65-67, L71, L88, L112, L125-127, L552, L554).
        request
            .put(&format!("/api/plans/{cp}/tolerances/time"))
            .json(&json!({ "limit": 10, "amber_from_percent": 70 }))
            .await
            .assert_status_ok();
        request
            .get(&format!("/api/plans/{cp}/tolerances"))
            .await
            .assert_status_ok();
        let unsched_p = create_plan(&request, "Project", "Wave12 Unscheduled Tol").await;
        request
            .put(&format!("/api/plans/{unsched_p}/tolerances/time"))
            .json(&json!({ "limit": 10, "amber_from_percent": 70 }))
            .await
            .assert_status_ok();
        request
            .put(&format!("/api/plans/{unsched_p}/tolerances/cost"))
            .json(&json!({ "limit": 10000, "amber_from_percent": 70 }))
            .await
            .assert_status_ok();
        request
            .get(&format!("/api/plans/{unsched_p}/tolerances"))
            .await
            .assert_status_ok();
        request.get("/api/tolerances").await.assert_status_ok();

        // 8. Assignments validation & empty work-profile (assignments.rs L204-206, L215, L217, L493-495).
        let at: Value = request
            .post(&format!("/api/plans/{unsched_p}/tasks"))
            .json(&json!({ "title": "Assign Edge Task", "assignee_ref": format!("person:{}", Uuid::new_v4()) }))
            .await
            .json();
        let at_pid = at["pid"].as_str().unwrap();
        assert_eq!(
            request
                .put(&format!("/api/plans/{unsched_p}/tasks/{at_pid}/assignment"))
                .json(&json!({ "duration_days": 5 }))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .put(&format!("/api/plans/{unsched_p}/tasks/{at_pid}/assignment"))
                .json(&json!({ "duration_days": -1, "units_percent": 100 }))
                .await
                .status_code(),
            422
        );
        assert_eq!(
            request
                .put(&format!("/api/plans/{unsched_p}/tasks/{at_pid}/assignment"))
                .json(&json!({ "duration_days": 5, "units_percent": -1 }))
                .await
                .status_code(),
            422
        );
        request
            .put(&format!("/api/plans/{unsched_p}/tasks/{at_pid}/assignment"))
            .json(&json!({ "duration_days": 5, "units_percent": 100 }))
            .await
            .assert_status_ok();
        assert_eq!(
            request
                .get(&format!("/api/plans/{unsched_p}/work-profile"))
                .await
                .status_code(),
            422
        );

        // 9. Onboarding duplicate open case 409 + closed case item edit 409 (onboarding.rs L252-260, L626).
        let ob_p = create_plan(&request, "Project", "Wave12 Onboarding").await;
        let ob_c: Value = request
            .post(&format!("/api/plans/{ob_p}/onboarding/cases"))
            .json(&json!({ "kind": "plan_intake", "effective_date": "2026-06-01" }))
            .await
            .json();
        let ob_pid = ob_c["pid"].as_str().unwrap();
        assert_eq!(
            request
                .post(&format!("/api/plans/{ob_p}/onboarding/cases"))
                .json(&json!({ "kind": "plan_intake", "effective_date": "2026-06-01" }))
                .await
                .status_code(),
            409
        );
        request
            .post(&format!("/api/onboarding/cases/{ob_pid}/cancel"))
            .json(&json!({ "reason": "No longer needed for this test" }))
            .await
            .assert_status_ok();
        assert_eq!(
            request
                .put(&format!(
                    "/api/onboarding/cases/{ob_pid}/items/{}",
                    Uuid::new_v4()
                ))
                .json(&json!({ "done": true }))
                .await
                .status_code(),
            409
        );

        // 10. Status updates overdue sorting across >=2 plans (status_updates.rs L558-565).
        for pname in ["Wave12 Overdue A", "Wave12 Overdue B"] {
            let sp = create_plan(&request, "Project", pname).await;
            request
                .put(&format!("/api/plans/{sp}/status-cadence"))
                .json(&json!({ "cadence_days": 1 }))
                .await
                .assert_status_ok();
            sqlx::query("UPDATE plan_status_cadences SET set_on = '2020-01-01' WHERE plan_pid = $1")
                .bind(sp.parse::<Uuid>().unwrap())
                .execute(db::pool(&ctx))
                .await
                .unwrap();
        }
        request.get("/api/status-updates/due").await.assert_status_ok();
        let _ = request
            .post("/api/director-packs")
            .json(&json!({
                "period": "2026-06",
                "audience": "board",
                "cut_off": "2026-06-30T23:59:59Z"
            }))
            .await;

        // 11. Cost rates neither/both person_ref & role 422 (cost_rates.rs L175), strategy idea vote overflow (strategy.rs L142).
        assert_eq!(
            request
                .post("/api/cost-rate-tables")
                .json(&json!({
                    "name": "Wave12 Table",
                    "person_ref": format!("person:{}", Uuid::new_v4()),
                    "role": "engineer",
                    "currency": "GBP"
                }))
                .await
                .status_code(),
            422
        );
        let idea: Value = request
            .post("/api/ideas")
            .json(&json!({ "title": "Wave12 Max Votes Idea", "description": "Edge" }))
            .await
            .json();
        let idea_pid = idea["pid"].as_str().unwrap();
        sqlx::query("UPDATE ideas SET votes = 2147483647 WHERE pid = $1")
            .bind(idea_pid.parse::<Uuid>().unwrap())
            .execute(db::pool(&ctx))
            .await
            .unwrap();
        assert_eq!(
            request
                .post(&format!("/api/ideas/{idea_pid}/vote"))
                .await
                .status_code(),
            422
        );
    })
    .await;
}
