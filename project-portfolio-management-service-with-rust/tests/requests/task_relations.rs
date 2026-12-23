//! Task-relation request tests (LT-10): shape and duplicate refusals,
//! acyclic `blocks`, `blocks` stopping a close, `precedes` on due dates
//! (at create and at edit), `duplicates` closing the twin, and removal.
//!
//! `#[ignore]`d: needs PostgreSQL; run with `cargo test -- --ignored`.

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use serde_json::{Value, json};
use serial_test::serial;

async fn plan(request: &axum_test::TestServer) -> String {
    let created: Value = request
        .post("/api/plans")
        .json(&json!({ "kind": "Project", "name": "Apollo" }))
        .await
        .json();
    created["pid"].as_str().expect("pid").to_string()
}

async fn task(request: &axum_test::TestServer, p: &str, title: &str, due: Option<&str>) -> String {
    let mut body = json!({ "title": title });
    if let Some(d) = due {
        body["due_date"] = json!(d);
    }
    let t: Value = request
        .post(&format!("/api/plans/{p}/tasks"))
        .json(&body)
        .await
        .json();
    t["pid"].as_str().expect("task pid").to_string()
}

async fn relate(
    request: &axum_test::TestServer,
    p: &str,
    from: &str,
    kind: &str,
    to: &str,
) -> axum_test::TestResponse {
    request
        .post(&format!("/api/plans/{p}/tasks/{from}/relations"))
        .json(&json!({ "kind": kind, "to_task_pid": to }))
        .await
}

async fn mv(request: &axum_test::TestServer, p: &str, t: &str, status: &str) -> u16 {
    request
        .patch(&format!("/api/plans/{p}/tasks/{t}"))
        .json(&json!({ "status": status }))
        .await
        .status_code()
        .as_u16()
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn relations_have_the_behaviours_redmine_proved() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let p = plan(&request).await;
        let a = task(&request, &p, "A", None).await;
        let b = task(&request, &p, "B", None).await;
        let c = task(&request, &p, "C", None).await;

        // Shape: a self-relation and an unknown kind are refused; an exact
        // duplicate is a 409, and `related` is symmetric.
        assert_eq!(
            relate(&request, &p, &a, "related", &a).await.status_code(),
            422
        );
        assert_eq!(
            relate(&request, &p, &a, "nope", &b).await.status_code(),
            422
        );
        relate(&request, &p, &a, "related", &b)
            .await
            .assert_status_ok();
        assert_eq!(
            relate(&request, &p, &a, "related", &b).await.status_code(),
            409
        );
        assert_eq!(
            relate(&request, &p, &b, "related", &a).await.status_code(),
            409,
            "symmetric"
        );

        // `blocks` must stay acyclic.
        relate(&request, &p, &a, "blocks", &b)
            .await
            .assert_status_ok();
        relate(&request, &p, &b, "blocks", &c)
            .await
            .assert_status_ok();
        assert_eq!(
            relate(&request, &p, &c, "blocks", &a).await.status_code(),
            422
        );

        // `blocks` stops the blocked task finishing while the blocker is open.
        let refused = request
            .patch(&format!("/api/plans/{p}/tasks/{b}"))
            .json(&json!({ "status": "done" }))
            .await;
        assert_eq!(refused.status_code(), 422);
        assert!(
            refused.text().contains("blocks"),
            "names the relation: {}",
            refused.text()
        );
        assert_eq!(
            mv(&request, &p, &a, "done").await,
            200,
            "the blocker itself is free to finish"
        );
        assert_eq!(
            mv(&request, &p, &b, "done").await,
            200,
            "unblocked once the blocker is done"
        );

        // Removing a relation lifts it.
        let rels: Value = request
            .get(&format!("/api/plans/{p}/tasks/{c}/relations"))
            .await
            .json();
        let incoming = rels["relations"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["kind"] == "blocks")
            .expect("C is blocked by B");
        assert_eq!(incoming["direction"], "incoming");
        // B is done already, so C is movable; prove removal on a fresh pair.
        let x = task(&request, &p, "X", None).await;
        let y = task(&request, &p, "Y", None).await;
        let rel: Value = relate(&request, &p, &x, "blocks", &y).await.json();
        assert_eq!(mv(&request, &p, &y, "done").await, 422);
        request
            .delete(&format!(
                "/api/plans/{p}/tasks/{x}/relations/{}",
                rel["pid"].as_str().unwrap()
            ))
            .await
            .assert_status_ok();
        assert_eq!(mv(&request, &p, &y, "done").await, 200);

        // `precedes`: the successor must be due strictly after the predecessor.
        let pa = task(&request, &p, "PA", Some("2026-10-05")).await;
        let pb = task(&request, &p, "PB", Some("2026-10-05")).await;
        assert_eq!(
            relate(&request, &p, &pa, "precedes", &pb)
                .await
                .status_code(),
            422,
            "same day"
        );
        let pc = task(&request, &p, "PC", Some("2026-10-06")).await;
        relate(&request, &p, &pa, "precedes", &pc)
            .await
            .assert_status_ok();
        let edit = |t: String, due: &'static str| {
            let (request, p) = (&request, p.clone());
            async move {
                request
                    .put(&format!("/api/plans/{p}/tasks/{t}"))
                    .json(&json!({ "title": "x", "due_date": due }))
                    .await
                    .status_code()
                    .as_u16()
            }
        };
        assert_eq!(
            edit(pc.clone(), "2026-10-04").await,
            422,
            "successor moved before predecessor"
        );
        assert_eq!(
            edit(pa.clone(), "2026-10-07").await,
            422,
            "predecessor moved after successor"
        );
        assert_eq!(
            edit(pa.clone(), "2026-10-03").await,
            200,
            "earlier predecessor is fine"
        );

        // `duplicates`: closing the primary closes the duplicate.
        let primary = task(&request, &p, "Primary", None).await;
        let dup = task(&request, &p, "Dup", None).await;
        relate(&request, &p, &dup, "duplicates", &primary)
            .await
            .assert_status_ok();
        assert_eq!(mv(&request, &p, &primary, "done").await, 200);
        let list: Value = request.get(&format!("/api/plans/{p}/tasks")).await.json();
        let dup_row = list["tasks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["pid"] == dup)
            .expect("dup");
        assert_eq!(dup_row["status"], "done");
        assert!(dup_row["done_at"].is_string(), "closed, with a done_at");
        let tr: Value = request
            .get(&format!("/api/plans/{p}/tasks/{dup}/transitions"))
            .await
            .json();
        assert!(
            format!("{tr}").contains("done"),
            "a transition row records the close: {tr}"
        );
    })
    .await;
}

/// AU-173: `precedes` and dependencies order one schedule, so a loop through both is refused from either side.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_loop_through_a_dependency_and_a_relation_is_refused() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let p = plan(&request).await;
        let a = task(&request, &p, "A", None).await;
        let b = task(&request, &p, "B", None).await;
        let depend = |from: &str, to: &str| {
            let body = json!({ "predecessor_pid": from, "successor_pid": to });
            let request = &request;
            async move { request.post("/api/dependencies").json(&body).await }
        };
        depend(&b, &a).await.assert_status_ok();
        let refused = relate(&request, &p, &a, "precedes", &b).await;
        assert_eq!(refused.status_code(), 422, "{}", refused.text());
        assert!(refused.text().contains("cycle"), "{}", refused.text());
        // Another kind orders nothing, so it may point either way.
        relate(&request, &p, &a, "related", &b)
            .await
            .assert_status_ok();
        let c = task(&request, &p, "C", None).await;
        relate(&request, &p, &a, "precedes", &c)
            .await
            .assert_status_ok();
        assert_eq!(depend(&c, &b).await.status_code(), 422);
        request
            .get(&format!("/api/plans/{p}/cpm"))
            .await
            .assert_status_ok();
        // A link to a task that was deleted orders nothing: D, then E, then F, and E goes.
        let d = task(&request, &p, "D", None).await;
        let e = task(&request, &p, "E", None).await;
        let f = task(&request, &p, "F", None).await;
        depend(&d, &e).await.assert_status_ok();
        depend(&e, &f).await.assert_status_ok();
        assert_eq!(
            relate(&request, &p, &f, "precedes", &d).await.status_code(),
            422
        );
        request
            .delete(&format!("/api/plans/{p}/tasks/{e}"))
            .await
            .assert_status_ok();
        relate(&request, &p, &f, "precedes", &d)
            .await
            .assert_status_ok();
    })
    .await;
}

/// AU-173: an import leaves out a link that would close a loop with a relation the plan already has.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn an_import_sees_the_relations_already_there() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let p = plan(&request).await;
        let import = |csv: &'static str| {
            let (request, url) = (
                &request,
                format!("/api/plans/{p}/import/jira?dry_run=false"),
            );
            async move {
                request
                    .post(&url)
                    .content_type("text/csv")
                    .text(csv)
                    .await
                    .json::<Value>()
            }
        };
        import("Issue key,Summary\nP-1,One\nP-2,Two\n").await;
        let listed: Value = request.get(&format!("/api/plans/{p}/tasks")).await.json();
        let pid = |title: &str| {
            let rows = listed["tasks"].as_array().unwrap();
            rows.iter().find(|t| t["title"] == title).unwrap()["pid"]
                .as_str()
                .unwrap()
                .to_string()
        };
        relate(&request, &p, &pid("Two"), "precedes", &pid("One"))
            .await
            .assert_status_ok();
        let report =
            import("Issue key,Summary,Outward issue link (Blocks)\nP-1,One,P-2\nP-2,Two,\n").await;
        assert_eq!(report["links_created"], 0, "{report}");
        assert!(
            report["unmapped"].to_string().contains("close a cycle"),
            "{report}"
        );
    })
    .await;
}

/// AU-134: a what-if that removes a dependency still sees the relation between the same two tasks, and sees no loop through a
/// task that was deleted.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_what_if_sees_the_relation_under_a_removed_dependency() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let p = plan(&request).await;
        let a = task(&request, &p, "A", None).await;
        let b = task(&request, &p, "B", None).await;
        let c = task(&request, &p, "C", None).await;
        let depend = async |from: &str, to: &str| -> Value {
            let made = request
                .post("/api/dependencies")
                .json(&json!({ "predecessor_pid": from, "successor_pid": to }))
                .await;
            made.assert_status_ok();
            made.json()
        };
        let try_out = async |edits: Value| {
            request
                .post(&format!("/api/plans/{p}/sandbox/preview"))
                .json(&json!({ "edits": edits }))
                .await
        };
        let link = depend(&a, &b).await;
        relate(&request, &p, &a, "precedes", &b)
            .await
            .assert_status_ok();
        let turned = json!([
            { "op": "remove_link", "link_pid": link["pid"] },
            { "op": "add_link", "predecessor_pid": b, "successor_pid": a }
        ]);
        let answer = try_out(turned).await;
        assert_eq!(answer.status_code(), 422, "{}", answer.text());
        assert!(answer.text().contains("cycle"), "{}", answer.text());

        depend(&b, &c).await;
        let back = json!([{ "op": "add_link", "predecessor_pid": c, "successor_pid": a }]);
        assert_eq!(try_out(back.clone()).await.status_code(), 422);
        request
            .delete(&format!("/api/plans/{p}/tasks/{b}"))
            .await
            .assert_status_ok();
        try_out(back).await.assert_status_ok();
    })
    .await;
}
