//! Tantivy-backed full-text search over stored plans.
//!
//! Replaces the earlier Postgres `ILIKE '%q%'` name search (spec §13),
//! adding tokenized full-text, fuzzy (typo-tolerant), and phonetic
//! (Soundex) retrieval, plus the **blocking** query that gives
//! `check-duplicates` a candidate set instead of a capped full scan.
//!
//! ## The index is a candidate generator, not a source of truth
//!
//! Every hit is a `pid` that the caller resolves against Postgres, and
//! soft-deleted rows are invisible to that lookup. So an index that has
//! drifted **stale** degrades gracefully: a document for a since-deleted
//! row simply fails to resolve and is dropped from the response — it can
//! never resurrect a record or leak a deleted one. The failure mode that
//! does matter is the opposite one (a *missing* document hides a live
//! record from search), which is why indexing failures are logged loudly
//! and [`crate::tasks::search::reindex`] exists to rebuild from the
//! database.
//!
//! Indexing is wired into `src/streaming.rs` — the one seam the plan
//! controller writes through — so no write path can quietly skip it.
//!
//! ## `kind` is a search filter, never a dedup gate
//!
//! `kind` is indexed (`src/search/index.rs`) so `search_page` can accept
//! an optional exact filter — a caller narrowing a search to one kind
//! (`?kind=project`). `SearchEngine::candidates` (the `check-duplicates`
//! blocking query) deliberately never applies it: the embedded matcher is
//! kind-agnostic by design (two plans with different `kind` labels may
//! still be the same identity), and gating duplicate detection by kind
//! would silently reintroduce the per-kind collection boundary the
//! service's data model removed. See `AGENTS.md` golden rule 5.

use std::path::Path;
use std::sync::{Mutex, OnceLock};

use axa::Error;
use project_portfolio_management_matcher::{Plan, phonetic::soundex};
use tantivy::{
    IndexWriter, TantivyDocument,
    collector::TopDocs,
    doc,
    query::{BooleanQuery, FuzzyTermQuery, Occur, Query, QueryParser, TermQuery},
    schema::{IndexRecordOption, Term, Value},
};
use uuid::Uuid;

pub mod index;

pub use index::{IndexStats, PlanIndex, PlanIndexSchema};

/// Result alias for the search layer (axa's error type, so handlers can
/// propagate with `?`).
pub type Result<T> = std::result::Result<T, Error>;

/// Build a search error. Kept in one place so every message carries the
/// same `search:` prefix in logs.
pub(crate) fn err(msg: &str) -> Error {
    Error::Message(format!("search: {msg}"))
}

/// Environment variable naming the index directory.
pub const INDEX_PATH_ENV: &str = "PROJECT_PORTFOLIO_MANAGEMENT_SEARCH_INDEX_PATH";

/// Index directory used when [`INDEX_PATH_ENV`] is unset.
pub const DEFAULT_INDEX_PATH: &str = "data/search-index";

/// Maximum Levenshtein distance for fuzzy term matching. Two edits is
/// the family-wide setting, chosen so a transposed or doubled letter
/// still matches while unrelated short names do not.
const FUZZY_DISTANCE: u8 = 2;

/// The file in the index directory that says the index holds every plan. It is absent while a rebuild runs, after one that
/// was interrupted, and in an index built before it was written; the next start then fills the index (AU-137).
pub const COMPLETE_FILE: &str = "complete";

/// Writer heap budget, in megabytes. Writes here are single-record, so
/// the buffer only has to hold one document plus Tantivy's overhead.
const WRITER_HEAP_MB: usize = 50;

/// Process-wide engine, initialized on first use.
///
/// `None` means the index could not be opened; that is recorded once
/// (not per request) and callers surface it rather than silently
/// returning no results — an empty result set and a broken index must
/// not look the same to an operator.
static ENGINE: OnceLock<Option<SearchEngine>> = OnceLock::new();

/// The configured index directory: [`INDEX_PATH_ENV`], else
/// [`DEFAULT_INDEX_PATH`].
#[must_use]
pub fn index_path() -> String {
    std::env::var(INDEX_PATH_ENV).unwrap_or_else(|_| DEFAULT_INDEX_PATH.to_string())
}

/// The process-wide search engine, or `None` when the index could not be
/// opened (the failure is logged once, at first use).
pub fn engine() -> Option<&'static SearchEngine> {
    ENGINE
        .get_or_init(|| {
            let path = index_path();
            match SearchEngine::new(&path) {
                Ok(engine) => {
                    tracing::info!(path = %path, "search index opened");
                    Some(engine)
                }
                Err(e) => {
                    tracing::error!(path = %path, error = %e, "search index unavailable");
                    None
                }
            }
        })
        .as_ref()
}

/// Which retrieval route a search uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchMode {
    /// Tokenized full-text over every indexed field.
    Exact,
    /// Typo-tolerant term matching (Levenshtein ≤ `FUZZY_DISTANCE`).
    Fuzzy,
    /// Soundex codes — names that sound alike.
    Phonetic,
}

/// The writes an index is known to have missed.
#[derive(Debug, Default)]
struct Missed {
    /// How many.
    count: u64,
    /// The file that says the index is complete is still to be removed, because that failed.
    unrecorded: bool,
}

/// Before the process ends: try once more to record that the index missed a write, if that failed until now. An index
/// that was never opened is left alone.
pub fn before_stop() {
    if let Some(Some(engine)) = ENGINE.get() {
        engine.record_missed();
    }
}

/// High-level search facade over a [`PlanIndex`].
pub struct SearchEngine {
    /// The underlying Tantivy index wrapper.
    index: PlanIndex,
    /// The single long-lived Tantivy writer.
    ///
    /// Held for the process rather than created per call. Tantivy's
    /// `IndexWriter` allocates its whole `WRITER_HEAP_MB` arena and
    /// spawns merge threads on construction, so building one per
    /// indexed document put **~150 ms of pure setup on every create,
    /// update, merge, and delete** — measured in `benches/`, not
    /// guessed. It also took and released the index directory's
    /// exclusive writer lock each time, so two concurrent writes could
    /// collide on it; one owner cannot.
    writer: Mutex<PendingWriter>,
    /// How many writes (as counted by [`PendingWriter::added`]) are committed and visible to the
    /// reader. Held while committing, so writers that arrive during a commit wait here and find
    /// their write already covered by it (group commit, CQ-10).
    committed: Mutex<u64>,
    /// The writes the index is known to have missed since it was opened. Held while the index is marked complete or
    /// not, so that a rebuild does not mark one that missed a write meanwhile.
    missed: Mutex<Missed>,
    /// Filesystem path the index lives at (diagnostics / reopen).
    pub index_path: String,
}

/// The writer and a count of the writes made through it, so a commit can say which writes it
/// covers.
struct PendingWriter {
    /// The index writer; guarded by its owner's lock.
    writer: IndexWriter,
    /// Running count of writes made through this writer; a write is durable once the committed count reaches its value.
    added: u64,
}

impl SearchEngine {
    /// The shared writer.
    ///
    /// A poisoned lock means an earlier write panicked. We recover the
    /// guard rather than failing for ever: the only operations held
    /// across it are `delete_term` / `add_document` / `commit`, and a
    /// permanently dead index would be a worse outcome than a retry.
    fn writer(&self) -> std::sync::MutexGuard<'_, PendingWriter> {
        self.writer
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
    /// Open or create the index under `path`, creating the directory if
    /// it does not yet exist.
    ///
    /// # Errors
    ///
    /// When the directory cannot be created or the index cannot be
    /// opened/created.
    pub fn new<P: AsRef<Path>>(path: P) -> Result<Self> {
        let p = path.as_ref();
        std::fs::create_dir_all(p).map_err(|e| err(&format!("ensure index dir: {e}")))?;
        let index = PlanIndex::create_or_open(p)?;
        // One writer for the process (see the field's docs).
        let writer = Mutex::new(PendingWriter {
            writer: index.writer(WRITER_HEAP_MB)?,
            added: 0,
        });
        Ok(Self {
            index,
            writer,
            committed: Mutex::new(0),
            missed: Mutex::default(),
            index_path: p.to_string_lossy().into_owned(),
        })
    }

    /// Index (or re-index) one plan under its public id ([`Self::write_plans`]).
    ///
    /// # Errors
    ///
    /// When the writer cannot be acquired or the commit fails.
    pub fn index_plan(&self, pid: Uuid, plan: &Plan) -> Result<()> {
        self.write_plans([(pid, Some(plan))])
    }

    /// Index (or re-index) plans under their public ids, and take out those given as `None`, in one commit. The writer is let go between two plans, so another
    /// write waits for one plan and for the commit, not for all of them.
    ///
    /// Idempotent: the prior document for a `pid` is deleted in the same
    /// writer batch, so an update replaces rather than duplicates. That
    /// matters because a duplicate document would let a *former* name go
    /// on matching for ever.
    ///
    /// # Errors
    ///
    /// When the writer cannot be acquired or the commit fails.
    pub fn write_plans<'a>(
        &self,
        plans: impl IntoIterator<Item = (Uuid, Option<&'a Plan>)>,
    ) -> Result<()> {
        let s = self.index.schema();
        let mut last = None;
        for (pid, plan) in plans {
            let mut pending = self.writer();
            let writer = &mut pending.writer;
            let pid_str = pid.to_string();
            // Replace-in-place: same batch, so a crash between the two
            // cannot leave the record indexed twice.
            writer.delete_term(Term::from_field_text(s.pid, &pid_str));
            if let Some(plan) = plan {
                writer
                    .add_document(doc!(
                        s.pid => pid_str,
                        s.name => plan.name.clone(),
                        s.alternate_names => plan.alternate_names.join(" "),
                        s.name_phonetic => phonetic_codes(&name_text(plan)),
                        s.identifiers => identifier_text(plan),
                        s.keywords => plan.keywords.join(" "),
                        s.tags => plan.tags.join(" "),
                        s.goals => goal_text(plan),
                        s.owner_org_name => plan.owner_org_name.clone().unwrap_or_default(),
                        s.code => plan.code.clone().unwrap_or_default(),
                        s.owner_org_id => plan.owner_org_id.clone().unwrap_or_default(),
                        s.kind => plan
                            .kind
                            .map_or_default(|k| format!("{k:?}").to_lowercase()),
                        s.status => plan
                            .status
                            .as_ref()
                            .map_or_default(|t| format!("{t:?}").to_lowercase()),
                        s.active => "true",
                    ))
                    .map_err(tantivy_err)?;
            }
            pending.added += 1;
            last = Some(pending.added);
        }
        last.map_or(Ok(()), |last| self.commit_through(last))
    }

    /// Make every write up to number `mine` durable and visible to search, committing only if
    /// no other caller's commit has already covered it. Concurrent writers add their documents
    /// one after another (quickly) and then share one commit (an fsync), instead of each paying
    /// for its own. A caller still returns only once its own write is searchable.
    fn commit_through(&self, mine: u64) -> Result<()> {
        let mut committed = self
            .committed
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if *committed >= mine {
            return Ok(());
        }
        let mut pending = self.writer();
        let upto = pending.added;
        pending.writer.commit().map_err(tantivy_err)?;
        drop(pending);
        self.index.reload()?;
        *committed = upto;
        Ok(())
    }

    /// Remove a plan from the index by public id. Called on soft-delete
    /// (and for the duplicate side of a merge), because a soft-deleted
    /// row must stop being a search hit.
    ///
    /// # Errors
    ///
    /// When the delete commit fails.
    pub fn delete_plan(&self, pid: Uuid) -> Result<()> {
        self.write_plans([(pid, None)])
    }

    /// Drop every document. Used by the rebuild task before replaying
    /// the database, so a record deleted while the index was offline
    /// does not survive the rebuild.
    ///
    /// # Errors
    ///
    /// When the delete-all commit fails.
    pub fn clear(&self) -> Result<()> {
        let mut pending = self.writer();
        pending.writer.delete_all_documents().map_err(tantivy_err)?;
        pending.added += 1;
        let mine = pending.added;
        drop(pending);
        self.commit_through(mine)
    }

    /// Whether the index is known to hold every plan ([`COMPLETE_FILE`]). A file that could not be removed after a missed
    /// write does not count.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        !self.missed_guard().unrecorded && Path::new(&self.index_path).join(COMPLETE_FILE).exists()
    }

    /// Record that the index holds every plan, or that it may not.
    ///
    /// # Errors
    ///
    /// When the file cannot be written or removed.
    pub fn set_complete(&self, complete: bool) -> Result<()> {
        let path = Path::new(&self.index_path).join(COMPLETE_FILE);
        let done = if complete {
            std::fs::File::create(&path).and_then(|file| file.sync_all())
        } else {
            match std::fs::remove_file(&path) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                other => other,
            }
        };
        done.map_err(|e| err(&format!("record completeness: {e}")))
    }

    /// The writes the index is known to have missed so far; a rebuild reads it first, for [`Self::complete_unless_missed`].
    #[must_use]
    pub fn missed(&self) -> u64 {
        self.missed_guard().count
    }

    /// Record that a write did not reach the index: it is not complete, so the next start fills it. When the file that says
    /// it is complete cannot be removed, that is tried again by [`Self::record_missed`]. Logs which it is.
    pub fn miss(&self) {
        let mut missed = self.missed_guard();
        missed.count += 1;
        match self.set_complete(false) {
            Ok(()) => {
                missed.unrecorded = false;
                tracing::error!(
                    "the search index missed a change to a plan; the next start fills it"
                );
            }
            Err(error) => {
                missed.unrecorded = true;
                tracing::error!(
                    %error,
                    "the search index missed a change to a plan, and the file `complete` in its directory could not be \
                     removed, so the next start would not fill it; this is tried again at the next write and at a clean stop"
                );
            }
        }
    }

    /// Remove the file that says the index is complete, if [`Self::miss`] could not; otherwise nothing is done.
    pub fn record_missed(&self) {
        let mut missed = self.missed_guard();
        if !missed.unrecorded {
            return;
        }
        match self.set_complete(false) {
            Ok(()) => {
                missed.unrecorded = false;
                tracing::warn!(
                    "the search index is now marked as not complete; the next start fills it"
                );
            }
            Err(error) => tracing::error!(
                %error,
                "the file `complete` in the directory of the search index still cannot be removed; remove it before the \
                 next start, or run search_reindex"
            ),
        }
    }

    /// Record that the index holds every plan, unless it has missed a write since [`Self::missed`] said `before`; whether
    /// it was recorded.
    ///
    /// # Errors
    ///
    /// When the file cannot be written.
    pub fn complete_unless_missed(&self, before: u64) -> Result<bool> {
        let mut missed = self.missed_guard();
        if missed.count != before {
            return Ok(false);
        }
        self.set_complete(true)?;
        missed.unrecorded = false;
        Ok(true)
    }

    /// The missed writes; a count poisoned by a panic is still a count.
    fn missed_guard(&self) -> std::sync::MutexGuard<'_, Missed> {
        self.missed
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// **Blocking query** for duplicate detection: the candidate set an
    /// incoming plan should be scored against.
    ///
    /// Union of three retrieval routes, because a duplicate can present
    /// as any one of them:
    ///
    /// 1. fuzzy name / alternate-name tokens (a re-named or abbreviated
    ///    plan),
    /// 2. exact identifier values (Jira key / Asana GID / URI / UUID —
    ///    the matcher's deterministic short-circuits; a record filed
    ///    under a completely different name is *only* reachable this
    ///    way),
    /// 3. phonetic codes of the name (a name transcribed by ear).
    ///
    /// Deliberately **not** filtered by `kind`: the matcher is
    /// kind-agnostic (see the module doc and `AGENTS.md` golden rule 5)
    /// — a `Portfolio`-labelled plan and a `Program`-labelled plan may
    /// still be the same identity, so gating candidates by kind would
    /// silently reintroduce a boundary the data model does not have.
    ///
    /// # Errors
    ///
    /// When the search fails.
    pub fn candidates(&self, plan: &Plan, limit: usize) -> Result<Vec<String>> {
        let searcher = self.index.reader().searcher();
        let s = self.index.schema();
        let mut sub: Vec<(Occur, Box<dyn Query>)> = Vec::new();

        let name_tokens = tokenize(&name_text(plan));
        for t in &name_tokens {
            for f in [s.name, s.alternate_names] {
                sub.push((
                    Occur::Should,
                    Box::new(FuzzyTermQuery::new(
                        Term::from_field_text(f, t),
                        FUZZY_DISTANCE,
                        true,
                    )),
                ));
            }
            if let Some(code) = soundex(t) {
                sub.push((
                    Occur::Should,
                    Box::new(TermQuery::new(
                        Term::from_field_text(s.name_phonetic, &code.to_lowercase()),
                        IndexRecordOption::Basic,
                    )),
                ));
            }
        }
        for t in tokenize(&identifier_text(plan)) {
            sub.push((
                Occur::Should,
                Box::new(TermQuery::new(
                    Term::from_field_text(s.identifiers, &t),
                    IndexRecordOption::Basic,
                )),
            ));
        }

        if sub.is_empty() {
            return Ok(Vec::new());
        }
        self.collect_pids(&searcher, &BooleanQuery::new(sub), limit)
    }

    /// Document and segment counts for the live index.
    ///
    /// # Errors
    ///
    /// When index stats cannot be read.
    pub fn stats(&self) -> Result<IndexStats> {
        self.index.stats()
    }

    /// Force the reader to observe the latest committed segments.
    ///
    /// # Errors
    ///
    /// When the reader fails to reload.
    pub fn reload(&self) -> Result<()> {
        self.index.reload()
    }

    /// One page of hits **plus the true total**: `(pids, total)`.
    ///
    /// The total comes from Tantivy's `Count` collector rather than the
    /// page length. No endpoint reports it any more: lists page by cursor
    /// with no total, which would count plans the caller may not see
    /// (`agents/restful.md`). `mode` picks the same three
    /// retrieval routes the un-paged methods expose; `kind_filter`, when
    /// set, additionally requires the exact (lowercased) `kind` label —
    /// an opt-in narrowing the caller requests, not a gate the service
    /// imposes (see the module doc).
    ///
    /// # Errors
    ///
    /// When the search fails.
    pub fn search_page(
        &self,
        query_str: &str,
        mode: SearchMode,
        kind_filter: Option<&str>,
        limit: usize,
        offset: usize,
    ) -> Result<(Vec<String>, usize)> {
        let searcher = self.index.reader().searcher();
        let Some(query) = self.build_query(query_str, mode, kind_filter) else {
            return Ok((Vec::new(), 0));
        };
        // Ask for the whole prefix up to the page end, then skip: Tantivy
        // has no "start at N" collector, and the offset is bounded by the
        // caller precisely so this stays finite.
        let wanted = offset
            .checked_add(limit)
            .ok_or_else(|| Error::Message("the search page end is out of range".into()))?;
        let (top, total) = searcher
            .search(
                query.as_ref(),
                &(
                    tantivy::collector::TopDocs::with_limit(wanted.max(1)).order_by_score(),
                    tantivy::collector::Count,
                ),
            )
            .map_err(tantivy_err)?;
        let s = self.index.schema();
        let mut pids = Vec::new();
        for (_score, addr) in top.into_iter().skip(offset) {
            let doc: TantivyDocument = searcher.doc(addr).map_err(tantivy_err)?;
            if let Some(v) = doc.get_first(s.pid)
                && let Some(t) = v.as_str()
            {
                pids.push(t.to_string());
            }
        }
        Ok((pids, total))
    }

    /// Build the query for one retrieval mode, optionally `Must`-combined
    /// with an exact `kind` filter, or `None` when the input tokenizes to
    /// nothing (an empty query matches nothing rather than everything).
    fn build_query(
        &self,
        query_str: &str,
        mode: SearchMode,
        kind_filter: Option<&str>,
    ) -> Option<Box<dyn Query>> {
        let s = self.index.schema();
        let base: Box<dyn Query> = match mode {
            SearchMode::Exact => {
                let fields = vec![
                    s.name,
                    s.alternate_names,
                    s.owner_org_name,
                    s.identifiers,
                    s.keywords,
                    s.tags,
                    s.goals,
                ];
                let parser = QueryParser::for_index(self.index.index(), fields.clone());
                if let Ok(query) = parser.parse_query(query_str) {
                    query
                } else {
                    // A query the parser rejects (unbalanced quotes, a
                    // bare operator) becomes an OR over its tokens rather
                    // than an error — a stray quote in a search box must
                    // not be a 500.
                    let tokens = tokenize(query_str);
                    if tokens.is_empty() {
                        return None;
                    }
                    let sub: Vec<(Occur, Box<dyn Query>)> = tokens
                        .iter()
                        .flat_map(|t| {
                            fields.iter().map(move |f| {
                                let q: Box<dyn Query> = Box::new(TermQuery::new(
                                    Term::from_field_text(*f, t),
                                    IndexRecordOption::Basic,
                                ));
                                (Occur::Should, q)
                            })
                        })
                        .collect();
                    Box::new(BooleanQuery::new(sub))
                }
            }
            SearchMode::Fuzzy => {
                let tokens = tokenize(query_str);
                if tokens.is_empty() {
                    return None;
                }
                let fields = [s.name, s.alternate_names, s.owner_org_name, s.keywords];
                let mut sub: Vec<(Occur, Box<dyn Query>)> = Vec::new();
                for t in &tokens {
                    for f in fields {
                        sub.push((
                            Occur::Should,
                            Box::new(FuzzyTermQuery::new(
                                Term::from_field_text(f, t),
                                FUZZY_DISTANCE,
                                true,
                            )),
                        ));
                    }
                }
                Box::new(BooleanQuery::new(sub))
            }
            SearchMode::Phonetic => {
                let codes: Vec<String> = tokenize(query_str)
                    .iter()
                    .filter_map(|t| soundex(t))
                    .collect();
                if codes.is_empty() {
                    return None;
                }
                let sub: Vec<(Occur, Box<dyn Query>)> = codes
                    .iter()
                    .map(|c| {
                        let q: Box<dyn Query> = Box::new(TermQuery::new(
                            Term::from_field_text(s.name_phonetic, &c.to_lowercase()),
                            IndexRecordOption::Basic,
                        ));
                        (Occur::Should, q)
                    })
                    .collect();
                Box::new(BooleanQuery::new(sub))
            }
        };
        match kind_filter {
            None => Some(base),
            Some(kind) => {
                let kind_term: Box<dyn Query> = Box::new(TermQuery::new(
                    Term::from_field_text(s.kind, &kind.to_lowercase()),
                    IndexRecordOption::Basic,
                ));
                Some(Box::new(BooleanQuery::new(vec![
                    (Occur::Must, base),
                    (Occur::Must, kind_term),
                ])))
            }
        }
    }

    /// Run `query` and project the top `limit` hits down to their stored
    /// `pid` strings, dropping any document missing one.
    fn collect_pids(
        &self,
        searcher: &tantivy::Searcher,
        query: &dyn Query,
        limit: usize,
    ) -> Result<Vec<String>> {
        // `TopDocs::with_limit` panics on zero, so a caller asking for
        // nothing gets nothing rather than a crash.
        if limit == 0 {
            return Ok(Vec::new());
        }
        let s = self.index.schema();
        let top = searcher
            .search(query, &TopDocs::with_limit(limit).order_by_score())
            .map_err(tantivy_err)?;
        let mut pids = Vec::with_capacity(top.len());
        for (_score, addr) in top {
            let doc: TantivyDocument = searcher.doc(addr).map_err(tantivy_err)?;
            if let Some(v) = doc.get_first(s.pid)
                && let Some(t) = v.as_str()
            {
                pids.push(t.to_string());
            }
        }
        Ok(pids)
    }
}

/// Every name-ish string on the plan, space-joined — the text the
/// phonetic field and the blocking query are built from.
fn name_text(plan: &Plan) -> String {
    let mut parts = vec![plan.name.clone()];
    parts.extend(plan.alternate_names.iter().cloned());
    parts.join(" ")
}

/// Identifier values, space-joined. Schemes are not indexed: a caller
/// searching for a Jira key should not have to know it is a Jira key.
fn identifier_text(plan: &Plan) -> String {
    plan.identifiers
        .iter()
        .map(|i| i.value.as_str())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Goal titles, space-joined — the defining attribute of a plan: what it
/// is trying to achieve.
fn goal_text(plan: &Plan) -> String {
    plan.goals
        .iter()
        .map(|g| g.title.as_str())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Soundex code for each token of `text`, space-joined. Tokens with no
/// ASCII letter (a pure number) encode to nothing and are dropped.
fn phonetic_codes(text: &str) -> String {
    tokenize(text)
        .iter()
        .filter_map(|t| soundex(t))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Wrap a Tantivy failure into the service's search error.
#[expect(
    clippy::needless_pass_by_value,
    reason = "passed directly as a `.map_err(tantivy_err)` function pointer"
)]
fn tantivy_err(e: tantivy::TantivyError) -> Error {
    err(&e.to_string())
}

/// Split a string into lowercase alphanumeric tokens, dropping empties.
/// Punctuation and underscores separate, so `"Apollo, Inc."` yields
/// `["apollo", "inc"]`.
fn tokenize(s: &str) -> Vec<String> {
    s.split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use project_portfolio_management_matcher::{Goal, IdentifierScheme, PlanIdentifier, PlanKind};
    use tempfile::TempDir;

    /// An engine over a throwaway directory, plus the directory guard.
    fn engine_in_temp() -> (SearchEngine, TempDir) {
        let dir = TempDir::new().unwrap();
        let engine = SearchEngine::new(dir.path()).unwrap();
        (engine, dir)
    }

    /// Index one plan and return the pid it was filed under.
    fn index(engine: &SearchEngine, plan: &Plan) -> Uuid {
        let pid = Uuid::new_v4();
        engine.index_plan(pid, plan).unwrap();
        pid
    }

    /// A fully-populated plan.
    fn apollo_plan() -> Plan {
        Plan {
            kind: Some(PlanKind::Project),
            alternate_names: vec!["Project Apollo".into()],
            owner_org_name: Some("Acme Astronautics".into()),
            owner_org_id: Some("organization:9a2f".into()),
            code: Some("PROJ-2026".into()),
            goals: vec![Goal {
                title: "Cut launch latency".into(),
                ..Default::default()
            }],
            keywords: vec!["migration".into()],
            identifiers: vec![PlanIdentifier {
                scheme: IdentifierScheme::JiraProjectKey,
                value: "APOLLO".into(),
            }],
            ..Plan::new("Apollo platform migration")
        }
    }

    /// An indexed plan is found by an exact full-text query.
    #[test]
    fn index_and_exact_search() {
        let (engine, _dir) = engine_in_temp();
        let pid = index(&engine, &apollo_plan());
        let (hits, total) = engine
            .search_page("Apollo", SearchMode::Exact, None, 10, 0)
            .unwrap();
        assert_eq!(hits, vec![pid.to_string()]);
        assert_eq!(total, 1);
    }

    /// Writers that share a commit (CQ-10) still each see their own write once they return, and
    /// a delete is visible when it returns.
    #[test]
    fn concurrent_writers_each_see_their_own_write() {
        let (engine, _dir) = engine_in_temp();
        let engine = &engine;
        std::thread::scope(|scope| {
            for n in 0..24 {
                scope.spawn(move || {
                    let name = format!("Groupcommit{n}x");
                    let pid = index(engine, &Plan::new(&name));
                    let (hits, _) = engine
                        .search_page(&name, SearchMode::Exact, None, 10, 0)
                        .unwrap();
                    assert_eq!(hits, vec![pid.to_string()], "write {n} not visible");
                    engine.delete_plan(pid).unwrap();
                    let (hits, _) = engine
                        .search_page(&name, SearchMode::Exact, None, 10, 0)
                        .unwrap();
                    assert!(hits.is_empty(), "delete {n} not visible");
                });
            }
        });
        assert_eq!(engine.stats().unwrap().num_docs, 0);
    }

    /// Fuzzy search survives a typo; exact search does not.
    #[test]
    fn fuzzy_search_tolerates_typo() {
        let (engine, _dir) = engine_in_temp();
        let pid = index(&engine, &Plan::new("Delivery programme"));
        assert!(
            engine
                .search_page("Delivry", SearchMode::Exact, None, 10, 0)
                .unwrap()
                .0
                .is_empty()
        );
        assert_eq!(
            engine
                .search_page("Delivry", SearchMode::Fuzzy, None, 10, 0)
                .unwrap()
                .0,
            vec![pid.to_string()]
        );
    }

    /// Phonetic search finds a name by how it sounds, and a query with no sound in it finds nothing (and does not error).
    #[test]
    fn phonetic_search_matches_by_sound_and_an_empty_code_finds_nothing() {
        let (engine, _dir) = engine_in_temp();
        let pid = index(&engine, &Plan::new("Smith programme"));
        let found = |q: &str| {
            engine
                .search_page(q, SearchMode::Phonetic, None, 10, 0)
                .unwrap()
                .0
        };
        assert_eq!(found("Smyth"), vec![pid.to_string()]);
        assert_eq!(
            engine
                .search_page("Smyth", SearchMode::Phonetic, Some("project"), 10, 0)
                .unwrap()
                .0,
            Vec::<String>::new(),
            "the kind filter still applies"
        );
        assert!(found("123 !!").is_empty());
    }

    /// The secondary fields are searchable, not just the name — the goal
    /// title especially, since it is what a plan is *trying to achieve*.
    #[test]
    fn secondary_fields_are_searchable() {
        let (engine, _dir) = engine_in_temp();
        let pid = index(&engine, &apollo_plan()).to_string();
        for q in [
            "Project Apollo",
            "Acme Astronautics",
            "Cut launch latency",
            "migration",
            "APOLLO",
        ] {
            let (hits, _) = engine
                .search_page(q, SearchMode::Exact, None, 10, 0)
                .unwrap();
            assert_eq!(hits, vec![pid.clone()], "query {q}");
        }
    }

    /// `?kind=` narrows a search to one kind label — an opt-in filter,
    /// not the dedup gate the matcher deliberately lacks.
    #[test]
    fn kind_filter_narrows_search_but_is_optional() {
        let (engine, _dir) = engine_in_temp();
        let project_pid = index(&engine, &apollo_plan());
        let mut program = Plan::new("Apollo platform migration");
        program.kind = Some(PlanKind::Program);
        index(&engine, &program);

        // Unfiltered: both hit.
        let (hits, total) = engine
            .search_page("Apollo", SearchMode::Exact, None, 10, 0)
            .unwrap();
        assert_eq!(hits.len(), 2);
        assert_eq!(total, 2);

        // Filtered to "project": only the project-kind plan.
        let (hits, total) = engine
            .search_page("Apollo", SearchMode::Exact, Some("project"), 10, 0)
            .unwrap();
        assert_eq!(hits, vec![project_pid.to_string()]);
        assert_eq!(total, 1);
    }

    /// The blocking query does **not** filter by kind — a project-kind
    /// and a program-kind plan with the same identifying name/identifier
    /// still block against each other, matching the matcher's
    /// kind-agnostic dedup rule.
    #[test]
    fn candidates_ignore_kind() {
        let (engine, _dir) = engine_in_temp();
        let mut stored = apollo_plan();
        stored.kind = Some(PlanKind::Program);
        let pid = index(&engine, &stored);

        let mut query = apollo_plan();
        query.kind = Some(PlanKind::Project);
        assert_eq!(
            engine.candidates(&query, 10).unwrap(),
            vec![pid.to_string()],
            "candidates must reach a differently-kinded plan"
        );
    }

    /// Re-indexing the same pid replaces the document.
    #[test]
    fn reindex_replaces_rather_than_duplicates() {
        let (engine, _dir) = engine_in_temp();
        let pid = index(&engine, &Plan::new("Old Name"));
        engine.index_plan(pid, &Plan::new("New Name")).unwrap();
        assert_eq!(engine.stats().unwrap().num_docs, 1);
        let (hits, _) = engine
            .search_page("New", SearchMode::Exact, None, 10, 0)
            .unwrap();
        assert_eq!(hits, vec![pid.to_string()]);
        assert!(
            engine
                .search_page("Old", SearchMode::Exact, None, 10, 0)
                .unwrap()
                .0
                .is_empty()
        );
    }

    /// Deleting removes the document.
    #[test]
    fn delete_removes_from_index() {
        let (engine, _dir) = engine_in_temp();
        let pid = index(&engine, &Plan::new("Ephemeral Plan"));
        engine.delete_plan(pid).unwrap();
        assert_eq!(engine.stats().unwrap().num_docs, 0);
    }

    /// `clear` empties the index (the rebuild task's first step).
    #[test]
    fn clear_empties_the_index() {
        let (engine, _dir) = engine_in_temp();
        index(&engine, &Plan::new("One"));
        index(&engine, &Plan::new("Two"));
        engine.clear().unwrap();
        assert_eq!(engine.stats().unwrap().num_docs, 0);
    }

    /// The blocking query reaches a plan whose name is entirely
    /// different but whose identifier matches — the deterministic
    /// short-circuit case a name-only block would silently lose.
    #[test]
    fn candidates_block_on_identifier_alone() {
        let (engine, _dir) = engine_in_temp();
        let ident = PlanIdentifier {
            scheme: IdentifierScheme::JiraProjectKey,
            value: "APOLLO".into(),
        };
        let stored = Plan {
            identifiers: vec![ident.clone()],
            ..Plan::new("Wholly Unrelated Plan")
        };
        let pid = index(&engine, &stored);
        let query = Plan {
            identifiers: vec![ident],
            ..Plan::new("Apollo platform migration")
        };
        assert_eq!(
            engine.candidates(&query, 10).unwrap(),
            vec![pid.to_string()]
        );
    }

    /// A query with nothing to block on returns no candidates.
    #[test]
    fn candidates_of_an_empty_query_are_empty() {
        let (engine, _dir) = engine_in_temp();
        index(&engine, &apollo_plan());
        assert!(engine.candidates(&Plan::new("  "), 10).unwrap().is_empty());
    }

    /// A query Tantivy's parser rejects falls back to a token OR rather
    /// than erroring, so a stray quote in a search box is not a 500.
    #[test]
    fn unparseable_query_falls_back_to_tokens() {
        let (engine, _dir) = engine_in_temp();
        let pid = index(&engine, &Plan::new("Apollo platform migration"));
        let (hits, _) = engine
            .search_page("\"apollo", SearchMode::Exact, None, 10, 0)
            .unwrap();
        assert_eq!(hits, vec![pid.to_string()]);
    }

    /// A page reports the **whole** match count, not the page length.
    #[test]
    fn search_page_reports_the_total_not_the_page() {
        let (engine, _dir) = engine_in_temp();
        for i in 0..5 {
            index(&engine, &Plan::new(format!("Paging Plan {i}")));
        }
        let (hits, total) = engine
            .search_page("Paging", SearchMode::Exact, None, 2, 1)
            .unwrap();
        assert_eq!(hits.len(), 2, "the page is two hits");
        assert_eq!(total, 5, "the total ignores the window");
    }

    /// `tokenize` lowercases and splits on punctuation.
    #[test]
    fn tokenize_splits_on_punctuation() {
        assert_eq!(tokenize("Apollo, Inc."), vec!["apollo", "inc"]);
        assert_eq!(tokenize("   "), Vec::<String>::new());
    }

    #[test]
    fn reload_overflow_empty_and_zero_limit_edges() {
        let (engine, _dir) = engine_in_temp();
        let mut plan = apollo_plan();
        plan.status = Some(project_portfolio_management_matcher::PlanStatus::Active);
        index(&engine, &plan);
        engine.reload().unwrap();

        // Page end overflow returns an error cleanly instead of wrapping.
        assert!(
            engine
                .search_page("Apollo", SearchMode::Exact, None, 10, usize::MAX)
                .is_err()
        );
        // Unparseable query with no tokens returns empty.
        assert_eq!(
            engine
                .search_page("\"\"", SearchMode::Exact, None, 10, 0)
                .unwrap(),
            (Vec::new(), 0)
        );
        // Fuzzy empty tokens returns empty.
        assert_eq!(
            engine
                .search_page("   ", SearchMode::Fuzzy, None, 10, 0)
                .unwrap(),
            (Vec::new(), 0)
        );
        // Zero-limit candidates returns empty without panicking.
        assert!(engine.candidates(&plan, 0).unwrap().is_empty());
        // Error wrapper formats Tantivy errors cleanly.
        let wrapped = tantivy_err(tantivy::TantivyError::InvalidArgument("bad".into()));
        assert!(wrapped.to_string().contains("bad"));
    }
}
