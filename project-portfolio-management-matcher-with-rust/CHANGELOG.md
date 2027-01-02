# Changelog

All notable changes to this crate are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
and this project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

> See also: [spec/index.md](./spec/index.md) — single source of truth;
> [README.md](./README.md) — user-facing intro; [AGENTS.md](./AGENTS.md) — agent guide.

## [Unreleased]

### Changed

- `cargo mutants` runs the tests with cargo-nextest, which kills a test that a mutant makes hang. Install `cargo-nextest` to run it.
  Nextest runs no doctests; check a missed mutant with `--test-tool cargo`.

## [0.3.2] - 2027-01-01

### Changed

- The minimum supported Rust version is 1.99.

### Fixed

- **A placeholder identifier, owner, code or `same_as` URL is no longer a certain match** (AU-251). Two plans that
  both carried `N/A`, `-`, `TBD` or `https://` scored 1.0. R-0, R-1, R-2 and the code and owner components now ignore
  a value with no letter or digit, one ending `://`, the all-zero UUID, and `n/a`, `n.a.`, `na`, `tbd`, `tbc`, `none`,
  `unknown`, `null`, `nil` (any case; spaces and a leading `#` aside). **A real key, owner or code spelled `NA`,
  `TBD`, `TBC`, `NONE`, `UNKNOWN`, `NULL` or `NIL` no longer short-circuits or scores**; the other components still
  apply. Not done: the
  service still requires 0.3.1, so it scores such values as before until a later service release.

## [0.3.1] - 2026-12-20

### Changed

- Updated `serde` / `serde_core` / `serde_derive` to `1.0.230` in both `Cargo.lock` and `fuzz/Cargo.lock`.
- Moved `profile = "mutants"` into `.cargo/mutants.toml` and removed the unused `[profile.mutants]` table from `fuzz/Cargo.toml`.
- Not done: no library code or API change since `0.3.0`; no MUSL build was run in this release check.

## [0.3.0] - 2026-12-17

- Release check (2026-12-17): `normalize::url` splits the userinfo with `rsplit_once`, not an index sum that a
  mutant could change without changing the result, and two tests pin the userinfo's case and a non-scheme before
  `://`. The release's mutation test of the matcher's changed lines missed 3 of 64 mutants; it now misses none.

### Changed

- The demo binary's allocator on MUSL static builds is jemalloc (`tikv-jemallocator`), replacing `mimalloc` (2026-12-10),
  as in the service. Still a MUSL-only dependency; the library is unchanged. **Not run:** a MUSL build.

### Fixed

- AU-97 follow-up (review): `normalize::url` took any text before a `://` as a scheme, so a URL-like value with
  `://` later in it (`/Go?u=http://Foo/Bar`) had its start lowercased. The text before `://` must now have a
  scheme's shape. Unit test. The matcher's `spec/index.md` does not yet state the scheme-shape rule.
- `same_as` URLs are compared with only the scheme and host lowercased (RFC 3986 §6.2.2.1); the path, query, fragment
  and userinfo keep their case (AU-97). Before, the whole URL was lowercased, so `/p/ABC` and `/p/abc` were one
  identity and forced a score of 1.0. **Behaviour change:** two records whose `same_as` URLs differ only in the case of
  the path or query no longer match by rule R-2; a string with no scheme is compared as written. Unit test. The split
  is textual, not a URL parser: no percent-decoding, no default-port or dot-segment handling. Not done: the service
  gets this only when it takes a matcher release.
- A relationship's `plan_id`, and a `Custom` relation's label, are compared with the white space around them removed.
  Before, a space before the id made the same link two different tokens and lowered `relationships_score` (AU-98).
  **Behaviour change:** that score can rise for such pairs. Unit test. Not done: the service gets this only when it
  takes a matcher release.
- A `parent_ref` of only white space or zero-width characters is now treated as unset, as an empty one already was;
  two such scored as the same parent (AU-43). **Behaviour change:** a blank against a real parent no longer scores 0.0,
  so that pair's score can rise. Unit test (failed before). Not done: the service gets this only when it takes a matcher
  release.
- An impossible date such as `2025-02-29` or `2025-04-31` is no longer read as a day in the next month and scored as
  matching evidence; the field is treated as absent (AU-16). Tested at month ends and leap years (failed before). Not
  done: the service still accepts such text in `start_date` and `target_date` (AU-29), and gets this change only when
  it takes a matcher release.
- Two plans that share an alternate name are no longer missed: alternate names are now compared with each other, not
  only with the other primary name (AU-15). Blank alternate names are skipped. Tested in both orders through the
  public engine (failed before). **Behaviour change:** name scores can only rise, except where a blank was matching a
  blank. Not done: only the first 16 non-blank alternate names of each record are paired (a merge appends at the end, AU-46;
  validate match bodies before taking this in the service, AU-45). The cost on long lists was
  not benchmarked. The service gets this only when it takes a matcher release.
- An `owner_org_id` of only white space no longer counts as a shared owner, which with equal local codes scored two
  unrelated plans as a certain duplicate (AU-14). A code that normalizes to nothing is now missing instead of scoring.
  Tested through the public engine (failed before). Zero-width characters count as blank for an owner. The service gets
  this only when it takes a matcher release.
- The matcher now scores identical plans as `1.0` when their combined custom weights overflow.
  It also preserves fractional scores when the total weight is subnormal. Verification covers the
  public Rust API. Service integration with a published crate is unverified.

### Added — mutation testing (2026-11-17)

- `cargo-mutants` found 36 of 261 viable mutants surviving; each was a missing test, and now has one (unit tests in
  `matcher.rs`, `normalize.rs`, `phonetic.rs`, `plan.rs` and `config.rs`), so none survives. Three equivalent
  mutants and `main` are excluded, with reasons, in `.cargo/mutants.toml`. CI mutates the changed lines on every run
  and every mutant weekly. Results: the root `BENCHMARKS.md`, "Mutation testing".
- No behaviour changed. **Not verified:** the CI jobs' timings on a GitHub runner (measured only locally).

### Changed

- **`mimalloc` is a dependency on MUSL targets only (2026-11-14).** Only the demo binary's allocator on a MUSL static
  build uses it (`src/main.rs`); elsewhere Rust 1.100 reported it as unused. Not verified: a MUSL build (the target is
  not installed on the machine that made the change).


## [0.2.2] - 2026-10-31

Published to crates.io on 2026-10-31 at the product owner's direction; the service depends on it.

### Changed — codes keep every script; Soundex declines non-Latin names (WW-1.10)

- `normalize::code` now applies NFKC and keeps alphanumerics of any script (it kept ASCII only), so a code such as
  `项目-2026` is `项目2026`, not empty, and the R-1 rule and the code component can match it. Full-width forms equal
  their ASCII ones. Behaviour change: an accented code keeps its accents (`café-1` is `CAFÉ1`, it was `CAF1`).
- `phonetic::soundex` removes accents and spells out `ß` `æ` `ø` `œ` `ł` `đ` `þ` first (`Müller` = `Muller`), and
  returns `None` for a name holding a letter of another script, so a Cyrillic, Arabic or Han name no longer gets a
  code from its Latin fragment. Phonetic matching is a stated Latin-only limit (spec §9); locale-aware case folding
  and word segmentation are stated limits (spec §8).
- Tests: `code_keeps_every_script`, `soundex_is_for_latin_script_only`.
- Not done: no phonetic algorithm for other scripts.

## [0.2.1] - 2026-10-19

Published to crates.io from this repository. A version 0.2.0 was already on crates.io, built from a different copy
of the source (the `main-x-service` repository), so this release carries this repository's code under a new number.
Compared with that 0.2.0, the only public-API difference is the addition of `MatchConfig::validated`; there are also
internal, documentation, test and benchmark differences, and the minimum supported Rust is 1.96 (it was 1.95).
Not verified: behaviour differences between the two copies beyond the public items, which I did not compare line by line.

### Added — `bench_field_arrays` Criterion group: per-field array-size scaling

`benches/match_pair.rs` had `bench_rank` scaling *candidate-list*
length (10/100/1000) but nothing scaling a single `Plan`'s own
`goals`/`keywords`/`relationships`/`tags` arrays — the O(n·m) cost
AGENTS.md golden rule 8 warns about (none of the four has a length cap
of its own) was inferable from the source but never directly visible
in `cargo bench` output. New `bench_field_arrays`: for each of the four
fields in turn, two records held fixed except that one field, grown to
`n` entries (10/100/1000, roughly half overlapping so the Jaccard
intersection/union does real work) while the other three stay at their
usual fixture size — so each field's own cost is visible on its own
axis rather than conflated with the others.

Recorded scaling (`cargo bench --bench match_pair -- field_arrays`,
this machine):

| field | n=10 | n=100 | n=1000 |
|---|---|---|---|
| goals | 7.21 µs | 50.85 µs | 1.143 ms |
| keywords | 5.76 µs | 34.36 µs | 1.049 ms |
| tags | 6.17 µs | 37.19 µs | 1.224 ms |
| relationships | 12.09 µs | 90.91 µs | 1.481 ms |

All four are markedly **super-linear**: a 10× growth in `n` from
100→1000 costs 22–30× the time, not ~10×, confirming the O(n·m) cost
is real for every one of them. `cargo bench --no-run` compiles the new
group; `cargo build --benches`/`clippy --all-targets -D
warnings`/`fmt --check`/`test` all clean. See spec/index.md.

### Fixed — doc drift: stale MSRV 1.95/N-3 reference (2026-09-06)

`Cargo.toml` already declares `rust-version = "1.96"` (matching
`ci/msrv.txt` and the repository's current **N-2** policy), but the
`[0.2.0] - 2026-08-26` entry below still says `"1.95"` and "current stable minus
three" — the policy in effect when that entry was written, since
tightened. That entry is left as-written (a dated record of what was
true then); this entry is the correction, matching the pattern already
used elsewhere in the family (e.g. course-service T-29,
authentication-verifier AV-3, organization-matcher). No behaviour
change — `Cargo.toml`, `ci/msrv.txt`, and `scripts/ci-check.sh msrv`
already agreed on 1.96 before this change.

### Added — `MatchConfig::validated`, guarding against caller-supplied negative/NaN weights

Every `MatchConfig` field is `pub` with no validating constructor, and
the property-test suite only ever exercised
`MatchingEngine::default_config()` — a caller-built config with a
negative, `NaN`, or infinite weight (or a bad `timeframe_sigma_days` /
out-of-range threshold) could reach `scoring::weighted_average`
unchecked, pushing the returned score outside `[0.0, 1.0]` or producing
`NaN`. Ported case-matcher's/organization-matcher's/care-pathway-
matcher's identical `MatchConfig::validated(self) -> Result<Self>` fix:
rejects a negative/`NaN`/infinite weight on any of the nine fields or
on `timeframe_sigma_days`, or a threshold outside `[0.0, 1.0]`, via a
new `Error::InvalidConfig(String)` variant naming the first offending
field; the plain struct literal keeps working for the common case.
Seven new unit tests in `src/config.rs`; a new proptest
(`validated_config_never_produces_an_unbounded_score`,
`tests/property_tests.rs`) generates adversarial weight/sigma/threshold
vectors and asserts an accepted config's score stays finite and bounded
while a rejected one really was malformed. Spec §7 documents the
validator; §19 states explicitly that the bounded-and-finite score
guarantee covers a hand-built `MatchConfig` only once it clears
`validated`. See spec/index.md §23.

### Documented — the caller must bound `goals`/`keywords`/`relationships`/`tags` array sizes

Each is compared by Jaccard over every element — an unbounded O(n·m)
operation — and this crate has no length cap of its own on any of the
four. The family's SEC-M1 caps live only in
`project-portfolio-management-service`'s validation layer, which runs
before this crate is ever called; a standalone integrator has no
equivalent. Ported case-matcher's identical fix: added a "the caller
must bound array sizes" section to the crate-root docs and a matching
note on `MatchingEngine::match_plans`'s rustdoc, a new `AGENTS.md`
golden rule, and a §22 anti-pattern line, all pointing at the service's
`MAX_ARRAY_LEN` (256) / `MAX_ITEM_LEN` (512) as the reference cap. No
code change; see spec/index.md §23.

### Changed
- MSRV raised to Rust 1.96 (N-2 policy tightened from N-3; see spec/rust-msrv-n-minus-2/index.md).

## [0.2.0] - 2026-08-26

### Added — `Plan.phase` + `PlanPhase` (wire-format addition; never a matcher signal)

- 2026-08-25 — **`Plan` gains an optional `phase` field and the
  `PlanPhase` enum** (`Initiating` / `Planning` / `Executing` /
  `Controlling` / `Closing` — the classic five process groups), following
  the `PlanStatus` precedent exactly: `#[serde(default)]`, so every
  stored payload and old peer round-trips unchanged, and
  **informational-only — never scored**. Two records of one initiative
  routinely sit in different phases, and the phase is precisely the
  field most likely to differ between two systems describing one plan;
  scoring it would make the matcher worse exactly where records are
  hardest to reconcile. Pinned by the `phase_is_not_scored` test, the
  same pin `status` carries.
- `PlanPhase` ships `ALL` (process order), `ordinal()`, `token()` (the
  wire tokens `initiating` … `closing`), and `parse()` — unknown input is
  `None`, refused by the caller rather than coerced, so a typo can never
  silently place a plan in `Initiating`. Re-exported from `lib.rs`
  alongside the other domain types.
- No weights, thresholds, deterministic rules, or scoring behaviour
  changed. The bump to 0.2 marks the DTO wire-format addition, not any
  matching change.

### Added — Criterion benchmarks

- `benches/match_pair.rs`, matching the harness the other matcher crates
  carry. Four groups over the paths a downstream integrator actually
  exercises: single-pair scoring in three regimes (identical clone,
  fuzzy near-match through the full pipeline, unrelated pair), the
  deterministic short-circuits (a shared Jira project key, and a shared owner-scoped code), `rank` at 10 / 100 / 1000
  candidates with `Throughput::Elements` set so per-candidate cost and
  any super-linear scaling are visible directly, and the same fuzzy pair
  under each shipped config preset.
- Fixtures are built from `Plan::new` and derived deterministically from
  an index, so a candidate list of any size is reproducible without
  randomness.

### Added — declared MSRV (Rust 1.95)

- `Cargo.toml` now declares `rust-version = "1.95"`, the repository's
  **current stable minus three** floor
  (`spec/rust-msrv-n-minus-3/index.md`). Sourced from `ci/msrv.txt` and
  enforced by `scripts/ci-check.sh msrv`, which asserts the declared
  value matches that file and then compiles the crate — `--all-targets`,
  so benches and tests count — against the 1.95 toolchain. Behaviour is
  unchanged; what changes is that the floor is now a checked claim
  rather than an unstated assumption.

### Added

- 2026-07-22 — **Five new `PlanKind` labels: `Practice`, `Process`,
  `Purpose`, `Pathway`, `Proposal`.** Additive on the closed set that
  already held `Portfolio` / `Project` / `Product` / `Program`; `kind`
  remains **optional descriptive metadata** and is still never a match
  gate, so the new labels change no scoring behaviour. A stored payload
  with one of the new labels round-trips through serde; old payloads are
  unaffected.

### Changed

- 2026-07-20 — **BREAKING: unified the four kinds into one recursive
  plan tree.** `Plan.kind` is now `Option<PlanKind>`
  (optional descriptive metadata) instead of a required discriminator,
  and the **hard kind gate (R-GATE) is removed** — any two plans
  may now match regardless of `kind`. `Plan::new` drops its `kind`
  argument (`new(name)`; kind defaults `None`). `parent_ref` is now a
  general containment link (any plan may contain any other), and the
  parent component (`parent_score`) applies to every plan rather
  than only the former child kinds. `MatchBreakdown.kind_gate_blocked` is
  retained but vestigial (always `false`). `PlanKind` loses its
  `Default` impl and `is_child()` method. Removed the kind-gate tests;
  added tests pinning that different kinds still match and that a shared
  deterministic id matches across kinds.

- 2026-07-18 — **Subproject renamed**: `portfolio` →
  `project-portfolio-management` (directory, crate/package name, lib
  ident, env-var prefix `PORTFOLIO_*` → `PROJECT_PORTFOLIO_MANAGEMENT_*`,
  database names). The **domain language is unchanged**: the plan
  kinds (portfolio / project / product / program), the `plans`
  table, the API routes, and the matcher's `Plan` type keep their
  names — the rename repositions the *subproject* as a project
  portfolio management (PPM) product; see the feature roadmap in
  `../spec/15-roadmap.md`.


### Added — cargo-fuzz harness (SEC-I2)

- A `fuzz/` [`cargo-fuzz`](https://rust-fuzz.github.io/book/) crate adopting
  the person-matcher reference scaffolding, with two coverage-guided
  libFuzzer targets: `match_plans` (deserialize a JSON `[plan_a, plan_b]` tuple →
  `MatchingEngine::match_plans`; finite score in `[0,1]`, both orders) and
  `normalize` (the pure `normalize` free functions — fold / code / URL / fold-set / ISO date — over arbitrary
  UTF-8, never-panic). Two targets rather than the reference three because
  this crate exposes its similarity primitives only through the engine (the
  `scoring` module publishes no string-similarity functions). Run on nightly:
  `cargo +nightly fuzz run <target>` (see `fuzz/README.md`). The `fuzz/` crate
  is standalone (not a workspace member), so it never affects the crate’s
  normal stable build/test/clippy. Verified: `cargo +nightly fuzz build`
  compiles both targets and short campaigns run clean (millions of execs, no
  panics).

### Added

- **SEC-M6 — property-based tests.** Added `proptest` (dev-dependency) and
  `tests/property_tests.rs`, proving the matcher and its pure helpers are
  well-behaved on arbitrary input rather than only hand-picked examples:
  - `score_is_finite_and_bounded` — the engine never panics and every
    `score` is a real number in `[0.0, 1.0]` (never `NaN`).
  - `matching_is_symmetric_same_kind` — `match_plans(a, b)` equals
    `match_plans(b, a)` in score, `is_match`, and confidence for
    same-kind records.
  - `kind_gate_blocks_all_cross_kind_pairs` — at the time this property
    landed, the **kind gate**: any pair of different `kind` always
    scored `0.0`, never matched, and set `kind_gate_blocked` with every
    component `None`. **Superseded 2026-07-20** (see the `Changed`
    entry above): the kind gate was removed, and this property was
    rewritten as `different_kinds_are_not_gated` — the opposite
    assertion — in `tests/property_tests.rs`.
  - `identical_clone_matches_itself` — reflexivity: a clone of any
    well-formed record clears the threshold (`is_match`).
  - `pure_helpers_never_panic` / `iso_date_never_overflows` — `fold`,
    `code`, `url`, `fold_set`, `iso_date_to_days`, and `soundex` never panic
    on arbitrary strings; `iso_date_to_days` never overflows on adversarial
    long-year date strings (guards the SEC-M4 fix).

  Tests + dev-dependency only — no weights, thresholds, or matching
  behaviour changed.

### Security

- **SEC-M2 — a bare root `same_as` URL no longer forces a deterministic
  match.** `normalize::url("/")` returns `"/"` (non-empty by design), so
  two different plans sharing only `same_as=["/"]` short-circuited to
  `1.0`. The `R-2` `same_as` overlap in `src/matcher.rs` now skips a value
  that is empty-after-normalization or a bare `"/"` root, so such a
  placeholder is not treated as identity evidence. Added the
  `trivial_root_same_as_does_not_short_circuit` test (with a positive
  control that a real shared URL still matches). No weights, thresholds, or
  probabilistic behaviour changed.

### Fixed

- **Security (SEC-M4): year bound in `normalize::iso_date_to_days`.** The
  year was parsed as an unbounded `i64`, so a crafted date such as
  `"99999999999999-01-01"` overflowed the `era * 146_097` term in
  `days_from_civil` (panic in debug, wrap in release) when the timeframe
  component parsed an attacker-supplied `start_date` / `target_date`. The
  year is now bounded to the ISO-8601 `0..=9999` range; out-of-range years
  return `None` (treated as an absent date). Regression test
  `iso_date_year_is_bounded_and_never_overflows`. Upholds the crate's
  "no panic in library code" rule.

## [0.1.0] - 2026-06-18

### Added

- **Inaugural release.** Specification + doc-set **and the implemented
  crate** for pairwise plan (Portfolio / Project / Product /
  Program) record matching, copy-adapted from the plan-matcher /
  care-pathway-matcher / case-matcher template. `spec/index.md` is the
  single source of truth. The crate builds and is fully tested
  (55 unit + 10 integration + 7 doctests; `clippy --all-targets
  --all-features -- -D warnings` clean; `cargo fmt` clean; zero
  `#[allow]`). Modules: `plan`, `matcher`, `scoring`, `config`,
  `normalize` (incl. `url` + ISO-date `iso_date_to_days`), `phonetic`,
  `error`; plus a `main.rs` demo binary. `MatchBreakdown` carries a
  `kind_gate_blocked` flag alongside `deterministic_match`.
  - Domain model: `Plan` (kind / name / alternate_names / code /
    owner_org_id / owner_org_name / lead_ref / portfolio_ref / status /
    goals / start_date / target_date / keywords / tags / identifiers /
    sameAs / in_language / relationships), `PlanKind` (closed set —
    Portfolio / Project / Product / Program, no `Custom`), `Goal` /
    `GoalStatus`, `PlanStatus`, `PlanIdentifier` /
    `IdentifierScheme`, `PlanRelationship` / `RelationKind`. The
    crate's `Plan` type is the API DTO + persisted JSONB payload +
    match input (no adapter).
  - **Kind gate (R-GATE)**: `A.kind != B.kind` short-circuits to `0.0`
    before every other rule — matching is within-kind only (replaces the
    ancestor's `plan_type` weighted component).
  - **Deterministic short-circuits**: R-0 globally-unique identifiers
    (URI, UUID, Jira project key, Asana GID, Trello board id, MS Project
    id, GitHub project id, Linear id); R-1 same-owner code; R-2
    `same_as` URL overlap. Owner-scoped (`Code`/`LocalId`) and `Custom`
    never short-circuit.
  - **Probabilistic components**: name 0.30 (Jaro-Winkler + Soundex
    bonus), goals 0.15 (Jaccard over folded goal titles), code 0.15
    (owner-scoped), owner org 0.10 (case-folded exact), portfolio 0.08
    (same parent `portfolio_ref`, child kinds), timeframe 0.07 (date
    proximity, Gaussian decay), keywords 0.05 (Jaccard), relationships
    0.05 (typed-set Jaccard over `(relation, plan_id)` pairs), tags
    0.05 (set Jaccard); renormalized over present components.
  - Normalization: `fold`, `code` (alphanumeric-only), `fold_set`.
  - Classification: `High` ≥ 0.95, `Medium` ≥ 0.70, else `Low`; default
    threshold 0.85 (`strict()` 0.95, `lenient()` 0.70).
