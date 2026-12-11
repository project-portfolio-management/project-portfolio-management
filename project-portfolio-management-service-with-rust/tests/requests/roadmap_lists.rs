//! Lists defined once (RE-7): organization codes and the national scope, and roadmap categories with translations.
//!
//! `#[ignore]`d: needs PostgreSQL; run with `cargo test -- --ignored`.

use axa_test::prelude::*;
use axum::http::StatusCode;
use project_portfolio_management::app::App;
use serde_json::{Value, json};
use serial_test::serial;

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn an_organization_code_is_unique_and_one_organization_at_most_is_national() {
    request::<App, _, _>(|request, _ctx| async move {
        let tag = uuid::Uuid::new_v4().simple().to_string()[..6].to_uppercase();
        let code = format!("HB{tag}");
        let board: Value = request
            .post("/api/organizations")
            .json(&json!({ "name": format!("Health board {tag}"), "kind": "partner", "code": code }))
            .await
            .json();
        assert_eq!(board["code"], code);
        assert_eq!(board["national"], false);

        // The same code in another case is the same code.
        let clash = request
            .post("/api/organizations")
            .json(&json!({ "name": format!("Another board {tag}"), "kind": "partner",
                           "code": code.to_lowercase() }))
            .await;
        assert_eq!(clash.status_code(), StatusCode::CONFLICT);

        let bad = request
            .post("/api/organizations")
            .json(&json!({ "name": format!("Bad code {tag}"), "kind": "partner", "code": "-NO" }))
            .await;
        assert_eq!(bad.status_code(), StatusCode::UNPROCESSABLE_ENTITY);

        // One national organization at most, wherever it was set.
        let existing: Value = request.get("/api/organizations").await.json();
        let already = existing["organizations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|o| o["national"] == true);
        if !already {
            let all_wales: Value = request
                .post("/api/organizations")
                .json(&json!({ "name": format!("All Wales {tag}"), "kind": "sponsor",
                               "code": format!("NAT{tag}"), "national": true }))
                .await
                .json();
            assert_eq!(all_wales["national"], true);
        }
        let second = request
            .post("/api/organizations")
            .json(&json!({ "name": format!("Second national {tag}"), "kind": "sponsor", "national": true }))
            .await;
        assert_eq!(second.status_code(), StatusCode::UNPROCESSABLE_ENTITY);
        let promoted = request
            .put(&format!("/api/organizations/{}", board["pid"].as_str().unwrap()))
            .json(&json!({ "national": true }))
            .await;
        assert_eq!(promoted.status_code(), StatusCode::UNPROCESSABLE_ENTITY);

        // The national organization is listed first.
        let list: Value = request.get("/api/organizations").await.json();
        assert_eq!(list["organizations"][0]["national"], true);

        // An empty code clears it; then the code is free again.
        let cleared: Value = request
            .put(&format!("/api/organizations/{}", board["pid"].as_str().unwrap()))
            .json(&json!({ "code": "" }))
            .await
            .json();
        assert_eq!(cleared["code"], Value::Null);
        request
            .post("/api/organizations")
            .json(&json!({ "name": format!("Another board {tag}"), "kind": "partner", "code": code }))
            .await
            .assert_status_ok();
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn an_organization_has_a_short_name_and_names_in_other_languages() {
    request::<App, _, _>(|request, _ctx| async move {
        let tag = uuid::Uuid::new_v4().simple().to_string()[..6].to_string();
        let made: Value = request
            .post("/api/organizations")
            .json(&json!({ "name": format!("Swansea Bay University Health Board {tag}"), "kind": "partner",
                           "short_name": "  Swansea Bay  ",
                           "translations": {
                               "cy": { "name": format!(" Bwrdd Iechyd Prifysgol Bae Abertawe {tag} "),
                                       "short_name": "Bae Abertawe" },
                               "zh-hans": { "name": format!("斯旺西湾大学卫生局 {tag}"), "short_name": "" } } }))
            .await
            .json();
        let pid = made["pid"].as_str().unwrap().to_string();
        assert_eq!(made["short_name"], "Swansea Bay", "trimmed");
        assert_eq!(
            made["translations"],
            json!({ "cy": { "name": format!("Bwrdd Iechyd Prifysgol Bae Abertawe {tag}"), "short_name": "Bae Abertawe" },
                    "zh-hans": { "name": format!("斯旺西湾大学卫生局 {tag}") } }),
            "trimmed, and an empty short name is none"
        );
        let listed: Value = request.get("/api/organizations").await.json();
        let row = listed["organizations"]
            .as_array()
            .unwrap()
            .iter()
            .find(|o| o["pid"] == pid.as_str())
            .unwrap()
            .clone();
        assert_eq!(row["translations"], made["translations"]);

        // A short name is not unique: another organization may have the same one.
        request
            .post("/api/organizations")
            .json(&json!({ "name": format!("Another {tag}"), "kind": "partner", "short_name": "Swansea Bay" }))
            .await
            .assert_status_ok();

        // Every problem in one 422, and nothing written.
        let bad = request
            .put(&format!("/api/organizations/{pid}"))
            .json(&json!({ "short_name": "S".repeat(51),
                           "translations": { "Welsh": { "name": "Bwrdd" }, "cy": { "name": " " } } }))
            .await;
        assert_eq!(bad.status_code(), StatusCode::UNPROCESSABLE_ENTITY);
        let text = bad.text();
        for said in ["short name", "`Welsh` is not a language code", "the `cy` name"] {
            assert!(text.contains(said), "{said}: {text}");
        }
        let unknown_field = request
            .put(&format!("/api/organizations/{pid}"))
            .json(&json!({ "translations": { "cy": { "name": "Bwrdd", "title": "x" } } }))
            .await;
        assert!(unknown_field.status_code().is_client_error());

        // Changing one field leaves the names; translations replace the set, and `{}` and "" clear.
        let renamed: Value = request
            .put(&format!("/api/organizations/{pid}"))
            .json(&json!({ "kind": "sponsor" }))
            .await
            .json();
        assert_eq!(renamed["short_name"], "Swansea Bay");
        assert_eq!(renamed["translations"], made["translations"]);
        let replaced: Value = request
            .put(&format!("/api/organizations/{pid}"))
            .json(&json!({ "translations": { "en": { "name": "Swansea Bay UHB" } } }))
            .await
            .json();
        assert_eq!(replaced["translations"], json!({ "en": { "name": "Swansea Bay UHB" } }));
        let cleared: Value = request
            .put(&format!("/api/organizations/{pid}"))
            .json(&json!({ "short_name": "", "translations": {} }))
            .await
            .json();
        assert_eq!(cleared["short_name"], Value::Null);
        assert_eq!(cleared["translations"], json!({}));
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_roadmap_category_is_defined_once_with_its_translations() {
    request::<App, _, _>(|request, _ctx| async move {
        let tag = uuid::Uuid::new_v4().simple().to_string()[..6].to_string();
        let name = format!("Patients and public {tag}");
        let made: Value = request
            .post("/api/roadmap-categories")
            .json(&json!({ "name": format!("  {name}  "),
                           "translations": { "cy": format!("Cleifion a'r cyhoedd {tag}") } }))
            .await
            .json();
        assert_eq!(made["name"], name, "trimmed");
        assert_eq!(
            made["translations"]["cy"],
            format!("Cleifion a'r cyhoedd {tag}")
        );
        let pid = made["pid"].as_str().unwrap().to_string();

        let twice = request
            .post("/api/roadmap-categories")
            .json(&json!({ "name": name.to_uppercase() }))
            .await;
        assert_eq!(twice.status_code(), StatusCode::CONFLICT);
        for bad in [
            json!({ "name": " " }),
            json!({ "name": "Ok", "translations": { "Welsh": "Iawn" } }),
            json!({ "name": "Ok", "translations": { "cy": " " } }),
        ] {
            let r = request.post("/api/roadmap-categories").json(&bad).await;
            assert_eq!(r.status_code(), StatusCode::UNPROCESSABLE_ENTITY, "{bad}");
        }

        // A rename and a new set of translations replace the old ones; retiring keeps the record.
        let renamed: Value = request
            .put(&format!("/api/roadmap-categories/{pid}"))
            .json(
                &json!({ "name": format!("Patients {tag}"), "translations": { "fr": "Patients" },
                           "active": false }),
            )
            .await
            .json();
        assert_eq!(renamed["name"], format!("Patients {tag}"));
        assert_eq!(renamed["translations"], json!({ "fr": "Patients" }));
        assert_eq!(renamed["active"], false);
        let list: Value = request.get("/api/roadmap-categories").await.json();
        let found = list["categories"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["pid"] == pid)
            .expect("still listed");
        assert_eq!(found["active"], false);

        let missing = request
            .put(&format!("/api/roadmap-categories/{}", uuid::Uuid::new_v4()))
            .json(&json!({ "active": true }))
            .await;
        assert_eq!(missing.status_code(), StatusCode::NOT_FOUND);
    })
    .await;
}

/// AU-79: stored translations that cannot be read are kept as they are by an edit that does not touch them, not
/// written back empty.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn an_edit_that_leaves_translations_alone_keeps_unreadable_ones() {
    request::<App, _, _>(|request, ctx| async move {
        let tag = uuid::Uuid::new_v4().simple().to_string()[..6].to_string();
        let made: Value = request
            .post("/api/roadmap-categories")
            .json(&json!({ "name": format!("Damaged {tag}"), "translations": { "cy": "Wedi'i ddifrodi" } }))
            .await
            .json();
        let pid = made["pid"].as_str().unwrap().to_string();
        sqlx::query("UPDATE roadmap_categories SET translations = $2 WHERE pid = $1::uuid")
            .bind(&pid)
            .bind(json!({ "cy": 5 }))
            .execute(project_portfolio_management::db::pool(&ctx))
            .await
            .expect("damage");
        request
            .put(&format!("/api/roadmap-categories/{pid}"))
            .json(&json!({ "active": false }))
            .await
            .assert_status_ok();
        let kept: Value = sqlx::query_scalar("SELECT translations FROM roadmap_categories WHERE pid = $1::uuid")
            .bind(&pid)
            .fetch_one(project_portfolio_management::db::pool(&ctx))
            .await
            .expect("read");
        assert_eq!(kept, json!({ "cy": 5 }), "left as it was");
    })
    .await;
}

/// AU-85: stored translations that would not pass the rule now (a language name for a code, an empty text) do not
/// refuse an edit that leaves them alone; translations the edit gives are still checked.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn an_edit_that_leaves_translations_alone_is_not_refused_for_stored_ones() {
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let tag = uuid::Uuid::new_v4().simple().to_string()[..6].to_string();
        let made: Value = request
            .post("/api/roadmap-categories")
            .json(&json!({ "name": format!("Old rule {tag}") }))
            .await
            .json();
        let pid = made["pid"].as_str().unwrap().to_string();
        let damaged = json!({ "Welsh": "Cleifion" });
        sqlx::query("UPDATE roadmap_categories SET translations = $2 WHERE pid = $1::uuid")
            .bind(&pid)
            .bind(&damaged)
            .execute(db)
            .await
            .expect("damage");
        let url = format!("/api/roadmap-categories/{pid}");
        let r = request.put(&url).json(&json!({ "active": false })).await;
        assert_eq!(r.status_code().as_u16(), 200, "{}", r.text());
        assert_eq!(r.json::<Value>()["translations"], damaged, "left as stored");
        let r = request
            .put(&url)
            .json(&json!({ "translations": damaged }))
            .await;
        assert_eq!(
            r.status_code().as_u16(),
            422,
            "given translations are still checked"
        );

        // The same for a family's colour.
        let plan: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Portfolio", "name": format!("Family {tag}") }))
            .await
            .json();
        let plan = plan["pid"].as_str().unwrap().to_string();
        let url = format!("/api/plans/{plan}/roadmap-family");
        request
            .put(&url)
            .json(&json!({ "colour": "#32508a", "translations": { "cy": "Teulu" } }))
            .await
            .assert_status_ok();
        let damaged = json!({ "cy": "" });
        sqlx::query("UPDATE roadmap_families SET translations = $2 WHERE plan_pid = $1::uuid")
            .bind(&plan)
            .bind(&damaged)
            .execute(db)
            .await
            .expect("damage");
        let r = request
            .put(&url)
            .json(&json!({ "colour": "#ffeb3b" }))
            .await;
        assert_eq!(r.status_code().as_u16(), 200, "{}", r.text());
        let f: Value = r.json();
        assert_eq!(f["colour"], "#ffeb3b");
        assert_eq!(f["translations"], damaged, "left as stored");
        let r = request
            .put(&url)
            .json(&json!({ "colour": "#ffeb3b", "translations": damaged }))
            .await;
        assert_eq!(
            r.status_code().as_u16(),
            422,
            "given translations are still checked"
        );
    })
    .await;
}
