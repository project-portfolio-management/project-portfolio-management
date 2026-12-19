//! Data-subject requests (RG-6): export everything held about a person; preview and apply a
//! pseudonymisation that keeps every form of the reference consistent, keeps other people's rows,
//! reaches the protected audit trail only inside its own transaction, and is idempotent.
//!
//! `#[ignore]`d: needs PostgreSQL; run with `cargo test -- --ignored`.

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use serde_json::{Value, json};
use serial_test::serial;
use sqlx::Row;

const ADA: &str = "3f2c6b7e-0000-4000-8000-00000000000a";
const BOB: &str = "3f2c6b7e-0000-4000-8000-00000000000b";

async fn count(db: project_portfolio_management::db::Counted<&sqlx::PgPool>, sql: &str) -> i64 {
    sqlx::query(sqlx::AssertSqlSafe(sql.to_string()))
        .fetch_optional(db)
        .await
        .expect("query")
        .expect("row")
        .try_get::<i64, _>("n")
        .expect("n")
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_person_is_exported_and_pseudonymised_everywhere_and_nobody_else_is_touched() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        // A plan with a task assigned to Ada (person: form), a risk owned by Bob, and audit rows:
        // one by Ada (bare subject), one by Bob.
        let plan: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Apollo" }))
            .await
            .json();
        let p = plan["pid"].as_str().unwrap().to_string();
        request
            .post(&format!("/api/plans/{p}/tasks"))
            .json(&json!({ "title": "Wire it", "assignee_ref": format!("person:{ADA}") }))
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/plans/{p}/risks"))
            .json(&json!({ "title": "R", "probability": 2, "impact": 2,
                           "owner_ref": format!("person:{BOB}") }))
            .await
            .assert_status_ok();
        for (actor, action) in [(ADA, "ada_did_a_thing"), (BOB, "bob_did_a_thing")] {
            sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
                "INSERT INTO audit_logs (entity_pid, action, actor, created_at, updated_at) \
                 VALUES (gen_random_uuid(), '{action}', '{actor}', now(), now())"
            ))).execute(db)
            .await
            .expect("audit seed");
        }

        // Export finds Ada in both forms and not Bob.
        let export: Value = request
            .get(&format!("/api/admin/subjects/person:{ADA}"))
            .await
            .json();
        let tables: Vec<&str> = export["tables"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["table"].as_str().unwrap())
            .collect();
        assert!(tables.contains(&"tasks"), "{tables:?}");
        assert!(tables.contains(&"audit_logs"), "{tables:?}");
        assert!(!tables.contains(&"risks"), "Bob's risk is not Ada's: {tables:?}");
        assert!(export["total_rows"].as_i64().unwrap() >= 2);

        // A preview changes nothing.
        let preview: Value = request
            .post(&format!("/api/admin/subjects/{ADA}/pseudonymise"))
            .await
            .json();
        assert_eq!(preview["applied"], false);
        assert!(preview["total_rows"].as_i64().unwrap() >= 2);
        let pseudonym = preview["pseudonym"].as_str().unwrap().to_string();
        assert_eq!(
            count(db, &format!("SELECT COUNT(*) AS n FROM tasks WHERE assignee_ref = 'person:{ADA}'")).await,
            1
        );

        // Applying replaces both forms, keeps each form's shape, leaves Bob alone.
        let done: Value = request
            .post(&format!("/api/admin/subjects/person:{ADA}/pseudonymise?apply=true"))
            .await
            .json();
        assert_eq!(done["applied"], true);
        assert_eq!(done["pseudonym"], pseudonym.as_str());
        assert_eq!(
            count(db, &format!("SELECT COUNT(*) AS n FROM tasks WHERE assignee_ref = 'person:{pseudonym}'")).await,
            1
        );
        assert_eq!(
            count(db, &format!("SELECT COUNT(*) AS n FROM audit_logs WHERE actor = '{pseudonym}' AND action = 'ada_did_a_thing'")).await,
            1,
            "the audit actor is pseudonymised in its bare form"
        );
        assert_eq!(count(db, &format!("SELECT COUNT(*) AS n FROM audit_logs WHERE actor = '{ADA}'")).await, 0);
        assert_eq!(count(db, &format!("SELECT COUNT(*) AS n FROM risks WHERE owner_ref = 'person:{BOB}'")).await, 1);
        assert_eq!(count(db, &format!("SELECT COUNT(*) AS n FROM audit_logs WHERE actor = '{BOB}'")).await, 1);

        // The original reference no longer appears in the audit row that records this very act.
        assert_eq!(
            count(db, &format!("SELECT COUNT(*) AS n FROM audit_logs WHERE snapshot::text LIKE '%{ADA}%' AND action LIKE 'subject_%'")).await,
            0
        );
        // The audit guard is back on: an ordinary update is still refused.
        assert!(sqlx::raw_sql("UPDATE audit_logs SET action = 'x' WHERE action = 'bob_did_a_thing'").execute(db)
            .await
            .is_err());

        // Idempotent: nothing of Ada's is left, and the pseudonym itself is refused as input.
        let again: Value = request
            .post(&format!("/api/admin/subjects/{ADA}/pseudonymise?apply=true"))
            .await
            .json();
        assert_eq!(again["total_rows"], 0);
        assert_eq!(
            request
                .post(&format!("/api/admin/subjects/{pseudonym}/pseudonymise?apply=true"))
                .await
                .status_code(),
            422
        );
        // The export of the old reference is now empty.
        let after: Value = request.get(&format!("/api/admin/subjects/{ADA}")).await.json();
        assert_eq!(after["total_rows"], 0);
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_blocked_change_rolls_back_everything_and_says_so() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let plan: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Apollo" }))
            .await
            .json();
        let p = plan["pid"].as_str().unwrap().to_string();
        // Ada is assigned a task, and holds "R" on another task in a RACI row.
        let assigned: Value = request
            .post(&format!("/api/plans/{p}/tasks"))
            .json(&json!({ "title": "Assigned", "assignee_ref": format!("person:{ADA}") }))
            .await
            .json();
        let assigned = assigned["pid"].as_str().unwrap().to_string();
        let shared: Value = request
            .post(&format!("/api/plans/{p}/tasks"))
            .json(&json!({ "title": "Shared" }))
            .await
            .json();
        let shared = shared["pid"].as_str().unwrap().to_string();
        request
            .put(&format!("/api/plans/{p}/tasks/{shared}/raci"))
            .json(&json!({ "assignments": [{ "person_ref": format!("person:{ADA}"), "roles": "R" }] }))
            .await
            .assert_status_ok();
        sqlx::raw_sql(
            "CREATE FUNCTION test_refuse() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN RAISE EXCEPTION 'no'; END $$;
             CREATE TRIGGER test_refuse BEFORE UPDATE ON raci_assignments FOR EACH ROW EXECUTE FUNCTION test_refuse();",
        )
        .execute(db)
        .await
        .expect("a rule that refuses the change");
        let refused = request
            .post(&format!("/api/admin/subjects/{ADA}/pseudonymise?apply=true"))
            .await;
        sqlx::raw_sql("DROP TRIGGER test_refuse ON raci_assignments; DROP FUNCTION test_refuse();")
            .execute(db)
            .await
            .expect("the rule goes");
        assert_eq!(refused.status_code(), 409, "{}", refused.text());

        // All or nothing: Ada's other rows were not changed either, and no audit row says it happened.
        assert_eq!(
            count(db, &format!("SELECT COUNT(*) AS n FROM tasks WHERE pid = '{assigned}' AND assignee_ref = 'person:{ADA}'")).await,
            1
        );
        assert_eq!(
            count(db, &format!("SELECT COUNT(*) AS n FROM raci_assignments WHERE person_ref = 'person:{ADA}' AND deleted_at IS NULL")).await,
            1
        );
        assert_eq!(
            count(db, "SELECT COUNT(*) AS n FROM audit_logs WHERE action = 'subject_pseudonymised'").await,
            0
        );
    })
    .await;
}

/// A person recorded again after an erasure can be erased again, where a table allows one row for each person (AU-121).
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_person_can_be_erased_twice() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let subject = uuid::Uuid::new_v4();
        let url = format!("/api/admin/subjects/{ADA}/pseudonymise");
        let preview: Value = request.post(&url).await.json();
        let pseudonym = preview["pseudonym"].as_str().unwrap().to_string();
        for round in 1..=3 {
            sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
                "INSERT INTO watchers (pid, subject_kind, subject_pid, sub) VALUES
                     (gen_random_uuid(), 'plan', '{subject}', '{ADA}'), (gen_random_uuid(), 'plan', gen_random_uuid(), '{ADA}');
                 INSERT INTO timesheet_weeks (pid, person_ref, week_start, status) VALUES (gen_random_uuid(), 'person:{ADA}', '2026-12-14', 'submitted');
                 INSERT INTO person_availabilities (pid, person_ref, from_date, to_date, max_percent) VALUES
                     (gen_random_uuid(), 'person:{ADA}', '2026-12-14', '2026-12-18', 50);"
            )))
            .execute(db)
            .await
            .expect("recorded again");
            let preview: Value = request.post(&url).await.json();
            let done: Value = request.post(&format!("{url}?apply=true")).await.json();
            assert_eq!((&done["applied"], &done["changed"]), (&json!(true), &preview["changed"]), "{done}");
            assert_eq!(count(db, &format!("SELECT COUNT(*) AS n FROM watchers WHERE sub = '{ADA}'")).await, 0);
            assert_eq!(count(db, "SELECT COUNT(*) AS n FROM watchers").await, 2 * round, "no row is lost");
            // The row that has no rival keeps the stable pseudonym; the one that has gets a reference of its own.
            assert_eq!(
                count(db, &format!("SELECT COUNT(*) AS n FROM watchers WHERE sub = '{pseudonym}'")).await,
                round + 1
            );
            assert_eq!(
                count(db, &format!("SELECT COUNT(*) AS n FROM timesheet_weeks WHERE person_ref = 'person:{pseudonym}'")).await,
                1
            );
            assert_eq!(
                count(db, "SELECT COUNT(*) AS n FROM timesheet_weeks WHERE person_ref ~ '^person:[0-9a-f-]{36}$'").await,
                round
            );
            // Ranges of one person may not overlap, so these too are nobody's together any more.
            assert_eq!(
                count(db, &format!("SELECT COUNT(*) AS n FROM person_availabilities WHERE person_ref = 'person:{pseudonym}'")).await,
                1
            );
            assert_eq!(
                count(db, "SELECT COUNT(*) AS n FROM person_availabilities WHERE person_ref ~ '^person:[0-9a-f-]{36}$'").await,
                round
            );
        }
    })
    .await;
}

/// Sets the erasure policy for one test and clears it again, even when the test fails.
struct PolicyGuard;

impl PolicyGuard {
    fn set(value: &str) -> Self {
        // SAFETY: the request tests run one at a time (`#[serial]`, `--test-threads=1`).
        unsafe { std::env::set_var("PROJECT_PORTFOLIO_MANAGEMENT_ERASURE_POLICY", value) };
        Self
    }
}

impl Drop for PolicyGuard {
    fn drop(&mut self) {
        // SAFETY: as above.
        unsafe { std::env::remove_var("PROJECT_PORTFOLIO_MANAGEMENT_ERASURE_POLICY") };
    }
}

/// WW-1.8: a deployment that chooses `delete` gets the person's own rows deleted and every other
/// reference replaced by one that links to nothing; shared records stay; a typo in the setting
/// refuses the erasure; unset, `/erase` pseudonymises.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_deployment_can_choose_to_delete_instead_of_pseudonymise() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let plan: Value = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Apollo" }))
            .await
            .json();
        let p = plan["pid"].as_str().unwrap().to_string();
        let task: Value = request
            .post(&format!("/api/plans/{p}/tasks"))
            .json(&json!({ "title": "Wire it", "assignee_ref": format!("person:{ADA}") }))
            .await
            .json();
        let t = task["pid"].as_str().unwrap().to_string();
        for who in [ADA, BOB] {
            sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
                "INSERT INTO watchers (pid, subject_kind, subject_pid, sub) VALUES (gen_random_uuid(), 'plan', '{p}', '{who}'); \
                 INSERT INTO notifications (pid, recipient_ref, subject_kind, subject_pid, kind, message) \
                 VALUES (gen_random_uuid(), 'person:{who}', 'plan', '{p}', 'note', 'hello')"
            ))).execute(db)
            .await
            .expect("seed");
        }
        sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
            "INSERT INTO audit_logs (entity_pid, action, actor, created_at, updated_at) \
             VALUES (gen_random_uuid(), 'ada_did_a_thing', '{ADA}', now(), now())"
        ))).execute(db)
        .await
        .expect("audit seed");

        // Ada's own view names them too: it is deleted, so it is not counted a second time as changed.
        sqlx::query("INSERT INTO saved_views (pid, sub, name, route, filter, sort, columns) VALUES (gen_random_uuid(), $1, 'Mine', '/tasks', $2, '[]', '[]')")
            .bind(ADA)
            .bind(json!({ "assignee_ref": format!("person:{ADA}") }))
            .execute(db)
            .await
            .expect("a view");

        // Unset, /erase is the default policy.
        let preview: Value = request
            .post(&format!("/api/admin/subjects/{ADA}/erase"))
            .await
            .json();
        assert_eq!(preview["policy"], "pseudonymise");
        assert!(preview["pseudonym"].is_string(), "{preview}");

        {
            let _bad = PolicyGuard::set("purge");
            let refused = request
                .post(&format!("/api/admin/subjects/{ADA}/erase?apply=true"))
                .await;
            assert_eq!(refused.status_code(), 503, "{}", refused.text());
        }

        let _policy = PolicyGuard::set("delete");
        let preview: Value = request
            .post(&format!("/api/admin/subjects/{ADA}/erase"))
            .await
            .json();
        assert_eq!(preview["applied"], false);
        assert_eq!(preview["policy"], "delete");
        assert!(preview.get("pseudonym").is_none(), "{preview}");
        assert_eq!(
            count(db, &format!("SELECT COUNT(*) AS n FROM watchers WHERE sub = '{ADA}'")).await,
            1,
            "a preview deletes nothing"
        );

        let done: Value = request
            .post(&format!("/api/admin/subjects/person:{ADA}/erase?apply=true"))
            .await
            .json();
        assert_eq!(done["applied"], true, "{done}");
        for part in ["changed", "deleted", "total_rows"] {
            assert_eq!(done[part], preview[part], "the preview counted the same {part}");
        }
        let deleted: Vec<&str> = done["deleted"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| d["table"].as_str().unwrap())
            .collect();
        assert!(deleted.contains(&"watchers") && deleted.contains(&"notifications"), "{deleted:?}");

        // Ada's own rows are gone, Bob's are not.
        assert_eq!(count(db, &format!("SELECT COUNT(*) AS n FROM watchers WHERE sub = '{ADA}'")).await, 0);
        assert_eq!(
            count(db, &format!("SELECT COUNT(*) AS n FROM notifications WHERE recipient_ref = 'person:{ADA}'")).await,
            0
        );
        assert_eq!(count(db, &format!("SELECT COUNT(*) AS n FROM watchers WHERE sub = '{BOB}'")).await, 1);
        // The task and the audit row stay, pointing at a reference that is not Ada and not her pseudonym.
        let salt = std::env::var("PROJECT_PORTFOLIO_MANAGEMENT_PSEUDONYM_SALT").unwrap_or_default();
        let pseudo = project_portfolio_management::subjects::pseudonym(ADA, &salt);
        let row = sqlx::query(sqlx::AssertSqlSafe(format!("SELECT assignee_ref FROM tasks WHERE pid = '{t}'"))).fetch_optional(db)
            .await
            .unwrap()
            .unwrap();
        let now_ref: String = row.try_get("assignee_ref").unwrap();
        assert!(now_ref.starts_with("person:"), "{now_ref}");
        assert_ne!(now_ref, format!("person:{ADA}"));
        assert_ne!(now_ref, format!("person:{pseudo}"), "delete is not the stable pseudonym");
        assert_eq!(
            count(db, &format!("SELECT COUNT(*) AS n FROM audit_logs WHERE actor = '{ADA}'")).await,
            0
        );
        assert_eq!(
            count(db, "SELECT COUNT(*) AS n FROM audit_logs WHERE action = 'ada_did_a_thing'").await,
            1,
            "the audit row itself stays"
        );
        assert_eq!(
            count(db, "SELECT COUNT(*) AS n FROM audit_logs WHERE action = 'subject_erased'").await,
            1
        );
    })
    .await;
}

/// A person is erased from the records that take no other change, and those take no other change even then (AU-117).
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_person_is_erased_from_every_append_only_record() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        // Each table with a reference to a person, and something of it that must never change.
        let records = [
            ("escalation_events", "actor", "level = 9"),
            ("framework_versions", "created_by", "name = 'changed'"),
            ("process_execution_logs", "actor", "event = 'step_failed'"),
            ("process_versions", "created_by", "version = 9"),
            ("process_versions", "created_by", "steps = '[]'"),
            (
                "process_versions",
                "created_by",
                "steps = REPLACE(steps::text, 'Sign', 'Pay')::json",
            ),
        ];
        sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
            "INSERT INTO escalation_events (pid, escalation_pid, event, level, actor)
                 VALUES (gen_random_uuid(), gen_random_uuid(), 'raised', 1, '{ADA}');
             INSERT INTO framework_versions (framework_pid, version, name, created_by)
                 VALUES (gen_random_uuid(), 1, 'First', '{ADA}');
             INSERT INTO process_execution_logs (pid, execution_pid, event, actor)
                 VALUES (gen_random_uuid(), gen_random_uuid(), 'execution_started', '{ADA}');
             INSERT INTO process_versions (pid, process_pid, version, steps, created_by)
                 VALUES (gen_random_uuid(), gen_random_uuid(), 1,
                         '[{{\"kind\":\"approve\",\"person_ref\":\"person:{ADA}\",\"title\":\"Sign\"}},
                           {{\"kind\":\"notify\",\"person_ref\":\"person:{BOB}\",\"title\":\"Tell\"}}]', '{ADA}');"
        )))
        .execute(db)
        .await
        .expect("seed");

        let done = request.post(&format!("/api/admin/subjects/{ADA}/pseudonymise?apply=true")).await;
        done.assert_status_ok();
        let pseudonym = done.json::<Value>()["pseudonym"].as_str().unwrap().to_string();
        for (table, column, change) in records {
            let here = format!("SELECT COUNT(*) AS n FROM {table} WHERE {column} = '{pseudonym}'");
            assert_eq!(count(db, &here).await, 1, "{table}");
            // Neither the person outside an erasure, nor anything else within one.
            for (erasing, set) in [("off", format!("{column} = 'x'")), ("on", change.to_string())] {
                let mut tx = project_portfolio_management::db::begin(&ctx).await.unwrap();
                sqlx::raw_sql(sqlx::AssertSqlSafe(format!("SELECT set_config('ppm.audit_pseudonymise', '{erasing}', true)")))
                    .execute(tx.conn())
                    .await
                    .unwrap();
                let refused = sqlx::raw_sql(sqlx::AssertSqlSafe(format!("UPDATE {table} SET {set} WHERE {column} = '{pseudonym}'")))
                    .execute(tx.conn())
                    .await;
                assert!(refused.is_err(), "{table}: {set} with the setting {erasing}");
            }
        }

        // The next such record: a guard on a table that names people must know of the erasure.
        let tables: Vec<&str> = project_portfolio_management::subjects::COLUMNS.iter().map(|(t, _)| *t).collect();
        let deaf: Vec<(String, String)> = sqlx::query_as(
            "SELECT DISTINCT c.relname::text, p.proname::text
             FROM pg_trigger t JOIN pg_class c ON c.oid = t.tgrelid JOIN pg_proc p ON p.oid = t.tgfoid
             WHERE NOT t.tgisinternal AND t.tgtype & 16 <> 0 AND c.relname = ANY($1)
               AND p.prosrc LIKE '%RAISE EXCEPTION%' AND p.prosrc NOT LIKE '%ppm.audit_pseudonymise%'
             ORDER BY 1",
        )
        .bind(&tables)
        .fetch_all(db)
        .await
        .unwrap();
        // This one refuses only a change of the text, its summary, version or document.
        assert_eq!(
            deaf,
            [(
                "document_versions".to_string(),
                "document_versions_guard".to_string()
            )]
        );
    })
    .await;
}

/// A person named inside a document, as a plan's lead or in a step of a process, is exported and erased too (AU-120).
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn a_person_named_inside_a_document_is_exported_and_erased() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let made = request
            .post("/api/plans")
            .json(&json!({ "kind": "Project", "name": "Led", "lead_ref": format!("person:{ADA}") }))
            .await;
        made.assert_status_ok();
        let plan = made.json::<Value>()["pid"].as_str().unwrap().to_string();
        let steps = json!([
            { "kind": "approve", "person_ref": format!("worker:{ADA}"), "title": "Sign" },
            { "kind": "approve", "person_ref": format!("person:{BOB}"), "title": format!("person:{ADA}") },
            { "kind": "notify", "person_ref": format!("person:{BOB}"), "title": "Tell" },
        ]);
        sqlx::query("INSERT INTO process_versions (pid, process_pid, version, steps) VALUES (gen_random_uuid(), gen_random_uuid(), 1, $1)")
            .bind(&steps)
            .execute(db)
            .await
            .expect("a process");
        sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
            "INSERT INTO automations (pid, name, trigger_kind, actions) VALUES (gen_random_uuid(), 'Assign', 'task_moved',
                 '[{{\"action_kind\":\"assign\",\"action_value\":{{\"assignee_ref\":\"person:{ADA}\"}}}}]');
             INSERT INTO automation_runs (pid, automation_pid, subject_kind, subject_pid, outcome, detail)
                 VALUES (gen_random_uuid(), gen_random_uuid(), 'task', gen_random_uuid(), 'applied',
                 '{{\"from\":\"person:{BOB}\",\"to\":\"person:{ADA}\"}}');
             INSERT INTO scheduled_actions (pid, subject_kind, subject_pid, action_kind, payload, due_at)
                 VALUES (gen_random_uuid(), 'task', gen_random_uuid(), 'notify',
                 '{{\"recipient_ref\":\"person:{ADA}\",\"message\":\"Look\"}}', now() + interval '9 days');
             INSERT INTO merge_records (main_pid, duplicate_pid, transferred)
                 VALUES (gen_random_uuid(), gen_random_uuid(), '{{\"name\":\"Old\",\"lead_ref\":\"person:{ADA}\"}}');"
        )))
        .execute(db)
        .await
        .expect("documents");

        let export: Value = request.get(&format!("/api/admin/subjects/{ADA}")).await.json();
        let rows = |table: &str, column: &str| {
            let found = export["tables"].as_array().unwrap().iter();
            found.clone().find(|t| t["table"] == table && t["column"] == column).map(|t| t["rows"].clone())
        };
        assert_eq!(rows("plans", "data"), Some(json!([{ "pid": plan, "name": "Led", "lead_ref": format!("person:{ADA}") }])));
        let step = rows("process_versions", "steps").expect("the step");
        assert_eq!(step.as_array().unwrap().len(), 2, "the step, and a title that reads like a reference");
        assert_eq!((&step[0]["at"], &step[0]["in"]), (&json!("0.person_ref"), &steps[0]), "Bob's step is not there");
        // What an automation does, did and will do, and the copy a merge kept.
        for (table, column) in [("automations", "actions"), ("automation_runs", "detail"), ("scheduled_actions", "payload"), ("merge_records", "transferred")] {
            assert_eq!(rows(table, column).map(|r| r.as_array().unwrap().len()), Some(1), "{table}.{column}");
        }

        let url = format!("/api/admin/subjects/{ADA}/pseudonymise");
        let preview: Value = request.post(&url).await.json();
        let done: Value = request.post(&format!("{url}?apply=true")).await.json();
        assert_eq!(done["changed"], preview["changed"], "the preview counted the same");
        let pseudonym = done["pseudonym"].as_str().unwrap();
        let read: Value = request.get(&format!("/api/plans/{plan}")).await.json();
        assert_eq!(read["lead_ref"], json!(format!("person:{pseudonym}")));
        let stored: Value = sqlx::query_scalar("SELECT steps FROM process_versions").fetch_one(db).await.unwrap();
        let mut expected = steps;
        expected[0]["person_ref"] = json!(format!("worker:{pseudonym}"));
        assert_eq!(stored, expected, "only the one reference changed");
        let sent: String = sqlx::query_scalar("SELECT payload ->> 'recipient_ref' FROM scheduled_actions").fetch_one(db).await.unwrap();
        assert_eq!(sent, format!("person:{pseudonym}"), "the reminder goes to nobody");
        let detail: Value = sqlx::query_scalar("SELECT detail FROM automation_runs").fetch_one(db).await.unwrap();
        assert_eq!(detail, json!({ "from": format!("person:{BOB}"), "to": format!("person:{pseudonym}") }));
        // The plan's digests cover the new text, so the integrity check does not report the erasure.
        let report: Value = request.get("/api/compliance/records/verify?limit=1000").await.json();
        assert_eq!((&report["intact"], &report["sha3_intact"]), (&report["records"], &report["records"]), "{report}");
        let again: Value = request.get(&format!("/api/admin/subjects/{ADA}")).await.json();
        assert_eq!(again["total_rows"], 1, "the title is free text and stays: {again}");
    })
    .await;
}

/// Every JSON column was looked at, and is either searched for a person or left out for a reason (AU-120).
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn every_json_column_is_searched_or_left_out_for_a_reason() {
    use project_portfolio_management::subjects::{DOCUMENTS, DOCUMENTS_EXCLUDED};
    request::<App, _, _>(|_request, ctx| async move {
        let held: Vec<(String, String)> = sqlx::query_as(
            "SELECT table_name::text, column_name::text FROM information_schema.columns
             WHERE table_schema = 'public' AND data_type IN ('json', 'jsonb')",
        )
        .fetch_all(project_portfolio_management::db::pool(&ctx))
        .await
        .unwrap();
        let mut held: Vec<(&str, &str)> =
            held.iter().map(|(t, c)| (t.as_str(), c.as_str())).collect();
        let mut known: Vec<(&str, &str)> = DOCUMENTS.to_vec();
        known.extend(DOCUMENTS_EXCLUDED.iter().map(|(t, c, _)| (*t, *c)));
        held.sort_unstable();
        known.sort_unstable();
        assert_eq!(held, known);
    })
    .await;
}
