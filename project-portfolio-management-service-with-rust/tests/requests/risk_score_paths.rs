//! OF-3: no path changes a risk's score without a row in its history.
//!
//! A trigger writes the row, so a path cannot forget it. The census finds every statement that names `risks` in the
//! source, and the walk goes through each; a new one fails the census until it is added to both. Two statements take the
//! table's name while running, so the census cannot see them: a handover (`controllers/handover.rs`) and the erasure of a
//! person (`controllers/subjects.rs`). Both change only who owns the risk, never its score.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use serde_json::{Value, json};
use serial_test::serial;

/// The files that write `risks`, and how many statements each has. Every one is walked below.
const WRITERS: &[(&str, usize)] = &[
    ("controllers/canvas.rs", 1),
    ("controllers/cost_risk.rs", 1),
    ("controllers/governance.rs", 3),
    ("controllers/schedule_risk.rs", 1),
];

fn rust_files(dir: &Path, into: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("read dir") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            rust_files(&path, into);
        } else if path.extension().is_some_and(|e| e == "rs") {
            into.push(path);
        }
    }
}

/// How many statements in this source write the table `risks`, whatever the case and the line breaks.
fn writes_of_risks(source: &str) -> usize {
    let words: Vec<String> = source
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect();
    let follows = |phrase: &[&str]| words.windows(phrase.len()).filter(|w| *w == phrase).count();
    follows(&["insert", "into", "risks"])
        + follows(&["merge", "into", "risks"])
        + follows(&["update", "risks"])
        + follows(&["update", "only", "risks"])
}

#[test]
fn every_statement_that_writes_a_risk_is_known() {
    assert_eq!(writes_of_risks("INSERT INTO risks\n (pid)"), 1);
    assert_eq!(writes_of_risks("update \"risks\"\n   SET a = 1"), 1);
    assert_eq!(
        writes_of_risks("INSERT INTO risks_kept; SELECT * FROM risks"),
        0
    );
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rust_files(&src, &mut files);
    let found: BTreeMap<String, usize> = files
        .iter()
        .map(|path| {
            let name = path.strip_prefix(&src).expect("under src");
            let source = std::fs::read_to_string(path).expect("read");
            (name.display().to_string(), writes_of_risks(&source))
        })
        .filter(|(_, n)| *n > 0)
        .collect();
    let known: BTreeMap<String, usize> = WRITERS
        .iter()
        .map(|(f, n)| ((*f).to_string(), *n))
        .collect();
    assert_eq!(
        found, known,
        "a path that writes a risk was added or taken out: walk it below, then change WRITERS"
    );
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test -- --ignored`"]
async fn every_path_that_changes_a_score_leaves_a_row() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let db = project_portfolio_management::db::pool(&ctx);
        let sent = async |method: &str, path: &str, body: Value| -> Value {
            let ask = if method == "PUT" { request.put(path) } else { request.post(path) };
            let answer = ask.json(&body).await;
            assert_eq!(answer.status_code(), 200, "{method} {path}: {}", answer.text());
            answer.json()
        };
        // The rows in the history, after checking that the newest of each risk is the score that it has.
        let rows = async |after: &str| -> i64 {
            let apart: Vec<String> = sqlx::query_scalar(
                "SELECT r.title FROM risks r LEFT JOIN LATERAL
                     (SELECT probability, impact, score FROM risk_scores s WHERE s.risk_pid = r.pid ORDER BY id DESC LIMIT 1) last ON TRUE
                 WHERE (last.probability, last.impact, last.score) IS DISTINCT FROM (r.probability, r.impact, r.probability * r.impact)",
            )
            .fetch_all(db)
            .await
            .unwrap();
            assert!(apart.is_empty(), "{after}: the history does not end with the score of {apart:?}");
            sqlx::query_scalar("SELECT COUNT(*) FROM risk_scores").fetch_one(db).await.unwrap()
        };
        let plan = sent("POST", "/api/plans", json!({ "name": "Scores" })).await;
        let plan = plan["pid"].as_str().unwrap().to_string();

        let risk = sent("POST", &format!("/api/plans/{plan}/risks"),
            json!({ "title": "Supplier", "probability": 2, "impact": 2 })).await;
        assert_eq!(rows("created").await, 1);
        let risk = format!("/api/plans/{plan}/risks/{}", risk["pid"].as_str().unwrap());
        sent("PUT", &risk, json!({ "probability": 4 })).await;
        assert_eq!(rows("rescored").await, 2);

        // These three write the risk and leave its score alone, so they leave no row.
        sent("PUT", &format!("{risk}/schedule-impact"), json!({ "probability_percent": 30 })).await;
        sent("PUT", &format!("{risk}/cost-impact"), json!({ "cost_impact_minor": 5000, "cost_currency": "GBP" })).await;
        sent("POST", &format!("{risk}/escalate"), json!({})).await;
        assert_eq!(rows("impacts set, escalated").await, 2);

        let canvas = sent("POST", "/api/canvases", json!({ "template": "swot", "title": "Canvas", "plan_pid": plan })).await;
        let canvas = canvas["pid"].as_str().unwrap().to_string();
        let item = sent("POST", &format!("/api/canvases/{canvas}/items"), json!({ "box": "threats", "body": "New entrant" })).await;
        sent("POST", &format!("/api/canvases/{canvas}/items/{}/promote", item["pid"].as_str().unwrap()),
            json!({ "target": "risk", "probability": 3, "impact": 4 })).await;
        assert_eq!(rows("promoted from a canvas").await, 3);

        // A statement that no path has today: many risks at once, of which one keeps its score.
        sqlx::query("UPDATE risks SET probability = 3").execute(db).await.unwrap();
        assert_eq!(rows("rescored together").await, 4);
    })
    .await;
}
