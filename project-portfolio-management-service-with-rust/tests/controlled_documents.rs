//! Controlled documents (PL-6), end to end with real PASETO identities: a version moves
//! `draft → in_review → approved → effective → superseded`; **a version once effective is
//! immutable** (an edit is the next draft), **exactly one version is effective**, **a
//! version with no approved approval cannot become effective**, superseding **records the
//! successor**, and every transition is audited. The database itself refuses what the
//! rules refuse, so the guarantees do not depend on this code being the only writer.
//!
//! Its **own process** (`own_process!`) (the verifier is a process-wide `OnceLock`).
//! `#[ignore]`d — needs PostgreSQL. `cargo test --test main controlled_documents:: -- --ignored`.

#![expect(
    clippy::too_many_lines,
    reason = "request-level test: long, linear, short names; recorded under CQ-14"
)]
#![cfg(feature = "paseto")]

use axa::task::{Task as _, Vars};
use axa_test::prelude::*;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use ed25519_dalek::SigningKey;
use project_portfolio_management::app::App;
use project_portfolio_management::tasks::reconcile_approvals::{
    ReconcileApprovals, run as reconcile,
};
use rusty_paseto::core::{Footer, Key, Paseto, PasetoAsymmetricPrivateKey, Payload, Public, V4};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const SEED: [u8; 32] = [91; 32];
const ISSUER: &str = "authentication-service";
const AUDIENCE: &str = "main-x-service";

/// The published Ed25519 key set plus its `kid`, derived the way the
/// verifier derives it (SHA-256 of the public key, base64url).
fn keys_and_kid() -> (Value, String) {
    let public = SigningKey::from_bytes(&SEED).verifying_key().to_bytes();
    let kid = URL_SAFE_NO_PAD.encode(Sha256::digest(public));
    let keys = json!({
        "keys": [{ "kty": "OKP", "crv": "Ed25519", "use": "sig",
                   "kid": kid, "x": URL_SAFE_NO_PAD.encode(public) }]
    });
    (keys, kid)
}

/// Mint a `v4.public` token for `sub`.
fn mint(kid: &str, sub: &str, access: &[&str], roles: &[&str]) -> String {
    let iat: i64 = 1_700_000_000;
    let payload = json!({
        "sub": sub,
        "email": format!("{sub}@example.com"), "name": sub,
        "iss": ISSUER, "aud": AUDIENCE,
        "exp": iat + 10_000_000_000_i64, "iat": iat,
        "sid": "test-sid", "attrs": { "access": access, "role": roles },
    })
    .to_string();
    let keypair = SigningKey::from_bytes(&SEED).to_keypair_bytes();
    let key = Key::<64>::from(keypair);
    let private = PasetoAsymmetricPrivateKey::<V4, Public>::from(&key);
    let footer = format!(r#"{{"kid":"{kid}"}}"#);
    let mut builder = Paseto::<V4, Public>::builder();
    builder.set_payload(Payload::from(payload.as_str()));
    builder.set_footer(Footer::from(footer.as_str()));
    builder.try_sign(&private).expect("sign")
}

fn auth_header(token: &str) -> (axum::http::HeaderName, axum::http::HeaderValue) {
    (
        axum::http::header::AUTHORIZATION,
        format!("Bearer {token}").parse().unwrap(),
    )
}

type Who = (axum::http::HeaderName, axum::http::HeaderValue);

const OWNER: &str = "3f2c6b7e-0000-4000-8000-0000000000a1";
const APPROVER: &str = "3f2c6b7e-0000-4000-8000-0000000000b2";
const STRANGER: &str = "3f2c6b7e-0000-4000-8000-0000000000d4";
const ADMIN: &str = "3f2c6b7e-0000-4000-8000-0000000000ad";

fn hdr(kid: &str, sub: &str, access: &[&str]) -> Who {
    auth_header(&mint(kid, sub, access, &[]))
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main controlled_documents:: -- --ignored`"]
async fn a_controlled_document_is_immutable_once_effective_and_never_without_an_approval() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    // SAFETY: `own_process!` runs this test alone in its process, so nothing races the process-wide verifier.
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS", keys.to_string());
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH", "1");
    }
    let (owner, approver, stranger, admin) = (
        hdr(&kid, OWNER, &["write"]),
        hdr(&kid, APPROVER, &["write"]),
        hdr(&kid, STRANGER, &["write"]),
        hdr(&kid, ADMIN, &["admin"]),
    );
    request::<App, _, _>(|request, ctx| async move {
        use axum::http::StatusCode as S;
        macro_rules! with { ($rb:expr, $who:expr) => { $rb.add_header($who.0.clone(), $who.1.clone()) }; }
        let audits = |action: &'static str| {
            let db = project_portfolio_management::db::pool(&ctx);
            async move { sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM audit_logs WHERE action = $1").bind(action).fetch_one(db).await.unwrap() }
        };
        let plan: Value = with!(request.post("/api/plans"), owner).json(&json!({ "kind": "Project", "name": "Apollo" })).await.json();
        let plan = plan["pid"].as_str().unwrap().to_string();

        // ── a document and its first draft ──
        with!(request.post("/api/documents"), owner).json(&json!({ "title": " " })).await.assert_status(S::UNPROCESSABLE_ENTITY);
        let doc: Value = with!(request.post("/api/documents"), owner).json(&json!({ "title": "Safety policy", "plan_pid": plan, "body": "Wear boots." })).await.json();
        let d = doc["pid"].as_str().unwrap().to_string();
        assert_eq!((doc["versions"][0]["status"].as_str(), doc["versions"][0]["version"].as_i64()), (Some("draft"), Some(1)));
        assert!(doc["in_force_today"].is_null(), "nothing is in force yet");
        let v = |n: i32| format!("/api/documents/{d}/versions/{n}");
        let edit = |n: i32, body: &str| {
            let (request, url, who) = (&request, v(n), owner.clone());
            let body = json!({ "body": body });
            async move { request.put(&url).add_header(who.0, who.1).json(&body).await }
        };
        edit(1, "Wear boots and a helmet.").await.assert_status_ok();
        let submit = |n: i32, who: &Who| {
            let (request, url, who) = (&request, format!("{}/submit", v(n)), who.clone());
            let body = json!({ "approver_ref": format!("person:{APPROVER}") });
            async move { request.post(&url).add_header(who.0, who.1).json(&body).await }
        };
        let make_effective = |n: i32, who: &Who| {
            let (request, url, who) = (&request, format!("{}/make-effective", v(n)), who.clone());
            async move { request.post(&url).add_header(who.0, who.1).await }
        };
        assert_eq!(submit(1, &stranger).await.status_code(), 403, "not the owner");
        assert_eq!(make_effective(1, &owner).await.status_code(), 409, "a draft is not effective");
        submit(1, &owner).await.assert_status_ok();
        assert_eq!(edit(1, "sneaky").await.status_code(), 409, "in review, the text is final");
        assert_eq!(submit(1, &owner).await.status_code(), 409, "already submitted");
        assert_eq!(make_effective(1, &owner).await.status_code(), 409, "in review is not approved");

        // A status flag is not an approval: forced to `approved` in the database with the approval still pending.
        sqlx::raw_sql(sqlx::AssertSqlSafe(format!("UPDATE document_versions SET status='approved' WHERE document_pid='{d}' AND version=1"))).execute(project_portfolio_management::db::pool(&ctx)).await.unwrap();
        let r = make_effective(1, &owner).await;
        r.assert_status(S::UNPROCESSABLE_ENTITY);
        assert!(r.text().contains("no approval"), "{}", r.text());
        sqlx::raw_sql(sqlx::AssertSqlSafe(format!("UPDATE document_versions SET status='in_review' WHERE document_pid='{d}' AND version=1"))).execute(project_portfolio_management::db::pool(&ctx)).await.unwrap();
        // And the database refuses an approved version with no approval at all.
        assert!(sqlx::raw_sql(sqlx::AssertSqlSafe(format!("UPDATE document_versions SET status='approved', approval_pid=NULL WHERE document_pid='{d}' AND version=1"))).execute(project_portfolio_management::db::pool(&ctx)).await.is_err());

        // ── the approver decides; the version follows ──
        let ap = with!(request.get("/api/approvals?mine=approver&status=pending"), approver).await.json::<Value>();
        let ap = ap.as_array().unwrap().iter().find(|a| a["subject_kind"] == "document_version").unwrap()["pid"].as_str().unwrap().to_string();
        assert_eq!(with!(request.post(&format!("/api/approvals/{ap}/decide")), stranger).json(&json!({ "decision": "approved" })).await.status_code(), 403);
        with!(request.post(&format!("/api/approvals/{ap}/decide")), approver).json(&json!({ "decision": "approved", "comment": "ok" })).await.assert_status_ok();
        let got: Value = with!(request.get(&format!("/api/documents/{d}")), owner).await.json();
        assert_eq!(got["versions"][0]["status"], "approved");
        assert_eq!(make_effective(1, &stranger).await.status_code(), 403, "only the owner or an admin");
        let eff: Value = make_effective(1, &owner).await.json();
        assert_eq!(eff["status"], "effective");
        let today = eff["effective_from"].as_str().unwrap().to_string();
        let got: Value = with!(request.get(&format!("/api/documents/{d}")), owner).await.json();
        assert_eq!(got["in_force_today"], 1);

        // ── an effective version is immutable: in the API and in the database ──
        assert_eq!(edit(1, "rewritten history").await.status_code(), 409);
        assert!(sqlx::raw_sql(sqlx::AssertSqlSafe(format!("UPDATE document_versions SET body='rewritten' WHERE document_pid='{d}' AND version=1"))).execute(project_portfolio_management::db::pool(&ctx)).await.is_err());
        assert!(sqlx::raw_sql(sqlx::AssertSqlSafe(format!("DELETE FROM document_versions WHERE document_pid='{d}' AND version=1"))).execute(project_portfolio_management::db::pool(&ctx)).await.is_err());
        let one: Value = with!(request.get(&v(1)), stranger).await.json();
        assert_eq!(one["body"], "Wear boots and a helmet.", "the text is unchanged");

        // ── the next draft ──
        let next: Value = with!(request.post(&format!("/api/documents/{d}/versions")), owner).json(&json!({ "change_summary": "add gloves" })).await.json();
        assert_eq!((next["version"].as_i64(), next["status"].as_str(), next["body"].as_str()), (Some(2), Some("draft"), Some("Wear boots and a helmet.")), "a copy of the text to edit");
        assert_eq!(with!(request.post(&format!("/api/documents/{d}/versions")), owner).json(&json!({})).await.status_code(), 409, "one in flight at a time");
        edit(2, "Wear boots, a helmet and gloves.").await.assert_status_ok();
        // Rejected: back to draft, with the approval let go; edit and submit again.
        submit(2, &owner).await.assert_status_ok();
        let ap = with!(request.get("/api/approvals?mine=approver&status=pending"), approver).await.json::<Value>();
        let ap = ap.as_array().unwrap().iter().find(|a| a["subject_kind"] == "document_version").unwrap()["pid"].as_str().unwrap().to_string();
        assert_eq!(with!(request.post(&format!("/api/approvals/{ap}/decide")), approver).json(&json!({ "decision": "rejected" })).await.status_code(), 422, "says why");
        with!(request.post(&format!("/api/approvals/{ap}/decide")), approver).json(&json!({ "decision": "rejected", "comment": "mention eye protection" })).await.assert_status_ok();
        let got: Value = with!(request.get(&format!("/api/documents/{d}")), owner).await.json();
        assert_eq!(got["versions"][1]["status"], "draft");
        assert!(got["versions"][1]["approval_pid"].is_null());
        edit(2, "Wear boots, a helmet, gloves and eye protection.").await.assert_status_ok();
        // Withdrawing the request also returns it to draft.
        submit(2, &owner).await.assert_status_ok();
        let mine = with!(request.get("/api/approvals?mine=requester&status=pending"), owner).await.json::<Value>();
        let ap_w = mine.as_array().unwrap().iter().find(|a| a["subject_kind"] == "document_version").unwrap()["pid"].as_str().unwrap().to_string();
        with!(request.post(&format!("/api/approvals/{ap_w}/withdraw")), owner).await.assert_status_ok();
        assert_eq!(with!(request.get(&format!("/api/documents/{d}")), owner).await.json::<Value>()["versions"][1]["status"], "draft");
        submit(2, &owner).await.assert_status_ok();
        let ap = with!(request.get("/api/approvals?mine=approver&status=pending"), approver).await.json::<Value>();
        let ap = ap.as_array().unwrap().iter().find(|a| a["subject_kind"] == "document_version").unwrap()["pid"].as_str().unwrap().to_string();
        with!(request.post(&format!("/api/approvals/{ap}/decide")), approver).json(&json!({ "decision": "approved" })).await.assert_status_ok();

        // Exactly one effective: the database refuses a second even if forced.
        assert!(sqlx::raw_sql(sqlx::AssertSqlSafe(format!("UPDATE document_versions SET status='effective', effective_from=CURRENT_DATE WHERE document_pid='{d}' AND version=2"))).execute(project_portfolio_management::db::pool(&ctx)).await.is_err(), "two effective versions");

        // ── the successor takes over; the predecessor records it ──
        let eff2: Value = make_effective(2, &admin).await.json();
        assert_eq!(eff2["status"], "effective");
        let got: Value = with!(request.get(&format!("/api/documents/{d}")), owner).await.json();
        assert_eq!(got["versions"][0]["status"], "superseded");
        assert_eq!(got["versions"][0]["superseded_by"], got["versions"][1]["pid"], "superseding records the successor");
        assert_eq!(got["versions"][0]["superseded_on"].as_str(), Some(today.as_str()));
        assert_eq!(got["in_force_today"], 2);
        let on = |date: &str| {
            let (request, url, who) = (&request, format!("/api/documents/{d}/in-force?on={date}"), stranger.clone());
            async move { request.get(&url).add_header(who.0, who.1).await.json::<Value>() }
        };
        assert_eq!(on("2099-01-01").await["in_force"]["version"], 2);
        assert!(on("2000-01-01").await["in_force"].is_null(), "nothing was in force before it began");
        assert_eq!(on("2099-01-01").await["in_force"]["body"], "Wear boots, a helmet, gloves and eye protection.");
        assert!(sqlx::raw_sql(sqlx::AssertSqlSafe(format!("UPDATE document_versions SET status='effective', superseded_by=NULL, superseded_on=NULL WHERE document_pid='{d}' AND version=1"))).execute(project_portfolio_management::db::pool(&ctx)).await.is_err(), "a superseded version does not come back");

        // ── every transition is audited ──
        for (action, n) in [
            ("document_created", 1), ("document_version_submitted", 4), ("document_version_approved", 2),
            ("document_version_returned_to_draft", 2), ("document_version_made_effective", 2), ("document_version_superseded", 1),
        ] {
            assert_eq!(audits(action).await, n, "{action}");
        }
        assert!(audits("document_version_edited").await >= 3);

        // A checklist case of the plan, opened while it was still public.
        let case: Value = with!(request.post(&format!("/api/plans/{plan}/onboarding/cases")), owner)
            .json(&json!({ "kind": "plan_intake", "effective_date": "2026-10-06" }))
            .await
            .json();
        let case = case["pid"].as_str().unwrap().to_string();
        // ── a document of a private plan is not there for someone outside it ──
        with!(request.put(&format!("/api/plans/{plan}/access")), owner).json(&json!({ "private": true, "members": [] })).await.assert_status_ok();
        assert_eq!(with!(request.get(&format!("/api/documents/{d}")), stranger).await.status_code(), 404);
        assert_eq!(with!(request.get(&format!("/api/documents/{d}/in-force")), stranger).await.status_code(), 404);
        assert_eq!(with!(request.get(&v(2)), stranger).await.status_code(), 404);
        let listed = with!(request.get("/api/documents"), stranger).await.text();
        assert!(!listed.contains(&d) && !listed.contains("Safety policy"), "{listed}");
        assert!(with!(request.get("/api/documents"), owner).await.text().contains(&d));
        // The guard reads the path the way the handlers do: a braced or percent-encoded
        // spelling of the plan id is no way round it.
        for path in [format!("/api/plans/{plan}/cpm"), format!("/api/plans/%7B{plan}%7D/cpm"), format!("/api/plans/%7b{plan}%7d")] {
            assert_eq!(with!(request.get(&path), stranger).await.status_code(), 404, "{path}");
        }
        assert_eq!(with!(request.get(&format!("/api/plans/%7B{plan}%7D")), owner).await.status_code(), 200, "members still get in");
        // A checklist of a private plan is not there either, nor can it be changed.
        assert_eq!(with!(request.get(&format!("/api/onboarding/cases/{case}")), stranger).await.status_code(), 404);
        assert_eq!(with!(request.post(&format!("/api/onboarding/cases/{case}/cancel")), stranger).json(&json!({ "reason": "x" })).await.status_code(), 404);
        assert_eq!(with!(request.get(&format!("/api/onboarding/cases/{case}")), owner).await.status_code(), 200);
        // Someone who cannot read the plan cannot create a document in it, nor ask for its approval.
        assert_eq!(with!(request.post("/api/documents"), stranger).json(&json!({ "title": "x", "plan_pid": plan })).await.status_code(), 404);
    })
    .await;
}

/// AU-22: the decision and what it changes commit together, and versions left behind before that can be repaired.
#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main controlled_documents:: -- --ignored`"]
async fn a_decision_and_its_document_version_commit_together() {
    axa_test::own_process!();
    let (keys, kid) = keys_and_kid();
    // SAFETY: `own_process!` runs this test alone in its process, so nothing races the process-wide verifier.
    unsafe {
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS", keys.to_string());
        std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH", "1");
    }
    let (owner, approver) = (
        hdr(&kid, OWNER, &["write"]),
        hdr(&kid, APPROVER, &["write"]),
    );
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let doc: Value = request
            .post("/api/documents")
            .add_header(owner.0.clone(), owner.1.clone())
            .json(&json!({ "title": "Atomic policy", "body": "Text." }))
            .await
            .json();
        let d = doc["pid"].as_str().expect("pid").to_string();
        let submitted: Value = request
            .post(&format!("/api/documents/{d}/versions/1/submit"))
            .add_header(owner.0.clone(), owner.1.clone())
            .json(&json!({ "approver_ref": format!("person:{APPROVER}") }))
            .await
            .json();
        let version = submitted["pid"].as_str().expect("version pid").to_string();
        let approval = submitted["approval_pid"].as_str().expect("approval pid").to_string();
        let state = || async {
            sqlx::query_as::<_, (String, String)>(
                "SELECT a.status, v.status FROM approval_requests a, document_versions v
                 WHERE a.pid = $1::uuid AND v.pid = $2::uuid",
            )
            .bind(approval.as_str())
            .bind(version.as_str())
            .fetch_one(db)
            .await
            .expect("state")
        };
        let decide = || async {
            request
                .post(&format!("/api/approvals/{approval}/decide"))
                .add_header(approver.0.clone(), approver.1.clone())
                .json(&json!({ "decision": "approved" }))
                .await
                .status_code()
                .as_u16()
        };

        // The step after the decision fails: the decision does not stand on its own.
        sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
            "CREATE OR REPLACE FUNCTION au22_refuse() RETURNS trigger LANGUAGE plpgsql AS
               $$ BEGIN RAISE EXCEPTION 'au22'; END $$;
             CREATE TRIGGER au22_version BEFORE UPDATE ON document_versions FOR EACH ROW
               WHEN (NEW.pid = '{version}' AND NEW.status = 'approved') EXECUTE FUNCTION au22_refuse();"
        )))
        .execute(db)
        .await
        .expect("trigger");
        let failed = decide().await;
        let after_failure = state().await;
        sqlx::raw_sql("DROP TRIGGER au22_version ON document_versions")
            .execute(db)
            .await
            .expect("drop");
        assert_eq!(failed, 500);
        assert_eq!(after_failure, ("pending".to_string(), "in_review".to_string()));
        assert_eq!(decide().await, 200, "and it can be decided again");
        assert_eq!(state().await, ("approved".to_string(), "approved".to_string()));

        // A withdrawal commits together with its version too.
        let second: Value = request
            .post("/api/documents")
            .add_header(owner.0.clone(), owner.1.clone())
            .json(&json!({ "title": "Atomic withdrawal", "body": "Text." }))
            .await
            .json();
        let d2 = second["pid"].as_str().expect("pid").to_string();
        let sent: Value = request
            .post(&format!("/api/documents/{d2}/versions/1/submit"))
            .add_header(owner.0.clone(), owner.1.clone())
            .json(&json!({ "approver_ref": format!("person:{APPROVER}") }))
            .await
            .json();
        let (v2, a2) = (
            sent["pid"].as_str().expect("pid").to_string(),
            sent["approval_pid"].as_str().expect("approval").to_string(),
        );
        sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
            "CREATE TRIGGER au22_withdraw BEFORE UPDATE ON document_versions FOR EACH ROW
               WHEN (NEW.pid = '{v2}' AND NEW.status = 'draft') EXECUTE FUNCTION au22_refuse();"
        )))
        .execute(db)
        .await
        .expect("trigger");
        let withdrawn = request
            .post(&format!("/api/approvals/{a2}/withdraw"))
            .add_header(owner.0.clone(), owner.1.clone())
            .await
            .status_code()
            .as_u16();
        let still: String =
            sqlx::query_scalar("SELECT status FROM approval_requests WHERE pid = $1::uuid")
                .bind(a2.as_str())
                .fetch_one(db)
                .await
                .expect("status");
        sqlx::raw_sql("DROP TRIGGER au22_withdraw ON document_versions")
            .execute(db)
            .await
            .expect("drop");
        assert_eq!((withdrawn, still.as_str()), (500, "pending"));

        // A version left behind before this change: decided, never applied. The task repairs it.
        sqlx::query("UPDATE document_versions SET status = 'in_review' WHERE pid = $1::uuid")
            .bind(version.as_str())
            .execute(db)
            .await
            .expect("stuck");
        let ours = |found: Vec<project_portfolio_management::models::_entities::approval_requests::Model>| {
            found.iter().filter(|a| a.pid.to_string() == approval).count()
        };
        assert_eq!(ours(reconcile(&ctx, false).await.expect("dry run")), 1);
        assert_eq!(state().await.1, "in_review", "a dry run changes nothing");
        assert_eq!(ours(reconcile(&ctx, true).await.expect("apply")), 1);
        assert_eq!(state().await.1, "approved");
        assert_eq!(ours(reconcile(&ctx, false).await.expect("again")), 0);

        // Two left behind, and the older cannot be applied: it is named, and the later one is applied all the same.
        request
            .post(&format!("/api/approvals/{a2}/decide"))
            .add_header(approver.0.clone(), approver.1.clone())
            .json(&json!({ "decision": "approved" }))
            .await
            .assert_status_ok();
        sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
            "UPDATE document_versions SET status = 'in_review' WHERE pid IN ('{version}', '{v2}');
             CREATE TRIGGER au22_version BEFORE UPDATE ON document_versions FOR EACH ROW
               WHEN (NEW.pid = '{version}' AND NEW.status = 'approved') EXECUTE FUNCTION au22_refuse();"
        )))
        .execute(db)
        .await
        .expect("both stuck");
        let found = reconcile(&ctx, false).await.expect("both");
        let found: Vec<String> = found.iter().map(|a| a.pid.to_string()).collect();
        assert_eq!(found, [approval.clone(), a2.clone()], "the oldest first");
        let task = |args: &[(&str, &str)]| {
            let mut vars = Vars::default();
            for (key, value) in args {
                vars.cli.insert((*key).to_string(), (*value).to_string());
            }
            let ctx = &ctx;
            async move { ReconcileApprovals.run(ctx, &vars).await.map_err(|e| e.to_string()) }
        };
        let second = || async {
            sqlx::query_scalar::<_, String>("SELECT status FROM document_versions WHERE pid = $1::uuid")
                .bind(v2.as_str())
                .fetch_one(db)
                .await
                .expect("status")
        };
        let unknown = task(&[("aply", "true")]).await.expect_err("an argument misspelt");
        assert!(unknown.contains("unknown argument \"aply\""), "{unknown}");
        for dry in [&[][..], &[("apply", "yes")][..]] {
            task(dry).await.expect("a dry run");
            assert_eq!(second().await, "in_review", "only apply:true applies");
        }
        let failed = task(&[("apply", "true")]).await.expect_err("one cannot be applied");
        assert!(failed.contains("1 of 2 could not be applied (the rest were)"), "{failed}");
        assert!(failed.contains(&approval) && !failed.contains(&a2), "{failed}");
        assert_eq!((state().await.1.as_str(), second().await.as_str()), ("in_review", "approved"));
        sqlx::raw_sql("DROP TRIGGER au22_version ON document_versions; DROP FUNCTION au22_refuse()")
            .execute(db)
            .await
            .expect("drop");
        task(&[("apply", "true")]).await.expect("nothing is in the way");
        assert_eq!(state().await.1, "approved");
    })
    .await;
}
