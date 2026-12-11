//! Withdrawing a mistaken entry (OA-4): a rehearsal, run as a test, of correcting free text that should never have been
//! typed (a patient's name in a plan's name), and of which copies the correction reaches. The procedure and the copies it
//! does not reach are in `operations/free-text.md`; this test keeps that page true.
//!
//! `#[ignore]`d: needs PostgreSQL; run with `cargo test -- --ignored`.

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use serde_json::{Value, json};
use serial_test::serial;

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_mistaken_name_is_withdrawn_from_the_record_and_search_and_stays_in_the_audit_snapshot() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        // A fictitious mistake: a person's name typed into a plan's name.
        let marker = format!("Zebedee{}", &uuid::Uuid::new_v4().simple().to_string()[..8]);
        let mistaken = format!("Ward 4 refit for {marker} Example");
        let created: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": mistaken }))
            .await
            .json();
        let pid = created["pid"].as_str().expect("pid").to_string();
        let found: Value = request
            .get(&format!("/api/plans/search?q={marker}"))
            .await
            .json();
        assert!(
            found.to_string().contains(&pid),
            "the mistake is searchable before: {found}"
        );

        // The withdrawal: edit the record to remove the text.
        request
            .put(&format!("/api/plans/{pid}"))
            .json(&json!({ "name": "Ward 4 refit" }))
            .await
            .assert_status_ok();

        // Reached: the record and search.
        let plan: Value = request.get(&format!("/api/plans/{pid}")).await.json();
        assert!(
            !plan.to_string().contains(&marker),
            "the record is corrected: {plan}"
        );
        let found: Value = request
            .get(&format!("/api/plans/search?q={marker}"))
            .await
            .json();
        assert!(
            !found.to_string().contains(&pid),
            "search no longer finds it: {found}"
        );

        // Not reached, by design: the audit trail keeps what each write said, sealed by its integrity MAC.
        let audit: Value = request.get(&format!("/api/plans/{pid}/audit")).await.json();
        assert!(
            audit.to_string().contains(&marker),
            "the audit snapshot still holds the mistake; operations/free-text.md says so: {audit}"
        );
    })
    .await;
}
