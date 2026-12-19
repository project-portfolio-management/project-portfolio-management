//! The personal-data inventory stays true to the schema (HD-11).
//!
//! `governance/personal-data-inventory.csv` names every column that can hold
//! personal data, with its class, purpose and retention class. This test reads
//! the entity files (`src/models/_entities/*.rs`) and fails when
//!
//! - a column that **can** hold personal data (by the rule below) is not in the
//!   inventory: a migration added one and nobody decided what it is;
//! - the inventory names a table or column that no longer exists;
//! - a row has an unknown class or retention class, or leaves a field blank;
//! - a retention class used by the inventory is missing from the retention
//!   schedule (`governance/retention-schedule.md`);
//! - a column, in an entity file or a migration, is named for a special-category HR matter (SA-6): this service
//!   is not an HR system, and such a column is refused, not listed.
//!
//! The rule is deliberately broad (it errs towards listing); a column judged not
//! personal is still listed, with class `opaque`, so a change is a decision.
//! No database: this runs in a normal `cargo test`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// Substrings that mark a column name as person-related.
const SUBSTR: &[&str] = &[
    "actor",
    "author",
    "owner",
    "lead",
    "person",
    "email",
    "assignee",
    "recipient",
    "reviewer",
    "approver",
    "requester",
    "facilitator",
    "sponsor",
    "respondent",
    "member",
    "holder",
    "user",
];
/// Exact column names that carry free text or documents.
const EXACT: &[&str] = &[
    "note",
    "notes",
    "comment",
    "comments",
    "body",
    "message",
    "reason",
    "rationale",
    "description",
    "summary",
    "snapshot",
    "payload",
    "data",
    "conditions",
    "filename",
    "label",
    "url",
    "token_hash",
    "previous_body",
    "change_summary",
    "sub",
    "destination",
    "settings",
    "title",
    "pitch",
    "tags",
    "votes",
    "mitigation",
    "value",
    "detail",
    "last_error",
    "error",
    "filters",
    "source_line",
    "candidate",
    "matches",
    "params",
    "name",
    "reference",
];
/// Name endings that mark a reference to a person or a free-text field.
const SUFFIX: &[&str] = &[
    "_ref",
    "_by",
    "_sub",
    "_note",
    "_notes",
    "_reason",
    "_comment",
    "_summary",
    "_body",
    "_rationale",
];

const CLASSES: &[&str] = &[
    "identifier",
    "free_text",
    "structured",
    "credential",
    "opaque",
];
const RETENTION_CLASSES: &[&str] = &[
    "AUD", "OPS", "PPL", "COM", "DOC", "GEN", "CRD", "EVT", "DRV",
];

/// Words a column's name may not hold (SA-6, supplier assurance SA-R6): the reason for an absence or a sickness,
/// health, occupational health, disciplinary matters, grievances and pay grades. A name is split into words at `_`
/// (and at a change to upper case), and each entry here is matched as whole words, so `diagnostics` or `discipline`
/// pass and `sick_days` does not. An absence itself (a date range with no reason) is not refused. The list reads names
/// only: a differently named column is not caught, which is why governance/record-of-processing.md states the rule.
const SPECIAL_CATEGORY_HR: &[&[&str]] = &[
    &["absence", "reason"],
    &["reason", "for", "absence"],
    &["absence", "type"],
    &["absence", "note"],
    &["leave", "reason"],
    &["sick"],
    &["sickness"],
    &["sickleave"],
    &["illness"],
    &["diagnosis"],
    &["diagnoses"],
    &["diagnosed"],
    &["medical"],
    &["health", "condition"],
    &["disability"],
    &["occupational", "health"],
    &["occ", "health"],
    &["disciplinary"],
    &["misconduct"],
    &["grievance"],
    &["pay", "grade"],
    &["paygrade"],
    &["pay", "band"],
    &["afc", "band"],
    &["salary"],
    &["wage"],
    &["wages"],
];

/// The words of a name: split at `_`, `-` and a change from lower to upper case, lower-cased.
fn words(name: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut last_lower = false;
    for c in name.chars() {
        if !c.is_ascii_alphanumeric() {
            if !current.is_empty() {
                out.push(std::mem::take(&mut current));
            }
            last_lower = false;
            continue;
        }
        if c.is_ascii_uppercase() && last_lower && !current.is_empty() {
            out.push(std::mem::take(&mut current));
        }
        last_lower = c.is_ascii_lowercase() || c.is_ascii_digit();
        current.push(c.to_ascii_lowercase());
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

/// The entry of [`SPECIAL_CATEGORY_HR`] a name holds, as words, if any. An entry's last word may be the start of the
/// name's word, so a plural or a longer form (`grievances`, `absence_reasons`, `illnesses`) is found too.
fn special_category(name: &str) -> Option<String> {
    let words = words(name);
    SPECIAL_CATEGORY_HR
        .iter()
        .find(|entry| {
            let last = entry.len() - 1;
            words.windows(entry.len()).any(|w| {
                w.iter()
                    .zip(entry.iter())
                    .enumerate()
                    .all(|(n, (a, b))| if n == last { a.starts_with(b) } else { a == b })
            })
        })
        .map(|entry| entry.join("_"))
}

/// A migration line with its comment and its string literals taken out: a comment may say what a table does not
/// hold, and a literal is a value (a seeded category, a `CHECK` list), not a name.
fn sql_names(line: &str) -> String {
    let code = line.split("--").next().unwrap_or_default();
    code.split('\'').step_by(2).collect::<Vec<_>>().join(" ")
}

fn is_candidate(column: &str) -> bool {
    EXACT.contains(&column)
        || SUFFIX.iter().any(|s| column.ends_with(s))
        || SUBSTR.iter().any(|s| column.contains(s))
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the crate sits inside the repository")
        .to_path_buf()
}

/// `table -> columns` of every entity's `Model`.
fn schema() -> BTreeMap<String, Vec<String>> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/models/_entities");
    let mut out = BTreeMap::new();
    for entry in std::fs::read_dir(&dir).expect("entities directory") {
        let path = entry.expect("entry").path();
        let name = path.file_stem().unwrap().to_string_lossy().to_string();
        if path.extension().is_none_or(|e| e != "rs") || name == "mod" || name == "prelude" {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("read entity");
        let Some(start) = text.find("pub struct Model {") else {
            continue;
        };
        let body = &text[start..];
        let end = body.find("\n}").expect("end of the Model struct");
        let columns: Vec<String> = body[..end]
            .lines()
            .filter_map(|l| {
                let l = l.trim();
                let rest = l.strip_prefix("pub ")?;
                let (col, _) = rest.split_once(':')?;
                Some(col.trim().to_string())
            })
            .collect();
        out.insert(name, columns);
    }
    // Tables made by a raw-SQL migration have no entity file; the columns the inventory names are listed here.
    out.entry("axa_idempotency".to_string())
        .or_insert_with(|| vec!["caller".to_string(), "body".to_string()]);
    out.entry("axa_outbox".to_string())
        .or_insert_with(|| vec!["payload".to_string()]);
    out.entry("axa_outbox_payloads".to_string())
        .or_insert_with(|| vec!["payload".to_string()]);
    out.entry("axa_outbox_attempts".to_string())
        .or_insert_with(|| vec!["by".to_string()]);
    out
}

/// Minimal CSV: quoted fields with `""` escapes, `\n` rows.
fn parse_csv(text: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match (c, quoted) {
            ('"', true) if chars.peek() == Some(&'"') => {
                field.push('"');
                chars.next();
            }
            ('"', true) => quoted = false,
            ('"', false) if field.is_empty() => quoted = true,
            (',', false) => row.push(std::mem::take(&mut field)),
            ('\n', false) => {
                row.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut row));
            }
            _ => field.push(c),
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    rows
}

struct Inventory {
    /// `(table, column)` -> `(class, retention class)`
    rows: BTreeMap<(String, String), (String, String)>,
    blanks: Vec<String>,
}

fn inventory() -> Inventory {
    let path = root().join("governance/personal-data-inventory.csv");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{} is missing: {e}", path.display()));
    let mut rows = BTreeMap::new();
    let mut blanks = Vec::new();
    let mut table = parse_csv(&text).into_iter();
    let header = table.next().expect("a header row");
    assert_eq!(
        header,
        [
            "table",
            "column",
            "class",
            "data_subjects",
            "purpose",
            "retention_class",
            "notes"
        ],
        "the inventory header changed"
    );
    for r in table {
        assert_eq!(r.len(), 7, "malformed inventory row: {r:?}");
        if r.iter().any(|f| f.trim().is_empty()) {
            blanks.push(format!("{}.{}", r[0], r[1]));
        }
        let key = (r[0].clone(), r[1].clone());
        assert!(
            rows.insert(key, (r[2].clone(), r[5].clone())).is_none(),
            "duplicate inventory row {}.{}",
            r[0],
            r[1]
        );
    }
    Inventory { rows, blanks }
}

#[test]
fn every_column_that_can_hold_personal_data_is_in_the_inventory() {
    let inv = inventory();
    let mut missing = Vec::new();
    for (table, columns) in schema() {
        for column in columns.iter().filter(|c| is_candidate(c)) {
            if !inv.rows.contains_key(&(table.clone(), column.clone())) {
                missing.push(format!("{table}.{column}"));
            }
        }
    }
    assert!(
        missing.is_empty(),
        "columns that can hold personal data are not in governance/personal-data-inventory.csv \
         (add a row with its class, purpose and retention class, and review the DPIA): {missing:?}"
    );
}

#[test]
fn the_inventory_names_only_real_columns() {
    let inv = inventory();
    let schema = schema();
    let stale: Vec<String> = inv
        .rows
        .keys()
        .filter(|(t, c)| !schema.get(t).is_some_and(|cols| cols.contains(c)))
        .map(|(t, c)| format!("{t}.{c}"))
        .collect();
    assert!(
        stale.is_empty(),
        "inventory rows name tables or columns that no longer exist: {stale:?}"
    );
}

#[test]
fn every_row_is_complete_and_uses_known_classes() {
    let inv = inventory();
    assert!(inv.blanks.is_empty(), "blank fields in: {:?}", inv.blanks);
    for ((t, c), (class, retention)) in &inv.rows {
        assert!(
            CLASSES.contains(&class.as_str()),
            "{t}.{c}: class {class:?}"
        );
        assert!(
            RETENTION_CLASSES.contains(&retention.as_str()),
            "{t}.{c}: retention class {retention:?}"
        );
    }
}

#[test]
fn the_retention_schedule_defines_every_class_the_inventory_uses() {
    let inv = inventory();
    let text = std::fs::read_to_string(root().join("governance/retention-schedule.md"))
        .expect("governance/retention-schedule.md exists");
    let used: BTreeSet<&str> = inv.rows.values().map(|(_, r)| r.as_str()).collect();
    for class in used {
        assert!(
            text.contains(&format!("| `{class}` |")),
            "retention class {class} is used by the inventory but not defined in the retention schedule"
        );
    }
}

/// Data-subject requests (RG-6) walk `subjects::COLUMNS`. Every identifier column in the inventory
/// must be there, or be excluded with a reason, so a new column that holds a person reference cannot
/// be missed by an export or a pseudonymisation.
#[test]
fn every_identifier_column_is_covered_by_the_data_subject_tools() {
    use project_portfolio_management::subjects::{COLUMNS, EXCLUDED};
    let inv = inventory();
    let covered: BTreeSet<(String, String)> = COLUMNS
        .iter()
        .map(|(t, c)| ((*t).to_string(), (*c).to_string()))
        .chain(
            EXCLUDED
                .iter()
                .map(|(t, c, _)| ((*t).to_string(), (*c).to_string())),
        )
        .collect();
    for ((t, c), (class, _)) in &inv.rows {
        if class == "identifier" {
            assert!(
                covered.contains(&(t.clone(), c.clone())),
                "{t}.{c} is an identifier in the inventory but is neither in subjects::COLUMNS nor subjects::EXCLUDED"
            );
        }
    }
    for (t, c) in &covered {
        let class = inv
            .rows
            .get(&(t.clone(), c.clone()))
            .map(|(class, _)| class.as_str());
        assert_eq!(
            class,
            Some("identifier"),
            "{t}.{c} is in the data-subject tools but is not an identifier in the inventory"
        );
    }
    for (t, c, why) in EXCLUDED {
        assert!(
            !why.trim().is_empty(),
            "{t}.{c} is excluded without a reason"
        );
    }
}

/// Every JSON column an erasure searches for a person is in the inventory as one that can hold a reference (AU-120).
#[test]
fn every_document_an_erasure_searches_is_in_the_inventory() {
    let inv = inventory();
    for (t, c) in project_portfolio_management::subjects::DOCUMENTS {
        let class = inv
            .rows
            .get(&((*t).to_string(), (*c).to_string()))
            .map(|(class, _)| class.as_str());
        assert!(
            matches!(class, Some("structured" | "free_text")),
            "{t}.{c} is in subjects::DOCUMENTS but the inventory has it as {class:?}"
        );
    }
}

/// SA-6: no column is named for a special-category HR matter. Entity files give the columns the service reads;
/// the migrations give every identifier the database was told, so a table with no entity file is covered too.
#[test]
fn no_column_is_named_for_a_special_category_hr_matter() {
    let mut found = Vec::new();
    for (table, columns) in schema() {
        for column in columns {
            if let Some(fragment) = special_category(&column) {
                found.push(format!("{table}.{column} ({fragment})"));
            }
        }
    }
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("migration/migrations");
    let mut read = 0;
    for entry in std::fs::read_dir(&dir).expect("migrations directory") {
        let path = entry.expect("entry").path();
        if path.extension().is_none_or(|e| e != "sql") {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("read migration");
        read += 1;
        for line in text.lines() {
            let code = sql_names(line);
            for word in code.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
                if let Some(fragment) = special_category(word) {
                    found.push(format!(
                        "{}: {word} ({fragment})",
                        path.file_name().unwrap().to_string_lossy()
                    ));
                }
            }
        }
    }
    assert!(read > 100, "the migrations were read: {read}");
    assert!(
        found.is_empty(),
        "a column is named for a special-category HR matter, which this service does not hold \
         (supplier assurance SA-R6; governance/record-of-processing.md): {found:?}"
    );
}

/// The rule finds what it is for and leaves ordinary names alone.
#[test]
fn the_special_category_rule_finds_planted_names_and_no_others() {
    for bad in [
        "absence_reason",
        "sickness_note",
        "sick_days",
        "is_sick",
        "occupational_health_referral",
        "disciplinary_stage",
        "grievance_pid",
        "pay_grade",
        "Salary_Band",
        "medical_note",
        "reason_for_absence",
        "leave_reason",
        "sickLeave",
        "health_condition",
        "disability_flag",
        "afc_band",
        "hourly_wage",
        "misconduct_finding",
        "grievances",
        "absence_reasons",
        "illnesses",
        "diagnosed_on",
    ] {
        assert!(special_category(bad).is_some(), "{bad} should be refused");
    }
    for fine in [
        "absence_from",
        "available_from",
        "person_ref",
        "schedule_health",
        "grade",
        "discipline",
        "rate_per_hour_minor",
        "note",
        "diagnostics",
        "secretary_ref",
        "leave_type",
        "health_check_at",
    ] {
        assert!(special_category(fine).is_none(), "{fine} should pass");
    }
    // A literal is a value, not a name; a comment is not code.
    let check = sql_names("CHECK (category IN ('salary', 'medical_devices')) -- no sickness here");
    assert!(
        !check.contains("salary") && !check.contains("medical") && !check.contains("sickness"),
        "{check}"
    );
    assert!(sql_names("ALTER TABLE people ADD COLUMN sick_days int").contains("sick_days"));
}
