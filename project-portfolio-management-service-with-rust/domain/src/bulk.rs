//! Bulk import / export of plans (T-8): the pure codecs and rules.
//! DB-free, unit-tested. The design is `spec/bulk-import-export.md`.
//!
//! **Two lossless formats.** JSONL is one plan object per line; CSV is
//! RFC 4180 with every repeated or nested field (`alternate_names`, `goals`,
//! `keywords`, `tags`, `identifiers`, `same_as`, `relationships`) as **compact
//! JSON in its cell**, so a CSV round-trips a plan exactly as JSONL does.
//!
//! **One bad row never aborts a load.** Every problem becomes a [`RowError`]
//! (`row_number, source_line, field, code, message`); the job's counters always
//! reconcile: `created + updated + unchanged + queued_for_review + failed ==
//! total`. The error report names the offending *field* and never echoes the
//! source value, so it can be shared without leaking personal data.

use project_portfolio_management_matcher::Plan;
use serde::Serialize;
use serde_json::{Map, Value};
use uuid::Uuid;

/// The CSV columns, in order. `pid` is the stable key on re-import.
pub const CSV_COLUMNS: &[&str] = &[
    "pid",
    "kind",
    "name",
    "alternate_names",
    "code",
    "owner_org_id",
    "owner_org_name",
    "lead_ref",
    "parent_ref",
    "status",
    "phase",
    "goals",
    "start_date",
    "target_date",
    "keywords",
    "tags",
    "identifiers",
    "same_as",
    "in_language",
    "relationships",
];

/// Columns whose cell is always compact JSON.
const JSON_COLUMNS: &[&str] = &[
    "alternate_names",
    "goals",
    "keywords",
    "tags",
    "identifiers",
    "same_as",
    "relationships",
];

/// Columns whose cell is text, taken as written: outer spaces are kept, and text that looks like JSON (`[2026]`,
/// `{draft}`) stays text (AU-95).
const TEXT_COLUMNS: &[&str] = &["name", "owner_org_name", "lead_ref"];

/// Text columns that are a row's natural key: never read as JSON, but trimmed, because the key a row is matched by
/// is the trimmed text (`keys_of`) and the stored value is compared exactly; a kept space made a second import of
/// the same file miss the plan the first one made.
const KEY_COLUMNS: &[&str] = &["code", "owner_org_id"];

/// Cap on rows in one import.
pub const MAX_ROWS: usize = 100_000;

/// One problem with one source row.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct RowError {
    /// 1-based ordinal among data rows.
    pub row_number: usize,
    /// The physical line the row starts on (differs for multi-line CSV cells
    /// and because of the CSV header).
    pub source_line: usize,
    /// The offending field, or empty for a whole-row failure.
    pub field: String,
    /// A stable machine code.
    pub code: &'static str,
    /// A message for people; never contains the source value.
    pub message: String,
}

/// The error report as CSV: `row_number,source_line,field,code,message`.
#[must_use]
pub fn errors_csv(errors: &[RowError]) -> String {
    let mut out = String::from("row_number,source_line,field,code,message\n");
    for e in errors {
        out.push_str(&csv_row(&[
            e.row_number.to_string(),
            e.source_line.to_string(),
            e.field.clone(),
            e.code.to_string(),
            e.message.clone(),
        ]));
    }
    out
}

/// The error report as JSONL.
#[must_use]
pub fn errors_jsonl(errors: &[RowError]) -> String {
    errors
        .iter()
        .map(|e| serde_json::to_string(e).unwrap_or_default() + "\n")
        .collect()
}

/// One CSV record, terminated by `\n`; each cell through [`crate::csv_cell::field`].
#[must_use]
pub fn csv_row(cells: &[String]) -> String {
    cells
        .iter()
        .map(|c| crate::csv_cell::field(c))
        .collect::<Vec<_>>()
        .join(",")
        + "\n"
}

/// One parsed CSV record and the physical line it starts on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CsvRecord {
    /// 1-based physical line of the record's first character.
    pub line: usize,
    /// The cells.
    pub cells: Vec<String>,
}

/// Parse RFC 4180 CSV: quoted fields, doubled quotes, `\n` or `\r\n`, and line
/// breaks inside quotes. A blank line is skipped.
///
/// # Errors
///
/// A message when a quoted field is never closed, or a carriage return outside
/// quotes has no line feed after it.
pub fn csv_parse(text: &str) -> Result<Vec<CsvRecord>, String> {
    let mut out: Vec<CsvRecord> = Vec::new();
    let mut cells: Vec<String> = Vec::new();
    let mut cell = String::new();
    let mut in_quotes = false;
    let mut line = 1usize;
    let mut record_line = 1usize;
    let mut chars = text.chars().peekable();
    let mut touched = false;
    while let Some(c) = chars.next() {
        if c == '\n' {
            line += 1;
        }
        if in_quotes {
            match c {
                '"' if chars.peek() == Some(&'"') => {
                    cell.push('"');
                    chars.next();
                }
                '"' => in_quotes = false,
                c => cell.push(c),
            }
            continue;
        }
        match c {
            '"' if cell.is_empty() => {
                in_quotes = true;
                touched = true;
            }
            ',' => {
                cells.push(std::mem::take(&mut cell));
                touched = true;
            }
            // A CR before another CR, a LF or the end adds nothing. One anywhere else would end a line in a file that
            // ends them with CR alone, which then reads as a header and no rows (AU-259).
            '\r' if matches!(chars.peek(), Some('\r' | '\n') | None) => {}
            '\r' => {
                return Err(
                    "a carriage return has no line feed after it; save the file with LF or CRLF line ends"
                        .to_string(),
                );
            }
            '\n' => {
                // A cell or a separator since the last line break always sets `touched`, so it alone says whether
                // this line held a record.
                if touched {
                    cells.push(std::mem::take(&mut cell));
                    out.push(CsvRecord {
                        line: record_line,
                        cells: std::mem::take(&mut cells),
                    });
                }
                touched = false;
                record_line = line;
            }
            c => {
                cell.push(c);
                touched = true;
            }
        }
    }
    if in_quotes {
        return Err("a quoted field is never closed".to_string());
    }
    if touched {
        cells.push(cell);
        out.push(CsvRecord {
            line: record_line,
            cells,
        });
    }
    Ok(out)
}

/// One decoded source row.
#[derive(Debug)]
pub struct Decoded {
    /// 1-based ordinal among data rows.
    pub row_number: usize,
    /// Physical line the row starts on.
    pub source_line: usize,
    /// The fields the row states: the CSV columns it has a cell for, or the keys of its JSON object. Empty for a
    /// row that could not be read.
    pub given: std::collections::BTreeSet<String>,
    /// The plan and its optional `pid`, or every problem found.
    pub result: Result<(Option<String>, Plan), Vec<RowError>>,
}

/// Build a per-row import error; `row` counts decoded rows, `line` is the line in the source file.
fn err(row: usize, line: usize, field: &str, code: &'static str, message: String) -> RowError {
    RowError {
        row_number: row,
        source_line: line,
        field: field.to_string(),
        code,
        message,
    }
}

/// Turn one decoded JSON object into a plan plus its optional `pid` (absent, null or blank means none; anything else that is not a UUID is a row error on `pid`). A decode failure reports only the field name and a fixed message, never the offending value.
fn plan_of(
    mut obj: Map<String, Value>,
    row: usize,
    line: usize,
) -> Result<(Option<String>, Plan), Vec<RowError>> {
    // No pid, or a blank one, is a row without that key. A pid that is given but is not a UUID is an error: read as
    // "no pid", the row would be keyless and create a plan the file meant to update (AU-96).
    let pid = match obj.remove("pid") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) if s.trim().is_empty() => None,
        Some(Value::String(s)) if Uuid::parse_str(s.trim()).is_ok() => Some(s.trim().to_string()),
        Some(_) => {
            return Err(vec![err(
                row,
                line,
                "pid",
                "decode",
                "the pid is not a UUID".to_string(),
            )]);
        }
    };
    // A key the format does not have is reported, never dropped silently, as a CSV column is (AU-259).
    let unknown: Vec<RowError> = obj
        .keys()
        .filter(|key| !CSV_COLUMNS.contains(&key.as_str()))
        .map(|key| {
            err(
                row,
                line,
                key,
                "unmapped_field",
                "this key is not part of the plan format".into(),
            )
        })
        .collect();
    if !unknown.is_empty() {
        return Err(unknown);
    }
    // A natural key is trimmed whatever the format, as for CSV (`KEY_COLUMNS`): the key a row is matched by is the
    // trimmed text, and a kept space would make a second import of the same JSONL miss the plan the first one made.
    for key in KEY_COLUMNS {
        if let Some(Value::String(s)) = obj.get_mut(*key) {
            let trimmed = s.trim();
            if trimmed.len() != s.len() {
                *s = trimmed.to_string();
            }
        }
    }
    serde_json::from_value::<Plan>(Value::Object(obj))
        .map(|p| (pid, p))
        .map_err(|e| {
            // The serde message may quote a value; keep only its shape.
            let msg = e.to_string();
            let field = msg
                .split('`')
                .nth(1)
                .filter(|f| !f.contains(' '))
                .unwrap_or_default()
                .to_string();
            vec![err(
                row,
                line,
                &field,
                "decode",
                "the row is not a valid plan".to_string(),
            )]
        })
}

/// The source without a leading UTF-8 byte order mark, which spreadsheets write and which is not data (AU-259).
fn without_bom(text: &str) -> &str {
    text.strip_prefix('\u{feff}').unwrap_or(text)
}

/// Decode a JSONL source: one plan object per non-blank line.
#[must_use]
pub fn decode_jsonl(text: &str) -> Vec<Decoded> {
    let text = without_bom(text);
    let mut out = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        if raw.trim().is_empty() {
            continue;
        }
        let row = out.len() + 1;
        let line = i + 1;
        let mut given = std::collections::BTreeSet::new();
        let result = match serde_json::from_str::<Value>(raw) {
            Ok(Value::Object(o)) => {
                given = o.keys().cloned().collect();
                plan_of(o, row, line)
            }
            Ok(_) => Err(vec![err(
                row,
                line,
                "",
                "decode",
                "each line must be a JSON object".into(),
            )]),
            Err(_) => Err(vec![err(
                row,
                line,
                "",
                "decode",
                "the line is not valid JSON".into(),
            )]),
        };
        out.push(Decoded {
            row_number: row,
            source_line: line,
            given,
            result,
        });
    }
    out
}

/// Decode a CSV source (header row required).
///
/// # Errors
///
/// A message when the CSV is malformed, has no header, or names a column twice.
pub fn decode_csv(text: &str) -> Result<Vec<Decoded>, String> {
    let mut records = csv_parse(without_bom(text))?.into_iter();
    let header = records
        .next()
        .ok_or_else(|| "the CSV has no header row".to_string())?;
    let columns: Vec<String> = header.cells.iter().map(|c| c.trim().to_string()).collect();
    // Of two columns with one name the last would win (AU-259). The names are not repeated: a file with no header
    // has its first row of data here.
    for (i, name) in columns.iter().enumerate() {
        if !name.is_empty()
            && let Some(first) = columns[..i].iter().position(|c| c == name)
        {
            return Err(format!(
                "the CSV header names one column twice, as columns {} and {}",
                first + 1,
                i + 1
            ));
        }
    }
    let mut out = Vec::new();
    for rec in records {
        let row = out.len() + 1;
        let mut errors = Vec::new();
        let mut obj = Map::new();
        // An unquoted comma shifts every later value one column, and the last has none (AU-259).
        if rec.cells.len() > columns.len() {
            errors.push(err(
                row,
                rec.line,
                "",
                "decode",
                "the row has more cells than the header has columns; quote a value that has a comma"
                    .into(),
            ));
        }
        for (i, name) in columns.iter().enumerate() {
            let raw = rec.cells.get(i).map_or("", String::as_str);
            // An empty or blank cell carries nothing, whatever its column.
            if raw.trim().is_empty() {
                continue;
            }
            // Each column is read as what it holds (AU-95). A text column is taken as written; any other is trimmed.
            let text = TEXT_COLUMNS.contains(&name.as_str());
            // The `'` that export put before a formula-like cell is taken off again.
            let cell = crate::csv_cell::read(if text { raw } else { raw.trim() });
            if !CSV_COLUMNS.contains(&name.as_str()) {
                // Reported once per row, never dropped silently.
                errors.push(err(
                    row,
                    rec.line,
                    name,
                    "unmapped_field",
                    "this column is not part of the plan format".into(),
                ));
                continue;
            }
            let text = text || KEY_COLUMNS.contains(&name.as_str());
            let value = if JSON_COLUMNS.contains(&name.as_str()) {
                let Ok(v) = serde_json::from_str::<Value>(cell) else {
                    errors.push(err(
                        row,
                        rec.line,
                        name,
                        "decode",
                        "the cell is not valid JSON".into(),
                    ));
                    continue;
                };
                v
            } else if !text && (cell.starts_with('{') || cell.starts_with('[')) {
                // A tagged value in an enumerated column, such as a status of `{"Custom":"Paused"}`.
                serde_json::from_str(cell).unwrap_or_else(|_| Value::String(cell.to_string()))
            } else {
                Value::String(cell.to_string())
            };
            obj.insert(name.clone(), value);
        }
        let result = if errors.is_empty() {
            plan_of(obj, row, rec.line)
        } else {
            Err(errors)
        };
        // A short row has no cell for its last columns, so it states nothing about them.
        let given = columns
            .iter()
            .zip(&rec.cells)
            .map(|(name, _)| name.clone())
            .collect();
        out.push(Decoded {
            row_number: row,
            source_line: rec.line,
            given,
            result,
        });
    }
    Ok(out)
}

/// `row` written over `stored`: a field named in `given` takes the row's value, and every other one stays as stored
/// (AU-250). A field the row states as empty (a blank CSV cell, a JSON `null` or `[]`) is therefore cleared.
///
/// # Errors
///
/// When a plan cannot be written as JSON or read back.
pub fn overlay(
    stored: &Plan,
    row: &Plan,
    given: &std::collections::BTreeSet<String>,
) -> Result<Plan, serde_json::Error> {
    let mut merged = serde_json::to_value(stored)?;
    let row = serde_json::to_value(row)?;
    if let (Some(merged), Some(row)) = (merged.as_object_mut(), row.as_object()) {
        for (field, value) in row {
            if given.contains(field) {
                merged.insert(field.clone(), value.clone());
            }
        }
    }
    serde_json::from_value(merged)
}

/// The field a masked export leaves out.
const LEAD: &str = "lead_ref";

/// The masked export as JSONL: [`encode_jsonl`] without a `lead_ref` key.
#[must_use]
pub fn encode_masked_jsonl(items: &[(Uuid, Value)]) -> String {
    let items: Vec<(Uuid, Value)> = items
        .iter()
        .map(|(pid, plan)| {
            let mut plan = plan.clone();
            if let Some(obj) = plan.as_object_mut() {
                obj.remove(LEAD);
            }
            (*pid, plan)
        })
        .collect();
    encode_jsonl(&items)
}

/// The masked export as CSV: [`encode_csv`] without a `lead_ref` column.
#[must_use]
pub fn encode_masked_csv(items: &[(Uuid, Value)]) -> String {
    let columns: Vec<&str> = CSV_COLUMNS.iter().copied().filter(|c| *c != LEAD).collect();
    csv_of(&columns, items)
}

/// Encode plans (with their pids) as JSONL: the plan object plus `pid`.
#[must_use]
pub fn encode_jsonl(items: &[(Uuid, Value)]) -> String {
    items
        .iter()
        .map(|(pid, plan)| {
            let mut obj = plan.as_object().cloned().unwrap_or_default();
            obj.insert("pid".to_string(), Value::String(pid.to_string()));
            serde_json::to_string(&Value::Object(obj)).unwrap_or_default() + "\n"
        })
        .collect()
}

/// Encode plans (with their pids) as CSV, JSON-in-cell for nested fields.
#[must_use]
pub fn encode_csv(items: &[(Uuid, Value)]) -> String {
    csv_of(CSV_COLUMNS, items)
}

/// A header of `columns` and one record per plan.
fn csv_of(columns: &[&str], items: &[(Uuid, Value)]) -> String {
    let mut out = csv_row(&columns.iter().map(|c| (*c).to_string()).collect::<Vec<_>>());
    for (pid, plan) in items {
        let cells: Vec<String> = columns
            .iter()
            .map(|col| {
                if *col == "pid" {
                    return pid.to_string();
                }
                match plan.get(*col) {
                    None | Some(Value::Null) => String::new(),
                    Some(Value::String(s)) if !JSON_COLUMNS.contains(col) => s.clone(),
                    Some(v) => {
                        // An empty list is an empty cell: nothing to carry.
                        if v.as_array().is_some_and(Vec::is_empty) {
                            String::new()
                        } else {
                            v.to_string()
                        }
                    }
                }
            })
            .collect();
        out.push_str(&csv_row(&cells));
    }
    out
}

/// The ways an existing plan may be identified, strongest first.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Key {
    /// The plan's own pid.
    Pid(Uuid),
    /// A globally-unique external identifier (`scheme` as its JSON name).
    Identifier {
        /// The scheme, as serialized (e.g. `JiraProjectKey`).
        scheme: String,
        /// The value.
        value: String,
    },
    /// An owner-scoped code — only meaningful with its owner.
    OwnerCode {
        /// The owning organization id.
        owner: String,
        /// The code.
        code: String,
    },
}

/// What tools write where they have no identifier (AU-251).
const PLACEHOLDERS: [&str; 9] = [
    "n/a", "n.a.", "na", "tbd", "tbc", "none", "unknown", "null", "nil",
];

/// Whether an identifier value, an owner or a code names nothing: no letter or digit, a URL that is a scheme and no
/// more, the all-zero UUID, or one of [`PLACEHOLDERS`], in any case or width, the spaces in it and a `#` before it
/// aside. The matcher's rule of the same name says the same (spec §15 there); keep the two alike.
fn names_nothing(value: &str) -> bool {
    let mut value = project_portfolio_management_matcher::normalize::fold(value);
    value.retain(|c| !c.is_whitespace());
    let word = value.trim_start_matches('#');
    // Not `Uuid::parse_str`, which refuses braced and `urn:uuid:` forms written without hyphens.
    let digits = word
        .trim_start_matches("urn:uuid:")
        .trim_matches(['{', '}'])
        .replace('-', "");
    !value.chars().any(char::is_alphanumeric)
        || value.ends_with("://")
        || PLACEHOLDERS.contains(&word)
        || (digits.len() == 32 && digits.bytes().all(|b| b == b'0'))
}

/// The keys a row offers, in precedence order: `pid`; every **deterministic**
/// identifier; then `(owner_org_id, code)` — and only when the owner is
/// present (a bare `code` is **not** a key). A placeholder value, owner or code is no key (AU-251).
/// An empty result means keyless.
#[must_use]
pub fn keys_of(pid: Option<&str>, plan: &Plan) -> Vec<Key> {
    let mut out = Vec::new();
    if let Some(p) = pid.and_then(|p| Uuid::parse_str(p).ok()) {
        out.push(Key::Pid(p));
    }
    for id in &plan.identifiers {
        if id.scheme.is_deterministic() && !names_nothing(&id.value) {
            let scheme = serde_json::to_value(&id.scheme)
                .ok()
                .and_then(|v| v.as_str().map(str::to_string))
                .unwrap_or_default();
            out.push(Key::Identifier {
                scheme,
                value: id.value.trim().to_string(),
            });
        }
    }
    if let (Some(owner), Some(code)) = (plan.owner_org_id.as_deref(), plan.code.as_deref())
        // A code with no letter or digit (`--`) names nothing (AU-44), nor does a placeholder owner or code (AU-251).
        && !names_nothing(owner)
        && !names_nothing(code)
    {
        out.push(Key::OwnerCode {
            owner: owner.trim().to_string(),
            code: code.trim().to_string(),
        });
    }
    out
}

/// A plan's identifier and owner-code keys as the matcher compares them (AU-262): an identifier value without regard
/// to case, width or outer spaces, a code by its letters and digits. Two plans that share one are certain duplicates.
/// Only for holding a row for review: a plan is written over by [`keys_of`] alone.
#[must_use]
pub fn compared_keys(plan: &Plan) -> Vec<Key> {
    use project_portfolio_management_matcher::normalize;
    keys_of(None, plan)
        .into_iter()
        .map(|key| match key {
            Key::Identifier { scheme, value } => Key::Identifier {
                scheme,
                value: normalize::fold(&value),
            },
            Key::OwnerCode { owner, code } => Key::OwnerCode {
                owner,
                code: normalize::code(&code),
            },
            pid @ Key::Pid(_) => pid,
        })
        .collect()
}

/// The job's counters. They **always reconcile**.
#[derive(Debug, Clone, Copy, Default, Serialize, PartialEq, Eq)]
pub struct Counters {
    /// Rows read.
    pub total: i64,
    /// Plans created.
    pub created: i64,
    /// Plans updated.
    pub updated: i64,
    /// Plans already identical.
    pub unchanged: i64,
    /// Rows held for review as probable duplicates.
    pub queued_for_review: i64,
    /// Rows that failed.
    pub failed: i64,
}

impl Counters {
    /// `created + updated + unchanged + queued_for_review + failed == total`.
    #[must_use]
    pub const fn reconciles(&self) -> bool {
        self.created + self.updated + self.unchanged + self.queued_for_review + self.failed
            == self.total
    }

    /// The status of a job that was cancelled part-way: always `cancelled`, never
    /// `completed`, whatever was finished — it says it stopped early.
    #[must_use]
    pub const fn cancelled_status() -> &'static str {
        "cancelled"
    }

    /// The terminal status of a job that ran to the end.
    #[must_use]
    pub const fn status(&self) -> &'static str {
        if self.failed > 0 {
            "completed_with_errors"
        } else {
            "completed"
        }
    }
}

/// How far a running job is, as a whole percent. It never reaches 100 while the job
/// is still running (100 means finished), is never below 1 once a row is done, and
/// is `0` for a job with nothing to do yet.
#[must_use]
pub fn progress_percent(done: i64, total: i64) -> i32 {
    if total <= 0 || done <= 0 {
        return 0;
    }
    let p = (done.min(total) * 100) / total;
    i32::try_from(p.clamp(1, 99)).unwrap_or(99)
}

/// How many rows are processed between looks at the cancel flag.
pub const CANCEL_CHECK_EVERY: usize = 10;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_is_whole_monotone_and_never_100_until_finished() {
        assert_eq!(progress_percent(0, 10), 0);
        assert_eq!(progress_percent(5, 10), 50);
        assert_eq!(
            progress_percent(10, 10),
            99,
            "100 is reserved for a finished job"
        );
        assert_eq!(progress_percent(1, 10_000), 1, "the first row shows");
        assert_eq!(progress_percent(0, 0), 0);
        assert_eq!(progress_percent(5, 0), 0, "no total, no claim");
        assert_eq!(progress_percent(50, 10), 99, "never past the total");
        let mut last = 0;
        for done in 0..=200 {
            let p = progress_percent(done, 200);
            assert!(p >= last, "progress went backwards at {done}");
            last = p;
        }
    }

    use serde_json::json;

    #[test]
    fn a_pid_that_is_not_a_uuid_fails_the_row_and_a_blank_one_is_no_key() {
        let good = Uuid::from_u128(9).to_string();
        let text = [
            json!({ "name": "A", "pid": "not-a-uuid" }).to_string(),
            json!({ "name": "B", "pid": 42 }).to_string(),
            json!({ "name": "C", "pid": "  " }).to_string(),
            json!({ "name": "D", "pid": null }).to_string(),
            json!({ "name": "E" }).to_string(),
            json!({ "name": "F", "pid": format!(" {good} ") }).to_string(),
        ]
        .join("\n");
        let rows = decode_jsonl(&text);
        for bad in &rows[..2] {
            let errors = bad.result.as_ref().expect_err("a malformed pid is refused");
            assert_eq!(errors.len(), 1);
            assert_eq!(
                (errors[0].field.as_str(), errors[0].code),
                ("pid", "decode")
            );
            assert!(
                !errors[0].message.contains("not-a-uuid"),
                "the value is not echoed"
            );
        }
        for keyless in &rows[2..5] {
            assert_eq!(keyless.result.as_ref().expect("decodes").0, None);
        }
        assert_eq!(
            rows[5].result.as_ref().expect("decodes").0.as_deref(),
            Some(good.as_str())
        );
        // The same in CSV, where every cell arrives as text.
        let csv = decode_csv("pid,name\nnot-a-uuid,A\n,B\n").expect("parses");
        assert_eq!(csv[0].result.as_ref().expect_err("refused")[0].field, "pid");
        assert_eq!(csv[1].result.as_ref().expect("decodes").0, None);
    }

    #[test]
    fn a_csv_column_is_read_as_what_it_holds() {
        let pid = Uuid::from_u128(10);
        let plan = json!({
            "kind": "Project", "name": " [2026] plan ", "code": "{A-1}",
            "owner_org_id": "[org]", "owner_org_name": "  Spaced  ", "lead_ref": "[\"x\"]",
            "status": { "Custom": "Paused" }, "keywords": ["a", "b"],
        });
        let text = encode_csv(&[(pid, plan)]);
        let rows = decode_csv(&text).expect("parses");
        let (got_pid, got) = rows.into_iter().next().unwrap().result.expect("decodes");
        assert_eq!(got_pid.as_deref(), Some(pid.to_string().as_str()));
        assert_eq!(
            got.name, " [2026] plan ",
            "text is kept as written, spaces and brackets too"
        );
        assert_eq!(got.code.as_deref(), Some("{A-1}"));
        assert_eq!(got.owner_org_id.as_deref(), Some("[org]"));
        assert_eq!(got.owner_org_name.as_deref(), Some("  Spaced  "));
        assert_eq!(got.lead_ref.as_deref(), Some("[\"x\"]"));
        assert_eq!(
            serde_json::to_value(&got.status).unwrap(),
            json!({ "Custom": "Paused" })
        );
        assert_eq!(got.keywords, vec!["a".to_string(), "b".to_string()]);
        // Other columns are still trimmed, and a blank cell is still no value.
        let rows = decode_csv("pid,kind,name,code\n , Project ,N,   \n").expect("parses");
        let (no_pid, got) = rows.into_iter().next().unwrap().result.expect("decodes");
        assert_eq!(no_pid, None);
        assert_eq!(serde_json::to_value(got.kind).unwrap(), json!("Project"));
        assert_eq!(got.code, None);
        // The natural key's columns are text, trimmed: the key is matched by the trimmed text.
        let rows =
            decode_csv("kind,name,code,owner_org_id\nProject,N, [A-1] , org1 \n").expect("parses");
        let (_, got) = rows.into_iter().next().unwrap().result.expect("decodes");
        assert_eq!(got.code.as_deref(), Some("[A-1]"));
        assert_eq!(got.owner_org_id.as_deref(), Some("org1"));
    }

    fn rich() -> Value {
        json!({
            "kind": "Project", "name": "Apollo, \"phase 1\"\nline two",
            "alternate_names": ["Moon shot", "Артемида"], "code": "PROJ-1",
            "owner_org_id": "organization:3f2c6b7e-0000-4000-8000-0000000000aa",
            "lead_ref": "person:3f2c6b7e-0000-4000-8000-000000000001",
            "start_date": "2026-10-05", "keywords": ["space"], "tags": ["a", "b"],
            "goals": [{ "title": "Land" }]
        })
    }

    #[test]
    fn csv_quotes_commas_newlines_and_utf8_round_trip() {
        let row = vec![
            "a,b".to_string(),
            "say \"hi\"".to_string(),
            "two\nlines".to_string(),
            "Артемида".to_string(),
            String::new(),
        ];
        let parsed = csv_parse(&csv_row(&row)).unwrap();
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].cells, row);
    }

    #[test]
    fn csv_line_numbers_are_physical_and_a_blank_line_is_skipped() {
        let text = "h1,h2\r\nx,\"a\nb\"\r\n\r\ny,z\n";
        let r = csv_parse(text).unwrap();
        assert_eq!(
            r.iter().map(|x| x.line).collect::<Vec<_>>(),
            [1, 2, 5],
            "the multi-line cell shifts the next record"
        );
        assert_eq!(r.len(), 3);
        assert!(csv_parse("a,\"unterminated").is_err());
        assert_eq!(
            csv_parse("last,row").unwrap()[0].cells,
            ["last".to_string(), "row".to_string()],
            "a final record needs no newline"
        );
    }

    #[test]
    fn blank_jsonl_lines_and_csv_edge_shapes_are_explicit() {
        let rows = decode_jsonl("\n  \n{\"name\":\"kept\"}\n");
        assert_eq!((rows.len(), rows[0].source_line), (1, 3));
        assert_eq!(decode_csv("").unwrap_err(), "the CSV has no header row");

        let rows = decode_csv("name,owner_org_name\nAlpha,{not-json}\n").unwrap();
        let (_, plan) = rows.into_iter().next().unwrap().result.unwrap();
        assert_eq!(plan.owner_org_name.as_deref(), Some("{not-json}"));
    }

    #[test]
    fn a_plan_survives_jsonl_and_csv_exactly() {
        let pid = Uuid::from_u128(7);
        let plan: Plan = serde_json::from_value(rich()).unwrap();
        let canonical = serde_json::to_value(&plan).unwrap();
        for text in [
            encode_jsonl(&[(pid, canonical.clone())]),
            encode_csv(&[(pid, canonical.clone())]),
        ] {
            let rows = if text.starts_with("pid,") {
                decode_csv(&text).unwrap()
            } else {
                decode_jsonl(&text)
            };
            assert_eq!(rows.len(), 1);
            let (got_pid, got) = rows.into_iter().next().unwrap().result.expect("decodes");
            assert_eq!(
                got_pid.as_deref(),
                Some(pid.to_string().as_str()),
                "the pid travels"
            );
            assert_eq!(serde_json::to_value(&got).unwrap(), canonical, "lossless");
        }
    }

    /// CQ-1: a formula-like name is written defused and comes back unchanged.
    #[test]
    fn a_formula_like_name_is_defused_in_csv_and_survives_import() {
        let pid = Uuid::from_u128(8);
        for name in [
            "=HYPERLINK(\"http://x\")",
            "@SUM(A1)",
            "'=already quoted",
            "-1",
        ] {
            let mut v = rich();
            v["name"] = json!(name);
            v["code"] = json!("+cmd");
            let plan: Plan = serde_json::from_value(v).unwrap();
            let canonical = serde_json::to_value(&plan).unwrap();
            let text = encode_csv(&[(pid, canonical.clone())]);
            let row = text.lines().nth(1).unwrap();
            assert!(
                row.split(',')
                    .all(|c| !c.trim_start_matches('"').starts_with(['=', '+', '@'])),
                "{row}"
            );
            let (_, got) = decode_csv(&text)
                .unwrap()
                .into_iter()
                .next()
                .unwrap()
                .result
                .expect("decodes");
            assert_eq!(serde_json::to_value(&got).unwrap(), canonical, "{name}");
        }
    }

    #[test]
    fn bad_rows_are_errors_with_the_field_and_never_the_value() {
        let bad_json = decode_jsonl("{not json}\n[1]\n{\"name\":\"ok\"}\n");
        assert_eq!(bad_json.len(), 3);
        assert!(
            bad_json[0].result.is_err()
                && bad_json[1].result.is_err()
                && bad_json[2].result.is_ok()
        );
        let csv = "name,bogus,tags\nAlpha,x,\"[not json\"\nBeta,,\"[\"\"t\"\"]\"\n";
        let rows = decode_csv(csv).unwrap();
        let first = rows[0].result.as_ref().unwrap_err();
        let codes: Vec<(&str, &str)> = first.iter().map(|e| (e.field.as_str(), e.code)).collect();
        assert!(
            codes.contains(&("bogus", "unmapped_field")) && codes.contains(&("tags", "decode")),
            "{codes:?}"
        );
        assert!(
            first.iter().all(|e| !e.message.contains("not json")),
            "the report never echoes a value"
        );
        assert!(rows[1].result.is_ok(), "the next row is unaffected");
        assert_eq!(rows[1].source_line, 3);
        let report = errors_csv(first);
        assert!(report.starts_with("row_number,source_line,field,code,message\n"));
    }

    #[test]
    fn keys_follow_precedence_and_a_bare_code_is_not_a_key() {
        let mut p: Plan = serde_json::from_value(json!({
            "name": "x", "code": "C-1",
            "identifiers": [{ "scheme": "JiraProjectKey", "value": "PROJ" }, { "scheme": "Code", "value": "C-1" }]
        })).unwrap();
        let pid = Uuid::from_u128(1).to_string();
        let k = keys_of(Some(&pid), &p);
        assert_eq!(k[0], Key::Pid(Uuid::from_u128(1)));
        assert_eq!(
            k[1],
            Key::Identifier {
                scheme: "JiraProjectKey".into(),
                value: "PROJ".into()
            }
        );
        assert_eq!(
            k.len(),
            2,
            "an owner-scoped Code identifier and a bare code are not keys"
        );
        p.owner_org_id = Some("organization:x".into());
        assert_eq!(
            keys_of(None, &p).last(),
            Some(&Key::OwnerCode {
                owner: "organization:x".into(),
                code: "C-1".into()
            })
        );
        assert!(keys_of(None, &Plan::new("keyless")).is_empty());
        // A code with nothing in it but punctuation or invisible characters is no key (AU-44).
        for nothing in ["--", " . / ", "\u{200b}", ""] {
            p.code = Some(nothing.into());
            p.identifiers.clear();
            assert!(keys_of(None, &p).is_empty(), "{nothing:?}");
        }
    }

    /// AU-251: what a tool writes where it has no identifier names no plan.
    #[test]
    fn a_placeholder_is_not_a_key() {
        let of = |scheme: &str, value: &str| {
            let plan: Plan = serde_json::from_value(json!({
                "name": "x", "identifiers": [{ "scheme": scheme, "value": value }]
            }))
            .unwrap();
            keys_of(None, &plan)
        };
        let owned = |code: &str| {
            let plan: Plan = serde_json::from_value(
                json!({ "name": "x", "owner_org_id": "organization:x", "code": code }),
            )
            .unwrap();
            keys_of(None, &plan)
        };
        for nothing in [
            "",
            "  ",
            "-",
            " -- ",
            "#",
            "?",
            "\u{200b}",
            "N/A",
            "n/a",
            "NA",
            " tbd ",
            "None",
            "Unknown",
            "https://",
            "Ｎ／Ａ",
            "#N/A",
            "N.A.",
            "N / A",
            "TBC",
            "null",
            "Nil",
            "00000000-0000-0000-0000-000000000000",
            "{00000000-0000-0000-0000-000000000000}",
            "urn:uuid:00000000-0000-0000-0000-000000000000",
            "00000000000000000000000000000000",
            "{00000000000000000000000000000000}",
            "urn:uuid:00000000000000000000000000000000",
        ] {
            assert!(of("JiraProjectKey", nothing).is_empty(), "{nothing:?}");
            assert!(of("Uri", nothing).is_empty(), "{nothing:?}");
            assert!(owned(nothing).is_empty(), "code {nothing:?}");
        }
        for real in [
            "0",
            "NAB",
            "N-A-1",
            "none-such",
            "TBD2",
            "urn:x",
            "项目",
            "#1",
            "00000000-0000-0000-0000-000000000001",
            "123e4567e89b12d3a456426614174000",
        ] {
            assert_eq!(of("JiraProjectKey", real).len(), 1, "{real:?}");
            assert_eq!(owned(real).len(), 1, "code {real:?}");
        }
    }

    // AU-251: a placeholder in place of an owner is no owner, so its codes are no key.
    #[test]
    fn a_placeholder_owner_makes_no_key() {
        let owned = |owner: &str| {
            let plan: Plan = serde_json::from_value(
                json!({ "name": "x", "owner_org_id": owner, "code": "001" }),
            )
            .unwrap();
            keys_of(None, &plan)
        };
        for nothing in [
            "N/A",
            "",
            "  ",
            "\u{200b}",
            "-",
            "#",
            "n.a.",
            "TBD",
            "unknown",
            "null",
            "00000000-0000-0000-0000-000000000000",
        ] {
            assert!(owned(nothing).is_empty(), "owner {nothing:?}");
        }
        for real in ["organization:x", "NAB", "1"] {
            assert_eq!(owned(real).len(), 1, "owner {real:?}");
        }
    }

    #[test]
    fn counters_reconcile_and_name_the_terminal_status() {
        let ok = Counters {
            total: 5,
            created: 2,
            updated: 1,
            unchanged: 1,
            queued_for_review: 1,
            failed: 0,
        };
        assert!(ok.reconciles() && ok.status() == "completed");
        let bad = Counters {
            failed: 1,
            total: 6,
            ..ok
        };
        assert!(bad.reconciles() && bad.status() == "completed_with_errors");
        assert!(
            !Counters {
                total: 3,
                ..Counters::default()
            }
            .reconciles()
        );
    }

    /// A JSONL row's natural key is trimmed as a CSV cell's is, so re-importing the same file finds the plan.
    #[test]
    fn a_jsonl_rows_key_is_trimmed_as_a_csv_cells_is() {
        let decoded = decode_jsonl(r#"{"name":" Kept ","code":" A-1 ","owner_org_id":" org-9 "}"#);
        let plan = &decoded[0].result.as_ref().expect("a plan").1;
        assert_eq!(plan.code.as_deref(), Some("A-1"));
        assert_eq!(plan.owner_org_id.as_deref(), Some("org-9"));
        assert_eq!(plan.name, " Kept ", "a text column is taken as written");
    }

    #[test]
    fn the_jsonl_report_is_one_object_per_line() {
        let errors = [
            err(1, 2, "name", "required", "name is required".into()),
            err(3, 5, "", "malformed", "the row could not be read".into()),
        ];
        assert_eq!(
            errors_jsonl(&errors),
            "{\"row_number\":1,\"source_line\":2,\"field\":\"name\",\"code\":\"required\",\"message\":\"name is required\"}\n\
             {\"row_number\":3,\"source_line\":5,\"field\":\"\",\"code\":\"malformed\",\"message\":\"the row could not be read\"}\n"
        );
        assert_eq!(errors_jsonl(&[]), "");
    }

    #[test]
    fn a_quote_inside_an_unquoted_cell_is_kept_and_an_empty_quoted_line_is_a_record() {
        let recs = csv_parse("name\nab\"c\n\"\"\n").unwrap();
        assert_eq!(recs.len(), 3);
        assert_eq!(recs[1].cells, vec!["ab\"c".to_string()]);
        assert_eq!(
            recs[2].cells,
            vec![String::new()],
            "a line holding only an empty quoted cell"
        );
        let recs = csv_parse("name\n\"\"").unwrap();
        assert_eq!(recs.len(), 2, "the same without a final newline");
    }

    #[test]
    fn rows_and_lines_count_from_one() {
        let rows = decode_jsonl("{\"name\":\"A\"}\n\n{\"name\":\"B\"}\n");
        assert_eq!(
            rows.iter()
                .map(|r| (r.row_number, r.source_line))
                .collect::<Vec<_>>(),
            vec![(1, 1), (2, 3)]
        );
        let rows = decode_csv("name\nA\nB\n").unwrap();
        assert_eq!(
            rows.iter().map(|r| r.row_number).collect::<Vec<_>>(),
            vec![1, 2]
        );
    }

    /// The `(field, code)` of each error of a row that failed.
    fn refused(row: &Decoded) -> Vec<(&str, &str)> {
        row.result
            .as_ref()
            .expect_err("the row is refused")
            .iter()
            .map(|e| (e.field.as_str(), e.code))
            .collect()
    }

    /// AU-259: an unquoted comma shifts every later value one column, and the last one has no column.
    #[test]
    fn a_row_with_more_cells_than_the_header_is_refused() {
        let rows = decode_csv(
            "name,code,owner_org_id\nAcme, Inc migration,AC-1,org-1\nKept,K-1,org-1\nBlank,B-1,org-1,\n",
        )
        .unwrap();
        assert_eq!(refused(&rows[0]), [("", "decode")]);
        assert!(rows[1].result.is_ok(), "as many cells as the header");
        assert_eq!(
            refused(&rows[2]),
            [("", "decode")],
            "the extra cell is blank"
        );
    }

    /// AU-259: a key the format does not have is reported, as a CSV column is.
    #[test]
    fn an_unknown_jsonl_key_is_refused() {
        let rows = decode_jsonl(r#"{"name":"A","targetDate":"2027-01-01","Code":"x"}"#);
        assert_eq!(
            refused(&rows[0]),
            [("Code", "unmapped_field"), ("targetDate", "unmapped_field")]
        );
    }

    /// A field the matcher gains must be a column too, or a JSONL export of it is refused on import.
    #[test]
    fn every_field_of_a_plan_is_a_column() {
        let plan = serde_json::to_value(Plan::new("x")).unwrap();
        for key in plan.as_object().unwrap().keys() {
            assert!(CSV_COLUMNS.contains(&key.as_str()), "{key}");
        }
    }

    /// AU-259: of two columns with one name, the last used to win.
    #[test]
    fn a_header_that_names_a_column_twice_is_refused() {
        assert_eq!(
            decode_csv("name,code, name \nA,B,C\n").unwrap_err(),
            "the CSV header names one column twice, as columns 1 and 3"
        );
        // Columns with no name, as a spreadsheet leaves at the end of a row, are not one column twice.
        assert!(decode_csv("name,,\nA,,\n").unwrap()[0].result.is_ok());
    }

    /// AU-259: with CR alone as the line end, the whole file was read as its header and held no rows.
    #[test]
    fn a_carriage_return_without_a_line_feed_is_refused() {
        let message =
            "a carriage return has no line feed after it; save the file with LF or CRLF line ends";
        assert_eq!(decode_csv("name\rA\rB\r").unwrap_err(), message);
        assert_eq!(decode_csv("name\nA\rB\n").unwrap_err(), message);
        for text in ["name\r\nA\r\n", "name\r\r\nA\r\r\n", "name\nA\r"] {
            let rows = decode_csv(text).unwrap();
            assert_eq!(rows.len(), 1, "{text:?}");
            assert_eq!(rows[0].result.as_ref().unwrap().1.name, "A", "{text:?}");
        }
        // Inside quotes it is part of the value.
        let rows = decode_csv("name\n\"A\rB\"\n").unwrap();
        assert_eq!(rows[0].result.as_ref().unwrap().1.name, "A\rB");
    }

    /// AU-259: a UTF-8 byte order mark, which Excel writes, is not part of the first name or line.
    #[test]
    fn a_byte_order_mark_is_not_read_as_text() {
        let rows = decode_csv("\u{feff}name,code\nA,B\n").unwrap();
        assert_eq!(rows[0].result.as_ref().unwrap().1.name, "A");
        let rows = decode_jsonl("\u{feff}{\"name\":\"A\"}\n");
        assert_eq!(rows[0].result.as_ref().unwrap().1.name, "A");
    }

    /// AU-262: keys the matcher takes for one compare equal, and are still different keys to write by.
    #[test]
    fn keys_compare_as_the_matcher_compares_them() {
        let of = |value: &str, code: &str| {
            let plan: Plan = serde_json::from_value(json!({
                "name": "x", "owner_org_id": "organization:x", "code": code,
                "identifiers": [{ "scheme": "JiraProjectKey", "value": value }],
            }))
            .unwrap();
            (compared_keys(&plan), keys_of(None, &plan))
        };
        let (upper, upper_exact) = of("BILL", "AB-1");
        let (lower, lower_exact) = of(" \u{ff42}ill ", "ab 1");
        assert_eq!(upper.len(), 2);
        assert_eq!(upper, lower);
        assert_ne!(upper_exact, lower_exact);
        let (other, _) = of("BILL2", "AB-2");
        assert!(other.iter().all(|k| !upper.contains(k)), "{other:?}");
    }

    #[test]
    fn a_decode_error_never_names_a_value_with_spaces() {
        let rows = decode_jsonl("{\"name\":\"A\",\"kind\":\"secret project words\"}\n");
        let errors = rows[0].result.as_ref().expect_err("not a kind");
        assert!(
            errors.iter().all(|e| !e.field.contains("secret")),
            "{errors:?}"
        );
        assert!(
            errors.iter().all(|e| !e.message.contains("secret")),
            "{errors:?}"
        );
    }

    #[test]
    fn a_string_in_a_json_column_is_written_as_json() {
        let text = encode_csv(&[(Uuid::nil(), json!({ "name": "A", "tags": "x" }))]);
        assert!(text.contains("\"\"\"x\"\"\""), "{text}");
    }

    /// AU-252: a masked export names no lead, in either format, and a row that names none keeps the stored one.
    #[test]
    fn a_masked_export_names_no_lead_and_an_unnamed_lead_is_kept() {
        let pid = Uuid::from_u128(9);
        let mut stored: Plan = serde_json::from_value(rich()).unwrap();
        let mut masked = stored.clone();
        masked.lead_ref = None;
        let items = [(pid, serde_json::to_value(&masked).unwrap())];
        let (jsonl, csv) = (encode_masked_jsonl(&items), encode_masked_csv(&items));
        assert!(
            !jsonl.contains("lead_ref") && !csv.contains("lead_ref"),
            "{jsonl}{csv}"
        );
        for row in [
            decode_jsonl(&jsonl).remove(0),
            decode_csv(&csv).unwrap().remove(0),
        ] {
            let (got_pid, plan) = row.result.expect("decodes");
            assert_eq!(got_pid.as_deref(), Some(pid.to_string().as_str()));
            let plan = overlay(&stored, &plan, &row.given).unwrap();
            assert_eq!(
                serde_json::to_value(&plan).unwrap(),
                serde_json::to_value(&stored).unwrap(),
                "nothing else is lost"
            );
        }
        // A row that names the lead says what it is, empty or not.
        stored.lead_ref = Some("person:kept".into());
        for (text, wanted) in [
            (r#"{"name":"N","lead_ref":null}"#, None),
            (
                r#"{"name":"N","lead_ref":"person:new"}"#,
                Some("person:new"),
            ),
            (r#"{"name":"N"}"#, Some("person:kept")),
        ] {
            let row = decode_jsonl(text).remove(0);
            let (_, plan) = row.result.unwrap();
            let plan = overlay(&stored, &plan, &row.given).unwrap();
            assert_eq!(plan.lead_ref.as_deref(), wanted, "{text}");
        }
        // The full export still names it.
        assert!(
            encode_csv(&items).contains("lead_ref") && encode_jsonl(&items).contains("lead_ref")
        );
    }

    #[test]
    fn a_row_states_the_cells_and_keys_it_has() {
        let rows = decode_csv("pid,name,code,tags\n,N,\n,N,,\n").unwrap();
        let given = |i: usize| rows[i].given.iter().map(String::as_str).collect::<Vec<_>>();
        assert_eq!(
            given(0),
            ["code", "name", "pid"],
            "a short row has no tags cell"
        );
        assert_eq!(given(1), ["code", "name", "pid", "tags"]);

        let rows = decode_jsonl("{\"name\":\"N\",\"code\":null}\nnot json\n");
        assert_eq!(
            rows[0].given.iter().map(String::as_str).collect::<Vec<_>>(),
            ["code", "name"]
        );
        assert!(rows[1].given.is_empty());
    }

    /// AU-250: what a row does not state stays as stored; what it states as empty is cleared.
    #[test]
    fn a_row_changes_only_what_it_states() {
        let stored: Plan = serde_json::from_value(rich()).unwrap();
        let row = decode_jsonl(r#"{"name":"New","code":null,"tags":[]}"#).remove(0);
        let (_, plan) = row.result.unwrap();
        let merged = overlay(&stored, &plan, &row.given).unwrap();
        let mut wanted = serde_json::to_value(&stored).unwrap();
        wanted["name"] = json!("New");
        wanted["code"] = Value::Null;
        wanted["tags"] = json!([]);
        assert_eq!(serde_json::to_value(&merged).unwrap(), wanted);

        // A row that states nothing changes nothing, whatever its plan holds.
        let merged = overlay(
            &stored,
            &Plan::new("Other"),
            &std::collections::BTreeSet::new(),
        )
        .unwrap();
        assert_eq!(
            serde_json::to_value(&merged).unwrap(),
            serde_json::to_value(&stored).unwrap()
        );
    }

    #[test]
    fn a_cancelled_job_says_cancelled() {
        assert_eq!(Counters::cancelled_status(), "cancelled");
    }
}
