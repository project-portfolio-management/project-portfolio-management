//! The whole-deployment export against a database (SA-10, SA-R10): its counts are the database's, its files are whole, and
//! a stored file that was lost is named.
//!
//! `#[ignore]`d: needs PostgreSQL (`DB_URL`). Run with:
//! `cargo test --test main deployment_export:: -- --ignored`

use std::collections::BTreeSet;
use std::path::Path;

use axa::task::{Task, Vars};
use axa_test::prelude::*;
use project_portfolio_management::app::App;
use project_portfolio_management::artifacts::{Store, sha256_hex};
use project_portfolio_management::deployment_export::export;
use project_portfolio_management::tasks::deployment_export::DeploymentExport;
use serde_json::{Value, json};

/// Every digest in `SHA256SUMS` is its file's, and nothing was written that it does not name.
fn assert_whole(dir: &Path) {
    let sums = std::fs::read_to_string(dir.join("SHA256SUMS")).unwrap();
    let mut listed = BTreeSet::from(["SHA256SUMS".to_string()]);
    for line in sums.lines() {
        let (sha256, file) = line.split_once("  ").unwrap();
        let bytes = std::fs::read(dir.join(file)).unwrap();
        assert_eq!(sha256_hex(&bytes), sha256, "{file}");
        listed.insert(file.to_string());
    }
    let mut written = BTreeSet::new();
    for sub in ["", "tables", "files"] {
        for entry in std::fs::read_dir(dir.join(sub)).unwrap() {
            let path = entry.unwrap().path();
            if path.is_file() {
                let path = path.strip_prefix(dir).unwrap();
                written.insert(path.to_str().unwrap().to_string());
            }
        }
    }
    assert_eq!(written, listed);
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main deployment_export:: -- --ignored`"]
async fn the_export_holds_every_row_and_file_and_names_a_lost_one() {
    axa_test::own_process!();
    request::<App, _, _>(|request, ctx| async move {
        let pool = project_portfolio_management::db::pool(&ctx);
        let name = "=Leaving, \"quoted\"\nand on two lines";
        let plan: Value = request
            .post("/api/plans")
            .json(&json!({ "name": name }))
            .await
            .json();
        let pid = plan["pid"].as_str().unwrap().to_string();
        let uploaded = request
            .post(&format!(
                "/api/attachments?subject_kind=plan&subject_pid={pid}&filename=kept.txt"
            ))
            .content_type("text/plain")
            .bytes(axum::body::Bytes::from_static(b"kept for the customer"))
            .await;
        assert!(uploaded.status_code().is_success(), "{}", uploaded.text());
        let (artifact, key): (uuid::Uuid, String) = sqlx::query_as(
            "SELECT pid, storage_key FROM artifacts WHERE filename = 'kept.txt' ORDER BY id DESC LIMIT 1",
        )
        .fetch_one(pool)
        .await
        .unwrap();

        let scratch = tempfile::tempdir().unwrap();
        let dir = scratch.path().join("export");
        let manifest = export(&ctx, &dir).await.unwrap();

        // Every table of the database is there, each with as many rows as the database counts and each file holds.
        let names: Vec<String> = sqlx::query_scalar(
            "SELECT table_name::text FROM information_schema.tables
             WHERE table_schema = 'public' AND table_type = 'BASE TABLE'",
        )
        .fetch_all(pool)
        .await
        .unwrap();
        let exported: BTreeSet<&str> = manifest.tables.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(exported, names.iter().map(String::as_str).collect());
        for table in &manifest.tables {
            let count: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
                "SELECT count(*) FROM public.\"{}\"",
                table.name
            )))
            .fetch_one(pool)
            .await
            .unwrap();
            assert_eq!(i64::try_from(table.rows).unwrap(), count, "{}", table.name);
            let lines = std::fs::read_to_string(dir.join(&table.jsonl.file)).unwrap();
            assert_eq!(i64::try_from(lines.lines().count()).unwrap(), count);
            if count > 0 {
                let csv = std::fs::read_to_string(dir.join(&table.csv.file)).unwrap();
                let records = project_portfolio_management::bulk::csv_parse(&csv).unwrap();
                assert_eq!(
                    i64::try_from(records.len()).unwrap(),
                    count + 1,
                    "{} with its header",
                    table.name
                );
            }
        }

        // The plan's own row is exact in JSON, and cannot run as a formula in the CSV.
        let plans = std::fs::read_to_string(dir.join("tables/plans.jsonl")).unwrap();
        let row = plans
            .lines()
            .map(|line| serde_json::from_str::<Value>(line).unwrap())
            .find(|row| row["pid"] == pid.as_str())
            .unwrap();
        assert_eq!(row["name"], name);
        let plans = std::fs::read_to_string(dir.join("tables/plans.csv")).unwrap();
        assert!(plans.contains("\"'=Leaving, \"\"quoted\"\"\nand on two lines\""));

        assert_whole(&dir);
        let audit = std::fs::read_to_string(dir.join("tables/audit_logs.jsonl")).unwrap();
        assert!(audit.contains("deployment_exported"));
        let file = std::fs::read(dir.join(format!("files/{artifact}"))).unwrap();
        assert_eq!(file, b"kept for the customer");

        // A directory that holds an export is not written over.
        assert!(export(&ctx, &dir).await.is_err());

        // A file lost from the store is named, the rest is exported, and the command fails.
        Store::from_env().remove(&key).unwrap();
        let again = scratch.path().join("again");
        let manifest = export(&ctx, &again).await.unwrap();
        assert!(manifest.missing().iter().any(|f| f.pid == artifact));
        assert!(again.join("SHA256SUMS").is_file());
        let third = scratch.path().join("third");
        let mut vars = Vars::default();
        vars.cli
            .insert("dir".into(), third.display().to_string());
        assert!(DeploymentExport.run(&ctx, &vars).await.is_err());
        assert!(third.join("manifest.json").is_file());
    })
    .await;
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main deployment_export:: -- --ignored`"]
async fn a_credential_is_in_no_file_and_the_manifest_says_so() {
    axa_test::own_process!();
    request::<App, _, _>(|_request, ctx| async move {
        let pool = project_portfolio_management::db::pool(&ctx);
        let secret = "https://hooks.example/a-persons-own";
        for statement in [
            "INSERT INTO notification_sinks (pid, sub, kind, destination, settings, enabled)
             VALUES (gen_random_uuid(), 'person:leaving', 'slack', $1, '{}', true)",
            "INSERT INTO webhook_deliveries (event_id, entity, kind, url, attempts, status, error)
             VALUES (gen_random_uuid(), 'plan', 'created', $1, 1, 'failed', 'cannot reach ' || $1)",
            "INSERT INTO sink_deliveries (pid, sink_pid, notification_pid, status, attempts, next_attempt_at, last_error)
             VALUES (gen_random_uuid(), gen_random_uuid(), gen_random_uuid(), 'failed', 1, now(), 'cannot reach ' || $1)",
            "INSERT INTO axa_idempotency (caller, key, fingerprint, claim, state, body, lease_until, expires_at)
             VALUES ('person:leaving', gen_random_uuid()::text, 'f', gen_random_uuid(), 'done',
                     convert_to($1, 'UTF8'), now(), now())",
        ] {
            sqlx::query(statement)
                .bind(secret)
                .execute(pool)
                .await
                .unwrap();
        }
        let scratch = tempfile::tempdir().unwrap();
        let dir = scratch.path().join("export");
        let manifest = export(&ctx, &dir).await.unwrap();
        let withheld: Vec<(&str, &str)> = manifest
            .tables
            .iter()
            .flat_map(|t| t.withheld.iter().map(|c| (t.name.as_str(), c.as_str())))
            .collect();
        assert_eq!(
            withheld,
            [
                ("axa_idempotency", "body"),
                ("notification_sinks", "destination"),
                ("sink_deliveries", "last_error"),
                ("webhook_deliveries", "url"),
                ("webhook_deliveries", "error"),
            ]
        );
        let in_hex: Vec<String> = secret.bytes().map(|b| format!("{b:02x}")).collect();
        let in_hex = in_hex.concat();
        for table in &manifest.tables {
            assert!(!withheld.iter().any(|(name, column)| *name == table.name
                && table.columns.iter().any(|c| c == column)));
            for file in [&table.jsonl.file, &table.csv.file] {
                let text = std::fs::read_to_string(dir.join(file)).unwrap();
                assert!(!text.contains(secret), "{file}");
                assert!(!text.contains(&in_hex), "{file}");
            }
            if withheld.iter().any(|(name, _)| *name == table.name) {
                assert!(table.rows > 0, "{}: the row itself is there", table.name);
            }
        }
    })
    .await;
}
