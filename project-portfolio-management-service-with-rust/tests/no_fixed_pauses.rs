//! A test waits on state, not the clock (RE-21; DHCW's roadmaps ban `time.sleep` in tests for the same reason).
//!
//! A fixed sleep passes on a fast machine and fails on a slow runner. Every sleep under `tests/` is listed in [`SLEEPS`], per
//! file, with a count and what it is. This test fails when a file sleeps more often than listed, when a file not listed sleeps,
//! and when a listed file sleeps less often (lower the count: a removal is never given back, so the list only shrinks).
//!
//! The kinds, read from the lines around each sleep on 2026-11-29 (not run under load, so not proved):
//!
//! - `poll`: the step of a loop that re-reads state until it holds or a deadline passes. This waits on state; it stays.
//! - `stub`: the sleep is the behaviour a test stub is built to have (a slow peer), not a wait for the test itself.
//! - `yield`: a deliberate micro-pause to interleave tasks, which is the thing under test.
//! - `fixed`: the test sleeps a set time and then looks, or sleeps to prove nothing more happens. These are the ones to replace
//!   with an awaited event, an injected clock or a poll with a deadline; a "nothing more happens" check has no event to await and
//!   may stay with a stated reason.
//!
//! **Not covered:** a pause in another form (`Instant` spin, `tokio::time::pause`), `src/` (back-off and polling are right
//! there), and the UI's tests (`tests/unit/no-fixed-pauses.test.ts`). No database: this runs in a normal `cargo test`.

use std::path::{Path, PathBuf};

/// `(file under tests/, sleeps, what they are)`.
const SLEEPS: &[(&str, usize, &str)] = &[
    ("fluvio_relay.rs", 1, "poll"),
    ("otlp_collector/mod.rs", 1, "poll"),
    (
        "requests/event_outbox.rs",
        5,
        "4 poll; 1 fixed (300 ms, rows stay owed while the sink is down)",
    ),
    ("requests/governance.rs", 1, "poll"),
    (
        "requests/status_evidence.rs",
        1,
        "poll (re-reads the clock until the two minutes before midnight have passed, OA-9; at most two minutes)",
    ),
    (
        "requests/live.rs",
        2,
        "fixed (150 ms, so a later timestamp is later)",
    ),
    (
        "requests/search_reindex.rs",
        3,
        "poll (re-reads pg_stat_activity until the page has been read, AU-137; searches until the plan is found, and until the index is filled, AU-190; \
         each at most 30 seconds)",
    ),
    (
        "requests/scheduled_jobs.rs",
        1,
        "fixed (100 ms, the loop ticks)",
    ),
    ("sqlx_layer.rs", 1, "fixed (500 ms, boot tasks settle)"),
    ("trace_span_concurrency.rs", 1, "yield"),
    (
        "wpm_bridge.rs",
        6,
        "1 stub (10 s slow peer); 4 poll; 1 fixed (300 ms, no second send)",
    ),
];

fn files_under(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("readable").flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path.file_name().is_some_and(|n| n == "fixtures") {
                continue;
            }
            files_under(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// The number of sleeping calls on a line.
fn sleeps_on(line: &str) -> usize {
    let code = line.split("//").next().unwrap_or("");
    code.matches("time::sleep(").count() + code.matches("thread::sleep(").count()
}

fn counts() -> Vec<(String, usize)> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests");
    let mut files = Vec::new();
    files_under(&root, &mut files);
    let mut found = Vec::new();
    for path in files {
        let rel = path
            .strip_prefix(&root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        if rel == "no_fixed_pauses.rs" {
            continue;
        }
        let n: usize = std::fs::read_to_string(&path)
            .unwrap()
            .lines()
            .map(sleeps_on)
            .sum();
        if n > 0 {
            found.push((rel, n));
        }
    }
    found.sort();
    found
}

#[test]
fn every_sleep_in_the_tests_is_listed_and_the_list_only_shrinks() {
    let found = counts();
    let mut problems = Vec::new();
    for (file, n) in &found {
        match SLEEPS.iter().find(|(f, _, _)| f == file) {
            None => problems.push(format!("{file} sleeps {n} time(s) and is not listed: wait on state, or list it with its kind")),
            Some((_, listed, _)) if n > listed => problems.push(format!("{file} sleeps {n} time(s), {listed} listed")),
            Some((_, listed, _)) if n < listed => problems.push(format!("{file} sleeps {n} time(s), {listed} listed: lower the count")),
            Some(_) => {}
        }
    }
    for (file, _, _) in SLEEPS {
        if !found.iter().any(|(f, _)| f == file) {
            problems.push(format!("{file} no longer sleeps: remove it from SLEEPS"));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn the_scan_counts_a_sleep_and_ignores_a_comment() {
    assert_eq!(
        sleeps_on("    tokio::time::sleep(Duration::from_millis(5)).await;"),
        1
    );
    assert_eq!(sleeps_on("    std::thread::sleep(d);"), 1);
    assert_eq!(sleeps_on("    // tokio::time::sleep(d) is banned"), 0);
}
