//! AU-81: a limit on what a person writes is counted in characters, as its message says, not in bytes.

use std::path::{Path, PathBuf};

use axa_test::prelude::*;
use project_portfolio_management::app::App;
use project_portfolio_management::validation::MAX_TEXT_LEN;
use serde_json::json;
use serial_test::serial;

/// What a limit on text is named after. One on a count of things (`MAX_ITEMS`) or on a size (`MAX_BYTES`) is not.
const TEXT: [&str; 12] = [
    "BODY",
    "CLAIM",
    "COMMENT",
    "ITEM",
    "LABEL",
    "MINUTES",
    "NAME",
    "NARRATIVE",
    "NOTE",
    "REASON",
    "TEXT",
    "TITLE",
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

/// The limit a length in bytes is compared with at `rest` (what follows `.len()`), if it is one on text.
fn text_limit(rest: &str) -> Option<&str> {
    let rest = rest.trim_start();
    let limit = [">=", "<=", ">", "<"]
        .iter()
        .find_map(|sign| rest.strip_prefix(sign))?
        .trim_start();
    let end = limit
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == ':'))
        .unwrap_or(limit.len());
    let name = limit[..end].rsplit("::").next()?;
    name.split('_')
        .any(|word| TEXT.contains(&word))
        .then_some(name)
}

#[test]
fn no_text_limit_counts_bytes() {
    assert_eq!(
        text_limit(" > crate::validation::MAX_TEXT_LEN {"),
        Some("MAX_TEXT_LEN")
    );
    assert_eq!(text_limit("\n        > MAX_NAME_LEN"), Some("MAX_NAME_LEN"));
    assert_eq!(text_limit(" > MAX_ITEMS {"), None);
    assert_eq!(text_limit(" == 3"), None);
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    for dir in ["src", "domain/src"] {
        rust_files(&root.join(dir), &mut files);
    }
    let mut faults = Vec::new();
    for path in &files {
        let source = std::fs::read_to_string(path).expect("read source");
        for (at, call) in source.match_indices(".len()") {
            if let Some(limit) = text_limit(&source[at + call.len()..]) {
                let line = source[..at].matches('\n').count() + 1;
                faults.push(format!("{}:{line}: {limit}", path.display()));
            }
        }
    }
    assert!(
        faults.is_empty(),
        "count characters (`validation::too_long`): {faults:#?}"
    );
}

/// Text of two-byte characters is taken up to the limit in characters, and refused one over it.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL); run with `cargo test --test main text_limits:: -- --ignored`"]
async fn a_title_may_have_as_many_accented_letters_as_plain_ones() {
    request::<App, _, _>(|request, ctx| async move {
        for (length, status) in [(MAX_TEXT_LEN, 200), (MAX_TEXT_LEN + 1, 422)] {
            let title = "ŵ".repeat(length);
            let answer = request
                .post("/api/objectives")
                .json(&json!({ "title": title, "period": "2026" }))
                .await;
            assert_eq!(answer.status_code(), status, "{length}: {}", answer.text());
            let kept: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM objectives WHERE title = $1")
                .bind(&title)
                .fetch_one(project_portfolio_management::db::pool(&ctx))
                .await
                .expect("count");
            assert_eq!(kept > 0, status == 200, "{length}");
        }
    })
    .await;
}
