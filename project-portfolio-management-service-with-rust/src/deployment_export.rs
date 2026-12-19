//! The whole deployment in documented formats, for a customer who leaves (SA-R10, SA-10): every table as JSON Lines and as
//! CSV, every stored file, a manifest with counts and SHA-256 digests, and `SHA256SUMS` over all of it.
//!
//! It is an operator's command (`task deployment_export`), never a route: it holds private plans, rates and everything else.
//! The tables are read in one read-only transaction that sees one moment, so the counts agree with each other whatever is
//! written meanwhile. A few columns that hold credentials are withheld (`WITHHELD`). The JSON Lines files are exact. The CSV files are for a spreadsheet: as in every CSV of this service a
//! cell that a spreadsheet would run as a formula is defused ([`crate::csv_cell`]), and a null looks like an empty text.

use std::fmt::Write as _;
use std::fs::File;
use std::io::{BufWriter, Write as _};
use std::path::{Path, PathBuf};

use crate::prelude::*;
use serde::Serialize;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::artifacts::{Store, sha256_hex};
use crate::models::audit_logs::Model as AuditModel;

/// The version of the export's layout, described in `operations/exit.md`.
const FORMAT: &str = "deployment-export/1";

/// Columns that are not exported, as (table, column), because what they hold opens something: the address of a chat
/// webhook is its credential. The record beside each is exported, and the manifest names what was withheld.
const WITHHELD: &[(&str, &str)] = &[
    // A copy of a whole answer, kept so that a repeated request gets it again.
    ("axa_idempotency", "body"),
    // A person's own chat webhook or bot address.
    ("notification_sinks", "destination"),
    // Versions before 10 November 2026 stored a failed delivery's error with the address in it, here and below.
    ("sink_deliveries", "last_error"),
    ("webhook_deliveries", "error"),
    // The operator's webhook, from its settings.
    ("webhook_deliveries", "url"),
];

/// One written file, as the manifest lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Written {
    /// The path inside the export.
    pub file: String,
    /// Its size.
    pub bytes: u64,
    /// SHA-256 of its content, in hex.
    pub sha256: String,
}

/// One table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Table {
    /// Its name.
    pub name: String,
    /// Its exported columns, in their order.
    pub columns: Vec<String>,
    /// Its columns that are not exported, because they hold credentials.
    pub withheld: Vec<String>,
    /// How many rows it has.
    pub rows: u64,
    /// One JSON object for each row and line.
    pub jsonl: Written,
    /// A header line and one record for each row.
    pub csv: Written,
}

/// One stored file: an attachment, or the result of an import, an export or a report that has not expired.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Stored {
    /// The `pid` of its row in `artifacts`.
    pub pid: Uuid,
    /// The name it was given.
    pub filename: String,
    /// What was written, or `None` when its bytes could not be had.
    pub content: Option<Written>,
    /// Why there is no content.
    pub problem: Option<String>,
}

/// What an export holds; `manifest.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Manifest {
    /// The layout's version.
    pub format: &'static str,
    /// The deployment's name, where it has one.
    pub deployment: Option<String>,
    /// When the export began.
    pub taken_at: crate::datetime::Timestamp,
    /// The version of the service that wrote it.
    pub service_version: &'static str,
    /// The newest migration of the database, which says what the columns mean.
    pub latest_migration: Option<i64>,
    /// Every table.
    pub tables: Vec<Table>,
    /// Every stored file.
    pub files: Vec<Stored>,
}

impl Manifest {
    /// The rows of every table together, or `None` when there are more than a `u64` holds.
    #[must_use]
    pub fn rows(&self) -> Option<u64> {
        self.tables
            .iter()
            .try_fold(0_u64, |sum, table| sum.checked_add(table.rows))
    }

    /// The stored files whose bytes could not be exported.
    #[must_use]
    pub fn missing(&self) -> Vec<&Stored> {
        self.files.iter().filter(|f| f.content.is_none()).collect()
    }
}

/// A file being written and digested at once.
struct Sink {
    out: BufWriter<File>,
    digest: Sha256,
    bytes: u64,
    file: String,
}

impl Sink {
    fn new(dir: &Path, file: String) -> Result<Self> {
        let out = private_file(&dir.join(&file)).map_err(|e| failed(&file, &e))?;
        Ok(Self {
            out: BufWriter::new(out),
            digest: Sha256::new(),
            bytes: 0,
            file,
        })
    }

    fn put(&mut self, text: &[u8]) -> Result<()> {
        self.out
            .write_all(text)
            .map_err(|e| failed(&self.file, &e))?;
        self.digest.update(text);
        self.bytes = u64::try_from(text.len())
            .ok()
            .and_then(|n| self.bytes.checked_add(n))
            .ok_or_else(|| Error::string("the file is too large to count"))?;
        Ok(())
    }

    fn done(self) -> Result<Written> {
        let file = self.out.into_inner().map_err(|e| failed(&self.file, &e))?;
        file.sync_all().map_err(|e| failed(&self.file, &e))?;
        let mut sha256 = String::with_capacity(64);
        for byte in self.digest.finalize() {
            let _ = write!(sha256, "{byte:02x}");
        }
        Ok(Written {
            file: self.file,
            bytes: self.bytes,
            sha256,
        })
    }
}

fn failed(what: &str, error: &dyn std::fmt::Display) -> Error {
    Error::string(&format!("cannot write {what}: {error}"))
}

/// Creates a file that only its owner can read.
fn private_file(path: &Path) -> std::io::Result<File> {
    let mut options = File::options();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(path)
}

/// Creates a directory that only its owner can enter; one that exists is refused.
fn private_dir(path: &Path) -> std::io::Result<()> {
    let mut builder = std::fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(path)
}

/// Makes `dir`, which must not exist, and the two directories in it.
fn prepare(dir: &Path) -> Result<()> {
    for path in [dir.to_path_buf(), dir.join("tables"), dir.join("files")] {
        private_dir(&path).map_err(|e| failed(&path.display().to_string(), &e))?;
    }
    Ok(())
}

/// Whether `name` is of the kind all the service's own are: it needs no escaping in SQL or in a file's name.
fn plain(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// `name`, which is [`plain`], as an SQL identifier.
fn quoted(name: &str) -> String {
    format!("\"{name}\"")
}

/// The statement that reads a whole table: the named columns of each row as JSON, and each as text, in the key's order.
fn select(table: &str, columns: &[String], key: Option<&str>) -> String {
    let names: Vec<String> = columns.iter().map(|c| quoted(c)).collect();
    let cells: Vec<String> = names.iter().map(|c| format!("t.{c}::text")).collect();
    let order = key.map_or_else(String::new, |k| format!(" ORDER BY {k}"));
    format!(
        "SELECT row_to_json(t)::text, ARRAY[{}]::text[] FROM (SELECT {} FROM public.{}) t{order}",
        cells.join(", "),
        names.join(", "),
        quoted(table)
    )
}

/// The columns to export of `table`, and those withheld.
fn split(table: &str, columns: Vec<String>) -> (Vec<String>, Vec<String>) {
    columns
        .into_iter()
        .partition(|column| !WITHHELD.contains(&(table, column.as_str())))
}

/// One table into its two files.
async fn table(
    tx: &mut crate::db::Tx,
    dir: &Path,
    (name, columns, key): (String, Vec<String>, Option<String>),
) -> Result<Table> {
    // Any name of another kind is refused, not guessed at.
    if let Some(odd) = std::iter::once(&name).chain(&columns).find(|n| !plain(n)) {
        return Err(Error::string(&format!(
            "the table {name:?} has a name this export cannot use: {odd:?}"
        )));
    }
    let (columns, withheld) = split(&name, columns);
    let mut jsonl = Sink::new(dir, format!("tables/{name}.jsonl"))?;
    let mut csv = Sink::new(dir, format!("tables/{name}.csv"))?;
    csv.put(crate::bulk::csv_row(&columns).as_bytes())?;
    let sql = select(&name, &columns, key.as_deref());
    let mut count = 0_u64;
    {
        let mut rows = sqlx::query_as::<_, (String, Vec<Option<String>>)>(sqlx::AssertSqlSafe(sql))
            .fetch(tx.conn());
        while let Some(row) = std::future::poll_fn(|cx| rows.as_mut().poll_next(cx)).await {
            let (json, cells) = row?;
            jsonl.put(json.as_bytes())?;
            jsonl.put(b"\n")?;
            let cells: Vec<String> = cells.into_iter().map(Option::unwrap_or_default).collect();
            csv.put(crate::bulk::csv_row(&cells).as_bytes())?;
            count = count
                .checked_add(1)
                .ok_or_else(|| Error::string("too many rows to count"))?;
        }
    }
    Ok(Table {
        name,
        columns,
        withheld,
        rows: count,
        jsonl: jsonl.done()?,
        csv: csv.done()?,
    })
}

/// One stored file, checked against the digest its row has.
fn stored(dir: &Path, row: (Uuid, String, String, String)) -> Result<Stored> {
    let (pid, filename, sha256, key) = row;
    let (content, problem) = match Store::from_env().get(&key) {
        Ok(bytes) if sha256_hex(&bytes) == sha256 => {
            let mut sink = Sink::new(dir, format!("files/{pid}"))?;
            sink.put(&bytes)?;
            (Some(sink.done()?), None)
        }
        Ok(_) => (None, Some("it is not what was stored".to_string())),
        Err(error) => (None, Some(format!("it cannot be read: {error}"))),
    };
    Ok(Stored {
        pid,
        filename,
        content,
        problem,
    })
}

/// Writes the export into `dir`, which must not exist yet. `SHA256SUMS` is written last, so a directory without it is
/// not a whole export. A stored file that is missing or damaged does not stop it: [`Manifest::missing`] names it.
///
/// The act is audited first, and an export that cannot be recorded is not made (NFR-6); its row is in the export.
///
/// # Errors
///
/// When `dir` exists or cannot be written, or the database fails. What was written until then stays.
pub async fn export(ctx: &AppContext, dir: &Path) -> Result<Manifest> {
    let taken_at = crate::datetime::Timestamp::now();
    prepare(dir)?;
    AuditModel::record_on(
        crate::db::pool(ctx),
        Uuid::nil(),
        "deployment_exported",
        None,
        Some(serde_json::json!({ "format": FORMAT })),
    )
    .await?;
    let mut tx = crate::db::begin(ctx).await?;
    for setting in [
        "SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY",
        "SET LOCAL TimeZone = 'UTC'",
        "SET LOCAL statement_timeout = 0",
        "SET LOCAL transaction_timeout = 0",
        "SET LOCAL idle_in_transaction_session_timeout = 0",
        // A policy on a table then fails the export instead of quietly leaving rows out.
        "SET LOCAL row_security = off",
    ] {
        sqlx::query(setting).execute(tx.conn()).await?;
    }
    let deployment = sqlx::query_scalar("SELECT deployment_id FROM deployment WHERE id = 1")
        .fetch_optional(tx.conn())
        .await?;
    let latest_migration = sqlx::query_scalar("SELECT max(version) FROM _sqlx_migrations")
        .fetch_one(tx.conn())
        .await?;
    let found: Vec<(String, Vec<String>, Option<String>)> = sqlx::query_as(
        "SELECT c.relname::text, array_agg(a.attname::text ORDER BY a.attnum),
                (SELECT string_agg('t.' || quote_ident(k.attname), ', ' ORDER BY array_position(i.indkey::int2[], k.attnum))
                 FROM pg_index i JOIN pg_attribute k ON k.attrelid = i.indrelid AND k.attnum = ANY (i.indkey::int2[])
                 WHERE i.indrelid = c.oid AND i.indisprimary)
         FROM pg_class c JOIN pg_attribute a ON a.attrelid = c.oid AND a.attnum > 0 AND NOT a.attisdropped
         WHERE c.relnamespace = 'public'::regnamespace AND c.relkind IN ('r', 'p') AND NOT c.relispartition
         GROUP BY c.oid, c.relname ORDER BY c.relname",
    )
    .fetch_all(tx.conn())
    .await?;
    let mut tables = Vec::with_capacity(found.len());
    for one in found {
        tables.push(table(&mut tx, dir, one).await?);
    }
    let kept: Vec<(Uuid, String, String, String)> = sqlx::query_as(
        "SELECT pid, filename, sha256, storage_key FROM artifacts WHERE storage_key IS NOT NULL ORDER BY id",
    )
    .fetch_all(tx.conn())
    .await?;
    tx.rollback().await?;
    let files = kept
        .into_iter()
        .map(|row| stored(dir, row))
        .collect::<Result<_>>()?;
    let manifest = Manifest {
        format: FORMAT,
        deployment,
        taken_at,
        service_version: env!("CARGO_PKG_VERSION"),
        latest_migration,
        tables,
        files,
    };
    sums(dir, &manifest)?;
    Ok(manifest)
}

/// `manifest.json`, then `SHA256SUMS` over it and everything it lists, in the form `sha256sum -c` reads.
fn sums(dir: &Path, manifest: &Manifest) -> Result<()> {
    let mut sink = Sink::new(dir, "manifest.json".into())?;
    sink.put(serde_json::to_string_pretty(manifest)?.as_bytes())?;
    sink.put(b"\n")?;
    let own = sink.done()?;
    let mut list = Sink::new(dir, "SHA256SUMS".into())?;
    let tables = manifest.tables.iter().flat_map(|t| [&t.jsonl, &t.csv]);
    let files = manifest.files.iter().filter_map(|f| f.content.as_ref());
    for written in std::iter::once(&own).chain(tables).chain(files) {
        list.put(format!("{}  {}\n", written.sha256, written.file).as_bytes())?;
    }
    list.done()?;
    Ok(())
}

/// The one argument, `dir:<path>`.
///
/// # Errors
///
/// When it is missing, or there is another.
pub fn directory<'a>(args: impl IntoIterator<Item = (&'a String, &'a String)>) -> Result<PathBuf> {
    let mut dir = None;
    for (key, value) in args {
        if key != "dir" {
            return Err(Error::string(&format!("unknown argument {key:?}")));
        }
        dir = Some(value.trim()).filter(|v| !v.is_empty());
    }
    dir.map(PathBuf::from)
        .ok_or_else(|| Error::string("name a new directory to write to: dir:<path>"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_table_is_read_by_its_key_with_every_name_quoted() {
        let columns = ["id".to_string(), "order".to_string()];
        assert_eq!(
            select("plans", &columns, Some("t.id")),
            "SELECT row_to_json(t)::text, ARRAY[t.\"id\"::text, t.\"order\"::text]::text[] \
             FROM (SELECT \"id\", \"order\" FROM public.\"plans\") t ORDER BY t.id"
        );
        assert!(plain("plan_links") && !plain("od\"d") && !plain("../x") && !plain(""));
        assert!(select("plans", &columns, None).ends_with("\"plans\") t"));
    }

    #[test]
    fn a_column_that_holds_a_credential_is_withheld_from_its_own_table_only() {
        let columns = || vec!["id".to_string(), "url".to_string()];
        let (kept, withheld) = split("webhook_deliveries", columns());
        assert_eq!((kept, withheld), (vec!["id".into()], vec!["url".into()]));
        assert_eq!(split("plan_links", columns()), (columns(), vec![]));
    }

    #[test]
    fn the_directory_is_asked_for_by_name() {
        let pair = |k: &str, v: &str| vec![(k.to_string(), v.to_string())];
        let read = |args: Vec<(String, String)>| directory(args.iter().map(|(k, v)| (k, v)));
        assert_eq!(read(pair("dir", " /x ")).unwrap(), PathBuf::from("/x"));
        assert!(read(pair("dir", " ")).is_err());
        assert!(read(pair("to", "/x")).is_err());
        assert!(read(vec![]).is_err());
    }

    #[test]
    fn the_directory_must_be_new_and_everything_in_it_is_its_owners_alone() {
        let dir = std::env::temp_dir().join(format!("ppm-export-{}", Uuid::new_v4()));
        prepare(&dir).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
            Sink::new(&dir, "files/x".into()).unwrap().done().unwrap();
            assert_eq!(mode(&dir), 0o700);
            assert_eq!(mode(&dir.join("tables")), 0o700);
            assert_eq!(mode(&dir.join("files")), 0o700);
            assert_eq!(mode(&dir.join("files/x")), 0o600);
        }
        assert!(prepare(&dir).is_err(), "it exists now");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
