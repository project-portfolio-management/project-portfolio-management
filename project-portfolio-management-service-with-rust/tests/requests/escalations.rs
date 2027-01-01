//! Escalations: raised at a level of the governance escalation path, acknowledged, taken up a level, resolved or
//! withdrawn, with an append-only history; and the link from a red tolerance to an escalation.
//!
//! `#[ignore]`d: needs PostgreSQL; run with `cargo test -- --ignored`.

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use serde_json::{Value, json};
use serial_test::serial;

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_project_escalates_along_its_governance_path_and_the_history_is_kept() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let make_plan = |name: &'static str, parent: Option<String>| {
            let request = &request;
            async move {
                let mut body = json!({ "kind": "Project", "name": name });
                if let Some(p) = parent {
                    body["parent_ref"] = json!(p);
                }
                let plan: Value = request.post("/api/plans?force=true").json(&body).await.json();
                plan["pid"].as_str().expect("pid").to_string()
            }
        };
        let programme = make_plan("Esc programme", None).await;
        let project = make_plan("Esc project", Some(programme.clone())).await;
        let url = format!("/api/plans/{project}/escalations");

        // With no governance framework, any level 1 to 9 is allowed and nothing is filled in.
        let free: Value = request.post(&url).json(&json!({ "title": "Early warning", "level": 5 })).await.json();
        assert_eq!((free["level"].as_i64(), free["escalated_to"].is_null()), (Some(5), true));
        assert_eq!(request.post(&url).json(&json!({ "title": "x", "level": 10 })).await.status_code(), 422);
        request.post(&format!("{url}/{}/withdraw", free["pid"].as_str().expect("pid"))).json(&json!({})).await.assert_status_ok();

        // The programme's governance framework declares the path; the project inherits it.
        let framework: Value = request
            .post("/api/governance-frameworks")
            .json(&json!({
                "name": "Escalation path",
                "escalation_path": [
                    { "level": 1, "body": "Programme manager", "trigger": "Red for a week" },
                    { "level": 2, "body": "Sponsor", "trigger": "Blocked for two weeks" },
                    { "level": 4, "body": "Board", "trigger": "Needs funding" }
                ]
            }))
            .await
            .json();
        request
            .put(&format!("/api/plans/{programme}/governance-framework"))
            .json(&json!({ "framework_pid": framework["pid"] }))
            .await
            .assert_status_ok();

        // The level defaults to the first, its body is filled in, and a level off the path is refused.
        let raised: Value = request
            .post(&url)
            .json(&json!({ "title": "Cost is beyond tolerance", "reason_kind": "tolerance", "tolerance_dimension": "cost", "respond_by": "2099-01-01" }))
            .await
            .json();
        let e = raised["pid"].as_str().expect("pid").to_string();
        assert_eq!((raised["level"].as_i64(), raised["escalated_to"].as_str(), raised["status"].as_str()), (Some(1), Some("Programme manager"), Some("open")));
        assert_eq!(request.post(&url).json(&json!({ "title": "x", "level": 3 })).await.status_code(), 422, "level 3 is not on the path");
        for (body, why) in [
            (json!({ "title": "" }), "a blank title"),
            (json!({ "title": "x", "reason_kind": "mood" }), "an unknown reason"),
            (json!({ "title": "x", "reason_kind": "risk", "tolerance_dimension": "cost" }), "a dimension on a risk escalation"),
            (json!({ "title": "x", "owner_ref": "nobody" }), "a bad owner"),
            (json!({ "title": "x", "respond_by": "2001-01-01" }), "a past date"),
        ] {
            assert_eq!(request.post(&url).json(&body).await.status_code(), 422, "{why}");
        }

        // Acknowledge once; again is a conflict. Taking it up needs a reason and skips the level the path lacks.
        request.post(&format!("{url}/{e}/acknowledge")).json(&json!({ "note": "Seen" })).await.assert_status_ok();
        assert_eq!(request.post(&format!("{url}/{e}/acknowledge")).json(&json!({})).await.status_code(), 409);
        assert_eq!(request.post(&format!("{url}/{e}/raise-level")).json(&json!({ "note": "short" })).await.status_code(), 422, "a reason is required");
        let up: Value = request.post(&format!("{url}/{e}/raise-level")).json(&json!({ "note": "No answer in a week" })).await.json();
        assert_eq!((up["level"].as_i64(), up["escalated_to"].as_str(), up["status"].as_str()), (Some(2), Some("Sponsor"), Some("open")), "back to open at the new level");
        let up: Value = request.post(&format!("{url}/{e}/raise-level")).json(&json!({ "note": "Needs a funding decision" })).await.json();
        assert_eq!((up["level"].as_i64(), up["escalated_to"].as_str()), (Some(4), Some("Board")), "level 3 does not exist");
        assert_eq!(request.post(&format!("{url}/{e}/raise-level")).json(&json!({ "note": "Nowhere further to go" })).await.status_code(), 409, "the top");

        // Resolve with an outcome and a written response; after that nothing moves.
        assert_eq!(request.post(&format!("{url}/{e}/resolve")).json(&json!({ "outcome": "maybe", "response": "A long enough answer" })).await.status_code(), 422);
        assert_eq!(request.post(&format!("{url}/{e}/resolve")).json(&json!({ "outcome": "decided", "response": "short" })).await.status_code(), 422);
        let done: Value = request
            .post(&format!("{url}/{e}/resolve"))
            .json(&json!({ "outcome": "decided", "response": "Funding approved from contingency" }))
            .await
            .json();
        assert_eq!((done["status"].as_str(), done["outcome"].as_str()), (Some("resolved"), Some("decided")));
        for action in ["acknowledge", "raise-level", "resolve", "withdraw"] {
            assert_eq!(request.post(&format!("{url}/{e}/{action}")).json(&json!({ "note": "a note long enough", "outcome": "decided", "response": "a response long enough" })).await.status_code(), 409, "{action}");
        }

        // The history is the whole story, in order.
        let one: Value = request.get(&format!("{url}/{e}")).await.json();
        let events: Vec<&str> = one["events"].as_array().expect("events").iter().filter_map(|x| x["event"].as_str()).collect();
        assert_eq!(events, ["raised", "acknowledged", "level_raised", "level_raised", "resolved"]);
        assert_eq!(one["events"][3]["level"], 4);

        // Lists and the register.
        let live: Value = request.get(&format!("{url}?status=live")).await.json();
        assert_eq!(live["escalations"].as_array().map(Vec::len), Some(0));
        let all: Value = request.get(&url).await.json();
        assert_eq!(all["escalations"].as_array().map(Vec::len), Some(2), "the withdrawn early warning and the resolved one");
        assert_eq!(request.get(&format!("{url}?status=nonsense")).await.status_code(), 422);
        let register: Value = request.get("/api/escalations?status=resolved").await.json();
        assert!(register["escalations"].as_array().expect("list").iter().any(|x| x["pid"] == e.as_str() && x["plan_name"] == "Esc project"));
        assert_eq!(request.get(&format!("{url}/00000000-0000-4000-8000-000000000000")).await.status_code(), 404);
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_red_tolerance_with_no_escalation_is_flagged_until_someone_escalates_it() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let plan: Value = request.post("/api/plans?force=true").json(&json!({ "kind": "Project", "name": "Needs escalating" })).await.json();
        let p = plan["pid"].as_str().expect("pid").to_string();
        request.post(&format!("/api/plans/{p}/risks")).json(&json!({ "title": "Vendor", "probability": 5, "impact": 5 })).await.assert_status_ok();
        let tolerance = |picture: &Value| picture["dimensions"].as_array().expect("dims").iter().find(|d| d["dimension"] == "risk").cloned().expect("risk");
        let set: Value = request.put(&format!("/api/plans/{p}/tolerances/risk")).json(&json!({ "limit": 10 })).await.json();
        let risk = tolerance(&set);
        assert_eq!((risk["status"].as_str(), risk["escalation_needed"].as_bool(), risk["open_escalations"].as_i64()), (Some("red"), Some(true), Some(0)));
        assert_eq!(set["escalation_needed"], true);

        let raised: Value = request
            .post(&format!("/api/plans/{p}/escalations"))
            .json(&json!({ "title": "Vendor risk is beyond tolerance", "reason_kind": "tolerance", "tolerance_dimension": "risk" }))
            .await
            .json();
        let after: Value = request.get(&format!("/api/plans/{p}/tolerances")).await.json();
        let risk = tolerance(&after);
        assert_eq!((risk["escalation_needed"].as_bool(), risk["open_escalations"].as_i64()), (Some(false), Some(1)));
        assert_eq!(after["escalation_needed"], false);

        // Once the escalation is answered, a still-red dimension needs a new one.
        request
            .post(&format!("/api/plans/{p}/escalations/{}/resolve", raised["pid"].as_str().expect("pid")))
            .json(&json!({ "outcome": "guidance_given", "response": "Mitigate it first, then report back" }))
            .await
            .assert_status_ok();
        let again: Value = request.get(&format!("/api/plans/{p}/tolerances")).await.json();
        assert_eq!(tolerance(&again)["escalation_needed"], true);
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn escalating_the_red_tolerances_raises_one_each_and_only_once() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let plan: Value = request
            .post("/api/plans?force=true")
            .json(&json!({ "kind": "Project", "name": "Escalate in one go" }))
            .await
            .json();
        let p = plan["pid"].as_str().expect("pid").to_string();
        request
            .post(&format!("/api/plans/{p}/risks"))
            .json(&json!({ "title": "Vendor", "probability": 5, "impact": 5 }))
            .await
            .assert_status_ok();
        request
            .put(&format!("/api/plans/{p}/tolerances/risk"))
            .json(&json!({ "limit": 10 }))
            .await
            .assert_status_ok();

        let first: Value = request
            .post(&format!("/api/plans/{p}/tolerances/escalate"))
            .await
            .json();
        let raised = first["raised"].as_array().expect("raised");
        assert_eq!(raised.len(), 1);
        assert_eq!(
            (
                raised[0]["reason_kind"].as_str(),
                raised[0]["tolerance_dimension"].as_str(),
                raised[0]["status"].as_str()
            ),
            (Some("tolerance"), Some("risk"), Some("open"))
        );
        assert_eq!(first["tolerances"]["escalation_needed"], false);

        let second: Value = request
            .post(&format!("/api/plans/{p}/tolerances/escalate"))
            .await
            .json();
        assert!(
            second["raised"].as_array().expect("raised").is_empty(),
            "asking twice raises nothing new"
        );

        let listed: Value = request
            .get(&format!("/api/plans/{p}/escalations"))
            .await
            .json();
        assert_eq!(listed["escalations"].as_array().map(Vec::len), Some(1));
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn the_scheduled_task_escalates_a_red_tolerance_once_and_waits_after_it_is_answered() {
    use project_portfolio_management::controllers::tolerances::raise_all_needed;
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let plan: Value = request
            .post("/api/plans?force=true")
            .json(&json!({ "kind": "Project", "name": "Escalated by the task" }))
            .await
            .json();
        let p = plan["pid"].as_str().expect("pid").to_string();
        request
            .post(&format!("/api/plans/{p}/risks"))
            .json(&json!({ "title": "Vendor", "probability": 5, "impact": 5 }))
            .await
            .assert_status_ok();
        request
            .put(&format!("/api/plans/{p}/tolerances/risk"))
            .json(&json!({ "limit": 10 }))
            .await
            .assert_status_ok();
        let count = |request: &axum_test::TestServer| {
            let url = format!("/api/plans/{p}/escalations");
            let request = request.get(&url);
            async move {
                let v: Value = request.await.json();
                v["escalations"].as_array().cloned().unwrap_or_default()
            }
        };

        assert!(raise_all_needed(&ctx, 7).await.expect("run") >= 1);
        let first = count(&request).await;
        assert_eq!(first.len(), 1);
        assert_eq!(
            (first[0]["reason_kind"].as_str(), first[0]["tolerance_dimension"].as_str(), first[0]["raised_by"].as_str()),
            (Some("tolerance"), Some("risk"), Some("system:tolerance-escalations"))
        );
        raise_all_needed(&ctx, 7).await.expect("run");
        assert_eq!(count(&request).await.len(), 1, "an open one is not raised again");

        // Answered, but raised today: the task waits.
        request
            .post(&format!("/api/plans/{p}/escalations/{}/resolve", first[0]["pid"].as_str().expect("pid")))
            .json(&json!({ "outcome": "guidance_given", "response": "Mitigate it first, then report back" }))
            .await
            .assert_status_ok();
        raise_all_needed(&ctx, 7).await.expect("run");
        assert_eq!(count(&request).await.len(), 1, "a recent one holds it back");

        // Raised ten days ago and still red: it is raised again.
        sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
                "UPDATE escalations SET raised_on = raised_on - 10 WHERE plan_pid = '{p}'"
            ))).execute(project_portfolio_management::db::pool(&ctx))
            .await
            .expect("backdate");
        raise_all_needed(&ctx, 7).await.expect("run");
        assert_eq!(count(&request).await.len(), 2);
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn the_person_an_escalation_names_is_told_in_their_inbox() {
    use project_portfolio_management::models::_entities::notifications;
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let plan: Value = request
            .post("/api/plans?force=true")
            .json(&json!({ "kind": "Project", "name": "Tell them" }))
            .await
            .json();
        let p = plan["pid"].as_str().expect("pid").to_string();
        let who = "person:3f2b1c9e-0000-4000-8000-000000000001";
        let told = || async {
            sqlx::query_as::<_, notifications::Model>(
                "SELECT * FROM notifications WHERE recipient_ref = $1 AND kind = $2",
            )
            .bind(who)
            .bind("escalation")
            .fetch_all(project_portfolio_management::db::pool(&ctx))
            .await
            .expect("notifications")
        };
        let raised: Value = request
            .post(&format!("/api/plans/{p}/escalations"))
            .json(&json!({ "title": "Vendor slipping", "owner_ref": who }))
            .await
            .json();
        let first = told().await;
        assert_eq!(first.len(), 1);
        assert!(
            first[0].message.contains("Vendor slipping")
                && first[0].message.contains("raised with you")
        );
        assert_eq!(first[0].subject_pid.to_string(), p);

        request
            .post(&format!(
                "/api/plans/{p}/escalations/{}/acknowledge",
                raised["pid"].as_str().expect("pid")
            ))
            .json(&json!({}))
            .await
            .assert_status_ok();
        assert_eq!(told().await.len(), 2, "the named person hears of each step");
    })
    .await;
}

/// OF-3b: an escalation that names a risk keeps the risk as it stood at each level, so that what was softened on the way
/// up can be seen.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn an_escalation_keeps_its_risk_as_it_stood_at_each_level() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let made = async |url: String, body: Value| -> Value {
            let answer = request.post(&url).json(&body).await;
            answer.assert_status_ok();
            answer.json()
        };
        let plan = async |name: &str| made("/api/plans?force=true".into(), json!({ "kind": "Project", "name": name })).await["pid"].as_str().unwrap().to_string();
        let (here, elsewhere) = (plan("Names a risk").await, plan("Another plan").await);
        let risk = async |plan: &str| {
            made(
                format!("/api/plans/{plan}/risks"),
                json!({ "title": "The supplier may fail", "description": "Two late accounts", "mitigation": "None yet", "probability": 5, "impact": 5 }),
            )
            .await["pid"]
                .clone()
        };
        let (mine, theirs) = (risk(&here).await, risk(&elsewhere).await);
        let url = format!("/api/plans/{here}/escalations");
        let refused = request.post(&url).json(&json!({ "title": "x", "risk_pid": theirs })).await;
        assert_eq!(refused.status_code(), 422, "a risk of another plan");

        let raised = made(url.clone(), json!({ "title": "Supplier", "reason_kind": "risk", "risk_pid": mine })).await;
        assert_eq!(raised["risk_pid"], mine);
        let one = format!("{url}/{}", raised["pid"].as_str().unwrap());
        let risk_url = format!("/api/plans/{here}/risks/{}", mine.as_str().unwrap());
        request
            .put(&risk_url)
            .json(&json!({ "mitigation": "Under control", "probability": 2, "impact": 2 }))
            .await
            .assert_status_ok();
        made(format!("{one}/acknowledge"), json!({})).await;
        made(format!("{one}/raise-level"), json!({ "note": "No answer in a week" })).await;
        // No route deletes a risk today.
        sqlx::query("UPDATE risks SET deleted_at = now() WHERE pid = $1::uuid")
            .bind(mine.as_str())
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .unwrap();
        made(format!("{one}/raise-level"), json!({ "note": "Still no answer at all" })).await;

        let events = request.get(&one).await.json::<Value>()["events"].clone();
        let at = |i: usize| (events[i]["event"].clone(), events[i]["risk"].clone());
        let as_first = json!({
            "title": "The supplier may fail", "description": "Two late accounts", "mitigation": "None yet",
            "status": "open", "probability": 5, "impact": 5
        });
        let mut softened = as_first.clone();
        softened["mitigation"] = json!("Under control");
        softened["probability"] = json!(2);
        softened["impact"] = json!(2);
        assert_eq!(at(0), (json!("raised"), as_first));
        assert_eq!(at(1), (json!("acknowledged"), Value::Null));
        assert_eq!(at(2), (json!("level_raised"), softened));
        assert_eq!(at(3), (json!("level_raised"), Value::Null), "the risk was deleted by then");

        // With the module off the risk is neither shown nor named; what was kept comes back with it.
        let modules = async |body: Value| {
            request.put(&format!("/api/plans/{here}/modules")).json(&body).await.assert_status_ok();
        };
        modules(json!({ "modules": ["tasks"] })).await;
        let hidden: Value = request.get(&one).await.json();
        assert!(hidden["events"].as_array().unwrap().iter().all(|e| e["risk"].is_null()), "{hidden}");
        assert_eq!(hidden["omitted"], json!([{ "name": "risk", "reason": "module_disabled" }]));
        let refused = request.post(&url).json(&json!({ "title": "x", "risk_pid": mine })).await;
        assert_eq!(refused.status_code(), 422);
        modules(json!({ "reset": true })).await;
        let back: Value = request.get(&one).await.json();
        assert_eq!((&back["events"], &back["omitted"]), (&events, &Value::Null));

        // One that names no risk is as before.
        let plain = made(url.clone(), json!({ "title": "No risk", "reason_kind": "risk" })).await;
        assert_eq!(plain["risk_pid"], Value::Null);
        let read: Value = request.get(&format!("{url}/{}", plain["pid"].as_str().unwrap())).await.json();
        assert_eq!(read["events"][0]["risk"], Value::Null);
    })
    .await;
}
