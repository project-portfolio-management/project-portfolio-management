//! AU-207: a field that has a default may be left out or given, and `null` is neither. The web client's types say so
//! (`tests/unit/client-bodies.test.ts` there holds them to the API document); this holds the document to the handlers.

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use serde_json::{Value, json};
use serial_test::serial;

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main requests:: -- --ignored`"]
async fn a_field_with_a_default_is_left_out_or_given_and_never_null() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let plan: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Hall" }))
            .await
            .json();
        let bookings = format!(
            "/api/plans/{}/allocations",
            plan["pid"].as_str().expect("pid")
        );
        let person =
            json!({ "person_ref": "person:aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa", "percent": 1 });
        let role = json!({ "role": "Mason", "placeholder": true, "percent": 1 });
        let proposal = json!({ "title": "A hall", "kind_target": "projects" });
        let idea = json!({ "title": "A hall" });
        // Where a field is needed for the rest of the body to be valid, leaving it out is not tried.
        for (url, body, field, value, optional) in [
            (
                "/api/proposals",
                &proposal,
                "external_ask",
                json!(true),
                true,
            ),
            ("/api/ideas", &idea, "tags", json!(["roof"]), true),
            (bookings.as_str(), &role, "person_ref", json!(""), true),
            (bookings.as_str(), &role, "placeholder", json!(true), false),
            (bookings.as_str(), &person, "requested", json!(true), true),
            (
                bookings.as_str(),
                &person,
                "skills_required",
                json!(["stone"]),
                true,
            ),
        ] {
            let with = |v: Option<Value>| {
                let mut out = body.clone();
                let fields = out.as_object_mut().expect("an object");
                fields.remove(field);
                if let Some(v) = v {
                    fields.insert(field.to_string(), v);
                }
                out
            };
            if optional {
                let left_out = request.post(url).json(&with(None)).await;
                assert_eq!(
                    left_out.status_code(),
                    200,
                    "{field} left out: {}",
                    left_out.text()
                );
            }
            let given = request.post(url).json(&with(Some(value))).await;
            assert_eq!(given.status_code(), 200, "{field} given: {}", given.text());
            let null = request.post(url).json(&with(Some(Value::Null))).await;
            assert_eq!(null.status_code(), 422, "{field} as null: {}", null.text());
        }
    })
    .await;
}
