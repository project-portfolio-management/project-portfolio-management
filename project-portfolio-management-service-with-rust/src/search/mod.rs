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

use std::collections::{BTreeSet, HashSet};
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

/// The file in the index directory that says the index holds every plan, and up to which database transaction it holds the
/// changes (AU-190). It is absent while a rebuild runs and after one that was interrupted, and holds no number in an index
/// from before the number was written; the next start then fills the index (AU-137).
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

/// What each route of [`SearchEngine::candidate_routes`] found, each in its own order.
pub struct CandidateRoutes {
    /// Plans that hold every word of one of the query's identifier values.
    pub identifier: Vec<Uuid>,
    /// Plans found by fuzzy and phonetic name terms and by identifier words.
    pub words: Vec<Uuid>,
    /// Plans found by character pairs.
    pub pairs: Vec<Uuid>,
}

impl CandidateRoutes {
    /// Each route, to cut down to what the caller may see. A plan that may not be seen is taken out here, before the
    /// places are shared, so that it takes none (AU-58, AU-70).
    pub fn each_mut(&mut self) -> [&mut Vec<Uuid>; 3] {
        [&mut self.identifier, &mut self.words, &mut self.pairs]
    }

    /// At most `limit` candidates of the routes, in the order of `shared_places`.
    #[must_use]
    pub fn share(self, limit: usize) -> Vec<Uuid> {
        shared_places(self.identifier, self.words, self.pairs, limit)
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
    /// The last write that is committed and visible to the
    /// reader. Held while committing, so writers that arrive during a commit wait here and find
    /// their write already covered by it (group commit, CQ-10).
    committed: Mutex<Written>,
    /// The plans that requests of this process wrote, for the next look for changes to write again ([`Self::write_own`]);
    /// `None` while nothing looks.
    own_writes: Mutex<Option<HashSet<Uuid>>>,
    /// Filesystem path the index lives at (diagnostics / reopen).
    pub index_path: String,
}

/// The writer and a count of the writes made through it, so a commit can say which writes it
/// covers.
struct PendingWriter {
    /// The index writer; guarded by its owner's lock. `None` after one failed, until the next write opens another.
    writer: Option<IndexWriter>,
    /// How many writers failed before this one.
    generation: u64,
    /// Running count of writes made through this writer; a write is durable once the committed count reaches its value.
    added: u64,
}

/// One write to the index: the writer that took it, and its number.
#[derive(Clone, Copy, Default)]
struct Written {
    /// [`PendingWriter::generation`] at the write.
    generation: u64,
    /// [`PendingWriter::added`] after the write.
    number: u64,
}

impl PendingWriter {
    /// Write with the index writer, opened if there is none.
    ///
    /// A writer that failed is let go, with all it had not committed. Tantivy's goes on after a worker of it met an I/O
    /// error (a full disk), but without that worker: it takes documents, drops them and says that it committed them. Nor
    /// is its `rollback` used, which panics at the second call if the first could not open the index.
    fn write<T>(
        &mut self,
        index: &PlanIndex,
        write: impl FnOnce(&mut IndexWriter) -> tantivy::Result<T>,
    ) -> Result<T> {
        let writer = match self.writer {
            Some(ref mut writer) => writer,
            None => self.writer.insert(open_writer(index)?),
        };
        write(writer).map_err(|error| {
            self.writer = None;
            self.generation += 1;
            tantivy_err(error)
        })
    }

    /// Count a write that was made.
    fn count(&mut self) -> Written {
        self.added += 1;
        Written {
            generation: self.generation,
            number: self.added,
        }
    }
}

/// Open the index writer, and take out what a commit that failed left behind: Tantivy does that only after a commit that
/// works, and one that makes the same writes again wants the same file names, which it finds taken.
fn open_writer(index: &PlanIndex) -> Result<IndexWriter> {
    let writer = index.writer(WRITER_HEAP_MB)?;
    writer.garbage_collect_files().wait().map_err(tantivy_err)?;
    Ok(writer)
}

/// The error of a write that another caller's failed commit took with it.
fn lost() -> Error {
    err("the write was lost with a commit that failed")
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
            writer: Some(open_writer(&index)?),
            generation: 0,
            added: 0,
        });
        Ok(Self {
            index,
            writer,
            committed: Mutex::default(),
            own_writes: Mutex::default(),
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
        let mut last: Option<Written> = None;
        for (pid, plan) in plans {
            let mut pending = self.writer();
            if last.is_some_and(|last| last.generation != pending.generation) {
                return Err(lost());
            }
            pending.write(&self.index, |writer| {
                let pid_str = pid.to_string();
                // Replace-in-place: same batch, so a crash between the two
                // cannot leave the record indexed twice.
                writer.delete_term(Term::from_field_text(s.pid, &pid_str));
                if let Some(plan) = plan {
                    let mut document = doc!(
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
                    );
                    for pair in name_grams(plan) {
                        document.add_text(s.name_grams, pair);
                    }
                    writer.add_document(document)?;
                }
                Ok(())
            })?;
            last = Some(pending.count());
        }
        last.map_or(Ok(()), |last| self.commit_through(last))
    }

    /// Make every write up to `mine` durable and visible to search, committing only if
    /// no other caller's commit has already covered it. Concurrent writers add their documents
    /// one after another (quickly) and then share one commit (an fsync), instead of each paying
    /// for its own. A caller still returns only once its own write is searchable, and with an error when a commit that failed
    /// took it away, whoever made that commit.
    fn commit_through(&self, mine: Written) -> Result<()> {
        let mut committed = self
            .committed
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if committed.generation == mine.generation && committed.number >= mine.number {
            return Ok(());
        }
        let mut pending = self.writer();
        if pending.generation != mine.generation {
            return Err(lost());
        }
        let upto = Written {
            generation: pending.generation,
            number: pending.added,
        };
        pending.write(&self.index, IndexWriter::commit)?;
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

    /// Write a plan that a request of this process saved, or take it out with `None`.
    ///
    /// Between the request's commit and this, a later change of the plan by another replica may have been written already, and
    /// this puts the older text over it. So the next look for changes reads the plan again ([`Self::take_own_writes`]).
    ///
    /// # Errors
    ///
    /// As [`Self::write_plans`].
    pub fn write_own(&self, pid: Uuid, plan: Option<&Plan>) -> Result<()> {
        let done = self.write_plans([(pid, plan)]);
        if let Some(own) = self.own_writes().as_mut() {
            own.insert(pid);
        }
        done
    }

    /// Remember from now on which plans [`Self::write_own`] wrote, or no more. Only while something takes them, or they
    /// would only become more.
    pub fn remember_own_writes(&self, yes: bool) {
        let mut own = self.own_writes();
        if yes {
            own.get_or_insert_default();
        } else {
            *own = None;
        }
    }

    /// The plans that [`Self::write_own`] wrote since the last call.
    #[must_use]
    pub fn take_own_writes(&self) -> HashSet<Uuid> {
        self.own_writes().as_mut().map_or_default(std::mem::take)
    }

    /// The remembered writes; a set poisoned by a panic is still a set.
    fn own_writes(&self) -> std::sync::MutexGuard<'_, Option<HashSet<Uuid>>> {
        self.own_writes
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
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
        pending.write(&self.index, |writer| writer.delete_all_documents())?;
        let mine = pending.count();
        drop(pending);
        self.commit_through(mine)
    }

    /// The database transaction before which the index holds every change of a plan ([`COMPLETE_FILE`]); `None` when it may
    /// not hold every plan.
    #[must_use]
    pub fn complete_through(&self) -> Option<i64> {
        std::fs::read_to_string(Path::new(&self.index_path).join(COMPLETE_FILE))
            .ok()
            .and_then(|text| text.trim().parse().ok())
    }

    /// Record that the index holds every change made before the transaction `through`, or with `None` that it may not hold
    /// every plan. The file is replaced whole, so a stop leaves the old one or the new one.
    ///
    /// # Errors
    ///
    /// When the file cannot be written or removed.
    pub fn set_complete(&self, through: Option<i64>) -> Result<()> {
        use std::io::Write;
        let path = Path::new(&self.index_path).join(COMPLETE_FILE);
        let done = if let Some(through) = through {
            let new = path.with_extension("new");
            std::fs::File::create(&new)
                .and_then(|mut file| {
                    file.write_all(through.to_string().as_bytes())?;
                    file.sync_all()
                })
                .and_then(|()| std::fs::rename(&new, &path))
        } else {
            match std::fs::remove_file(&path) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                other => other,
            }
        };
        done.map_err(|e| err(&format!("record completeness: {e}")))
    }

    /// **Blocking query** for duplicate detection: the candidate set an
    /// incoming plan should be scored against.
    ///
    /// Four retrieval routes, because a duplicate can present as any one of
    /// them:
    ///
    /// 1. fuzzy name / alternate-name tokens (a re-named or abbreviated
    ///    plan),
    /// 2. exact identifier values (Jira key / Asana GID / URI / UUID —
    ///    the matcher's deterministic short-circuits; a record filed
    ///    under a completely different name is *only* reachable this
    ///    way),
    /// 3. phonetic codes of the name (a name transcribed by ear),
    /// 4. half or more of the character pairs of a name in a script written
    ///    without spaces (such a name is one long word to the routes above).
    ///
    /// The plans with the query's identifier come first, then the others as
    /// `shared_places` orders them. A caller that hides plans from its user
    /// takes them out of [`Self::candidate_routes`] instead, before sharing.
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
        let found = self.candidate_routes(plan, limit)?.share(limit);
        Ok(found.iter().map(Uuid::to_string).collect())
    }

    /// The routes of [`Self::candidates`], each asked on its own for at most `depth` plans.
    ///
    /// # Errors
    ///
    /// When a search fails.
    pub fn candidate_routes(&self, plan: &Plan, depth: usize) -> Result<CandidateRoutes> {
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

        let run = |query: Option<BooleanQuery>| -> Result<Vec<Uuid>> {
            let Some(query) = query else {
                return Ok(Vec::new());
            };
            let pids = self.collect_pids(&searcher, &query, depth)?;
            Ok(pids.iter().filter_map(|pid| pid.parse().ok()).collect())
        };
        // Each route is asked on its own: their scores do not compare. A fuzzy term adds one, whatever it matched, and
        // each shared pair adds to a score, so in one list either could push the others past the limit (AU-253).
        Ok(CandidateRoutes {
            identifier: run(self.identifier_query(plan))?,
            words: run((!sub.is_empty()).then(|| BooleanQuery::new(sub)))?,
            pairs: run(self.pair_query(plan))?,
        })
    }

    /// The plans that hold every word of one of the identifier values of `plan`; `None` when it has no such word.
    fn identifier_query(&self, plan: &Plan) -> Option<BooleanQuery> {
        let s = self.index.schema();
        let mut values: Vec<(Occur, Box<dyn Query>)> = Vec::new();
        for identifier in &plan.identifiers {
            let words: Vec<(Occur, Box<dyn Query>)> = tokenize(&identifier.value)
                .iter()
                .map(|word| {
                    let term = Term::from_field_text(s.identifiers, word);
                    let q: Box<dyn Query> =
                        Box::new(TermQuery::new(term, IndexRecordOption::Basic));
                    (Occur::Must, q)
                })
                .collect();
            if !words.is_empty() {
                values.push((Occur::Should, Box::new(BooleanQuery::new(words))));
            }
        }
        (!values.is_empty()).then(|| BooleanQuery::new(values))
    }

    /// The plans that hold at least half of the character pairs of one of the names of `plan`; `None` when no name has a
    /// pair. A word of a script written without spaces is a whole phrase, which a near-duplicate matches only within
    /// `FUZZY_DISTANCE` (AU-253).
    fn pair_query(&self, plan: &Plan) -> Option<BooleanQuery> {
        let s = self.index.schema();
        let mut names: Vec<(Occur, Box<dyn Query>)> = Vec::new();
        for name in std::iter::once(&plan.name).chain(&plan.alternate_names) {
            let pairs = character_pairs(name);
            if pairs.is_empty() {
                continue;
            }
            let least = pairs.len().div_ceil(2);
            let clauses = pairs
                .iter()
                .map(|pair| {
                    let term = Term::from_field_text(s.name_grams, pair);
                    let q: Box<dyn Query> =
                        Box::new(TermQuery::new(term, IndexRecordOption::Basic));
                    (Occur::Should, q)
                })
                .collect();
            names.push((
                Occur::Should,
                Box::new(BooleanQuery::with_minimum_required_clauses(clauses, least)),
            ));
        }
        (!names.is_empty()).then(|| BooleanQuery::new(names))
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

/// One place in this many, among those that no identifier takes, is kept for the next plan found by character pairs.
const PAIR_SHARE: usize = 4;

/// At most `limit` candidates, each once: `exact` first; then `others` and `pairs` in turn, every [`PAIR_SHARE`]th place for
/// the next of `pairs`, and a list that has no more leaves its places to the other. The share holds along the whole list,
/// so a caller that takes only its beginning has it too.
fn shared_places(exact: Vec<Uuid>, others: Vec<Uuid>, pairs: Vec<Uuid>, limit: usize) -> Vec<Uuid> {
    let mut found = exact;
    found.truncate(limit);
    let mut seen: HashSet<Uuid> = found.iter().copied().collect();
    let (mut others, mut pairs) = (others.into_iter(), pairs.into_iter());
    let mut turn = 0_usize;
    while found.len() < limit {
        turn += 1;
        let (first, second) = if turn.is_multiple_of(PAIR_SHARE) {
            (&mut pairs, &mut others)
        } else {
            (&mut others, &mut pairs)
        };
        let Some(pid) = first
            .find(|pid| !seen.contains(pid))
            .or_else(|| second.find(|pid| !seen.contains(pid)))
        else {
            break;
        };
        seen.insert(pid);
        found.push(pid);
    }
    found
}

/// Every name-ish string on the plan, space-joined — the text the
/// phonetic field and the blocking query are built from.
fn name_text(plan: &Plan) -> String {
    let mut parts = vec![plan.name.clone()];
    parts.extend(plan.alternate_names.iter().cloned());
    parts.join(" ")
}

/// Whether `c` is of a script written without spaces between words: Thai, Lao, Myanmar, Khmer, kana or Han.
fn is_unspaced(c: char) -> bool {
    matches!(
        c,
        '\u{0E00}'..='\u{0EFF}'
            | '\u{1000}'..='\u{109F}'
            | '\u{1780}'..='\u{17FF}'
            | '\u{3040}'..='\u{30FF}'
            | '\u{31F0}'..='\u{31FF}'
            | '\u{3400}'..='\u{4DBF}'
            | '\u{4E00}'..='\u{9FFF}'
            | '\u{F900}'..='\u{FAFF}'
            | '\u{FF66}'..='\u{FF9F}'
            | '\u{20000}'..='\u{3FFFF}'
    )
}

/// The pairs of adjacent characters of those words of `name` that have a character of an unspaced script.
fn character_pairs(name: &str) -> BTreeSet<String> {
    let mut pairs = BTreeSet::new();
    for word in tokenize(name) {
        if word.chars().any(is_unspaced) {
            let chars: Vec<char> = word.chars().collect();
            pairs.extend(chars.windows(2).map(String::from_iter));
        }
    }
    pairs
}

/// The [`character_pairs`] of the name and of each alternate name.
fn name_grams(plan: &Plan) -> BTreeSet<String> {
    std::iter::once(&plan.name)
        .chain(&plan.alternate_names)
        .flat_map(|name| character_pairs(name))
        .collect()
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

    /// AU-190: when a commit fails, every write that was in it says so, also when a later commit works; and later writes work.
    #[test]
    fn a_failed_commit_loses_no_write_in_silence() {
        use std::os::unix::fs::PermissionsExt;
        let (engine, dir) = engine_in_temp();
        let mode = |mode| {
            std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(mode)).unwrap();
        };
        let found = |name: &str| engine.candidates(&Plan::new(name), 10).unwrap().len();
        index(&engine, &Plan::new("Kept"));
        // Another caller's write, which is not committed yet.
        let theirs = {
            let mut pending = engine.writer();
            pending
                .write(&engine.index, |writer| {
                    writer.add_document(doc!(engine.index.schema().name => "theirs"))
                })
                .unwrap();
            pending.count()
        };
        mode(0o555);
        assert!(
            engine
                .index_plan(Uuid::new_v4(), &Plan::new("Dropped"))
                .is_err()
        );
        mode(0o755);
        index(&engine, &Plan::new("Later"));
        assert!(engine.commit_through(theirs).is_err(), "it is not there");
        assert_eq!(found("Later"), 1, "the index can be written again");
        assert_eq!(found("Kept"), 1);
        assert_eq!(found("Dropped"), 0);
    }

    /// AU-190: a commit that failed at its last step, the list of the index's parts, can be made again.
    #[test]
    fn a_commit_that_failed_at_its_last_step_can_be_made_again() {
        let (engine, dir) = engine_in_temp();
        // So many that the one deleted shares its part of the index with others, whichever worker takes it.
        let plan = Plan::new("Stays");
        let mut pids: Vec<Uuid> = (0..200).map(|_| Uuid::new_v4()).collect();
        engine
            .write_plans(pids.iter().map(|pid| (*pid, Some(&plan))))
            .unwrap();
        let goes = pids.pop().unwrap();
        let (list, aside) = (dir.path().join("meta.json"), dir.path().join("meta.aside"));
        for _ in 0..2 {
            // Opened again, as after an error: this one begins to count where the index is, so the same writes have the
            // same numbers each time.
            let mut pending = engine.writer();
            pending.writer = None;
            pending.writer = Some(open_writer(&engine.index).unwrap());
            drop(pending);
            std::fs::rename(&list, &aside).unwrap();
            std::fs::create_dir_all(list.join("in the way")).unwrap();
            assert!(engine.delete_plan(goes).is_err());
            std::fs::remove_dir_all(&list).unwrap();
            std::fs::rename(&aside, &list).unwrap();
        }
        engine.delete_plan(goes).unwrap();
        assert_eq!(engine.stats().unwrap().num_docs, 199);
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

    /// Two names of 40 bytes or more with no space in them: each is one token (AU-253).
    const LONG_CHINESE: &str = "北京市朝阳区老旧小区供水管网更新改造工程项目";
    const LONG_JAPANESE: &str = "基幹業務システム刷新および移行計画";

    /// AU-253: a long name with no space is found, exactly and with a typo, and is a candidate.
    #[test]
    fn a_long_name_without_spaces_is_found() {
        let (engine, _dir) = engine_in_temp();
        for name in [
            LONG_CHINESE,
            LONG_JAPANESE,
            "Donaudampfschifffahrtsgesellschaftskapitaensprogramm",
        ] {
            assert!(name.len() >= 40, "{name}");
            let pid = index(&engine, &Plan::new(name)).to_string();
            for mode in [SearchMode::Exact, SearchMode::Fuzzy] {
                let (hits, _) = engine.search_page(name, mode, None, 10, 0).unwrap();
                assert!(hits.contains(&pid), "{mode:?} {name}: {hits:?}");
            }
            let hits = engine.candidates(&Plan::new(name), 10).unwrap();
            assert!(hits.contains(&pid), "candidates {name}: {hits:?}");
        }
    }

    /// AU-253: a name in a script written without spaces that differs by more than the two edits of a fuzzy term is a
    /// candidate when it shares at least half of the query's character pairs, and one that shares only a common word is not.
    #[test]
    fn a_near_duplicate_of_an_unspaced_name_is_a_candidate() {
        let (engine, _dir) = engine_in_temp();
        let chinese = index(&engine, &Plan::new(LONG_CHINESE)).to_string();
        let mut other = Plan::new("Orchard");
        other.alternate_names = vec![LONG_JAPANESE.into()];
        let japanese = index(&engine, &other).to_string();
        for (query, pid) in [
            (
                "北京市朝阳区老旧小区供水管网更新改造二期工程建设项目",
                &chinese,
            ),
            ("基幹業務システムの全面刷新および移行計画", &japanese),
        ] {
            let hits = engine.candidates(&Plan::new(query), 10).unwrap();
            assert_eq!(hits, vec![pid.clone()], "{query}");
        }
        let unrelated = Plan::new("上海市浦东新区智慧交通信号控制系统建设项目");
        assert_eq!(
            engine.candidates(&unrelated, 10).unwrap(),
            Vec::<String>::new()
        );
    }

    /// AU-253: the pair route takes one place in four of those no identifier takes. Each shared pair adds to a score and a
    /// fuzzy term adds one, so in one list many names of one template would push a plan found by identifier or alternate
    /// name past the limit.
    #[test]
    fn the_pair_route_takes_no_place_from_the_other_routes() {
        let (engine, _dir) = engine_in_temp();
        let jira = |value: &str| PlanIdentifier {
            scheme: IdentifierScheme::JiraProjectKey,
            value: value.into(),
        };
        let mut by_identifier = Plan::new("Orchard");
        by_identifier.identifiers = vec![jira("APOLLO")];
        let mut by_alternate_name = Plan::new("Harbour");
        by_alternate_name.alternate_names = vec!["Zeppelin".into()];
        let templated: Vec<Plan> = (1..=60)
            .map(|i| {
                Plan::new(format!(
                    "北京市朝阳区第{i}号老旧小区供水管网更新改造建设项目"
                ))
            })
            .collect();
        // Others, so that the pairs of the template are not in most plans, which would give them next to no weight.
        let others: Vec<Plan> = (0..200)
            .map(|i| Plan::new(format!("filler{i:03}")))
            .collect();
        engine
            .write_plans(
                templated
                    .iter()
                    .chain(&others)
                    .map(|plan| (Uuid::new_v4(), Some(plan))),
            )
            .unwrap();
        let by_identifier = index(&engine, &by_identifier).to_string();
        let by_alternate_name = index(&engine, &by_alternate_name).to_string();

        let mut query = Plan::new("北京市朝阳区老旧小区供水管网更新改造建设项目");
        query.alternate_names = vec!["Zeppelin".into()];
        query.identifiers = vec![jira("APOLLO")];
        let hits = engine.candidates(&query, 50).unwrap();
        assert!(hits.contains(&by_identifier), "identifier: {hits:?}");
        assert!(
            hits.contains(&by_alternate_name),
            "alternate name: {hits:?}"
        );
        // The pairs fill their share and what the other routes leave, each plan once.
        assert_eq!(hits.len(), 50);
        assert_eq!(hits.iter().collect::<HashSet<_>>().len(), 50);
    }

    /// AU-253: a fuzzy term of one or two characters matches every word as short, so the fuzzy route alone can have more
    /// plans than the limit. A share of the places is kept for the pairs, near the start of the list too, and a plan with
    /// the query's identifier stays first.
    #[test]
    fn a_plan_found_only_by_pairs_is_not_pushed_out_by_fuzzy_hits() {
        let (engine, _dir) = engine_in_temp();
        let short: Vec<Plan> = (0..60)
            .map(|i| Plan::new(format!("道路照明工程{i:02}（一期）")))
            .collect();
        engine
            .write_plans(short.iter().map(|plan| (Uuid::new_v4(), Some(plan))))
            .unwrap();
        let near = index(&engine, &Plan::new("供水管网更新改造与修复")).to_string();
        let mut query = Plan::new("供水管网改造（一期）");
        let hits = engine.candidates(&query, 50).unwrap();
        assert!(hits.contains(&near), "near-duplicate: {hits:?}");
        assert_eq!(hits.len(), 50, "the places not used go to the other routes");
        // check-duplicates asks for more than it scores, and takes the beginning.
        let hits = engine.candidates(&query, 2000).unwrap();
        assert!(
            hits.iter().take(50).any(|pid| *pid == near),
            "near the start: {hits:?}"
        );

        let mut by_identifier = Plan::new("Orchard");
        by_identifier.identifiers = vec![PlanIdentifier {
            scheme: IdentifierScheme::JiraProjectKey,
            value: "APOLLO-7".into(),
        }];
        let by_identifier_pid = index(&engine, &by_identifier).to_string();
        query.identifiers = by_identifier.identifiers;
        assert_eq!(
            engine.candidates(&query, 1).unwrap(),
            vec![by_identifier_pid]
        );
    }

    /// AU-253: a plan that more than one route finds is a candidate once.
    #[test]
    fn a_plan_that_two_routes_find_is_a_candidate_once() {
        let (engine, _dir) = engine_in_temp();
        let mut plan = Plan::new("北京市老旧小区供水管网改造工程");
        plan.identifiers = vec![PlanIdentifier {
            scheme: IdentifierScheme::JiraProjectKey,
            value: "APOLLO".into(),
        }];
        // Found by its identifier, by a fuzzy term and by its pairs.
        let all = index(&engine, &plan).to_string();
        // Found by a fuzzy term and by its pairs.
        let two = index(&engine, &Plan::new("北京市老旧小区供水管网改造项目")).to_string();
        // Found by its pairs only.
        let pairs = index(
            &engine,
            &Plan::new("北京市老旧小区供水管网更新改造修复工程"),
        )
        .to_string();
        let hits = engine.candidates(&plan, 10).unwrap();
        assert_eq!(hits.len(), 3, "{hits:?}");
        assert_eq!(
            hits.iter().cloned().collect::<HashSet<_>>(),
            HashSet::from([all, two, pairs])
        );
    }

    /// AU-253: an index made before the long names were kept is made again, and no longer says that it is complete, so the
    /// next start fills it from the database.
    #[test]
    fn an_index_from_before_is_made_again_and_is_not_complete() {
        use tantivy::schema::{FAST, STORED, STRING, Schema, TEXT};

        let dir = TempDir::new().unwrap();
        // The schema of 0.4.4.
        let mut old = Schema::builder();
        old.add_text_field("pid", STRING | STORED);
        for name in [
            "name",
            "alternate_names",
            "name_phonetic",
            "identifiers",
            "keywords",
            "tags",
            "goals",
            "owner_org_name",
        ] {
            old.add_text_field(name, TEXT);
        }
        for name in ["code", "owner_org_id", "kind", "status"] {
            old.add_text_field(name, STRING);
        }
        old.add_text_field("active", STRING | FAST);
        let index_before = tantivy::Index::create_in_dir(dir.path(), old.build()).unwrap();
        let mut writer: IndexWriter = index_before.writer(15_000_000).unwrap();
        writer.add_document(TantivyDocument::default()).unwrap();
        writer.commit().unwrap();
        drop(writer);
        std::fs::write(dir.path().join(COMPLETE_FILE), "42").unwrap();

        let engine = SearchEngine::new(dir.path()).unwrap();
        assert_eq!(engine.complete_through(), None);
        assert_eq!(engine.stats().unwrap().num_docs, 0);
        let pid = index(&engine, &Plan::new(LONG_CHINESE)).to_string();
        let (hits, _) = engine
            .search_page(LONG_CHINESE, SearchMode::Exact, None, 10, 0)
            .unwrap();
        assert_eq!(hits, vec![pid]);

        // The same schema again is kept, with what it holds and its mark.
        engine.set_complete(Some(7)).unwrap();
        drop(engine);
        let engine = SearchEngine::new(dir.path()).unwrap();
        assert_eq!(engine.complete_through(), Some(7));
        assert_eq!(engine.stats().unwrap().num_docs, 1);
    }

    /// AU-253: an index another process is writing to is not made again under it.
    #[test]
    fn an_index_in_use_is_not_made_again() {
        let dir = TempDir::new().unwrap();
        let mut old = tantivy::schema::Schema::builder();
        old.add_text_field("pid", tantivy::schema::STRING | tantivy::schema::STORED);
        let index_before = tantivy::Index::create_in_dir(dir.path(), old.build()).unwrap();
        let writer: IndexWriter = index_before.writer(15_000_000).unwrap();
        std::fs::write(dir.path().join(COMPLETE_FILE), "42").unwrap();
        assert!(SearchEngine::new(dir.path()).is_err());
        assert!(dir.path().join(COMPLETE_FILE).exists());
        drop(writer);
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
