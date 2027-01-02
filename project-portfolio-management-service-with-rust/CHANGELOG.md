# Changelog

All notable changes to this crate are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
and this project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

> See also: [spec/index.md](./spec/index.md), [README.md](./README.md), [AGENTS.md](./AGENTS.md).

## [Unreleased]

### Changed

- `cargo mutants` runs the tests with cargo-nextest, which kills a test that a mutant makes hang. Install `cargo-nextest` to run it.
  Nextest runs no doctests; check a missed mutant with `--test-tool cargo`.

## [0.5.0] - 2027-01-01

Released with `domain` 0.5.0 (its public API changed) and `migration` 0.2.2; `datetime` stays at 0.2.0 and the service
requires `matcher` 0.3.1. Several behaviours change: read
[Upgrading to 0.5.0](../operations/upgrade-and-migration.md#upgrading-to-050) before upgrading.

### Fixed

- **A partial import row no longer erases the fields it leaves out** (AU-250). A row that found its plan replaced it,
  so a CSV of `pid,name,status` cleared the code, owner, lead, dates, goals, keywords, tags and identifiers and
  reported `updated`. A row now changes only the CSV columns it has a cell for, or the keys of its JSONL object. A
  field it states as empty (a blank cell, `null`, or `[]`) is still cleared. **To keep a field, leave its column or
  key out, not its cell blank.** This includes the lead: a row from a caller who reads in full now removes it only by
  naming it empty, not by leaving it out (the masking test names it so). A full export imported unchanged changes
  nothing, except that CSV turns a stored empty string into none and a key stored with outer spaces comes back trimmed,
  as before. A row that names no `parent_ref` is now applied when the plan is reparented while the import runs, keeping
  the new parent, where it failed as `moved`. Not run: the whole request suite, only the database suites that import.
  Not done: a row still has to carry `name`; nothing restores fields an earlier import already cleared (the audit log
  and backups are the only record); a row with fewer cells than the header is still accepted. Not verified: two writers
  at once (the row is applied over the locked plan, but no test races it).

- **Importing an unchanged masked bulk export no longer removes a plan's lead** (AU-252). It did so for a plan with a
  lead and no owner, where nothing showed that the row was masked. A masked bulk export now has no `lead_ref` column or key, and
  an import row without one keeps the stored lead. **Behaviour changes:** a consumer that expects the `lead_ref` column
  in a masked CSV will not find it (match columns by name); and leaving `lead_ref` out of a row no longer removes a
  lead, so name it as empty (`null`, or a blank cell), from a full export or by a caller who reads in full (the masking
  test names it so). Not done: a masked file exported before this change still carries an empty lead, and still removes
  it; export it again. Leads already removed are not restored. **Not changed:** `GET /api/plans/{pid}/export`, when it
  masks, still carries `record.lead_ref: null`, and `GET /api/plans/{pid}/masked` still carries `lead_ref: null`; a
  caller who reads in full and sends such a record back (an edit, or an import row) still removes the lead of a plan
  with no owner. Not run: the whole request suite, only the database suites that import.

- **A placeholder identifier, owner or code is no longer an import key** (AU-251). Rows that each carried `N/A` as a
  Jira project key updated one another's plans. A value with no letter or digit, one ending `://`, the all-zero UUID,
  and `n/a`, `n.a.`, `na`, `tbd`, `tbc`, `none`, `unknown`, `null` or `nil` (any case; spaces and a leading `#` aside)
  no longer finds a plan, as an identifier, an owner or an owner's code. **Warning: `NA`, `TBD`, `TBC`, `NONE`,
  `UNKNOWN`, `NULL` and `NIL` can be real keys, owners or codes, and no longer make a key.** Such a row needs its
  `pid` or another key, or it is treated as keyless: held for review, or, with `on_keyless=create`, **created again
  beside the plan it meant to update**. The service takes matcher 0.3.1 from crates.io, which still scores 1.0 two
  plans that share such an identifier, or an owner (a placeholder one too) and a placeholder word such as `TBD` as
  code (a code with no letter or digit it already ignores), so a keyless row may be held for review against the other.
  Not done: plans an earlier import overwrote are not restored; the matcher change is in matcher 0.3.2, which the
  service does not require yet. Not run: the whole
  request suite, only the database suites that import.
- **Smart Score strategic alignment (AU-254).** The heaviest objective link's weight is now divided by 5, the greatest
  weight the API accepts, not by 100. A link of weight 5 is full marks and never lowers a score. Scores, bands, the
  ranked queue, generated scenario drafts and frontier values change for plans with a link. A link below weight 5 can
  still lower a score that is otherwise higher, as any weak evidence does. Not verified: the effect on a real estate's
  ranking.

- **A converted sprint note starts where the workflow starts (AU-256).** The task takes the initial state of the task
  workflow in force, is stamped done if that state is a done one, and has its opening transition logged with it. Tasks converted before this keep their status and
  have no opening transition. One left in an undeclared status under restricted moves can be freed by an
  administrator, who moves it to another plan and back (`POST /api/tasks/move`); that drops its component, sprint and
  parent, and a task with subtasks is refused until they are detached. Not fixed: the `set_task_status` automation
  action writes any status with no transition, and registering a workflow does not check the tasks already on the plan.
  Not done: conversion still does not ask for required custom fields, records no `task_created` audit entry (only
  `sprint_note_converted`), publishes no live event and adds no watcher. Not verified: the web client against a custom
  workflow, or how many stored tasks are affected.

- **The drum's capacity buffer is kept on both sides (AU-264).** A proposed start could fall the day before an earlier
  project took the drum again, or right after a longer use of it, while the reason said it came after "last drum use plus
  a capacity buffer". A moved project is now kept clear, before and after, of every use of the projects already placed that the drum could
  not carry with it, and the reason names the end date of the use it follows, saying "proposed" where that use was itself
  moved. Proposals can be later than before. Not changed: a project that fits on its own dates is asked for no buffer, so
  one placed later may sit directly beside a proposed use; only starts aligned to the project's first use are tried, so
  a project with several uses may not be given the earliest start that would do. Not verified: the `/pipeline` page in a
  browser with the new sentence.

- **The plan schedule's critical marks read the link type (AU-265).** `on_critical_path` and `critical_path` of
  `GET /api/plans/{pid}/schedule` were a longest chain that treated every link as finish-to-start; they are now the
  children the answer's own `cpm` block calls critical, and the old computation is removed. What changes besides link
  types: `critical_path` can hold several parallel chains; the plan itself is never marked; undated children are never
  marked; a child with spare days before the next one starts is no longer marked; with no links, the children that finish
  last are marked, not the longest one. Not changed: the `cpm` block counts a child's calendar days as business days, so
  under a plan calendar with days off the marks follow that too. The web client needed no code change. Not verified: the
  schedule and Gantt pages in a browser against this service. Database suites run: `requests::`, `cross_plan::` and `private_aggregates::`
  (435 passed), which include the new test in `tests/requests/visibility.rs`; the other database suites were not run.

- **A misspelt event transport stops the start (AU-266).** `PROJECT_PORTFOLIO_MANAGEMENT_EVENT_TRANSPORT` accepts
  `memory` or `outbox`, in any case; any other word was read as `memory`, so no event was stored, no relay ran and no
  webhook was sent, with no log line. A server that starts with the relay switched on or webhook targets set under
  `memory` now logs an `error`; under `outbox` with webhook targets and the relay off it logs a `warn`, as another
  process may run the relay. **Operators:** a deployment with any other value now stops at start.
- Not verified: no test captures the two log lines or boots the service with the bad value; the tests cover the
  setting check and the choice of message. A value that is not valid UTF-8 still reads as unset, as for every setting.
  Webhook targets under `outbox` with the relay off everywhere are still not sent, and no metric or alert says so.

- **A relay that is not running raises an alert (AU-268).** A relay that refused the outbox's schema (before migration
  `20261230000148`) retried every 5 seconds with a warning, while readiness stayed green and `/metrics.prom` had no
  outbox series, so no rule could fire. A process whose relay is to start now exports `ppm_event_relay_running`: `0`
  until it has its outbox and its sink, `1` once it relays, and `0` where it would not start (a Fluvio endpoint without
  the feature, or refused TLS settings). The new `PpmEventRelayNotRunning` rule fires per process after 5 minutes at `0`.
- Not covered: readiness is unchanged. Once at `1` it stays there, so a database or broker lost later, or a relay task
  that dies, is left to the backlog and stale-count rules, which take the `max()` over all relays. Where no relay is to
  start the series is absent and nothing alerts. No test drives the Fluvio, TLS or unreachable-broker paths, or the
  readiness answer on the old schema.

- `scheduled_job_runs_total` is exposed at 0 for every job and outcome from start-up, so the
  `PpmScheduledJobFailed` alert sees the first failure after a restart (AU-280).

- The image has no health check, and never had one: the OCI build drops `HEALTHCHECK` (AU-281). Pass
  `--health-cmd` as in `operations/deployment.md`, or use `compose.yaml`.

- **Two steps on one review no longer both succeed (AU-257).** Respond, submit and withdraw checked the status and then
  wrote by id alone, so a second verdict could replace a final one, a withdrawal could remove one, and a verdict
  could be written to an invitation just withdrawn, each answering `200`. The write now also requires the status the request
  read and a live row; otherwise it is `409` and changes nothing. A withdrawal that meets an acceptance made at the
  same moment is also `409` and has to be sent again. Verdicts already replaced or removed are not repaired or
  detected. The same condition covers an expiry that lands in between; that case has no test. Not changed or tested: two invitations to one reviewer sent at the same moment, and the web client,
  which has no message of its own for this `409`.

- **A canvas item is promoted once (AU-258).** The "already promoted" check ran before the write, which updated by id
  alone, so two promotions made together both answered `200` and created two targets, one of them unreferenced. The
  write now also requires a live, unpromoted item; the loser is `409` and its target and audit rows are rolled back.
  An item deleted while being promoted is now `409` as well. Targets already duplicated are not found or removed.

- **The CSV time report says what it left out (AU-271).** `GET /api/time-reports?format=csv` sent neither the
  truncation nor the omitted count that the JSON answer carries. A cut report now has `x-report-truncated: true` and
  the file name `time-report-truncated.csv`; omitted entries are counted in `x-report-omitted-unreadable`. Both headers
  are exposed to cross-origin pages. The CSV body is unchanged, so a saved file whose name was changed, or a script that
  ignores headers, still cannot tell; omitted entries are not named in the file. Not tested: the cross-origin header in
  a browser.

- **A weekly exceptions digest that misses a named recipient is a failed run (AU-267).** The scheduled run reported
  `ok`, with `0 sent`, when an entry could not be addressed, and an `ok` run blocks the next for seven days. It is now
  `failed`: tried again after 1, 5, 25 and 125 minutes, counted in `scheduled_job_runs_total{outcome="failed"}`, and
  the `exceptions_digest` task exits with an error. The record gives counts only. Entries that can be addressed are
  still sent to, once. With no recipients configured the run stays `ok`, as nobody was to be told; its record now says
  that the setting names nobody, and the scheduled run logs a warning.
- Not covered: a job switched on with no recipients raises no alert, and that `ok` run still holds the next for seven
  days. A recipient who has turned the digest off still counts as a good run, even when every recipient has. A
  well-formed reference to a user id that does not exist is still counted as sent. After the fifth failed attempt the
  job waits until a week after the first; run the task to send sooner.

- **A malformed import file is no longer accepted silently** (AU-259). A CSV row with more cells than the header, and
  a JSONL key the format does not have, now fail their row (`decode`, `unmapped_field`). A CSV header that names a
  column twice, and a carriage return outside quotes with no line feed after it (so also a file with CR line ends
  only), now fail the job, and nothing in the file is imported. A leading UTF-8 byte order mark is ignored. Not
  refused: a CSV row with fewer cells than the header; an unknown key inside a nested value (a goal, an identifier); a
  key written twice in one JSONL object (the last is read). Nothing repairs plans an earlier import made from shifted
  rows.

- **`dry_run` on a plan import no longer writes** (AU-260). `POST /api/plans/import` read only `format` and
  `on_keyless` and passed over every other query parameter, so `dry_run=true` imported the file. Any other parameter,
  `dry_run` and `dedupe_mode` included and whatever its value, is now `400` and nothing is stored. A caller that
  sent an extra parameter, such as `dry_run=false`, must drop it. Not built: a dry run of this import, and a
  `dedupe_mode`, which the API specification had listed. Other routes that ignore an unknown parameter are unchanged.
  Plans a past `dry_run` wrote are not removed.

- **An import row with an unknown `pid` no longer overwrites another plan** (AU-261). A `pid` that named no live plan
  was passed over for the row's identifier, or its owner and code, and the plan found that way was updated. The row now
  fails with `unknown_pid`, and no other key is tried. This includes the `pid` of a deleted plan, and a file exported
  from another installation: take the `pid` column or keys out to match such a file by its other keys. Not done:
  plans an earlier import wrote over this way are not found or restored.

- **Import keys that differ only in case no longer make certain duplicates** (AU-262). `BILL` and `bill` created two
  plans. A keyed row that finds no plan by its keys as written, but shares an identifier (case, width and outer spaces
  aside) or an owner's code (also punctuation aside, as the matcher reads codes) with a visible plan, is now held in the
  review queue, also with `on_keyless=create`. Codes such as `A-11` and `A1-1` are held too. The row is not written over
  the plan: confirm it to create it, or reject it and edit its key to update. Confirming a held row
  answers `409` when a live plan has one of its keys, so two held rows with one key do not make two plans; a held row is
  queued again by each import that carries it. The refusal on confirmation compares keys as written, so two
  held rows whose keys differ only in case (`bill`, `Bill`) can both be confirmed. A job that creates or queues a keyed row reads every live plan once, 500
  documents at a time and inside that row's transaction under the import lock, and keeps their keys in memory; its time
  and memory use on a large registry was not measured. Not done:
  duplicates already in the registry are left; `POST /api/plans` is unchanged. Not covered: an owner id that differs in
  case; a key another writer gives an existing plan, or a restored plan, while the job runs; two jobs' rows are serialised
  as before (AU-174), but no test races them with keys that differ in case.


### Fixed — a long name with no space is found and checked for duplicates (AU-253)

- The search index dropped a word of 40 bytes or more. A Chinese or Japanese name has no space, so one of 14 characters or
  more was **not found by search, and raised no duplicate warning** from check-duplicates or a bulk import. A word is now
  kept at any length.
- Duplicate candidates for Han, kana, Thai, Lao, Khmer and Myanmar names also come from the pairs of adjacent characters two
  names share (at least half of the query's), so a near-duplicate that differs by more than two characters is offered to the
  matcher. Candidates are now ordered: first the plans that hold the query's identifier (when more hold it than there
  are places, only that many are scored); then those found by similar words and sounds, with every fourth place kept for
  the pairs (a quarter: 50 of the 200 that check-duplicates scores, 12 of the 50 of a bulk import row); places one of
  these does not use go to the other. So for a name in these scripts, short words, which are "similar" to any other,
  cannot take the pairs' places. A Latin-script name has no pairs, and such words can still fill every place, as before.
  Hidden plans take no place. This applies to short names in these scripts too, so check-duplicates and a bulk import
  may report matches that they did not before. Search is unchanged: it still finds such a name by the whole run, not by a word inside it.
- **Operators:** the index is made again at the first start and filled from the database; until then search and the duplicate
  check find only what has been filled. With `SEARCH_BOOT_REINDEX` off, run `task search_reindex`. Before going back to an
  older version, delete the index directory's contents.
- Not verified: the size of the index and the time of a fill on a large portfolio, recall on real Chinese, Japanese or Thai
  portfolios, and an upgrade of a running deployment (the rebuild is tested on an index of the old shape in a temporary
  directory). Thai, Lao, Khmer and Myanmar text is split at some combining marks, as before. Of the request suites, only
  `plans`, `bulk`, `search_reindex`, `coverage_wave7` and `privacy_lookup_failure` were run. The signed-in authorisation
  tests (`--ignored`, PostgreSQL 19) of `list_search_check_duplicates_authz`, `list_paging`, `masking` and `guests` ran and
  passed; those of the other modules were not run.

### Changed

- `PUT /api/capacity-commitments` keeps the stored `delivered_fte` and `note` when the body leaves them out, and
  removes one only on `null` (or, for the note, blank). Before, every save without them wrote both as absent
  (AU-255). **Clients** that relied on leaving one out to remove it must send `null`. What was already erased is not
  restored, and the audit entry still does not record either field.

- `domain`: the schedule-risk gamma sampler asserts, in debug builds, that it has not rejected a thousand draws
  running; a release build is unchanged. With the list of known looping mutants (`.cargo/mutants-loops.txt`, AU-278)
  and faster-failing tests, this is meant to stop the weekly mutation run failing on timeouts it can never clear. Not
  verified on a hosted runner.
- **Utilization by plan is a figure for each plan (AU-270).** `GET /api/capacity/utilization?by=plan` answered the team's
  figure under another label. **Its `utilization` is now a list** (it was one object), one row for each plan with effort
  in the window that the caller may read, with `plan_pid` and `people_counted`, plus `omitted_unreadable`. A plan's
  figure is over the whole declared capacity of the people who recorded effort on it, so rows do not add up to the
  team's. A client that reads the old object must change; the web client does not ask for `by=plan`.
- **A `window_days` outside 1 to 366 is `422` (AU-270).** It was answered as 28 days.

Not tested: a plan's own calendar in a `by=plan` row, the
`omitted_unreadable` count, and the time a request takes with many plans.


### Documentation

- **CSAT answers are recorded and not reported (AU-269).** The specification said the stakeholder aggregate covered NPS
  and CSAT with a response count and rate. Only NPS is reported, with its count. This corrects the claim rather than
  building the report: which of the 0 to 10 answers count as satisfied is not decided, and the number of people asked is
  not recorded, so there can be no rate. CSAT answers are still accepted and stored, and no route reads them back. The
  API table for value, performance, TPC and controls now lists the routes that are mounted; it listed reads, edits,
  deletes and a portfolio-wide performance route that are not. Only that table was checked: the other tables of the API
  specification were not corrected.

## [0.4.4] - 2026-12-27

Supersedes `v0.4.3` (whose release run `52124882903` pushed the multi-arch GHCR image but failed at
`Attest build provenance (GHCR)` before creating the GitHub Release). Application code is unchanged from `0.4.3`;
`domain` stays at `0.4.1`, `migration` at `0.2.1`, `datetime` at `0.2.0`, and `matcher` at `0.3.1`.

**Before upgrading from v0.4.1**, inspect old queued rows in `bulk_jobs`. The service image runs the worker by default.
Deployments with dedicated workers can run `start` for HTTP only. Scenarios with costs in currencies outside the cap
are infeasible and a commit returns `422`.

### Fixed — release workflow

- `.github/workflows/release.yml` now runs `podman login --authfile` into a `0700` temp directory, installs a `0600`
  copy at `$HOME/.docker/config.json`, exports `DOCKER_CONFIG`, and removes both files in an `if: always()` step so
  `actions/attest-build-provenance` can authenticate to GHCR without Docker or third-party login actions.

### Known limitations

Critical-chain levelling can still run away or schedule beyond part-time availability (AU-213 and AU-214). Production
deployment, live SMTP delivery and signing key custody were not verified.

## [0.4.3] - 2026-12-27

**Before upgrading from v0.4.1**, inspect old queued rows in `bulk_jobs`. The service image now
runs the worker by default. Deployments with dedicated workers can run `start` for HTTP only.
Scenarios with costs in currencies outside the cap are infeasible and a commit returns 422.
This release includes the changes recorded for 0.4.2, which did not have a release tag.

### Fixed

- Scenario commitment holds its inputs through the audit. Funding validation locks the budget line
  and checks the source in the same transaction.
- Creating a plan and applying a personal preset succeed or roll back together.
- Concurrent sweeps coordinate on each exception. Domain 0.4.1 recognises the delivery exception
  notification preference. Active scheduled jobs retain their claim for six hours.
- Schedule changes check the reachable links. The web client checks currency precision and requires
  a fresh preview after what-if edits.

### Dependencies

- axa 0.29 and axa-test 0.20. When a request timeout is configured, a timed-out write now returns
  504. Check whether it took effect before retrying. There is still no request timeout by default.
- Updated lettre, redis, curve25519-dalek and the optional Stalwart mail profile. RustSec still flags
  the transitive 4.1.4 backport (AR-7). The matcher stays at 0.3.1.

### Known limitations

Critical-chain levelling can still run away or schedule beyond part-time availability (AU-213 and
AU-214). Production deployment, live SMTP delivery and signing key custody were not verified.

## [0.4.2] - 2026-12-26

Released together with web client `0.4.2` and `project-portfolio-management-domain` `0.4.0`. The `migration` (`0.2.1`),
`datetime` (`0.2.0`), and `matcher` (`0.3.1`) crates are unchanged.

### Updated — dependencies

- Updated Cargo dependencies (including `axa` 0.28.1, `tokio` 1.55.0, `uuid` 1.30.0, and `zip` 9.10.1 in `Cargo.lock`
  and `fuzz/Cargo.lock`).

### Not done / not verified

- Critical-chain levelling can run away when critical tasks may move on one person (AU-213) and slides part-time tasks
  past declared availability (AU-214).
- `linux/amd64` native container builds and smoke tests were not run on this `arm64` host; optional Fluvio broker source
  `Containerfile` (AU-232) is not built; `PPM_RELEASE_SIGNING_KEY` custody is external (AU-233).

### Changed — scenarios with costs outside the cap currency are infeasible (AU-211, 2026-12-26)

- Added `strategy::Evaluation::is_feasible()`, which requires both `violations` and `outside_cap` to be empty.
- `GET /api/scenarios/{pid}/evaluate` and `GET /api/scenarios/compare` now return `feasible: false` when `outside_cap`
  is non-empty.
- **Breaking for commit callers:** `POST /api/scenarios/{pid}/commit` now refuses (`422`) scenarios with costs in
  currencies other than the cap's, naming those currencies.

### Fixed — count same-period recovery as paid back (AU-108, 2026-12-26)

- `viability::payback_of` sums discounted flows per period in a `BTreeMap` before crossing checks and returns
  `Some(Payback { periods: 0, fraction_bp: 0 })` when the cumulative total is non-negative at the last outflow's period.
  Earlier inflows that already cover a later outlay also report zero-period payback; a later outlay that pulls the total
  negative defers payback past that outlay.

### Fixed — run the background job worker by default in the container image (AU-212, 2026-12-26)

- Changed `Containerfile` default command from `CMD ["start"]` to `CMD ["start", "--all"]` so bulk imports and exports
  are processed out of the box. Deployers who split HTTP and worker replicas can run `start` and `start --worker`.
- **Operator warning:** inspect `bulk_jobs` for any old `queued` rows before upgrading, as they will execute once the
  worker starts.
- Verified by `scripts/container-smoke.sh full`, which now submits a 1-row JSONL import against the default image and
  waits for `status: "completed"`.

### Changed — rootless Podman `FROM scratch` OCI image and `*_FILE` secret mounts (2026-12-25)

- Replaced `Dockerfile` / `Dockerfile.fluvio-cli` with `Containerfile` / `Containerfile.fluvio-cli` building a minimal
  `FROM scratch` runtime (90.2 MB, 31 MB `.oci.tar`, `USER 1000:1000`, built-in executable-form `HEALTHCHECK`
  (corrected 2026-12-31, AU-281: the OCI build drops it, so the image has none),
  exact `ldd`-resolved loader/libraries, CA certs, zoneinfo, minimal `/etc/{passwd,group,nsswitch.conf}`, sliced
  `/var/lib/dpkg/status`, and embedded CycloneDX 1.5 SBOM).
- Added `src/secret_file.rs` (`read_env_or_file`) accepting `PROJECT_PORTFOLIO_MANAGEMENT_REDIS_URL_FILE`,
  `PROJECT_PORTFOLIO_MANAGEMENT_CURSOR_KEY_FILE`, `PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS_FILE`,
  `PROJECT_PORTFOLIO_MANAGEMENT_PSEUDONYM_SALT_FILE`, and `SMTP_PASSWORD_FILE` alongside `DB_URL_FILE`, refusing when
  both `NAME` and `NAME_FILE` are set.
- Updated dependencies: `axa` 0.28.1 (`axa-test` 0.19.1), `tokio` 1.55.0, `uuid` 1.30.0, and
  `project-portfolio-management-matcher` 0.3.1 (`fuzz/Cargo.toml` aligned). `axa` 0.28.1 was taken before the usual
  two-day publish-age wait at the maintainer's direction.
- Verified: `cargo fmt`, `cargo clippy --locked --workspace --all-targets --all-features -D warnings`, nextest lib
  (1,824 passed, 2 skipped), DB-free `main` (63 passed, 618 skipped), `cargo doc -D warnings`, rootless Podman build,
  hardened smoke test (TLS 1.3 `X25519MLKEM768`, `SIGTERM` exit 0), Syft/Grype scan (411 packages: `deb` +
  `rust-crate`, 0 blocking findings), `--network=none` offline rebuild, and Ed25519 bundle transfer/verification.
- Not verified here: `linux/amd64` native build/smoke (host is `arm64`), hosted CI workflow runs, optional Fluvio
  broker image (upstream publishes prebuilt broker images only to Docker Hub), and production signing key custody.

## [0.4.1] - 2026-12-25

Before deployment, follow the [upgrade guide](https://github.com/project-portfolio-management/project-portfolio-management/blob/v0.4.1/operations/upgrade-and-migration.md#upgrading-to-axa-028)
for axa 0.28 and migration `20261225000147`. Check `DB_URL` and `PGHOSTADDR` before starting the service.

Rust callers of the service and domain 0.3.0 must now handle `Option` from `cost_rates::labour_cost_minor`,
`cost_rates::price_days`, `financial_year::group` and `ledger::untraced`, an `Option<i128>` last parameter on
`evm::eac_variants`, `evm::Absent::TooLarge`, and the new `AmountsTooLarge` errors of `cost_risk` and `joint_risk`.
Scenario results also have new fields. The HTTP API stays at 1.0. No currency conversion is included.

### Added — tests of an import that loses its job, and of stuck approvals (AU-156, 2026-12-25)

- A bulk import whose job another worker takes between two rows writes neither the next row, whatever kind it is, nor its record, tries no row after it, and leaves the job `running` for the other; so when the job is taken after the last row, or before the import says how far it is. A row that is already recorded is not written again, whatever kind it is, and the import goes on.
- `task reconcile_approvals apply:true` names a decision that it cannot apply and applies the later ones, lists the oldest first, and moves on a process that waited on one; only `apply:true` applies, and an unknown argument is refused.
- Not done: a second worker that writes at the same moment was not tried, only one that has taken the job. No behaviour changed, and the coverage was not measured again.

### Added — the currencies a scenario's cap was not compared with (AU-211, 2026-12-25)

- The `evaluation` of a scenario (`GET /api/scenarios/{pid}/evaluate`, `GET /api/scenarios/compare`, and what a commit records) has `outside_cap`: the currencies of a cost that is in another one than the cap, A to Z; empty without a cap. Amounts are not converted.
- Not changed: such a cost is no violation, so the scenario is `feasible` and can be committed.

### Fixed — every other money total is checked (AU-210, 2026-12-25)

- The funding allocations and what one bought, the money by funding source, what a paused programme still holds, money held at gates, a plan's cost, its recorded labour and the change of labour cost in a deployment move or a sandbox add with a check. A total that does not fit is the same `500` as before for the caller; the log now names the figure, and nothing panics.
- The cost of work that does not fit was reported as the largest amount there is. It is an error now. `POST /api/plans/{pid}/labour-costs/record` lists such an entry under the new `too_large`, with the reason `cost_too_large`, and records the others.
- An estimate at completion that does not fit was also the largest amount, so a plan over a budget of that size read as exactly on budget. It is `null` with the new reason `too_large`, and so are its ETC and VAC. `GET /api/plans/{pid}/earned-value/forecast` no longer fails on a total of the periods to come that it did not show. Clients that know every reason must accept this one.
- `GET /api/cost-risk` and `GET /api/plans/{pid}/{cost-risk,joint-risk}` answer `422` when a currency's lines and risks can come to more than half of the 64-bit range, and name the currency; a threshold in that currency says so, and one in another is checked as usual. Such amounts no longer stop `GET /api/at-a-glance`.
- A test reads the source and refuses a new unchecked sum of amounts.
- Not done: the test does not see a total under another name, or one amount added to or taken from another. The change of labour cost in a move and in the sandbox, and the money held at gates have no test of their own at these amounts. Totals of minutes, days and story points are not checked.

### Fixed — large amounts in the frontier's caps and in the score (AU-205, 2026-12-25)

- The evenly spread caps of `GET /api/scenarios/frontier` multiply in 128 bits, so the last cap is exactly the total and none falls. A total of 1,100,000,000,000,000,000 minor units with the default ten steps used to panic, though every cap fits.
- The sums of a plan's budget lines, of all plans, of a plan's benefits and of its spending are checked (`scenarios/generate`, `scenarios/frontier`, `prioritization`, `plans/{pid}/smart-score`, `plans/{pid}/benefits`). One that does not fit is the same `500` as before for the caller; the log now names the figure and the plan, and nothing panics.
- Not done: other money totals of the service still add without a check (AU-210).

### Changed — a scenario's members are read together (AU-206, 2026-12-25)

- Evaluating, comparing and committing a scenario reads the plans, budget lines, risks, objective links and proposals of all members with one statement each. Before, it took three statements for each plan and one for each proposal: 768 for a scenario of 256 plans. The answers are the same; `inputs_read` lists the rows of each plan in the order they were made, where the order was not fixed before.
- Pricing for `POST /api/scenarios/generate` and `GET /api/scenarios/frontier` finds a plan's budget lines by binary search and no longer goes through those of every plan.
- Tested by the number of statements, for one member of each kind and for four. Not measured: the time either takes, and a scenario of 256 members.

### Fixed — the frontier added an unknown cost as zero (AU-203, 2026-12-25)

- Each point of `GET /api/scenarios/frontier` has `cost_incomplete`: the included plans with budget lines in another currency, which `cost_minor` does not hold. Each row of its `rationale`, and of `POST /api/scenarios/generate`'s, has `cost_incomplete` (`true` or `false`). Clients that read the answers strictly must accept the two new fields.
- What is chosen does not change: a plan that must be included still is, with or without a price. A plan with lines in both currencies was also short of a part of its cost, and is named too.

### Fixed — a scenario counted a member twice when it was named twice (AU-202, 2026-12-25)

- `POST /api/scenarios` answers `422` when `plan_pids`, `proposal_pids` or `must_include` names the same record more than once, and names it. Its cost, exposure and alignment were added once for each mention, so a scenario within its cap could be reported as over it, and could not be committed.
- A scenario saved before this counts each member once wherever it is evaluated, compared or committed; its stored list is left as it is.
- Not done: a proposal and the plan that it became are still two members, and both count.

### Security — axa 0.28.0 (AU-192, 2026-12-25)

- axa 0.28.0 with `axa-test` 0.19.0, `axa-transactional-outbox` 0.5.3 and `axa-request-rate-limit` 0.3.8. No route or setting changes.
- **Changed at the start and in `db migrate`, for every `APP_ENV` but `development` and `test`:** a `DB_URL` without TLS is refused when its address, `host` or `hostaddr` names another machine, or when `PGHOSTADDR` does beside a local address. `DB_ALLOW_INSECURE=true` lets it through as before.
- **Migration `20261225000147`** replaces the function that guards the outbox's payloads with the one of outbox 0.5.3, which a temporary table can no longer stand in for. No table is rewritten.
- When the file of `DB_URL_FILE` cannot be read, the message names the setting and not the path. Control characters in the errors that axa logs for a request are spaces.
- **The new rate-limit crate leaves the verdict of an inner refusal on the response**, so the general and the expensive limit's `429` would have been counted in `client_address_lockouts_total` and logged as a lockout. Ours no longer carry one; their headers are as before. Found in review, before any release.
- Not done: axa 0.28.1 and 0.29 are younger than the two days this project waits. The Fluvio and Keycloak container tests were not run with this version.

### Fixed — the API document left out 72 query parameters (AU-209, 2026-12-25)

- `openapi.json` names every query parameter that a handler reads, with its type and a description, both from the handler's own type. 72 were missing, on 38 operations, among them `GET /api/prioritization` and `GET /api/proposals`, 41 had no description, and 48 were documented as text where the service reads a whole number or a yes or no.
- **Six operations asked for a part of their path as a query parameter** (`{version}` of a document, `{index}` of a process step, `{n}` of a cutover criterion), and seventeen did not name one at all, so a client made from the document could not call them.
- `document_version` is among the documented subjects of a comment and a reaction, as the service has long taken it.
- `aging-wip`, `constraints` and the two cost-only runs shared a type with other routes, and took parameters that they never used. They have types of their own, so an unreadable value of one of those is passed over and no longer a `400`.
- The seed of a delivery forecast is documented as a whole number of 0 or more, and its trials as 1 or more, as the service has long asked.
- Two tests and a check in the generator hold this. Nothing else changed in what the service takes or answers. Not done: a query parameter that a route does not know is passed over, not refused; and the answers of many routes are not described yet.

### Changed — testcontainers 0.29 in the tests (2026-12-24)

- The tests with a real Keycloak in a container use testcontainers 0.29.2 (was 0.28). No code changes, and nothing in a built service. It no longer needs `astral-tokio-tar`, which nobody maintains, so the exception
  for RUSTSEC-2026-0440 is gone. Both Keycloak tests pass under Podman, with axa 0.27.1. Not done: the Fluvio tests were not run.

### Changed — axa 0.27.1 (2026-12-24)

- axa 0.27.1 with `axa-test` 0.18.1, redis 1.8.5, tracing 0.1.45 and tracing-subscriber 0.3.24. No code, route, setting or migration changes: axa's outbox and queue crates are the ones used before.
- **Changed in the log:** a request whose method is not one of the nine standard ones is logged as `_OTHER` in axa's lines, so a client cannot write its own text there.
- Not done: axa 0.28, a security release of 23 December, and 0.29 are younger than the two days this project waits. 0.28 needs a migration of ours for a function of the outbox.

### Fixed — a merge no longer removes a plan that other plans are linked to (AU-113) (2026-12-24)

- **A merge soft-deletes the duplicate, and left the dependencies and `precedes` or `blocks` relations of other plans pointing into it.** A delete of the same plan was refused. The merge is refused
  now by the same rule: `409`, naming the plans the caller may read and counting the rest, also when the plan on the other end is the survivor. A link that is being made at that moment is waited for.
- **Changed for clients:** some merges that answered `200` answer `409`. Remove the links first, or merge the other way round if the survivor has no links of its own.
- Not done: links that earlier merges left are not cleaned up; the duplicate's tasks and issues are still not moved (AU-64), and nothing else of the merge is changed.

## [0.3.2] - 2026-12-24

Published to crates.io with its crates `project-portfolio-management-domain`, `-datetime` (both for the first time) and `-migration`, all 0.2.0. Not tagged: there is no container image and no
GitHub release of this version. Read [the upgrade guide](../operations/upgrade-and-migration.md) first: it has the locks of the new migrations and the changed settings.

### Fixed — the search index of a replica follows the other replicas (AU-190) (2026-12-23)

- Each replica has its own search index and wrote to it only the plans saved through itself. **A plan saved through another was not found by its search, nor by its check for duplicates, until the index was filled again.**
  Now each looks every 15 seconds (`PROJECT_PORTFOLIO_MANAGEMENT_SEARCH_FOLLOW_SECS`, `0` turns it off) for the plans that changed, deleted ones too, and writes them.
- A single instance gains as well: a change whose own write to the index failed (a full disk), or was cut off by a crash, is written at the next look or the next start. For this a failed index writer is replaced: Tantivy's goes on
  after an I/O error by taking documents, dropping them and saying that they are committed. **Before this, search missed every later plan too, until a restart.** So the marking of an index that missed a write
  (AU-137, below, in no release) is gone, and nobody has to remove the file `complete` by hand after a crash.
- **Changed:** migration `20261223000146` gives each plan the number of the transaction that last wrote it (a trigger), with an index. Nobody can read or write plans while it runs (0.06 s for 40,000 plans). Writes to plans
  cost a little more: on a laptop, one run each, 20,000 inserted in 387 ms instead of 194, 40,000 updated in 707 and 825 instead of 480 and 596. The first start fills the index once more.
- The number is used and not `plans.updated_at`, which no statement changes: it is the time of creation. No route shows that column; it is left as it is.
- Tests: two indexes on one database; a transaction that commits late; a failed write, at its last step and in a directory that cannot be written; an older text written late; a look while plans change; an index of another
  database; the running service. Each rule was broken in turn and a test failed. Tried by hand: two running services, one stopped and started again; and a small disk that was filled and freed under a running
  service. Not done: a plan is found up to 15 seconds late. Not tested: a failover; more than two services.
- Found by its two reviewers before it was merged: the writer that drops documents, which the first version of this took for success; an older text written late; a look that did not end under steady writes; a fill that failed and was not repeated; and, in the second reading, a commit that could not be made again because the failed one had left a file.

### Fixed — a change of the "today" zone gives a failed scheduled action no more tries (AU-138) (2026-12-23)

- The count of tries is kept under the action's day, which since earlier today was the day in the deployment's zone: changing that setting between two tries began the count again. It is
  the day in UTC, whatever the setting. Found by the re-read of the commit that made it; it was in no release.
- Correction: the census of limits has no line for the two background senders because they stop with a counting loop, a form it does not see, and not because they have no limit.

### Changed — five mutants of the weekly run are caught (OA-7) (2026-12-23)

- Tests at the boundary: a trade-off of exactly 10 characters, and 0 FTE. No behaviour changed.
- Two conditions that could never matter are gone: the upper bound of a percentile's index, and the separate checks of `::1` and `::`, which `::/96` refuses.
- `.cargo/mutants.toml` excludes the unset default approver, which `settings_env` tests. Not done: the payback mutant waits for AU-108.

### Changed — a census finds a day that is taken as a day in UTC (AU-178) (2026-12-23)

- The census of time zones refused the date of an instant (`.date_naive()`), but not the other way round: a day in the deployment's zone made an instant with `and_utc()`. It now finds that too, in the service and in the
  domain crate.
- It found the week of the exceptions digest, which started at midnight UTC of the deployment's Monday. **Far east of UTC a second digest could go out in one week, and west of UTC one could be left out.** The digest compares days in the deployment's zone since AU-138, below.
- Not done: a date taken inside a statement, in SQL, is not looked for.

### Fixed — a key result stored the wrong way can be edited (AU-178) (2026-12-23)

- `PUT /api/key-results/{pid}` judges the target only when it changes. A key result that was stored with a target on the wrong side of its start, before there was a rule, could not even be given another title (`422`).
- Not done: such a key result stays unmeasurable (`wrong_way`) until its target is put right.

### Fixed — three more answers say that they stopped, and the census of limits reads more (AU-132) (2026-12-23)

- `GET /api/plans/{pid}/schedule-risk` gives the earliest 400 finish dates of its histogram; the new `histogram_truncated` says that there are later ones. The percentiles always counted every run.
- `GET /api/portfolio-money` and the director pack: `whole_life_forecast.truncated` says that the programme has more plans than were added up (no more are looked for once 2,000 are found). The text of the pack says it too.
- `GET /api/portfolio-pipeline`: a project with no slot said that no start within 1,500 days fits, also when only the first 400 possible starts were tried. It says now which it was.
- **The census of limits passed over much.** It stopped at the first test module of a file, and did not see a `limit` in small letters or at the end of a line, two on one line, `FETCH FIRST`, or `.chunks(n).next()`, nor the
  domain crate. It now reads `src` and `domain/src`, all but the tests in them, function by function, and finds: `LIMIT` and `FETCH FIRST` other than of one row, `row_number() OVER`, `.take`, `.truncate`, `cut`,
  `.split_off`, the first of `.chunks`, and an `if` or `while` that stops at the length of a list. It found 19 more places. Three were silent, and are put right above.
- Not done: it does not see a limit written some other way: a slice, a loop that counts by itself or over a range, SQL outside the Rust source, or a limit in another crate. The web interface and the mobile apps do not
  show the new words.

### Added — the upgrade guide warns of two changes in this release (AU-175, AU-178) (2026-12-23)

- [`operations/upgrade-and-migration.md`](../operations/upgrade-and-migration.md) says that `SCHEDULED_RETENTION_APPLY=on` now deletes, how to see beforehand what would go, how to keep the dry run, and that an unknown word stops
  start-up; and that committing or resolving a booking can answer `422` where the register is required.
- Not verified: the commands were not run in a Compose stack.

### Changed — a refused commit or resolve names the code and not the details (AU-175) (2026-12-23)

- `POST …/allocations/{a_pid}/commit` and `POST …/allocations/{a_pid}/resolve` answer `422 register_incomplete` with one general sentence, "the register of the programme is incomplete", the same for every caller.
- Not verified: how the web interface and the mobile apps show the sentence.

### Fixed — an answer that stopped at a limit says so (AU-132, the census) (2026-12-23)

- **The scheduled-action sweep** said `capped: true` when exactly 500 were due and all had fired. It now says so only when more are due.
- **Bare lists** send the header `x-list-truncated: true` when they left rows out: ideas, proposals, a proposal's duplicates and its lessons, approvals, bulk jobs, the review queue, dependencies, a plan's time entries
  and a sink's deliveries. The calendar feed does too. The last page of such a list had no `Link`, which reads as "this was all". A browser on another origin may read this header and `x-report-truncated`.
- **Objects** have a new field: `truncated` on change requests (a plan's and all), releases, investments, break-glass grants, the inbox, what a person watches, a day's plan, the records that refer to one, value realization, a
  task's transitions, time analysis and roll-up; `stakeholder.truncated` on performance; `snapshots_truncated` on buffer management; `artifacts_capped` on the bulk sweep;
  `peer_demand_withdrawals_truncated` on an unlinked pool; `overdue_reviews_total` on the risk heatmap. A plan or a task read with `?include=` names in `truncated` the sets that have more than 200 rows.
- `total` of a plan's change requests was at most 1,000. It now counts all that match.
- **The flow distribution** read any 5,000 finished tasks and then dropped those outside the window, so a plan with much old work could show none. The window is now in the query.
- **The calendar feed** cut at 2,000 tasks before it left out the plans that its owner may not see. It now leaves them out first. So does `relations` in a task read.
- `tests/fixed_limits.rs` reads the source for places that cut rows, and fails for one that has no line saying what its answer says. What it reads is in the entry about the census above. It checks that the word is there, not that it is true.
- Not done: no test stores more rows than the limit for the buffer snapshots, the bulk sweep's files and an unlinked pool's figures. The web
  interface and the mobile apps do not show the new words.

### Changed — control coverage and keyed imports no longer slow down with what is stored (AU-136) (2026-12-23)

- `GET /api/plans/{pid}/controls/coverage` and `GET /api/controls/coverage` ran a statement for each control and one for each reading that nobody had accepted: 8 for one control with four readings, 84 for twenty.
  Now one statement reads them all. The answers are the same.
- An import read every plan for each row, to find the one it names by identifier, by owner and code, or by name. **Migration `20261223000145_import_lookup_indexes`** adds three indexes on `plans`. **It takes a `SHARE`
  lock on `plans` while it builds them: reads go on, writes to plans wait.** On 50,000 plans of 1.4 kB (65 MB) it took 0.13 seconds, and a lookup went from 16 to 27 ms down to under 0.1 ms. The three take 8 MB.
- The index alone was not used for an identifier: with `LIMIT 1` PostgreSQL walked the primary key instead. The statement now finds first and sorts after.
- **Every write of a plan now keeps three more indexes.** On 20,000 plans of about 1 kB, inserting them all went from 149 to 212 ms, and updating them all from between 63 and 109 ms to between 159 and 179 ms.
  PostgreSQL no longer updates a plan in place (a HOT update), so `plans` leaves more for autovacuum to clear.
- Not done: this was measured on made-up plans, not on a real deployment's. Coverage still reads every reading of the controls it reports on. No import was timed from end to end.

### Fixed — the required register could be walked round by proposing first (AU-175, the rest) (2026-12-23)

- With `REGISTER_REQUIRED` on, a committed booking on a programme with an incomplete register was refused, but the same booking proposed and then committed was not. `POST …/allocations/{a_pid}/commit` and
  `POST …/allocations/{a_pid}/resolve` for a committed placeholder now answer `422 register_incomplete` too. **A deployment that requires the register can see refusals where there were none.**
- With the setting off (the default) nothing is refused, and these two steps now write the audited warning that a committed booking wrote.
- Not done: firm bookings that are there already are not looked at. **So a plan with a firm booking can be moved under a programme whose register is incomplete, and nothing is refused.** When a commit is answered `409` for capacity and sent again with `?confirm=true`, the warning is written twice.

### Fixed — the other smaller faults (AU-178, third part) (2026-12-23)

- **Capacity heatmap.** `partner_delivery_short` was true when one partner had delivered all of theirs and another had not reported yet. It now looks only at what was reported; the new field
  `partner_supply_unreported_fte` is the rest.
- **Earned value no longer counts hammocks.** One was counted as an open task, so percent complete, earned value and the indexes were too low, and change for a plan that has hammocks. A hammock cannot be given a
  percent complete (`422`).
- `POST /api/sprints/{pid}/commit` on a sprint with no tasks is `422`. It answered `committed: 0`, stored nothing and could be called again.
- `POST /api/reactions` answers `created: false` only for a reaction that is there. Any other failure to store it is now an error.
- Ten pages that carry `as_of` had another `ETag` at every read, so `If-None-Match` never gave `304`: a plan's OKR, effort, phase history, flow distribution, financial forecast, value realization, performance and
  control coverage, and the forecast and the control coverage of the portfolio.
- `PROJECT_PORTFOLIO_MANAGEMENT_SCHEDULED_RETENTION_APPLY=on` stayed a dry run. **It now deletes records past their period, as `true`, `yes` and `1` did: a deployment that has `on` there should look at this before
  the upgrade.** A word that is neither on nor off now stops start-up.
- The specification no longer lists changing and deleting a time entry; there are no such routes.
- Not done: earned value snapshots that are stored keep their figures. A sprint that was committed while empty can be committed once it has tasks. The web interface does not show `partner_supply_unreported_fte`.

### Fixed — a stored instant is dated in the deployment's time zone (AU-178, second part) (2026-12-23)

- With a "today" time zone other than UTC, some answers took the UTC date of an instant and compared it with a date in that zone. What was done in the morning in Auckland counted for the day before, and on the first
  of a month for the month before. These now use the deployment's zone: `achieved_on` of a milestone, burndown, schedule health, earned value, gate decisions, the months of deployments, of finished milestones and of
  external asks, the capacity heatmap's first month, the current month of the confidence history and of the portfolio map, the cut-off day of a director pack and the insights that compare with today. **With UTC,
  the default, nothing changes.**
- A pack that a schedule drafts is cut off at the last second of the month in that zone. It was the last second in UTC.
- A test refuses a new `.date_naive()` in the controllers.
- Not done: packs that are already drafted keep their text and cut-off. The audit log's count for each day stays by UTC day. The test does not refuse an instant that is formatted as a month directly. A test with
  another zone covers milestones, burndown, schedule health, gate decisions, the heatmap in a pack and the scheduled cut-off; the other places were changed by reading.

### Fixed — six smaller rules (AU-178, first part) (2026-12-23)

- **`GET /api/plans/{pid}/financials/forecast`: the wire form changes.** Actual cost in dollars and in yen was added to one figure. `excluded_other_currencies` lists it by currency, and
  `excluded_other_currency_minor` is `null` when there is more than one other currency.
- **Work contours change.** A `custom` contour gave whole days to its parts: 50 and 50 over five days put 60% in the first half, and with fewer days than parts some parts were left out. A day that two parts share now
  takes its part of both. `no_weight` can no longer come from having few days.
- A key result cannot be a `decrease` with a target above its start, or an `increase` with one below (`422`). One stored that way counted moving the wrong way as progress; it is now unmeasurable, `wrong_way`,
  so the score of its objective changes.
- Subtasks nest at most ten deep also when the tree is built from the bottom: the task that moves counts with what is under it. A task in a tree that is deeper already can still be edited where it is.
- `POST /api/plans/merge` leaves out the links between the two plans. The survivor kept one to itself and one to the deleted plan.
- `GET …/joint-risk` failed at a delay cost that the route accepts, with many iterations and a long delay. It answers now; a cost that cannot be held is `422`.
- Not done: links that other plans have to the merged plan stay. Links that an earlier merge left are not removed. The Jira, Asana and Microsoft Project imports still judge depth by the file alone. A budget near the
  largest number can still stop the cost simulations. The web interface shows its general text for `wrong_way`.

### Changed — a return with no value in money has no realized total (AU-170, continued) (2026-12-23)

- **The wire form changes**: in `GET /api/plans/{pid}/value-realization`, `transformation_roi.realized_minor` is `null`, no longer `0`, when no value point is money (`absent: unrealized`). Absent evidence is
  `null` with a reason, never zero. `investment_minor` is still given.
- To know about the change to labour costs (AU-159): work with no assignee and no working day to place it on now counts in `unrated_minutes`. Before, it was in no figure.
- Not done: no other client than the web interface was looked at.

### Fixed — the answer for a budget line that is not there (AU-170, continued) (2026-12-23)

- `PUT /api/plans/{pid}/budget-lines/{line}/funding-source` answers `404` for a line that is not there, also when the funding source is wrong, as it did before AU-170.

### Fixed — a milestone sweep of exactly 500 is not `capped` (AU-172, continued) (2026-12-23)

- `POST /api/automations/milestones/sweep` said `capped: true` when exactly 500 milestones were due and none was left out. Now `capped` means that there are more.
- Not done: `POST /api/scheduled-actions/sweep` still says `capped: true` at exactly 500, as before.

### Fixed — the audit row of a plan that follows another framework (AU-174, continued) (2026-12-23)

- When two requests changed which framework a plan follows at the same moment, the second audit row could name the wrong one as the one before, and two removals wrote two rows. Both changes are now made one
  at a time.
- Not done: rows that were written before are not corrected.

### Changed — a tolerance has one live escalation, also when it is raised by hand (AU-174, continued) (2026-12-23)

- `POST /api/plans/{pid}/escalations` for a tolerance (`reason_kind: tolerance`) now answers `409` when the plan has an open or acknowledged escalation of the same `tolerance_dimension`. Before, one raised by
  hand could stand beside one that the tolerance check raised at that moment, or beside an earlier one. **A client that raised a second one on purpose now gets `409`**: take the first up a level, or answer it.
- Not done: a second live escalation that is there already stays. The web interface and the mobile apps show the message of the `409` as they show any other; that was not tried.

### Fixed — a scenario member deleted while the scenario is committed (AU-139, continued) (2026-12-23)

- A plan or a proposal deleted between the evaluation and the commit was committed with the scenario. Now the commit looks at its members again, holds them until it ends, and answers `422` when one is gone.
- Not done: a budget or a risk that changes at that moment is still not seen, as before.

### Fixed — a phase move beside another one of the same programme (AU-134, continued) (2026-12-23)

- The limit on programmes in delivery was asked about the phase a programme had before the move took its row. A programme that was taken out of delivery at that moment could go back to `executing` past a
  full limit. Now the question is asked again for the phase it has.
- Not done: a programme that is paused or made active at that moment is still judged by the status it had.

### Fixed — imports of tasks beside other changes of the plan's tasks (AU-174, continued) (2026-12-23)

- An import from MS Project, Jira or Asana, a new order of the tasks, a what-if commit and a template sync now take the rows of the tasks they change in one order. Before, two of them at the same moment
  could wait for each other, and the database ended one with an error.
- An import reads the tasks it changes, and sets parents, under the lock that a change of a parent takes. A parent in a Jira or Asana file that would put a task under itself, through parents set in the
  plan, is left out and named in `unmapped`; before, the loop was stored. Two imports of one file at the same moment make each task once: before, the second failed.
- A template sync looks at the tasks as they are when it writes, so a task edited at that moment counts as edited.
- The order of all locks is written down once, in `spec/index.md`.
- Not done: loops that an earlier import stored are not looked for or mended. A dry run does not say which parents would be left out. An import still does not check how deep tasks are nested in the plan.

### Fixed — a threshold run beside an override that is just recorded (AU-174, continued) (2026-12-23)

- A threshold run looks for an override under the lock that opens the plan's exception, and a decision takes that lock too. Before, a run could open an exception while an override was being recorded.
- Not done: a run still judges the figures (confidence, forecast, P80 cost) before it takes the lock.

### Fixed — a `precedes` relation made while a due date changes (AU-174, continued) (2026-12-23)

- A new `precedes` relation is checked against the due dates of its two tasks as they are when it is written. Before, a date changed at that moment could leave a pair that the relation does not allow.
- Setting a due date no longer waits for other changes of the schedule, unless the date changes and the task has a `precedes` relation. It reads that task's relations only, not every link.
- Not done: a bulk edit still writes each task in a transaction of its own, so it takes the lock once for each task that has such a relation.

### Fixed — much open work no longer hides what was finished (AU-172, continued) (2026-12-23)

- In a plan with 1,000 or more unfinished tasks no finished one was read: the flow figures said 0 completions and the forecast had no history. Unfinished and finished tasks now have a limit of 1,000 each, and
  are told apart by the category of their state, so a task that was reopened is read as unfinished. **Those figures change.** `board.tasks_read` can now be up to 2,000.
- Not done: the figures themselves still take the first time a task was finished (`done_at`), so a reopened task counts as finished in them, as before. Not measured: the time of an answer over 2,000 tasks.

### Fixed — the commitments list filters first and cuts after (AU-172, continued) (2026-12-23)

- `GET /api/capacity-commitments` now makes every filter before it keeps the 1,000 latest months and sets `truncated`. The other lists that got a flag for AU-172 were read again and already do so.
- Not measured: the time of the list in a deployment with very many programmes.

### Fixed — two writes that left no audit row (AU-159) (2026-12-23)

- Deleting a custom checklist template and rejecting a held import row now write an audit row in the same transaction: when it cannot be written, nothing is changed. The row of a rejection names the import job
  and the line, not what the line held.
- Not done: a held row that is confirmed is on record as the plan it creates, as before, not as a decision of its own. Earlier deletions and rejections get no row.

### Fixed — a scenario no longer counts deleted members (AU-139) (2026-12-23)

- A plan deleted after it was put in a scenario still added its budget, risks and alignment, and the scenario could be committed. Now a deleted plan or proposal adds nothing, is named in
  `evaluation.missing_members`, and is a violation, so the scenario is not feasible and is not committed. The comparison of two scenarios reads the same evaluation. **Figures of such scenarios change.**
- Not done: a scenario's members cannot be edited, so one with a deleted member has to be made again without it. A scenario committed before keeps its status. The web interface shows how many violations
  there are, not their text.

### Fixed — the smaller places where two requests met (AU-174, the rest) (2026-12-23)

- Two requests at once no longer put two tasks under each other, break a `precedes` relation with a due date, or order the tasks under a parent by an old list.
- An assessment that finds an exception just opened, a tolerance set for the first time twice, and a framework edited twice were `409`; now both requests succeed. A closed exception is not filled in, and a
  framework that a plan has just begun to follow is not deleted.
- The four standard controls, a fixed cost from an import, an escalation of a red tolerance and a step of a resumed process are made once. A new feed token always ends the earlier ones.
- Text sent for a canvas item, and a new name for an issue type or an organisation role, no longer put back the box or the place another request changed.
- Not tested with two writers: the fixed cost of an import, and a threshold run beside an assessment. Not done: a parent task set by an import takes no such lock, and two imports that both make a rate table
  for one person: the second is refused by the database, as before.

### Fixed — two decisions at the same moment (AU-134, the rest) (2026-12-23)

- The second of two requests no longer writes over the first, or makes its record twice, when: a sprint note or a control action is converted, an idea is converted or dismissed, a scenario is
  committed or rolled back, a scheduled action is cancelled, an issue is raised from a risk or a task. No vote for an idea is lost.
- Two programmes that start at once do not both take the last place of the limit: the second is refused and queued. An override and the end of the wait are now written in the transaction that moves the
  phase; before, a move that then failed left them behind.
- Not done: the limit is not checked when a paused programme becomes active again, as before. A scenario is checked before it is committed: a budget changed at that moment is not seen.

### Fixed — two imports, or two bookings, at the same moment (AU-174, second part) (2026-12-23)

- Two imports of one file made every plan twice. Now they make plans one at a time, and look for the plan again before they make it. A row with a key then changes the plan the other import made; a row
  without one is held for review.
- Two bookings of one person made firm at the same moment both passed the capacity check. The check now reads the bookings and the availability in the transaction that writes, one person at a time. A
  placeholder given to a person is checked the same way.
- A booking removed or resolved meanwhile is no longer made firm, and is removed once.
- Not done: a keyless row beside another import's plan of a nearly equal name, and a plan made at the same moment by a single `POST /api/plans`. Making a firm booking directly still does not check
  capacity, as before.

### Fixed — a limit no longer hides what a filter would keep (AU-132, and the rest of AU-172) (2026-12-23)

- The stand-up reads its own plan's events; before, 500 events elsewhere hid them. The milestone sweep passes over milestones that fired, so a new one is reached behind 500 old ones.
- `GET /api/exceptions` filters before it cuts, and keeps the longest open. `GET /api/tolerances` and the weekly digest measure only plans that have a tolerance.
- Flow, ageing and forecast figures of a plan with over 1,000 tasks read the unfinished and the last finished, not the oldest. **Those figures change.** `GET /api/capacity-commitments` keeps the
  latest months.
- Each answer says when it was cut (`truncated`, `matching`, `board`, `plans_not_measured`); a cut evidence CSV says it in its file name and in `x-report-truncated`. The issue register's note now
  says that its summary follows the plan and owner filters.
- Not done: the census of every fixed limit that AU-132 asks for. The web interface does not show the new fields. Not verified: the time on a large deployment; `GET /api/exceptions` now reads
  every exception of the status asked for.

### Fixed — a return, an allocation and a cost plan that add up (AU-170, the rest) (2026-12-23)

- `GET /api/plans/{pid}/value-realization`: the return adds only value points in money, and only when they and the budget lines are in one currency. Before, dollars were added to
  pounds, and hours saved to pence. **The answer changes:** `realized_minor` and `investment_minor` are `null` with `mixed_currency`; `currency` and `points_not_money` are new. A
  value point recorded without a currency no longer counts as money, so a return that rested on such points changes.
- A budget line moved to another funding source leaves the old source's allocation, and the answer names it (`left_allocation_pid`). A line left there by an earlier version no longer counts there.
- `GET …/cost-plan` lists assigned work it cannot place (`unplaced_work`), and the what-if and the deployment move count it (`unplaced_minutes_before`, `_after`).
- Not done: the web interface does not show `unplaced_work` or `points_not_money` yet, and its words for `mixed_currency` name only the budget lines. Value points stored without a
  currency are not repaired: nothing says what they were.

### Fixed — the day of an import is not the day the work was finished (AU-171) (2026-12-23)

- **`spi_t` can become null.** AU-171 (below) stops SPI(t) on the day the last task was finished, and took the day a finished task was imported, copied or
  created for that day. No record says when such work was finished, so the answer is now `finish_date_unknown`. The same holds for a task put into a finished
  first state by a move to another plan. A task reopened and finished again has its real day.
- Work finished before the baseline starts gave `no_planned_value_yet` beside a planned value. The reason is now `finished_before_baseline`, a new one.
- A finished task that an automation moved, which leaves no line in the log of moves, is dated by its last change of state.
- Not done: a task imported finished before the log of moves existed looks the same as one finished then, so the day of the import still counts for it.
  Telling them apart needs a record that was never kept.
- Not done: the interface shows the general text for `finished_before_baseline`; only its type knows the new reasons.

### Fixed — one programme too large to simulate does not stop the threshold sweep (AU-171) (2026-12-23)

- `POST /api/threshold-sweep` and the scheduled sweep answered `422`, or failed, for every programme when one had more than 1,000 budget lines and cost risks
  beneath it. AU-171 (below) made that easier to reach, as it reads every level. That threshold is now `not_computed`, with a `reason` and `crossed` null, and
  the others are checked. The job's record says how many were not computed.
- Not done: the P80 of such a programme is not worked out in another way. The interface does not show `not_computed`.

### Fixed — someone away is listed with no working time declared (AU-169) (2026-12-23)

- In `GET /api/capacity/utilization`, a person away on a working day of the window is listed as `no_declared_capacity` when no working time is declared.
  AU-169 (below) had dropped them, as it judged an absence by the minutes it takes off.

### Fixed — the room before a join leaves out days nobody can use (AU-167) (2026-12-23)

- **`room_before_join_days`, `would_push_chain` and `push_days` change** where the last feeding task's person is part-time or away. The room counted days that person does
  not work, so a two-day buffer could seem to fit between a Wednesday and a Monday that a Monday-to-Wednesday person cannot fill. It is now the days the task can slip.
- Not done: the size of a buffer is still in the plan's business days, not the person's.

### Fixed — a pin is judged by where the work lands (AU-127) (2026-12-23)

- **`hard_conflict` changes** for a must-start-on or must-finish-on task whose assignee has a calendar of their own. A pin on a day they do not work was compared by
  the day it names, not the day the work lands, and could be flagged when every limit was kept. Dates and floats do not change.

### Changed — a date is found without a search (AU-127) (2026-12-23)

- A calendar now works out a date from a business day, where it searched for it. Dates do not change: a test holds both directions to a walk over every day,
  on 60 random calendars.
- One critical-path run over 1,000 tasks (`own_calendars` in `calculation_bench`, one machine): 21.6 ms to 0.94 ms with a personal calendar on every task, 4.2 ms
  to 0.61 ms on the plan's calendar. This more than wins back what AU-127 cost. Not measured: a whole risk simulation.

### Fixed — earned value after the finish, and in large trees (AU-171) (2026-12-23)

- **SPI(t) changes for finished plans.** `actual_days` and `spi_t` stop on the day the last of the work was finished. Before, a plan finished on time fell
  from 1.00 every day afterwards and was shown as behind. A task reopened and finished again counts from its last finish.
- Work complete only by a person's percent has no known finish: `spi_t` is null with the new reason `finish_date_unknown`.
- **Roll-up totals change for deep trees.** `earned-value/rollup`, `portfolio-earned-value`, the director pack and the P80 threshold sweep now read every
  level; they stopped ten levels down and did not say so.
- The limit of 500 plans stays for the roll-ups, but `truncated` and `plans_not_counted` now say what is past it, and the pack's text does. The limit is taken
  after the plans you cannot read are left out. The P80 sweep has no limit.
- Not done: issued packs keep their figures. The interface shows the new reason as "not available", and does not show `truncated`. Not verified: the time a
  roll-up of 500 plans with baselines takes.

### Fixed — capacity figures (AU-169) (2026-12-23)

- **Utilization changes.** An absence takes off only its working days inside the window, each once. Before, leave booked for next month, weekends and leave
  recorded twice all came off, and someone at work could show no capacity.
- The window is `window_days` days ending today, for effort too: it was one day longer at the start, and time dated in the future counted.
- A corrected working day (`POST /api/working-time`) replaces the one before it. Before, the organization's became a second row and either was read. No
  migration: where two are left, the later is read, and the next correction retires both.
- A plan's own working day is read for its planned hours, and for utilization with `plan_pid`. **API:** a `scope_ref` other than `plan:<pid>` is now `422`,
  and a plan the caller cannot read `404`.
- Not done: utilization across plans uses the organization's working day even where a plan has its own, and nobody's own calendar is read. The interface still says that a plan's working day cannot be replaced.

### Fixed — the critical chain in four cases (AU-167) (2026-12-23)

- **Chains and buffers change.** A part-time person's days off no longer break a chain in two. A milestone on the chain no longer refuses every buffer.
- `room_before_join_days`, `would_push_chain` and `push_days` count the joining link's lag and kind.
- The declared buffer's rule and its fever chart count baselined work with negative float; the point of a programme that has such work moves at once.
- A frozen buffer plan keeps the chain it was frozen with: freeze a new one to use these rules. Not done: links other than finish-to-start are still not
  followed as chain links.

### Fixed — the critical path keeps to the days the assignee works (AU-127) (2026-12-23)

- **Floats, dates and critical flags change** for tasks whose assignee has a calendar of their own (part-time, holidays, absences) and for the tasks linked to
  them; so do schedule health, leveling, the risk simulation and buffers, which read them. With one calendar nothing changes.
- Every limit on a start or a finish (all six constraints, the deadline, all four links, both passes) is placed on the assignee's days. Must-start-on no
  longer shows false negative float; finish-no-earlier-than and links into a finish no longer place work too late.
- Free float is now a slip of the start, as total float is. A chain of critical tasks runs across the assignee's days off.
- A baseline taken before shows the new dates as a change. Not verified: the time a simulation takes on a large plan with many own calendars.

### Fixed — a late director pack is kept whatever the last attempt said (AU-138) (2026-12-23)

- A scheduled pack finished after its claim ran out was kept only when the last attempt had stopped without a word. When that attempt had failed with an error of its own, the
  pack was thrown away and the month had none. Whether the month was given up on is now read from the schedule's `last_run_on`, not from the words of `last_result`.
- A pack whose schedule a person changed while it was drafted is still not kept, as before.

### Fixed — a message sent late is recorded as sent (AU-133) (2026-12-23)

- A sender of a notification or an email that succeeded after its claim ran out recorded nothing. When the next sender had failed, the message went out again, or stayed `failed`
  though it had arrived. A success is now recorded also then, unless the delivery is `sent` already or was skipped because the person removed the destination. A late failure still
  changes nothing.
- Not done: when the next sender is sending at that moment, the message arrives twice. It is sent at least once, not exactly once.

### Fixed — a worked day inside other days off of an MS Project file is listed (AU-151) (2026-12-23)

- A worked day (`DayWorking` 1) was listed in the report only when the week has that weekday off. One inside another exception's days off (a worked Wednesday in a week off) was left
  out without a word. It is now listed; it stays off, as before.
- The same period off in the newer form of an exception and worked in the older one is listed too.
- Not done: worked days off are still not supported. Not verified: a file saved by MS Project itself.

### Fixed — filling the search index ends while plans are being created (AU-137) (2026-12-23)

- A fill read page after page until one was empty, so it did not end while plans kept being created. It now ends at the last plan that was there when it began. A plan created
  later is indexed as it is saved; if that fails, the index is not marked complete, as before.
- Not verified: a fill under a real import. The test creates a plan after each page.

### Fixed — a search index in a directory that cannot be written is filled later (AU-137) (2026-12-23)

- When a write to the index failed because its directory could not be written, the file `complete` could not be removed either. It stayed, no later write tried again, and the
  plan was not found after a restart. The removal is now tried again at every later write and at a clean stop. The log says one thing: that the next start fills the index, or
  that the file could not be removed.
- Not done: when the directory cannot be written until the process ends, or the process is killed before the next write, a person must remove the file. The runbook says so.

### Fixed — a recurring holiday, a lag in percent and a worked day off in an MS Project file (AU-151) (2026-12-23)

- A calendar exception that recurs was read as every day of its period, so New Year's Day from 2027 to 2036 took off a whole year and more. Its days are read by Microsoft's schema:
  daily, weekly, monthly, yearly, and by a count of days or weekdays. One whose days the file does not settle takes no day off and is listed in the report.
- A lag in percent was read as tenths of a minute, and the report gave a wrong reason. Microsoft's page does not say how it is written: the link has no lag, and the report says why.
- A day off that is worked (a Saturday, for example) is listed in the report. It was left out without a word.
- An exception that the file holds twice, in the newer and the older form, is read once, by its type.
- Not done: a worked day off is not supported, nor are other working hours. Not verified: a file saved by MS Project itself; the tests follow the examples of Microsoft's schema.

### Documentation — what the search index of a replica holds (AU-137) (2026-12-23)

- The deployment guide, the runbook and the spec said, or let one think, that each replica's index holds every plan. A replica indexes only what is saved through itself, until
  its index is filled again. The service is designed for one instance.
- Not done: an index that follows the other replicas.

### Fixed — a rebuild of the search index leaves the service free, and misses no plan (AU-137) (2026-12-23)

- Each plan was committed to the index by itself, on a thread that also answers requests. A page of plans is now one commit, on a thread of its own: 3,001 plans took 2.8 s in
  a debug build, no request thread was held for more than 10 ms, and a plan saved meanwhile waited at most 0.6 s.
- A plan deleted during a rebuild moved another past the reader, and the index was marked complete without it. Plans are read by id.
- A write to the index that fails removes the file `complete`, so the next start fills the index. A fill also takes deleted plans out.
- Not done: a process that stops between saving a plan and writing it to the index leaves the index marked complete without that change. The runbook says what to do after a
  crash.

### Fixed — the auditor findings stay quick for a caller with many hidden plans (AU-135) (2026-12-23)

- The count of rows with no actor searched every snapshot in the database for every plan hidden from the caller: 17 to 31 s for 80,000 rows and 300 hidden plans. The
  snapshots are read a page at a time and searched once each: 1.1 to 1.3 s (a debug build). A caller from whom nothing is hidden is counted in the database, as before.
- The audit rows of a plan and the recent events use the same quicker search. The rule is the same; a unit test compares it with the old one.
- Not done: the work still grows with the number of rows that have no actor.

### Changed — a claim on a notification or on scheduled work goes by the database's clock (AU-133, AU-138) (2026-12-23)

- The end of a claim, the next attempt and whether one is due were read from the clock of the host that asked, so a host whose clock was more than 5 minutes ahead took
  over what another was still sending. All are the database's `now()`.
- Not done: the interval of a scheduled job (`scheduled_job_runs`) and the due date of a scheduled action still go by the host's clock.

### Documentation — the locks of migrations 134 and 135 (AU-135, AU-138) (2026-12-23)

- `operations/upgrade-and-migration.md` names the locks of migration `20261223000134`, up and down, and of rolling `20261223000135` back, as read from `pg_locks` on
  PostgreSQL 19. Not verified: how long they wait on a busy service.

### Fixed — nobody gets the weekly digest twice (AU-138) (2026-12-23)

- A digest that failed on a Sunday and was tried again after midnight counted as the new week's, so people who had it got a second one. A run that is tried again keeps
  the week of its first run; `scheduled_job_runs` has a column for it, `first_started_at` (migration `20261223000134`).
- The scheduler and a cron task at one moment could both send it. Whether a person has it is now decided, and the digest written, under one lock for that person.
- The week begins at midnight of the deployment's time zone; it was midnight UTC.
- **Changed:** when all runs of an interval have failed, the next interval counts from the first of them and has its own five runs.
- Known: a digest that was tried again and written after midnight on Sunday counts as the one of the new week too, as each person gets one for each Monday-to-Sunday week. That
  person can miss the next one.
- Not done: the `exceptions_digest` task run again by hand or by cron on Monday sends the new week's digest, as it does not know the run it repeats.

### Fixed — a director pack finished after its claim ran out is kept (AU-138) (2026-12-23)

- The last attempt at a scheduled pack, still at work when its claim of 5 minutes ran out, was given up on by the next sweep, and the finished pack was thrown away: the
  month had none. The pack is now kept, unless the month has one by then.
- A status reminder, a scheduled pack or a scheduled action that fails after its claim ran out no longer shortens the claim of the process that took over.
- A scheduled pack that fails is written to the log, not only to the schedule's last result.
- Verified on PostgreSQL 19 with drafts held at a lock. Not done: a reminder or a scheduled action that a stopped process takes up again after it was given up on is not sent.

### Fixed — a sender that lost its claim changes nothing, and a stopped one has used an attempt (AU-133) (2026-12-23)

- A sender of a notification or an email that took longer than its claim of 5 minutes wrote its result over the one of the sender that took over, so a message already sent
  could go out again. It now records a result only while the claim is its own; the number of the attempt marks it.
- The attempt on a sink's delivery is counted when it is claimed. One whose sender stopped each time was tried for ever; it is now given up on after five.
- An email left by a stopped sender is closed when its delivery is given up on, or skipped because the person removed the destination. It stayed `queued`.
- Verified on PostgreSQL 19 with claims moved into the past and senders stopped in the send. Not done: emails left `queued` in this way before are not closed.

### Fixed — very large numbers in an imported file answer `422` (AU-152) (2026-12-23)

- A Microsoft Project duration, lag or `MinutesPerDay`, or ledger amounts, too large to compute with made the code panic (`500`). They now answer `422`, which names the task
  and the element, or the cost code. **Changed:** a `MinutesPerDay` above 1440 is refused, and a lag that does not fit is no longer read as none.
- Not done: other totals of stored amounts were not looked at.

### Fixed — elapsed time in a Microsoft Project file is not read as working time (AU-151) (2026-12-23)

- Three elapsed days (72 hours) became nine business days, and the report did not say so. The import now reads `DurationFormat` by Microsoft's table and takes the working
  days the duration covers in the file's calendar. An elapsed lag becomes the same share of a week. Both are listed in the report, in English as the others are.
- A calendar exception longer than 367 days is still cut there, and is now listed.
- **Changed:** a file imported before gives other durations when it is imported again. Tasks already imported keep theirs until then.
- Not verified: a file saved by Microsoft Project itself. Microsoft's page for `LagFormat` has no table of codes; the one for durations is used.

### Changed — the audit trail has indexes, and the auditor findings are counted in the database (AU-135) (2026-12-23)

- Migration `20261223000135` adds `audit_logs_by_entity` and `audit_logs_by_action`. Writes wait while it builds them; `operations/upgrade-and-migration.md` says for how
  long and how to build them first. On 1.5 million rows one record's history took 0.2 ms, not 52 ms.
- `GET /api/auditor/findings` no longer reads every audit row with its snapshot into memory. Its answer is the same.
- Not done: the evidence pack still walks the older rows to reach its window (0.4 s on that table), and the count of rows with no actor still reads the table. Not
  verified: a real estate's table.

### Fixed — an interrupted rebuild of the search index is finished (AU-137) (2026-12-23)

- The index directory holds a file `complete` once every plan is in the index; a start without it fills the index, while it serves. A plan changed during a
  rebuild keeps its new text. **Changed:** the first start of this version fills an existing index once.
- The runbook says that `task search_reindex` needs the service stopped, and how to rebuild without it.
- Not done: a rebuild by an administrator over the API.

### Fixed — scheduled work is tried again when it fails (AU-138) (2026-12-23)

- Status reminders, scheduled director packs, the weekly digest and scheduled actions are marked done in the transaction that does them. One that fails is
  tried again after 1, 5, 25 and 125 minutes, five attempts in all; then it is closed and says why.
- **Changed:** any scheduled job that fails runs again within its interval, by the same rule. `POST /api/status-updates/remind` and
  `POST /api/director-pack-schedules/sweep` also answer `failed`; the `exceptions_digest` and `director_pack_schedule` tasks exit with an error when something failed.
- A pack the schedule drafted carries its origin from the start, and the database refuses to issue it without a review. Migration `20261223000134` adds the table
  `work_attempts` and that check, and marks scheduled drafts whose origin was missing.
- Verified on PostgreSQL 19 with a write refused at each step. Not done: report schedules and automation rules on milestones, which record a failure and do not try it
  again. Not verified: a process killed in the middle (its claim is set by hand in the tests).

### Fixed — a notification is sent once by two senders (AU-133) (2026-12-23)

- Sink deliveries and emails are claimed one at a time, just before each is sent, for longer than a send may take (30 seconds for a webhook, 120 for an email).
  An email whose sender stopped is tried again, at most five attempts in all. **Changed:** an email being sent is listed as `queued`.
- Verified on PostgreSQL 19 with two senders, a slow target and a clock moved on. Not verified: a real mail server. A send whose result could not be
  recorded is sent again.

### Fixed — the rate limits are checked under their real names (AU-186) (2026-12-23)

- `RATE_LIMIT_…` in place of names nothing reads; a test holds the list to `rate_limit.rs`. **Changed:** a value out of range now stops the start; it was
  ignored before.

### Fixed — two attachments wrongly refused (AU-176) (2026-12-23)

- `[Content_Types].xml` may be anywhere in an Office file; a text may start with `MZ` unless it holds a NUL.
- Not done: the ZIP directory itself is not read.

### Fixed — what is in use, and what no longer is (AU-175) (2026-12-23)

- `DELETE /api/workflows/{pid}` checks the tasks that follow the deployment's default, for the default in force; two withdrawals are one after the other.
- `PUT …/change-requests/{cr}/links` takes an issue over from a rejected or withdrawn request, and names it in the audit entry (`taken_over`). The request and
  its issues are locked while it is checked.
- Framework counts and `409` go by live plans. Not done: a task moved into the state at the same moment; the guard for registers.

### Fixed — a decision is made once (AU-174, first part) (2026-12-23)

- A threshold decision closes its exception only while it is open, and a programme's status is read under the lock that writes it; the second is `409`.
- Not done: bulk imports, bookings and the smaller places.

### Fixed — one check for loops in the schedule (AU-173, AU-134 in part) (2026-12-23)

- `cpm::hold_schedule_links` reads dependencies and `precedes` relations under one lock, taken after a request's other writes; every writer of either uses it.
  A way through a deleted task or plan is no loop. A what-if that removes a dependency still sees a relation between the same tasks.
- An import whose link a `precedes` relation already makes counts it as present. A plain request waits while another adds a link.
- Not verified: the Microsoft Project imports under the lock (by reading). Not done: loops already stored; the other checks of AU-134.

### Fixed — the ranked queue scores every plan (AU-172, first part) (2026-12-23)

- `limit` (at most 500) cuts the ranked answer, not the plans scored; equal scores keep one order, the oldest plan first.
- Not verified: the time with many thousands of plans. Not done: the time analysis, tolerance and capacity lists.

### Fixed — a ledger row is matched by budget line (AU-170, first part) (2026-12-23)

- Codes mapped to one line are summed before the comparison, and the row names them all. Not done: `value.rs`, `funding.rs` and `cost_rates.rs`.

### Fixed — finished work goes by the category of its state (AU-168) (2026-12-23)

- `workflow::work_category` is the one rule for the views that count work; a state the workflow does not declare keeps its built-in meaning. Moves are
  still checked against the workflow alone. Work not begun in a state other than `todo` no longer counts as in progress in the cumulative flow.
- Not done: an automation rule accepts only built-in state names; rework in the flow figures goes by the built-in order.

### Fixed — spending without a benefit in money gives no ROI evidence (AU-165) (2026-12-22)

- The Smart Score's `roi` needs a benefit in money with an amount recorded (or marked realized or missed), money spent, and one currency; otherwise it is
  named in `missing`. Scores and ranks of such plans rise.

### Fixed — a RACI role both people hold no longer stops a handover (AU-164) (2026-12-22)

- The row is removed instead of moved (`raci_already_held` in the audit trail); the preview marks it `already_held`, and the `handover_etag` covers it.
- The new person being given the role between the check and the write is `409 stale_preview` (by reading; no test).
- `PUT …/tasks/{t_pid}/raci` takes the plan's handover lock and reads its "before" in the same transaction; the audit rows of a handover name the RACI task. Not done: the page does not show `already_held`.

### Fixed — an unscheduled task comes with its stored schedule (AU-162) (2026-12-22)

- Each entry of `unscheduled` in `GET /api/plans/{pid}/cpm` has `external`, `planned_start`, the three durations, `constraint`, `constraint_date` and `deadline`.
- Not done here: the page that erased them is changed in its own commit.

### Fixed — board trends are the latest snapshots (AU-130) (2026-12-22)

- `GET /api/board/trends` keeps the latest `limit` snapshots, oldest first, and answers `truncated`. Not done: the page does not show `truncated`.

### Fixed — benefit amounts recorded at the same moment add up (AU-129) (2026-12-22)

- `POST …/benefits/{b_pid}/realize` reads the benefit `FOR UPDATE` in the transaction that writes it.
- Verified on PostgreSQL 19 with a test that holds the row while the request runs; it lost 100 of 105 before. Not done: totals already wrong are not repaired;
  the audit trail holds each amount.

### Fixed — a milestone asks for nobody's time in leveling (AU-166) (2026-12-22)

- A task of zero days adds no load, so it causes no over-allocation and no move. Not verified: the page was not opened.

### Fixed — the simulation leaves out a task with no duration (AU-126) (2026-12-22)

- `schedule_risk` (and the joint risk run, which uses it) keeps a task with no duration unscheduled in every trial, as the critical path does.
- A risk on a task that has no dates is skipped as `task_not_scheduled` in both runs, and such a task's `sensitivity` is `null`.
- Not done: figures already copied elsewhere are not recalculated; a plan with such tasks can show another finish than before.

### Fixed — one project that exceeds the drum does not stop the others (AU-125) (2026-12-22)

- `drum::stagger` compares the load with the drum's capacity on the days of the project being placed, not on every day.
- Not verified: the drum page was not opened.

### Security — `rusty_paseto` 0.10.2 (AU-161, 2026-12-22)

- Raised from 0.10.1 in `Cargo.lock` and `fuzz/Cargo.lock` for RUSTSEC-2026-0714 (the claim parser, which the service does not use).
- Verified: `cargo deny check advisories` and the token tests. Not done: `v0.3.1` still holds 0.10.1.

### Fixed — the chaos test leaves your test database alone (AU-187, 2026-12-23)

- `scripts/chaos-test.sh` used the Compose project and the container name of `compose.test.yaml`, so it could take down, with its data, a test
  database a developer had started. It now has names of its own; `compose.test.yaml` takes the container's name from `TEST_DB_CONTAINER`.
- Test: `scripts/test-chaos-isolation.sh`, with stand-ins for the runtime. Not done: a whole chaos run after the change.

### Security — the Keycloak container tests run 26.8.3 (2026-12-20)

- `keycloak_container` and `keycloak_entra_broker` start Keycloak 26.8.3, from 26.0. 26.8.3 fixes CVE-2026-127227, CVE-2026-114461, CVE-2026-133434, CVE-2026-112206 and CVE-2026-18967; CVE-2026-18963 was fixed in 26.7.2.
- The broker test mounts its realm as `mxi-entra-realm.json`: Keycloak now refuses a `*-realm.json` import file not named after its realm.
- Verified: both tests pass under Podman. Not done: upgrading an existing Keycloak database was not tried.

## [0.3.1] - 2026-12-20

### Added — signature and MAC agility verified (PQC-10, 2026-12-20)

- Documented and pinned with tests that integrity MACs / webhook signatures (`d1.<key_id>:<hex>` + retired key rotation),
  PASETO tokens (`v4.public.`), OIDC/Keycloak JWTs (`alg` allowlist + `kid`), and pagination cursors (versioned HMAC)
  refuse unknown versions, schemes, algorithms (`alg: "none"`), or keys rather than falling back (`spec/post-quantum-cryptography/inventory.md`,
  service spec `PQC-10`). Pagination cursors hold a single active key by design (ephemeral pagination tokens).
- Adopted published `project-portfolio-management-matcher` `0.3.0`, removing residual transitive `mimalloc` `0.1.52` from
  both service lockfiles, and updated Cargo dependencies (`rustls 0.23.49`, `serde* 1.0.230`, `tokio 1.54.2`,
  `axum-test 21.1.0`, `tonic 0.14.11`, `tracing-core 0.1.37`, `jiff* 1.1.1`, `roxmltree 0.21.3`).
- Not done / not verified: no post-quantum signature algorithm (ML-DSA) exists yet in PASETO or upstream token crates (`PQC-14`).

### Added — an export of the whole deployment (SA-10, 2026-12-19)

- `task deployment_export dir:<new directory>`: every table as JSON Lines (exact) and CSV (formulas defused), every stored file, `manifest.json`, and `SHA256SUMS` written last.
  `notification_sinks.destination`, `webhook_deliveries.url` and `.error`, `sink_deliveries.last_error` and `axa_idempotency.body` are withheld, as they hold credentials or may. Every file is its owner's alone.
  One read-only transaction gives one moment. The act is audited first (`deployment_exported`). A missing or damaged stored file is named and the task fails after writing the rest.
- Not done: no import of it, no encryption, no limit on its size.

### Changed — keys in Redis carry the deployment's name (SA-21, 2026-12-19)

- Every key is `ppm:<DEPLOYMENT_ID>:…` (`ppm::…` in development without a name), so two deployments given one Redis read nothing of each other.
  Before, both wrote one `ppm:epoch` and shared cached answers for a plan whose id and reader were the same. Old keys expire by themselves.
- Not done: CI does not run the test that uses a real Redis (`cache::tests::two_deployments_on_one_redis_do_not_read_each_other`); it was run by hand.

### Added — an audit feed for a SIEM (SA-8, 2026-12-19)

- `GET /api/auditor/feed?after=&limit=`: every audit row after an id, oldest first, at most 1,000 a page, with `next_after` to keep. It needs
  `access=admin` or the new attribute `audit=feed` (area `audit_feed`), which a `scope=readonly` token may hold; `svc=true` alone does not open it.
- A page ends before an id that an open transaction may still fill, and says `waiting`, so a row that commits late is not passed over. `409`
  `feed_position_unknown` for an id that no row has yet, as after a restore.
- Rows about rates and costs are withheld as in the trail. A read is audited as `oversight_audit_feed_read`, unless its page holds only such rows.
- The audit row of a redelivered webhook holds the target's `host`, no longer its whole `url`, which some chat services treat as a secret. Rows
  written before keep it.
- Not done: tried with a real SIEM; push, syslog or CEF; the example collector in `operations/audit-feed.md` was run by hand against the service,
  not in CI. A database that makes prepared transactions of its own on `audit_logs` is outside the ordering promise.

### Changed — axa 0.26.1, with axa-test 0.17.1 and authentication-verifier 0.10.0 (AU-119, 2026-12-19)

- Migration `20261219000133` replaces the outbox's functions `axa_outbox_owe` and `axa_outbox_follow` with those of
  `axa-transactional-outbox` 0.5.2; it rewrites no table. They run with their owner's rights, and `PUBLIC` may no longer execute them, after
  `scripts/restore.sh` too. The job
  queue adds `axa_schedule.ended_at` itself.
- An access policy's `mask:<group>` obligation gives the masked view of a plan and of the regulator's extract, as `mask` does. It was ignored.
- A relay opens one database connection more. The `413` for a compressed body that is too large has the problem document as its body.
- `ring`'s TLS provider is no longer linked (connections already used `aws-lc-rs`); `ring` is still linked for token signatures.

### Fixed — rates and costs are answered to finance access only (SA-5, 2026-12-19)

- `POST /api/plans/{pid}/deployment-moves`, `…/{mpid}/decision` and the `GET` gave the knock-on labour cost to any reader of the plan. Without
  `access=admin` or `finance=cost_rates`, `knock_on_cost` is now `{"available": false, "reason": "no_finance_access"}`, `knock_on_labour` is
  empty and the new `cost_available` is false.
- `GET /api/portfolio-earned-value` with `ac=labour` or `ac=both` is `403` for such a caller, as `GET /api/plans/{pid}/earned-value` was.
- `GET /api/plans/audit/recent` and `…/{pid}/audit` leave out the rows of rate tables, rates, task costs and recorded labour for such a caller; `GET
  /api/auditor/trail` and `…/evidence-pack` keep them with the `snapshot` withheld and no `hash`, `hash_sha3` or `mac`.
- A `person:`, `worker:` or `organization:` reference is refused (`422`) unless its UUID has its hyphens, in every field that asks for a UUID. One stored
  otherwise stays, an erasure does not find it, and an update that sends it back is `422` (KPIs, draft proposals, RACI, tasks, components,
  canvas items); a handover takes any `person:` or `worker:` reference as `from_person`. Other fields, such as a time entry's `actor_ref`, take other forms as before.

### Changed — a lead is a reference, and an erasure can be repeated (AU-121, AU-123, 2026-12-19)

- `lead_ref` of a plan must be `person:<id>` or `worker:<id>`, the id a UUID, as for a component: anything else is `422` on create and on an edit that changes it, and the error of an
  import's row. One stored before stays until it is changed.
- `…/pseudonymise` and `…/erase` no longer answer `409` when an earlier erasure left the pseudonym in a table that allows one row for each person, or no overlapping ranges for one (availability).
  Such a row gets a random reference of its own.

### Fixed — the audit trail and the stand-up keep to visible plans (2026-12-19)

- `GET /api/plans/audit/recent` and `…/{pid}/audit` leave out a row whose snapshot names a task of a plan the caller may not see, and
  `risks_raised_estate_wide` of `GET /api/plans/{pid}/standup` does not count risks of such plans.

### Changed — fewer statements for linked milestones, and an index (AU-118, 2026-12-19)

- Migration `20261219000132_dependency_successor_index` adds `plan_dependencies_successor`. It holds writes to `plan_dependencies` while it is built.

### Fixed — an erasure and an export reach a person named inside a document (AU-120, 2026-12-19)

- `GET /api/admin/subjects/{subject}`, `…/pseudonymise` and `…/erase` cover the `lead_ref` of a plan, deleted plans included, and the JSON columns
  of `subjects::DOCUMENTS`. An export gives each place as `{id, at, in}`: the row, the path and what is around it. A preview counts the same
  rows. A test fails for a JSON column that is neither searched nor left out for a reason. Repeat earlier erasures after the upgrade.

### Added — a hidden relation can be removed (AU-115, 2026-12-19)

- `GET /api/plans/{pid}/tasks/{t_pid}/relations` gives the number of hidden relations, `hidden`, and lists those that stop a delete of the plan in
  `hidden_relations` (`pid`, `kind`, `direction`), for a caller who may edit the plan. The audit row of a removed relation has its kind and both tasks.

### Fixed — an erasure reaches every append-only record (AU-117, 2026-12-19)

- Migration `20261219000131_erasure_reaches_history`: the guards of `escalation_events`, `framework_versions`, `process_versions` and
  `process_execution_logs` let an erasure replace the reference to the person, and nothing else. They refused it, so
  `POST /api/admin/subjects/{subject}/pseudonymise` and `…/erase` answered `409` for anyone named there.

### Added — an escalation can name a risk (OF-3b, 2026-12-19)

- `POST /api/plans/{pid}/escalations` takes `risk_pid`, a risk of the same plan (else `422`). `GET …/escalations/{epid}` gives
  `risk` on each `raised` and `level_raised` event: the risk as it stood then. Migration `20261219000130_escalation_risk` adds two columns;
  escalations raised before name no risk.

### Added — a plan edit can be refused when the plan changed since it was read (RE-43, 2026-12-18)

- `GET /api/plans/{pid}` answers an `ETag`, and `PUT /api/plans/{pid}` takes it as `If-Match`: a plan edited or moved since is a
  `412` and nothing is written. Without the header the later save still replaces the earlier one, so a client that does not send it must.
- Not covered: the tag does not come with `?include=`, and deleting or merging a plan takes no `If-Match`. Not tested: a masked reader's
  tag, nor two saves at the same moment (they are compared under the plan's row lock).

### Changed — the attachment search's count of unindexed files is bounded (AG-2, 2026-12-18)

- `GET /api/attachments/search` checked access once for every unindexed file in the deployment. It now checks once per record, for the
  200 records with the newest such files. The new `unindexed_truncated` is true when there were more; `unindexed_attachments` is then
  "at least". Files the caller may not read can fill the 200, so a cut count can miss readable ones.

### Changed — webhook deliveries are bounded, and waited for at shutdown (AG-6, 2026-12-18)

- Every event made one waiting task per webhook target, without limit, and stopping the service dropped them all unrecorded. At most
  1,024 deliveries now wait or are sent at once (64 sending, as before). One more is not sent: it is counted in the new
  `webhook_deliveries_refused_total` and kept in the delivery log as `failed` with `0` attempts, so it can be redelivered.
- Shutdown waits up to 10 seconds for the deliveries in hand, then gives up the rest, logs how many and tries to record each as `failed`.
  **Stopping can take up to 12 seconds longer:** allow for it in `terminationGracePeriodSeconds` or `stop_grace_period`.
- Not built: an alert on the new count; sending a refused or given-up delivery again by itself. Not tested: stopping the real process
  with deliveries in hand (the test calls the same drain directly), nor a database too busy to record a refusal.

### Added — one file of merge cases for both sides (RE-34, 2026-12-18)

- `tests/fixtures/merge-cases.json` says who wins when two people change a field. The change set's unit test and the web interface's
  tests read it, so a rule changed on one side only fails a test. No behaviour of the service changed.

### Changed — opening a plan says when that publishes its roadmap (RE-42, 2026-12-18)

- **Breaking for API clients, in one case:** `PUT /api/plans/{pid}/access` and `PUT /api/plans/{pid}/handling-mark` answer
  `409 roadmap_becomes_public`, and write nothing, when the change would put the plan's published roadmap on the public reader. Send
  `confirm_roadmap_public: true` to agree. The audit row says `roadmap_made_public` (FR-16e24).
- Not covered: a changed handling-mark scheme, or turning the reader on. Not tested: two such writes at the same moment.

### Fixed — a checklist's items do not change once it is closed (AG-3, 2026-12-18)

- `PUT /api/onboarding/cases/{pid}/items/{item}` read the checklist as open before its transaction, so an edit could land after the
  checklist closed. It now locks the checklist and then the item: the edit is whole before the close, or a `409`. Two edits
  of one item take turns, and each audit row's `from` is what the edit replaced. Erasing a person still clears them from closed
  checklists, as it should. The race test failed on the old code at its first case (the audit row); its second case, completing
  while an item is reopened, covers the close, which was right already.

### Fixed — two creates at once do not pass a person's cap (AG-5, 2026-12-18)

- `POST /api/me/notification-sinks` (at most 10 for a person) and `POST /api/reports/{pid}/schedule` (at most 20) counted before their
  transaction, so two at once could both find the last place. They now count and insert under a lock on the person; the
  second gets the `422` it always did. A person already over a cap keeps what they have.
  The race test failed on the old code for sinks, where it stops; for schedules it was run on the new code only.

### Fixed — a control reading is kept as recorded by the database (AG-4, 2026-12-18)

- Migration `20261218000129_control_readings_guard`: `control_readings` takes no delete, and no update but its acceptance, once. Only the code
  kept this before.
- **Changed for API clients:** accepting a reading that is already accepted (`POST /api/readings/{pid}/actions`, kind `accept`) is a
  `409`. It replaced the first acceptance's time and reason; only the action and its audit row remained of the first.

### Changed — a published roadmap takes no direct write (RE-36, 2026-12-18)

- **Breaking for API clients:** while a public product roadmap is published, `PUT …/roadmap`, the item routes and the
  translation routes answer `409 roadmap_published` and write nothing (FR-16e24). Change it through `…/roadmap/publish`.
  `published: false` and `…/reviewed` stay direct. Before, such a write reached the public reader at its next read. The
  database test failed on the old code first.
- **Not done:** the service cannot tell whether the person was asked before a client publishes; that is the client's part.
  A category's or an organization's change, and opening a private plan whose roadmap is already published, still reach the
  reader with no publish (RE-42).

### Added — removals, orders, translations and the address in a roadmap's change set (RE-37, service half, 2026-12-18)

- `POST …/roadmap/publish` and its preview take `removed`, `order` and `translations`, and `slug` among the roadmap's fields
  (FR-16e24). Pure rules `order_outcome` and `orders_are_whole` in the domain crate. Unit tests and two request tests,
  one of them with a colleague's move between base and publish.
- A translation in the set carries the text it was made from; one made from a text the record no longer has is kept as
  needing review. A slug another roadmap has or had is a conflict marked `taken`. An item to be moved that a colleague
  has moved or removed is a conflict naming it. (The last two, and an outdated translation stored as current, were found
  by a reviewer before the commit.)
- **Not done:** the direct translation routes take no source text, so a translation saved there counts as made from the present text. A
  slug taken in the moment between the check and the write is a `409` without the list of conflicts.

## [0.3.0] - 2026-12-17

### Changed — jemalloc replaces mimalloc, with its figures in `/metrics.prom` (2026-12-10)

- `src/bin/main.rs`: the global allocator is `tikv_jemallocator::Jemalloc` on every target but MSVC (it was `mimalloc` on
  MUSL only, so the glibc image used glibc's allocator). `src/allocator.rs` reads jemalloc's allocated and resident bytes
  through `tikv-jemalloc-ctl`; `Metrics::render` publishes them as `ppm_allocator_allocated_bytes` and
  `ppm_allocator_resident_bytes`. Spec §7 "Allocator". **Not measured:** memory use or latency against the old allocator;
  the image was not built.

### Added — TLS to the Fluvio broker (PQC-12, 2026-12-10)

- `src/relay.rs`: `PROJECT_PORTFOLIO_MANAGEMENT_FLUVIO_TLS` (`verified` with the domain, CA, client certificate and key
  file settings; `anonymous`; `off`) and `…_FLUVIO_ALLOW_PLAINTEXT`. Outside development, test and `container-dev` the
  relay refuses to start against a plaintext broker unless allowed. **Behaviour change** for a deployment that relays to
  Fluvio in plaintext: set one of the two. **Not verified:** no handshake with a Fluvio broker was run.

### Fixed — Plan, goal, and bulk-reparenting locking, merge UUID check, and OpenAPI `409` (2026-12-07)

- `src/controllers/bulk.rs`: `update_row`'s reparenting branch now locks `plans` `FOR UPDATE` (`deleted_at IS NULL`) and
  re-applies `restore_masked` and `phase_to_keep` against the locked row in both branches so integrity digests stay true.
- `src/controllers/goals.rs`: lock `plans` `FOR UPDATE` before checking record ABAC, `If-Match`, and mutating `goals`.
- `src/controllers/plans.rs` & `src/openapi.rs`: check `authorize_record` on the locked stage in `plans::update`, compare
  parsed UUIDs for self-merge (`422`), run `validate_at` after parent choice in `plans::merge`, and document `409` on
  `PUT /api/plans/{pid}`.
- `src/models/audit_logs.rs` & `src/models/merge_records.rs`: include `reparent_tx` in the pool-while-holding-transaction
  census and remove unused `MergeRecordModel::record` (in favour of `record_on`).
- **Not done:** not run in CI.

### Fixed — MS Project UTF-8 title truncation and Asana out-of-range start dates (AU-78 follow-up, 2026-12-07)

- `src/controllers/mspdi_import.rs`: truncate task titles at `MAX_TEXT_LEN` characters rather than bytes, preventing
  panics when a multi-byte UTF-8 character straddles byte 1024.
- `src/controllers/tracker_import.rs`: validate `start` with `cpm::schedule_problems`, report out-of-range start dates
  in `unmapped`, and keep stored `start_date` values on re-import when out of range.
- **Not done:** not run in CI.

### Fixed — `axa_outbox_owed_line` index includes `tenant` (2026-12-07)

- Added migration `20261207000124_axa_outbox_owed_line_index` to drop and recreate `axa_outbox_owed_line` on
  `(topic, key, tenant, id) WHERE state <> 'failed'` (because `20261206000123`'s `CREATE INDEX IF NOT EXISTS` was a
  no-op over migrations `109` and `114`).
- Strengthened `tests/migrations.rs` `schema()` to capture `tgenabled`, `prosecdef`, and `proconfig`, and asserted the
  four-column index and two-step rollback back to `20261204000122`.
- **Not done:** not run in CI.

### Changed — axa 0.25.0, and the database connection offers the post-quantum hybrid (2026-12-06)

- `axa` 0.24.1 → 0.25.0 and `axa-test` 0.15.1 → 0.16.0, with the seven axa crates they bring. Taken the day of
  release, inside the 2-day publish-age cooldown, at the maintainer's request (overridden for the one `cargo update`).
- sqlx is now built on `aws-lc-rs`, which closes PQC-3: the client connected to a local PostgreSQL 18.4 offering only
  `X25519MLKEM768` (by hand, once). A test that reads the `ClientHello` failed on 0.24 and passes now.
- New migration `20261206000123`: the outbox's `sending_since` column. Without it the relay could not connect; a test
  on a database built from the migrations failed first. It rolls back to the schema before it.
- The bulk-job worker says it is safe to run again; otherwise axa 0.25 would hold a lost job for review, and one lost
  before its claim would stay `queued`.
- **Not done:** `ring` is still linked and used by other libraries (PQC-14). No container image was built, nothing was
  run in CI, no upgrade of a database holding events was rehearsed, and no relay was run against a real broker. Not
  reviewed independently.

### Fixed — a goal edit no longer overwrites a reparenting made meanwhile (AU-80, last part, 2026-12-06)

- Adding, replacing or removing a goal wrote the whole plan as it was read, so a reparenting (or any other edit) committed
  since was overwritten. The goals are now put onto the plan as it is once locked. A test that holds a reparenting open
  failed first (the parent came back empty).
- **Not done:** the goal list itself is still last write wins unless the caller sends `If-Match` (as before). AU-80 is now
  done. Not run in CI.

### Fixed — a bulk-import update no longer overwrites a reparenting made meanwhile (AU-80, part, 2026-12-06)

- An imported row that kept the parent it read wrote the whole payload, so a reparenting committed since was
  overwritten. It now locks the plan, reads its parent again, and fails the row with `moved` ("the plan was moved while the
  import ran; import the row again"). A test that holds a reparenting open failed first.
- **Not done:** the goals writer (the last part of AU-80). A row that fails this way is a failed row in the report, not
  retried. Not run in CI.

### Fixed — the merge record is written inside the merge (AU-80, part, 2026-12-06)

- The record of a merge (who, why, what was carried over) was written after the merge committed, and a failure was only
  logged, so a merge could stand with no record, which the auditor view reports as a finding. It is now written in the
  merge's transaction: one that cannot be written refuses the merge and changes nothing. A test that renames the table
  failed first (the merge went through).
- **Not done:** a bulk-import update that keeps the parent, and the goals writer (the rest of AU-80). Not run in CI.

### Fixed — a plain edit no longer overwrites a reparenting made meanwhile (AU-80, part, 2026-12-06)

- `PUT /api/plans/{pid}` that keeps the parent it read wrote the whole payload, so a reparenting committed since it was
  read was overwritten (and could close a loop with a third write). The edit now locks the plan, reads its parent again,
  and answers `409` ("the plan was moved while you edited it") if it changed. A test that holds a reparenting open failed
  first (the edit answered `200`). The two automations that write a plan (AU-76) read it under the same row lock now.
- **Not done:** a bulk import update that keeps the parent, and the goals writer, still write a stale payload; the merge
  record is still written outside the merge's transaction. `tests/reparent_lock.rs`'s waiting check now also counts a
  row-lock wait. Not run in CI.

### Fixed — an actual cost and an estimate that do not add no longer read as no estimate (AU-68, 2026-12-06)

- A plan whose actual cost and estimate to complete each fit a number but not together got an estimate to complete with no
  estimate at completion and `absent: null`, which a roll-up then added as zero. `financials::forecast` now gives no
  forecast (the route's `500`, the rule for every other sum that does not fit, RCA-IN-6). A unit test failed first. One
  older test that expected an answer here was changed to expect none.
- **Not done:** sums across plans that overflow still answer `500` (the standing rule in the spec), not a figure with a
  note; AU-68 had asked for the forecast and earned-value roll-ups, portfolio money and director pack drafting to be
  looked at, and I did not change them. Not tried through the routes, only the domain function. Not run in CI.

### Fixed — a merge no longer drops the survivor's place in the tree (AU-82, 2026-12-06)

- A survivor that sat under the duplicate lost its parent (it became a root) instead of taking the duplicate's own parent.
  The parent is now chosen from the survivor's, then the duplicate's, skipping the duplicate itself, the survivor itself
  and any that would close a loop. A test failed first.
- A merge whose duplicate sat under a plan below the survivor was refused as a loop; it now goes ahead and the survivor
  keeps its place. `tests/reparent_lock.rs` expected the `422` and was changed on purpose; the lock check itself is
  unchanged and the test still shows no loop.
- **Not done:** the duplicate's children are still not moved to the survivor (AU-64, an owner decision). Not run in CI.

### Fixed — an edit that leaves translations alone no longer erases unreadable ones (AU-79, 2026-12-06)

- Editing a roadmap category (or a plan's roadmap family colour) without giving translations wrote the stored ones back
  after reading them, and ones that could not be read (for example a value that is not text) were written back empty.
  They are now left as stored. A test on a category failed first.
- **Not done:** the family path has the same change but no test of its own; the data has to be damaged by hand to show
  it (the table only checks that it holds an object). Not run in CI.

### Fixed — the label and date automations write as an edit does (AU-76, 2026-12-06)

- `add_label` and `shift_dependents` read a plan, changed their copy and wrote it back with no lock, so a concurrent
  edit could be overwritten; and they wrote no `updated` audit row, event or search update. They now lock the plan, write
  through the edit path and publish after commit. A test that expects the `updated` row failed first.
- **Not done:** the lost-update race itself has no test (it needs two requests interleaved); only the audit row is
  tested. A dependent's shift now writes an `updated` row beside its `automation_shifted_dependent` one. The other
  automation actions were not re-read for the same pattern. Not run in CI.

### Fixed — an export and a ledger reconcile no longer answer success when a visibility lookup fails (AU-83, 2026-12-06)

- `POST /api/plans/export` queued a job for no plans, and `POST /api/ledger/reconcile` listed every code as unmatched, when the
  lookup of who may see a plan failed. Both now answer `503` (`unavailable`); the export checks before it queues, so no
  job exists. A test that renames a table failed first.
- **Not done:** the list of read-by-`POST` routes is by hand, with no census; other routes may read this way. Not tried
  against a real database fault, only a renamed table.

### Fixed — bulk import took its duplicate candidates before dropping hidden ones (AU-70, 2026-12-06)

- A keyless import row was scored against the index's best 50 candidates and the hidden ones dropped afterwards, so
  50 or more private plans ranking above a visible duplicate let the row be created beside it. Hidden ones are now
  dropped first, as `check-duplicates` does since AU-58 (up to 2,000 candidates read). The scan is as long as the limit plus the
  number of hidden plans, so an import with none pays no more than before. A real-token test with 51 private plans
  failed first.
- **Not done:** a duplicate behind more than 2,000 hidden candidates is still not found, and nothing says so. The
  hidden set is the one recorded when the import was queued, as before. Not tried with a large import or on
  the review queue's confirm path.

### Fixed — a failed visibility lookup in a duplicate check answered 200 (AU-69, 2026-12-06)

- `POST /api/plans/check-duplicates` reads by `POST`, so the `503` a failed visibility lookup brings to a `GET` did not reach
  it: it answered `200` with fewer hits or none, which reads as "no duplicates". It now answers `503`. A test failed
  first.
- The fault check now sits inside the idempotency layer: a short answer to a request with an `Idempotency-Key` was
  stored and replayed after the fault was over (a retry got the empty answer). A test failed first.
- **Not done:** two other routes that read by `POST` still answer success with less when a lookup fails: `POST
  /api/plans/export` (a job for no plans) and `POST /api/ledger/reconcile` (every code unmatched) (AU-83), and the
  bulk import's duplicate check, which runs in a job (AU-70). The route list in the middleware is by hand, with no
  census. Not tried against a real database fault, only a renamed table.

### Fixed — a child could not be merged into its parent (AU-73, 2026-12-06)

- Merging a plan into its own parentless parent took the child's parent, which is the survivor itself, and was then
  refused as a loop (422). The survivor now keeps no parent in that case, as it already did when the duplicate was
  its parent. A test failed first.
- A test of an earlier wave (`coverage_wave7`) expected the old `422` for this merge, and its assertion was removed;
  the new test covers the case.
- **Not done:** when the parent is cleared, the duplicate's own parent is not taken in its place; a duplicate whose
  parent is a descendant of the survivor is still refused as a loop; the duplicate's children are not re-homed
  (AU-64). The UI merge screen was not changed or tried (AU-82).

### Fixed — three text limits counted bytes, not characters (AU-77, 2026-12-06)

- Proposal text fields, a review's comment and an automation's notification message refused accented or non-Latin text
  at about half the limit the error named (1024 "characters"). They now count characters. A test failed first
  (1025 two-byte characters were accepted as 1024 was refused).
- **Not done:** about 35 other checks of user text still count bytes against a limit named in characters (AU-81), so
  they refuse accented or non-Latin text early. Not tried with right-to-left or combining text, where a character is
  not a letter. No database column counts bytes.

### Fixed — merge and bulk update could close a containment loop (AU-75, 2026-12-06)

- A merge and a bulk-import update that changes a plan's parent checked for a loop and then wrote, without the lock an
  edit takes, so two such writes at once could put two plans inside each other. They now check and write under that
  lock. A test that holds the lock and reparents a plan failed first for both.
- **Behaviour change:** a merge is now one transaction under the default (in-memory) event transport too, so a failed
  audit row fails the merge; before, it was logged and the merge stood.
- A merge also reads both plans again once it holds the lock, so an edit made while it waited is not overwritten, and
  merging a plan already merged or deleted is a `404`. Every merge now waits for the one reparenting lock.
- The guard that no handler uses the pool while it holds a transaction now ends its scan where the transaction is
  returned or passed on by value; it was not otherwise loosened.
- **Not done:** a writer that leaves the parent as it read it still checks and writes outside the lock, so a
  reparenting made at the same moment can be overwritten: a plain edit, a bulk-import update that keeps the parent,
  goals, and the label and date automations (AU-80, AU-76). The merge record is written after the merge and is not in
  its transaction. One request test (an attachment upload at the size cap) failed once in the full run under heavy
  machine load and passed three times alone; its cause is not known. Plans already in a loop are not found. Not tried under real load
  or with two service instances.

### Fixed — a re-import erased what it could not read (AU-78, 2026-12-06)

- Re-importing an MS Project, Jira or Asana file overwrote an existing task's dates, duration, constraint or deadline
  with nothing when the file's value was not understood or was refused. The stored value now stays, and an MS Project
  value that was dropped without a word is now reported. A test failed first.
- **Behaviour change:** where the file carries a hard constraint the caller may not set, or an as-late-as-possible
  one, the stored constraint is now kept, not removed.
- **Not done:** values already erased are not recovered. A value the file simply leaves out is still cleared; whether
  it should be is a product decision. A parent still follows the file's outline. Where one of a start and duration is not understood, neither is updated. Not
  tried with real exports.

### Fixed — shifting dependent plans erased partial dates (AU-74, 2026-12-06)

- The `shift_dependents` automation wrote back nothing for a date it could not read, such as `2026-05`. Such a date
  now stays as written, and a successor with no date it can read is not written or counted as moved. A test failed
  first.
- **Not done:** dates already erased are not recovered. Where only one of two dates can be read, only that one moves
  (which can leave the start after the end), and nobody is told the other did not. The automation still writes its own copy of the plan (AU-76).

### Fixed — two writers could save a plan an edit refuses (AU-72, 2026-12-06)

- Promoting a proposal stored its whole summary as a keyword, even blank or past a keyword's 512 characters; such a
  summary now stays on the proposal alone, and the promoted plan is checked as a new plan is.
- The `add_label` automation could take a plan past 256 tags; it now records a failed run. Tests failed first.
- **Not done:** plans already saved this way are not found or repaired. The label automation still writes its own
  copy of the plan, so it can overwrite an edit made at the same moment (AU-76). A review reading the other writers of a
  plan's payload found no other that skips create's field checks; two related faults are AU-74 and AU-75.

### Fixed — the statement limit stopped migrations (AU-67, 2026-12-06)

- `DB_STATEMENT_TIMEOUT_MS` (30 s in the shipped Compose file) also bounded the migration runner, so a long migration,
  or waiting for another replica's, failed the start. The runner's connection now has no `statement_timeout` and is
  closed afterwards. The limit still bounds each wait for a busy table, as the runner's `lock_timeout`, so the
  service's statements do not stay queued behind a blocked migration. Tests failed first; this was also why the
  `statement_timeout` test failed now and then.
- **Behaviour change:** a `statement_timeout` set on the database role no longer stops a migration either.
- **Not done:** with no limit set (`0`), a blocked migration waits as long as before. Not tried with a long real
  migration, two replicas or a connection pooler.

### Fixed — a merge could save a plan past the list caps (AU-59, 2026-12-05)

- `POST /api/plans/merge` saved the combined lists unchecked, so the survivor could exceed what an edit and the duplicate
  check accept. Such a merge now answers `422` naming the field, and neither plan changes. A test failed first.
- **Not done:** plans already merged past a cap are not found or repaired. A plan that was already invalid usually
  cannot now be merged, as survivor or duplicate, until it is fixed; nor can a duplicate whose name is over 512
  characters. The test covers one list cap; the others use the same check. **The merge screen does not say which field:**
  it shows only that something entered is not accepted (AU-71). It was not tried in a browser.

### Fixed — hidden plans used up the duplicate check's candidates (AU-58, 2026-12-05)

- `POST /api/plans/check-duplicates` took the search index's first 200 candidates and then dropped the ones the caller
  may not read, so enough hidden plans ranking higher left a visible duplicate unfound. It now takes the first 200 the
  caller can see, reading at most 2,000. A test failed first.
- **Not done:** past 2,000 candidates a duplicate is still not found, and nothing says so. The test covers private
  plans, not marked or policy-denied ones, which share the filter. Every check now asks the index for up to 2,000
  candidates, and one with fewer than 200 visible reads up to ten batches from the database; neither was timed,
  and nothing was tried against a running service.

### Changed — `aws-lc-rs` wherever this crate chooses the provider (PQC-13, 2026-12-05)

- `lettre`, the direct `rustls` entry and the test-only `testcontainers` no longer select `ring`. A test reads the
  manifest.
- **Not done:** `ring` is not removed. axa (with sqlx), `authentication-verifier`, `jsonwebtoken`, `rusty_paseto` and,
  with the `keycloak` feature, `axum-keycloak-auth` still bring it, and the database connection and OIDC and
  Keycloak signature checks still use it. `jsonwebtoken` is this crate's own pinned dependency too. No SMTP server was sent to over TLS, and the tests that need containers were not run.

### Fixed — one stored oversized baseline failed other views (AU-57, 2026-12-05)

- A budget baseline whose periods total more than the service can hold (storable before AU-39 refused it) made the
  plan's financial forecast, the forecast roll-up, the tolerance board, portfolio money and director pack drafting
  answer `500`. Now the forecast says `absent: unreadable_baseline` with no estimate, roll-ups leave the plan out of
  their rows and count it, and the cost tolerance is `unknown` with the reason. Tests (the service one failed before).
- **Not done:** the stored baseline is not repaired; budget lines or costs that overflow on their own still answer
  `500`, as do sums across plans that overflow (AU-68). The plan left out takes its actual spend out of those rows too. The tolerance task and the other readers of baselines not named here were not exercised with such a baseline.

### Fixed — a CSV report run did not say it had stopped (AU-56, 2026-12-05)

- A saved report run reads the newest 1,000 plans; only the JSON body said so. A run that stopped now sends
  `x-report-truncated: true`, a CSV download is named `…-truncated.csv`, and the file a scheduled run stores (CSV or
  JSON) ends `-truncated`. Test in `tests/report_limits.rs` (failed before).
- A long report name is now cut short rather than the ending, and a `/` or `\` in it no longer drops what comes
  before it, in these downloads and in every scheduled run's file name (found in review).
- **Not done:** the schedule's own listing does not say it, nor does the interface's CSV link beyond the file's name.
  The web interface's proxy does not pass the new header on.

### Fixed — a task update from a stale copy overwrote newer values (AU-40, 2026-12-05)

- The task list, a single task and the answers of create, update and move now carry `edit_tag`, a digest of the fields `PUT …/tasks/{t_pid}` writes. Sent back as
  `If-Match`, a task changed since is refused with `412` and nothing written; the row is locked for the comparison.
  A status move or schedule edit does not change the tag. A stale copy is told so before the rest of its body is
  judged. Database test, with the change landing while the update waits (failed before).
- **Not done:** `If-Match` is optional, so a client that sends none still overwrites. Only this route: other task
  writers do not take it. Checks made before the update (parent, due date against links) still use the earlier read. A plan read with
  `?include=tasks` carries no tag. The tag is weak and compared weakly, as the goals routes do.

### Fixed — a merged-in name could be out of the matcher's reach (AU-46, 2026-12-05)

- A merge appended the duplicate's name after the survivor's other alternate names. It is now put first, also when the
  survivor already listed it further down. Unit test (failed before).
- **Not done:** the matcher still compares only the first 16 alternate names with another record's, so older former
  names move down with each merge. The duplicate's own alternate names are still appended. Survivors merged earlier are
  not reordered. The limit applies only once the service takes a matcher with AU-15.

### Fixed — matching took plans that create refuses (AU-45, 2026-12-05)

- `POST /api/plans/match` and `/check-duplicates` did not validate their bodies, so lists of any length reached the
  matcher, whose cost grows with them. Both now make create's field checks and answer `422`, naming the place for
  `match`. A match takes at most 1000 candidates. A custom identifier scheme or relation name, which the matcher also
  reads, is now capped at 512 characters, on create and edit too. Tests (the request test failed before at
  check-duplicates, the cap's unit test before the cap).
- **Behaviour change:** a caller sending a blank name or an oversized field now gets `422`, including a duplicate check
  of a plan stored before a rule existed, or of a survivor whose merged lists exceed a cap (merge does not validate
  what it unions: AU-59). Creating or editing with a longer custom name is now refused.
- **Not done:** the cost of the largest permitted request was not measured, and matching still runs on the request's
  thread. Error messages still quote some of the caller's own values in full, as create's do. Create's other checks (parent,
  containment cycle) do not apply. The match half was not run against the old code.

### Fixed — a placeholder code could update an unrelated plan on import (AU-44, 2026-12-05)

- Bulk import formed its `(owner, code)` key from any non-blank code, so rows coded `--` under one owner updated one
  another's plan. A code with no letter or digit is no longer a key. Unit test (failed before).
- **Behaviour change:** such a row with no `pid` or external identifier is now keyless (held for review as a probable
  duplicate, or created), so importing the same file again can create duplicates.
- **Not done:** plans already overwritten are not repaired. No request test of the whole import. An owner of only
  zero-width characters still counts as an owner.

### Fixed — hidden rows used up four more row limits (AU-38, 2026-12-05)

- The release register (200), capacity commitments (1,000) and the duplicate-demand check (newest 1,000 plans) took
  their rows first and removed hidden plans afterwards. Hidden plans, and for commitments another organization's rows,
  are now left out in the query, and deleted plans' commitments. The role drill-down (500 tasks) reads the tasks of private
  and deleted plans last; `omitted_unreadable` now counts only those among the 500 read, so it falls when visible tasks
  fill the limit. Request test with more hidden rows than each limit (failed before at the drill-down).
- **Not done:** only the drill-down's failure was seen before the fix; the other three were not run against the old code.
  Plans refused only by an attribute policy still count towards the drill-down's and commitments' limits (the release
  register and duplicate check apply no attribute policy, as before). The release register,
  commitments (which keep the **earliest** months) and the duplicate check still do not say when they stop. The
  organization filter on commitments was not tested with more rows than the limit. `check-duplicates` takes its search
  candidates before filtering (AU-58).

### Fixed — a currency could vanish from earned value (AU-39, 2026-12-05)

- A budget baseline whose periods total more than the service can hold was accepted, then left out of the earned-value
  figures, snapshots and roll-ups without a word (and the S-curve answered 500). It is now refused, and a stored one is
  named (`unreadable_currencies`, `plans_with_a_currency_left_out`, performance `unreadable_baseline`). The forecast
  still answers for the other currencies. Request test (failed before).
- **Not done:** stored baselines of this kind are not repaired. The plan's financial forecast, the portfolio forecasts, the
  tolerance board and, where the baseline is a plan's newest, drafting a director pack can still fail on one (AU-57). A baseline with no periods (which the API does not create) was not
  tested; nor was the director pack's section.

### Fixed — utilization and saved report runs stopped at a limit without saying (AU-37, 2026-12-05)

- `GET /api/capacity/utilization` and `GET /api/reports/{pid}/run` (listed and grouped) now answer `truncated`: more
  than 5,000 time entries or non-working periods, or older plans than the newest 1,000. Request test (failed before).
- The task also named resource-plan allocations: they are read without any limit, so nothing changed there.
- **Not done:** nothing pages. A CSV run does not say, nor does a scheduled run's stored CSV file (a scheduled JSON file does) (AU-56). The non-working-period
  limit alone was not tested. The new ordering by id of utilization's reads was not timed on a large estate.

### Fixed — two plan limits that left plans out without saying (AU-35, 2026-12-05)

- `GET /api/tpc` took the newest 1,000 *observations*, so a plan observed often pushed others out of the ranking. It now
  takes each plan's newest observation, then at most 1,000 plans, and answers `truncated`. Request test (failed before).
- The flow-metrics refresh read the first 1,000 plans in no order, tasks or not. It now reads plans with tasks in `pid`
  order and publishes `ppm_flow_plans_unscanned`.
- **Not done:** neither pages: plans past a limit are still not ranked or measured; while the plans do not change, the
  same ones are left out of every metrics refresh. The new queries were not timed on a large estate, and the triage reads
  the whole observation history each time. (That the triage ranked soft-deleted plans is fixed above, AU-55.)

### Fixed — an edit could change or drop a plan's phase (AU-33, 2026-12-05)

- `PUT`, bulk import and the other edits wrote whatever `phase` the payload held, or none, while the phase column and
  history stayed. The payload now keeps the row's phase; a different value sent is ignored without an error. A plan
  already out of step is put right the next time it is edited, from its column. Request test (failed before).
- **Not done:** plans created with a `phase` in the payload still have no column value or history (AU-53). An edit racing a phase move was not
  covered (AU-2). Plans not edited again are not repaired.

### Fixed — deleted plans still counted in portfolio totals (AU-65, 2026-12-05)

- A deleted plan's records stayed in the dashboard, capacity and utilization, budget exposure and variance, the risk,
  security, compliance and technical-debt registers, blocked tasks, the milestone calendar and flow, delivery metrics
  and releases, workload, controls coverage, benefits, alignment, dependency risk, time reports, resource hours and new
  estate snapshots. Time reports and resource hours already left them out of the figures; its entries no longer use up
  their row limit, and time reports no longer count them as ones the caller may not read.
- A differential test (failed before) compares the aggregate routes with and without a plan that was added and then
  deleted. History (audit, events, decisions) still shows what happened.
- Records stranded on a merged duplicate (AU-64: tasks, and also its risks, budget lines and benefits, which merge
  does not move) now drop out of these views too.
- Views over past periods (releases, delivery metrics, capacity for past dates, time reports) now leave a deleted plan
  out of the past as well. Snapshots already stored are not rewritten.
- **Not done:** only what the test's data reaches is shown to be right, and dependency edges to a deleted plan are not
  seeded. Documents, reviews, compliance findings and the board pack still name a deleted plan; leveling still treats
  its bookings as load, the milestone-due sweep still selects its milestones, and your weekly timesheet still counts
  its entries as unreadable (AU-66).

### Known — merge leaves the duplicate's tasks behind (AU-64, 2026-12-05)

- The specification says merge re-homes the duplicate's tasks and issues. It does not: they stay with the deleted
  duplicate and are listed on neither plan. Reproduced for a task with a temporary test, since removed; issues by reading.
  A stranded task can still be moved with `POST /api/tasks/move`; read the warnings in `tasks.md` first. **Not fixed**; it needs decisions (`tasks.md`).

### Fixed — the triage ranking offered deleted plans (AU-55, 2026-12-05)

- `GET /api/tpc` ranked, or listed as excluded, plans that had been deleted. A request test (failed before).
- The per-plan TPC routes already refuse a deleted plan (read, not tested).
- **Not done:** other portfolio views were not audited. Observations of deleted plans are kept, including those of a
  plan merged into another: they are not carried to the survivor (AU-64).

### Fixed — two ways a mask still got through (AU-52, part, 2026-12-05)

- A bulk import by someone shown only masked records removed the lead of a plan with no redacted owner to recognise.
  Which stages the requester reads in full is now recorded with the job (a request test, failed before). A redacted
  owner with outer spaces, in a `PUT` or a JSONL row, was stored as the owner; spaces are now ignored (unit test, failed
  before; no request test). CSV cells were already trimmed, so the CSV case AU-31 and AU-52 named did not exist, short of
  a stored owner that itself has outer spaces.
- **Not done:** a full reader's `PUT` of a masked view that has no redacted owner still removes the lead, as it cannot
  be told from a removal; a create with redacted values and a redacted row matched only by owner and code store them
  (a decision, AU-52). Import jobs queued before this behave as before. A decision that changes between the request and
  the run is not re-read.

### Fixed — saving a masked view stored the mask (AU-31, 2026-12-05)

- A caller shown the masked record who saved it removed the lead and stored the redacted owner. So did importing a bulk
  export, whose default profile is masked. Redacted owner values are now kept; so is an omitted lead when the body
  carries a redacted owner, or on `PUT` when the caller is shown the masked record. Unit, request and bulk-import tests
  (failed before).
- **Not done:** records already saved this way are not repaired. Without a redacted owner to recognise, a bulk row, or a
  `PUT` by a full reader, that omits the lead still removes it, also when the importer is only shown masked records
  (AU-52). A create with redacted values, a redacted row matched only by owner and code, and a CSV cell differing from
  the mask in outer spaces are stored as sent (AU-52). A caller who only sees the masked record cannot remove a lead.
  Other people references were not examined.

### Fixed — a must-finish-on pin slipped a week on an assignee's calendar (AU-8, 2026-12-05)

- The pin was turned into a start on the plan calendar and then placed forward on the assignee's, so it could end after
  the date without a flag. It is now scheduled backwards on the assignee's calendar, and `hard_conflict` is set when the
  work cannot end on that day. Tested with a Monday-only assignee, a day they never work and a late earliest start
  (failed before), and an assignee's deadline, which AU-9 had left untested. A finish-to-finish link to such a pin is judged by the finish.
- **Not done:** a zero-duration milestone on a day its assignee does not work is not flagged. Must-start-on on an
  assignee's calendar was not examined. Not tested through the service's calendar loading. The interface still labels every conflict "overrides its
  predecessors" (AU-42). Work with more days than the calendar has had since 1970 can be misplaced without a flag.

### Fixed — a weekend or holiday deadline counted as the next working day (AU-9, 2026-12-05)

- A deadline, finish-no-later-than, start-no-later-than or must-finish-on date on a day nobody works now means the last
  working day before it. Tested with a task and a milestone, a holiday, and an ordinary day (failed before).
- **Behaviour change:** plans with such dates can now show negative float, and a must-finish-on pin lands on the earlier
  day.
- **Not done:** must-start-on still rounds forward. The bound's date is rounded on the plan calendar; late dates then
  follow the assignee's own working days (the must-finish-on placement on them is AU-8, above).

### Fixed — a project could finish before its own final milestone (AU-7, 2026-12-05)

- The published project finish is now the latest published node finish. Leveling, the schedule-health checks and the
  schedule-risk delay and on-time share compare positions, not that date; a final milestone and a task ending with it
  both count as the finish; a buffered finish no longer starts a day early after a milestone. Tested in the domain
  crate (finish, leveling, health, buffer and schedule-risk cases).
- **A new limit:** work running through a final milestone's own date does not change the project's date, so measures
  that compare dates (schedule tolerance, baseline variance, fever chart, what-if, critical chain, risk percentiles) do
  not show that day (AU-41; it was visible before).
- **Behaviour change:** a plan ending in a milestone that follows work now shows a finish one working day later than
  before. Baselines already taken keep the old date, so variance, the schedule tolerance and the fever chart can show
  one day of slip against them that is not new work.
- **Not done:** a floating milestone's late finish can still read after the project finish. The buffer
  endpoint has no test of its own with a milestone.

### Fixed — task writers acting on a stale read (AU-27, 2026-12-05)

- A handover could overwrite an assignment made after its freshness check; it now locks each holding as it reads it. A
  bulk edit could put a previous assignee back when changing another field; an assignment setting could work from old
  units, as could a schedule change; the assign action could record the wrong previous holder. Each now reads the task
  under its row lock inside its transaction. One held-lock test with five cases, each seen failing without its fix.
- **Not done:** something newly given to the person after the commit's check is not moved and does not refuse it. The
  full task update (`PUT`) writes what the client sent, so a client's stale copy still wins (AU-40). Moves between
  plans and imports were not examined. A deadlock between a handover and a writer of several rows was not tested
  (PostgreSQL would refuse one of them).

### Fixed — a half-saved earned-value snapshot, and failures counted as nothing (AU-25, 2026-12-05)

- A plan's currencies were written one statement at a time, so a failure left some of the day's rows, and the daily pass
  then took the plan as done. They now commit together. The pass counted a failing plan as zero rows; it now records the
  others and ends with an error counting the failed plans and naming the first 10, which the scheduler logs. Deleted
  plans are no longer swept. Tested with a refused second currency, by
  request and by the pass (failed before).
- **Not done:** days already left with only some currencies are not found or repaired (earned value and actual cost are
  not dated at source). The figures are read before the transaction. Two snapshots of one plan at once were not tested. A currency whose figures cannot be computed (no periods, or a
  total that does not fit) is still left out without an error (named since AU-39, above).

### Fixed — hidden plans used up report row limits (AU-24, 2026-12-05)

- The time report, utilization, resource-plan hours and saved report runs took their capped rows first and removed a
  caller's hidden plans afterwards, so those rows could push visible ones out. Hidden plans are now left out in the
  query. The effort roll-up gains `truncated` when it stops at 5,000 entries. Tested with more hidden rows than each
  limit (failed before at the time report).
- **Not done:** utilization, resource-plan allocations and saved report runs still stop at their limits without saying
  so. Plans refused by an attribute policy rather than a private mark still count towards the limits. Absences are
  capped as before. The interface does not show the new `truncated`. Releases, role tasks, capacity commitments and
  the duplicate-demand check also limit before filtering visibility (AU-38). Not tested: handling marks, scheduled
  report runs.

### Fixed — a change request could get two baselines, or leave one unlinked (AU-23, 2026-12-05)

- `POST …/change-requests/{cr}/baseline` checked "none yet" unlocked, took the baseline in one transaction and linked it
  in another. It now does both, with their audit rows, in one, under the request's row lock. Baselines of one plan are
  also taken one at a time, so the kept-baselines limit and the next version are read as they are. Tested with a refused
  link and two simultaneous callers (failed before).
- **Not done:** the schedule is still read just before that transaction, so an edit in between is not in the snapshot.
  Baselines already left unlinked are not found or removed (they are append-only). The per-plan limit was not tested
  under concurrency.

### Fixed — a decision could be recorded and never applied (AU-22, 2026-12-05)

- `decide` and `withdraw` committed the request first and applied it to the document version or process execution in a
  second transaction; a failure between left the version `in_review` (or the process waiting) on a request nobody
  could decide again. Both now commit together. The execution is locked before the request, the order `cancel` uses.
- New `task reconcile_approvals` (dry run unless `apply:true`) repairs what is already stuck.
- Behaviour change: when applying fails, the decision is refused (`500`) and stays `pending`.
- Tested with database triggers that make the second step fail, for `decide` (failed before) and `withdraw`; the
  request, approval, process and document suites, library and integration tests passed. **Not tested:** the lock order under
  concurrency, the task against a stuck process execution (documents only) or through the command line.

### Fixed — concurrent board moves (AU-21, 2026-12-05)

- `PATCH …/tasks/{t_pid}` counted a capped column and read the task before its transaction, so two moves could both
  take the last place and a move could overwrite a newer status, logging a transition from the old one. Moves on a
  plan's board now take turns; the task and the count are read under that lock. A task that meanwhile took a third
  status is `409` (already in the requested one: `200`); one that left the plan is `404`. Tested with the lock held by
  the test (failed before); the request suites, library and integration tests and clippy passed.
- **Not done:** bulk move, task relations and automation still write status from an earlier read, automation writes no
  transition or audit row, and none of them applies a column limit (AU-36). The blocker check still runs before the lock.

### Fixed — the unfunded-line list did not match its count (AU-10, 2026-12-04)

- `listed_lines_with_no_funding_source` took lines of every year, and undated ones, in table order, while the count
  beside it was for the financial year only. Both now use the year; the list is the earliest 100. Tested (failed
  before). A director pack keeps the list computed when it was drafted: drafts and issued packs alike, until redrafted.
- **Not done:** the cap of 100 itself is not tested.

### Fixed — roll-ups could leave out parts of their own subtree (AU-5, 2026-12-04)

- The forecast, time-based and flow-distribution roll-ups read the first 1,000 (distribution: 5,000) plans of the
  whole table and walked what they got, so in a larger estate descendants went missing with `truncated: false`. They
  now load the tree under the chosen plan level by level. New migration `20261204000122`: an index on
  `plans (parent_pid)` for live plans. Tested with a three-plan tree after 5,100 others (failed before).
- **Not done:** the same whole-table cap remains in the flow gauges (`flow_metrics`) and `GET /api/tpc`. Latency was not
  measured; the index was not tried on a large database, and it is built without `CONCURRENTLY` (writes to `plans` wait).

### Fixed — concurrent writes to one timesheet week (AU-4, 2026-12-04)

- Submission, decision and a new time entry read the week's state before their transaction, so overlapping requests
  could record two decisions or add time to a week just approved. All three now take a per-person, per-week advisory
  lock and read under it. Tested by holding that lock while the three wait (the test failed before the change); the
  298 request tests, the timesheet suites and the library tests passed.
- **Not done:** weeks already affected are not found or repaired. Contention and latency were not measured.

### Fixed — the published `Plan` request schema left out `phase` (AU-1, 2026-12-04)

- The service already read it; the web client now sends it back on an edit. Not done: an edit that sends a different
  phase still changes the payload and not the `phase` column (AU-33).

### Fixed — gate approval and phase change left the integrity values stale (AU-3, 2026-12-04)

- Both changed a field the record's hashes cover without rewriting them, so `GET /api/compliance/records/verify`
  reported an untouched record as mismatched. Both now write the hashes and MAC from the locked row; phase change also
  locks the row and checks the move again. Tested over the routes with and without a MAC key.
- **Not done:** records already affected stay reported as mismatched until their next edit, which re-digests them
  without any check, as every edit already did (AU-30). Two concurrent writers were not tested.
  Plan edit, delete, merge and automation writes still start from an earlier read, so one that overlaps a gate
  approval or phase change can still leave stale values (AU-2).

### Changed — outbound TLS offers the post-quantum hybrid (PQC-1 to PQC-7, 2026-12-04)

- The service installs rustls's `aws-lc-rs` provider (new `src/tls.rs`), so its HTTPS clients, `rediss://` and SMTP
  STARTTLS offer `X25519MLKEM768` first and keep the classical groups. `ring` stays linked; `aws-lc-sys` is new and
  needs a C compiler to build. The Compose PostgreSQL sets `ssl_groups`; `scripts/check-tls-group.sh` and a CI step
  check it. A test holds the inventory of cryptographic crates (`spec/post-quantum-cryptography/inventory.md`).
- Checked by hand: the built binary's `rediss://` connection and identity-key fetch sent a hybrid key share to
  `openssl s_server`; the rebuilt database image agrees the hybrid and still takes X25519; the container image builds.
- Tests run: clippy, the 1,452 library tests, the database-free integration tests, `cargo deny`, and the database suites on
  PostgreSQL 18 from the new image: 296 of 297 request tests (one,
  `requests::status_evidence::claims_cite_checked_sources_and_the_numbers_are_counted_as_published`, failed in the full run
  and passed alone; cause not established, its message was not kept) and 102 of 102 others. Not run: the restore drill,
  the load and chaos tests, the new CI step.
- **Not done:** the database connection offers no hybrid (axa builds sqlx on `ring`; PQC-3); no metric of the group a
  connection agreed; SMTP was not observed on the wire; the Fluvio relay sends event payloads
  with no TLS (PQC-12); signatures are unchanged; no cryptographer has reviewed this.
  Nothing here makes the service quantum-safe or compliant with anything.

### Added — a record that access was confirmed (RE-22)

- `POST /api/access-review/confirmations` records that a named administrator looked at a standing grant and kept it; the access
  review counts a grant as due when it has gone `older_than_days` since it was granted or last confirmed, and reports who
  confirmed it and when. A reviewer cannot confirm their own grant, and a grant that does not stand cannot be confirmed. Migration
  `20261129000119_access_confirmations`. Not built: a screen, a reminder, a six-month default (it stays 365 days). The own-grant
  refusal is unit-tested, not tested through a signed token.

### Fixed — concurrent edits to a risk

- A mitigation or impact edit could restore an old probability after a concurrent rescore and record
  that reversal in the score history. The update now locks the risk before validating the merged scores.
  The regression test overlaps two PostgreSQL sessions and checks the stored risk, history and audit.
  Production contention and latency remain unmeasured.

### Changed — axa 0.24.1 (2026-11-27)

- `axa` 0.20.1 → 0.24.1 and `axa-test` 0.11.0 → 0.15.1 (`axa-idempotency-key` 0.3.0, `axa-postgres-job-queue`
  0.7.0, `axa-transactional-outbox` 0.4.1, `axa-request-rate-limit` 0.3.4, `axa-openapi-docs` 0.1.1 with them).
  0.24.1 was published inside the two-day cooldown and taken by the maintainer's exception. Nothing failed to compile:
  the service calls none of the functions 0.22 made fallible, and builds `Defaults` with `..Defaults::default()`.
- Taken from the new axa: `Cli::environment`; `Cli::config`, so a task's configuration leaves out the settings only a
  server reads and `start`'s `--binding` and `--port` are applied by axa (`app::service_config_from`);
  `Tasks::run_or_list` for `task`; `axa::tls::install_provider` in place of `app::install_tls_provider`, which is
  deleted with the direct `rustls` dependency; `Defaults::request_timeout_seconds: Some(0)` in place of clearing the
  timeout by hand when `REQUEST_TIMEOUT_SECONDS` is unset.
- Not taken: `cli::answer` (the service's `check` also checks its own settings, the cache and the mailer);
  `Settings::retired` (it refuses an old name even when the new one is set too, which the service's
  `renamed_settings` allows); `Defaults::hsts` and `cors_origins` (a variable would win over them, and both are
  `http_security`'s whatever the environment says); `AppRoutes::into_app_with` (it would move the service's own
  layers inside the standard middleware, a change of order this upgrade does not make).
- Tests: `axa_test::own_process!` (axa 0.21, TST-12) in place of this crate's `tests/own_process.rs`, which is deleted;
  `tests/main.rs` wraps it under the old name and keeps the list of process-wide state that makes a test need it. One
  difference: the child's output is shown when it fails, not on every run.
- Upgrade notes: `operations/upgrade-and-migration.md`, "Upgrading to axa 0.24".

### Fixed — a page of plans is full while visible plans remain; axa-cursor-pagination 0.1.4 (2026-11-27)

- `axa-cursor-pagination` 0.1.2 → 0.1.4 (the lockfile only; published inside the two-day cooldown, by the maintainer's
  exception). 0.1.4 adds `CursorPage::fill` and `next_link_at`, and refuses a cursor whose page would not fit SQL as a
  bad cursor instead of saturating it.
- `GET /api/plans` and `GET /api/plans/search` dropped the plans the caller may not see after reading a page, so a page
  came back short (saying how many were hidden) and lost its next link when the extra row that showed more was hidden,
  ending the list early. They now fill the page (`pagination::Page::fill`, at most `FILL_SCAN_PAGES` = 10 pages read,
  `MAX_FILL_SCAN` = 5,010 rows; the budget is a `checked_mul`, as the arithmetic census requires)
  and start the next page after the last row returned. Test: `requests::plans::hidden_plans_do_not_shorten_a_page_or_end_the_list`,
  which fails on the old code.
- Not changed: the other paged lists, which already leave hidden rows out in SQL. A page that spends the read budget can
  still be short; a page that reads past many hidden plans takes longer, which a careful caller could notice.

### Changed — team utilization reports no figure instead of a bound; `Figure` is deleted (2026-11-23)

- `spec/rust-checked-arithmetic` (RCA-DECL-6, RCA-IN-6, RCA-INT-4): `effort::utilization`, `team_utilization` and
  `group_utilization` return `Option` (`None` when a sum or `declared − non-working` does not fit); the utilization route
  answers `500` through `or_overflow`. With that, no site uses `Figure::total_*`, so `domain/src/figures.rs`, its
  tests and its re-export are deleted. The unsigned count differences became `checked_sub(..).unwrap_or(NAMED_ZERO)`
  (FIG-2, a constant per site: `NONE_DROPPED`, `NO_ROWS`, `NO_OPEN_WORK`, `NOTHING_REMAINING`, `LOWEST_LEVEL`);
  `status_updates` answers `500` and `tba::percentile` returns `None` where a negative count would mean inconsistent
  inputs.
- Not done: `Iterator::sum`, `product`, `unwrap_or_default` and `clamp` are still not banned (the module-by-module
  adoption, RCA-ENF-3); `arithmetic_side_effects`, `as_conversions` and `indexing_slicing` are not enabled; the RCA-ENF-5 grep
  for unwrapped checked results is not in CI; the `500` paths are untested end to end (database-gated).

## [0.2.2] - 2026-11-24

0.2.1 was tagged on 2026-11-24 but never released: its image reached GHCR, then the run failed on the build-cache export before the provenance
attestation and the GitHub Release. 0.2.2 supersedes it, and everything listed under 0.2.1 is in it.

### Changed — axa 0.23.0 and axa-test 0.14.0 (2026-11-24)

- `axa` 0.21.0 to 0.23.0 and `axa-test` 0.12.0 to 0.14.0, with the transitive `axa-cursor-pagination` 0.1.3, `axa-idempotency-key` 0.3.0,
  `axa-openapi-docs` 0.1.1, `axa-postgres-job-queue` 0.7.0, `axa-request-rate-limit` 0.3.4 and `axa-transactional-outbox` 0.4.1. **Cooldown:**
  `axa` and `axa-test` were 5 hours old and the others 20 hours old against the 2-day minimum; the maintainer approved the exception, used once
  as `CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow cargo update -p axa -p axa-test`. The 0.22 and 0.23 upgrade guides' compile breaks (the
  `Result` and `Option` returns of the job-queue and schedule functions, `Defaults` with every field named) do not touch this service: it
  compiled with no source change.
- **Refactored onto axa:** `axa::tls::install_provider` replaces the service's own `app::install_tls_provider` (10 call sites), and the
  direct `rustls` dependency is gone (`cargo machete` and `cargo deny` clean; the default build still has no `aws-lc-rs`);
  `axa_test::own_process!` replaces `tests/own_process.rs` (60 test files, 90 uses; the file and `mod own_process` are deleted; the child's output is
  no longer echoed through the parent unless the test fails); `AppContext::for_test` replaces a hand-built context in the automation tests.
  Stale "axa 0.20" in the `AGENTS.md` files and `llms.json` is now 0.23.
- **Not adopted, on purpose:** `Settings::renamed` (axa refuses an old name only in production; the spec refuses in every environment),
  `AppRoutes::into_app_with` (the service's own security headers, authentication and rate limit sit outside axa's stack by design; moving them
  reorders it), the new `Defaults` CORS, HSTS, timeout and compression fields (`http_security` owns them), `Error::with_detail` (it sets `code` to
  the HTTP reason; the spec, section 8.3a, requires service-specific codes) and `Config::for_task` (no task builds its own `Config`).
- **Checked locally (macOS, Postgres 18):** clippy `-D warnings` over the workspace with every feature; 1,405 unit and migration tests (1 skipped); 29
  database-free tests; the database suites in full, 243 request tests and 95 others; `cargo deny`; `cargo machete`. The logs of the
  database suites show none of axa 0.23's new warning about dropping a handler's plain-text answer, but they may not print log output at all, so
  that is not proof there is none. **Not run:** the `keycloak` and `fluvio` features' container suites, the load test, the restore drill and CI.

## [0.2.1] - 2026-11-24

### Changed — jiff 1.0.1 to 1.0.2 (2026-11-24)

- `Cargo.lock` only: `jiff` and `jiff-static` move from 1.0.1 to 1.0.2; the `1.0` requirement in `datetime/Cargo.toml` already allowed it.
  The lockfile also still lists a `jiff` 0.2.46 that no workspace member uses (`cargo tree` finds no path to it); it was left.
- **Checked locally:** clippy `-D warnings` over the workspace; 1,405 unit and migration tests (1 skipped, as before); 29 database-free
  integration tests; `cargo deny check`. **Not run:** the database suites (CI runs them).

### Changed — five on/off flags are checked at start-up (SET-1, 2026-11-24)

- `EVENT_RELAY`, `HEATMAP_SHOW_PARTNERS`, `PUBLIC_ROADMAPS`, `PUBLIC_ROADMAPS_REVIEWED_ONLY` and `PUBLIC_ROADMAPS_NOINDEX` accept the
  on/off words of `REGISTER_REQUIRED` and refuse any other word at start-up. Before, a typo read as off and the feature stayed silently
  disabled. The three readers now share one parser, `settings::flag_is_on` (`on`, `1`, `true`, `yes`, any case), so a word the validator accepts is read the same everywhere: the public roadmaps flags used to accept only `on`, `true` and `1` (so `yes` or `True` was off), and the heatmap flag only `1`, `true`, `TRUE` and `yes` (so `on` was off); both now accept all four.
- **Left as it is:** `REQUIRE_AUTH` reads an unrecognised word as on, deliberately (secure by default). **Not done:** other boolean readers,
  if any, were not found by the search; the readers keep their lenient parse for the absent case. Unit test only; database suites and CI were not run.

### Changed — four more word-valued settings are checked at start-up (SET-1, 2026-11-24)

- `EVM_AC_SOURCE`, `SCHEDULE_HEALTH_THRESHOLDS`, `DEFAULT_MODULES` and `ERASURE_POLICY` join the `CHOICES` table, from the audit of
  readers that fell back on bad input (RCA-IN-4): supplied and invalid, the service does not start and names the setting. The
  readers keep their own handling for the absent case. `AcSource::parse` is now `pub(crate)` for this.
- **Not done:** `RETENTION_*` and `PUBLIC_ROADMAPS` were not read in the audit; no audit of variables outside `std::env::var(` calls
  found by search. Checked by the validator's unit test only; the database suites and CI were not run for this change.

### Changed — the `WIP_LIMITS` JSON is checked at start-up (SET-1, 2026-11-24)

- `PROJECT_PORTFOLIO_MANAGEMENT_WIP_LIMITS` joins the word-valued settings: supplied and not a JSON object of known task status to a
  cap of at least 1, the service does not start and names it. Before, the three readers quietly took "no limits".
- **Not done:** no audit of every other environment variable the service reads for a fallback on invalid input (the spec says so);
  the readers keep their own handling for the absent case. Checked by the validator's unit test only; the database suites and CI
  were not run for this change.

### Changed — three word-valued settings are checked at start-up (SET-1, 2026-11-24)

- `DEFAULT_WORKING_WEEK` (a valid weekday mask), `CCPM_ESTIMATE_RULE` (`explicit_only` or `half_of_safe`) and `REGISTER_REQUIRED`
  (`on`/`1`/`true`/`yes` or `off`/`0`/`false`/`no`, any case) join the validator in a second table (`CHOICES`): supplied and invalid,
  the service does not start and names the setting; absent or blank still takes the default. Before, each fell back (RCA-IN-4).
  The spec's accepted words for `REGISTER_REQUIRED` are the implementer's (RCA-DECL-3: they need the maintainers' review): the four
  "off" words were not recognised before and any other word meant off.
- **Not done:** the `WIP_LIMITS` JSON still falls back when invalid. The readers keep their own fallbacks for the absent case. Checked
  by the validator's unit test only; the database suites and CI were not run for this change.

### Changed — four more numeric settings are checked at start-up (SET-1, 2026-11-24)

- `MINUTES_PER_DAY` (1 to 1 440), `WIP_LIMIT` (1 to 1 000), `SUPPRESSION_FLOOR_MINUTES` (0 to 100 000) and `MIN_GROUP_PEOPLE`
  (2 to 1 000) join the settings validator: supplied outside its range, or not a whole number, the service does not start and
  names the setting; absent or blank still takes the reader's default. Before, each fell back to its default on a bad value
  (RCA-IN-4). The ranges are the readers' own, so no value that worked is refused unless it was already being replaced.
- **Not done:** `DEFAULT_WORKING_WEEK`, `CCPM_ESTIMATE_RULE`, `REGISTER_REQUIRED` and the `WIP_LIMITS` JSON still fall back
  when invalid (they are not numeric ranges; the spec lists them). The readers' own fallbacks stay for the absent case. Checked
  here by the validator's unit test only; the database suites and CI were not run for this change.

### Added — tests for the API-version middleware (2026-11-23)

- `version::require_version_mw` had no test of its own: three unit tests now drive it through a bare router (an API request
  echoes the resolved version, an unsupported `Accepts-version` is refused with 406 and no echo, a path outside `/api` is not
  versioned).
- **Measured** by `make coverage-db` on `7403e133` (Postgres 18, all runners passed): 94.40% (50,697 of 53,707 lines); domain
  98.16%, datetime 98.03%, migration 95.24%, service 93.23%. **Not re-measured** after these tests.
- **Not done:** the other least-covered service files need a service context, a clock or a network (`tasks/dhcw_roadmaps_apply`
  18.75%, `scheduler` 58.57%, `relay` 60.32%, `controllers/components` 73.73%, `auth/verifier` 74.76%, `snapshots` 75.56%,
  `webhooks` 75.60%); they are the next slices. 100% is not reached and no threshold is set.

### Added — tests for effort categories and status-evidence metrics (2026-11-23)

- `effort::EffortCategory::token` and `parse`, and `status_evidence::Counts::value`, each have a test (about 14 uncovered lines
  before, by the database-free run on `7cc13e33`).
- **Not done:** `tz::set_today_zone` stays untested here, because it writes a process-wide zone that another unit test reads
  as UTC; it is exercised by the database suites. The environment readers are still not tested (RCA-IN-4 slice). Coverage was
  not re-measured after these tests.

### Changed — axa 0.21.0 and axa-test 0.12.0 (2026-11-23)

- `axa` 0.20.1 to 0.21.0 and `axa-test` 0.11.0 to 0.12.0 (`Cargo.toml`, `Cargo.lock`; nothing else moved). No source change was
  needed: the upgrade guide's one compile break is the `axa-test` version, and the service already refuses the old setting
  names (`DATABASE_URL`, `BODY_LIMIT_BYTES`, `HEADER_READ_TIMEOUT_SECONDS`) itself in every environment (`app.rs`).
- **Checked locally (macOS, Postgres 18):** clippy `-D warnings` over the workspace; 1,399 unit and migration tests; 29
  database-free integration tests; 243 request tests and 95 other database tests, all passed.
- **Not done:** axa 0.21 now offers `axa_test::own_process!` and `Settings::renamed`, which could replace the service's own
  `tests/own_process.rs` (61 files, 195 uses) and the renamed-settings table in `app.rs`; both are left as they are, as separate
  changes. Not run: the `keycloak` and `fluvio` features and their container suites, the load test, the restore drill.

### Added — tests for four domain sentences and tokens (2026-11-23)

- `start_control::Refusal::message` (the pool sentence), `approvals::Refusal::message`, `scheduling_rules::Rule::parse` and
  `token`, and `ccpm_estimates::Rule::name` each have a test (11 uncovered lines before, by a database-free `make coverage`
  run on `7cc13e33`: domain 96.28%, datetime 97.66%).
- **Not done:** the other uncovered domain lines are readers of environment variables (`working_time`, `start_control::limit`,
  `ccpm_estimates::configured_rule`, `deployment_moves::default_approver`), which fall back on a bad value (RCA-IN-4). They
  are a separate slice (validate at start-up), not tested by setting the environment. The coverage figures were not
  re-measured after these tests, and the service crate and the database suites were not measured.

### Changed — the tests run under cargo-nextest (2026-11-23)

- `.config/nextest.toml` (profiles `default`, `ci` and `db`) and CI: the unit tests, the migration tests, the database-free
  integration binary, both database groups and the restore drill's seeding and suite run with `cargo nextest run` (the
  action is the one already pinned for zizmor). The `db` profile puts the whole `main` binary in a test group of one thread,
  which is what `--test-threads=1` did. The documented gates (`AGENTS.md`, the Makefile, spec §11) say nextest; `cargo test`
  still runs the same tests.
- **Checked locally (macOS, Postgres 18):** 1,395 unit and migration tests passed (1 skipped, as before); the database-free
  binary passed 29 (339 skipped); and the database suites passed in full, 243 request tests and 95 others, with no failure.
  The filters select the same 339 ignored tests as before (243 + 95, and `load_test` left out).
- **Not faster by itself:** the request suites took 659 s in nextest, about what they took in CI under `--test-threads=1`
  (12.4 minutes including compiling). The gain is that a binary can now be split by test (`--partition`), which is the
  next step. Not done here: splitting the database suites across CI jobs, and any change to the coverage job (tarpaulin runs
  `cargo test`). Not run: the CI jobs with the new steps; the first push is their test. Doctests are not run by nextest
  and never were. `own_process!` still re-launches the binary for each test that uses it; under nextest that is a second
  process that is no longer needed (nextest sets `NEXTEST`), and skipping it is a possible saving, not made.

### Changed — team utilization reports no figure instead of a bound; `Figure` is deleted (2026-11-23)

- `spec/rust-checked-arithmetic` (RCA-DECL-6, RCA-IN-6, RCA-INT-4): `effort::utilization`, `team_utilization` and
  `group_utilization` return `Option` (`None` when a sum or `declared − non-working` does not fit); the utilization route
  answers `500` through `or_overflow`. With that, no site uses `Figure::total_*`, so `domain/src/figures.rs`, its
  tests and its re-export are deleted. The unsigned count differences became `checked_sub(..).unwrap_or(NAMED_ZERO)`
  (FIG-2, a constant per site: `NONE_DROPPED`, `NO_ROWS`, `NO_OPEN_WORK`, `NOTHING_REMAINING`, `LOWEST_LEVEL`);
  `status_updates` answers `500` and `tba::percentile` returns `None` where a negative count would mean inconsistent
  inputs.
- Not done: `Iterator::sum`, `product`, `unwrap_or_default` and `clamp` are still not banned (the module-by-module
  adoption, RCA-ENF-3); `arithmetic_side_effects`, `as_conversions` and `indexing_slicing` are not enabled; the RCA-ENF-5 grep
  for unwrapped checked results is not in CI; the `500` paths are untested end to end (database-gated).

### Changed — heatmap, phase and payback figures report no figure instead of a bound (2026-11-23)

- `spec/rust-checked-arithmetic` (RCA-DECL-6, RCA-IN-6): `capacity_heatmap::verdict` and `linked_verdict`,
  `phase::durations` and the payback `crossing` in `viability` return `Option`; the heatmap and phase routes answer `500`
  through `or_overflow`. The heatmap's `supply - demand` was a plain subtraction (a release panic on overflow) and is now
  `checked_sub`. Tests: `figures_that_overflow_give_no_reading`, and `durations_report_every_phase` asserts `None` for spans that
  do not total.
- Not done: team and group utilization in `effort` (three `Figure` sums and `total_sub`; an overflow needs a way to say
  "out of range" in `Unavailable`, which the UI maps and translates), and the unsigned count differences (FIG-2:
  `handling_marks`, `status_updates`, `cohort`, `gauges`, `report_schedules`, `product_flow`, `engineering`), which each
  need a stated reason. The `500` paths are untested end to end (database-gated).

### Changed — benefit and baseline totals in the controllers answer 500 instead of a bound (2026-11-23)

- `spec/rust-checked-arithmetic` (RCA-DECL-6, RCA-IN-6): the per-currency benefit target and realized totals in the board
  pack, regulator extract and technology-benefits routes, the realized amounts in the board pack, and the baseline total
  in the tolerances route use `checked_add` and answer `500` through `or_overflow`. The regulator extract handler got
  `#[expect(clippy::too_many_lines)]`.
- Not done: `phase`, `capacity_heatmap`, `viability`, team utilization (about 12 `Figure` sites in the domain crate) and the
  unsigned count differences (FIG-2). The `500` paths are untested end to end (database-gated).

### Changed — time-analysis stored times are range-checked, and its sums are proven (2026-11-23)

- `spec/rust-checked-arithmetic` (RCA-IN-1, RCA-EXC-2, RCA-DECL-6): `tba::check_times` refuses a board whose stored
  times (task created and done, each transition, the as-of time) fall outside 1970 to 2100 (`MAX_EPOCH_MS`), with a `500`
  from `analyze_board` and the single-task analysis; with that, the 20 `Figure` sums and differences of spans inside `tba`
  are plain operators, each commented with the proof. `history_window` returns `Option`, `throughput_history` returns
  empty for a window past an `i64`, the batch and items forecasts return a `reason` for an out-of-range history or period
  count, and the cumulative-flow, period and history-window arithmetic in the `tba` and governance controllers, and the
  per-person absence minutes in the effort controller (`Iterator::sum` before, which panics on overflow in release), use
  `checked_*` and answer `500`.
- **Behaviour change:** a task or transition stamped outside 1970 to 2100 now makes the time-analysis routes and the
  flow-metrics refresh answer `500` (the refresh fails as a whole, not for that board alone). Before, such a value was
  summed and displayed.
- Not done: the plain operators are justified by a comment, not by an `#[expect]` (the `arithmetic_side_effects` lint is not
  enabled), so a wrong proof would show only as the release overflow panic. `.max(0)` and `clamp` on spans from
  out-of-order stored times (a transition before creation reads as zero, not as corrupt) remain. About 20 `Figure` sites
  remain: the oversight and insights benefit sums, tolerances, `phase`, `capacity_heatmap`, `viability`, team
  utilization, and the unsigned count differences (FIG-2). Only the range check's unit tests exist; the `500` is untested end
  to end (database-gated).

### Changed — scenario sums report no figure instead of a bound (2026-11-23)

- `spec/rust-checked-arithmetic` (RCA-DECL-6, RCA-IN-6): `strategy::evaluate_scenario`, `generate_scenario` and `frontier`
  return `Option`, `None` when a planned total, the exposure or alignment total, or the remaining budget does not fit its
  type; the scenario evaluate, generate, frontier and compare routes answer `500` through `or_overflow`. The remaining
  budget was a plain `cap - cost`, and the exposure and alignment totals were `Iterator::sum`, both of which now panic on
  overflow in release (`overflow-checks`); they are `checked_sub` and `try_fold(checked_add)`. Test:
  `amounts_that_overflow_give_no_evaluation`.
- Not done: `tba` (about 25 sites), `capacity_heatmap`, `phase`, `viability`, `engineering`, `product_flow` and team
  utilization still use `Figure`. `Iterator::sum` elsewhere still panics on overflow in release until it is banned
  and replaced (RCA-AGG-1). The `500` paths are untested end to end (database-gated).

### Changed — benefit, value and earned-value sums report no figure instead of a bound (2026-11-22)

- `spec/rust-checked-arithmetic` (RCA-DECL-6, RCA-IN-6): `benefit_validation::group` and `value::roi` return `Option`
  (`None` when the stored amounts do not total within an `i64`); the earned-value controller's actual-cost, labour and
  estimate-at-completion sums and the ROI route's investment and realized sums use `checked_add` and answer `500`
  through `or_overflow`. `unvalidated_claim_minor` now uses `checked_sub` for `claimed − validated`, which was a plain
  subtraction. Tests: `amounts_that_overflow_give_no_grouping`, and `extreme_values_are_total` now asserts no ROI for
  values that overflow.
- Not done: `strategy` (scenario evaluation and generation, the controller's budget-line totals), `tba`,
  `capacity_heatmap`, `phase`, `viability`, `engineering`, `product_flow` and team utilization still use `Figure`
  (about 40 sites). The `500` paths are untested end to end (database-gated).

### Changed — forecasts and earned-value totals report no figure instead of a bound (2026-11-22)

- `spec/rust-checked-arithmetic` (RCA-DECL-6, RCA-IN-6): `financials::forecast`, `rollup_forecast` and
  `Baseline::remaining_planned_minor`, `earned_value::bac` and `evm::add` return `Option` and are `None` when a total
  does not fit an `i64`; the financials, funding, earned-value and portfolio routes answer `500` through
  `or_overflow`. A test, `amounts_that_overflow_give_no_forecast`, covers the forecast and roll-up; the unit tests of
  small amounts go through local wrappers.
- Not done: `earned_value::block` returns `None` both for a baseline with no periods and for one whose budget overflows,
  so a caller cannot tell them apart (the overflow is not a `500` there). The sums in the earned-value controller
  (`budget_ac`, `labour_ac`, the slot totals), `benefit_validation`, `strategy`, `value`, `tba`, `capacity_heatmap` and
  team utilization (about 50 sites) still use `Figure`. The `500` paths are untested end to end (database-gated).

### Changed — the budget variance reports no figure instead of a bound (2026-11-22)

- `spec/rust-checked-arithmetic` (RCA-DECL-6, RCA-IN-6): `insights::variance_by_currency` and `group_report` return
  `Option`, `None` when a per-currency total or `planned − actual` does not fit an `i64`. `controllers::or_overflow`
  turns that into a `500` (logged with the figure's name) in the executive health, financial variance and exposure,
  alignment, board pack, regulator extract and grouped-report routes; `rag_by_pid` returns a `Result`; the estate
  snapshot returns a `sqlx` protocol error. A new test, `amounts_that_overflow_give_no_figure`, covers the domain side.
- Not done: the remaining `Figure::total_add` / `total_mul` / signed `total_sub` sites (about 65: financials, evm,
  earned value, benefit validation, strategy, value, tba, capacity heatmap, team utilization). The `500` paths are untested
  end to end (database-gated). Two handlers got `#[expect(clippy::too_many_lines)]` for the extra `?` lines.

### Changed — the effort roll-up reports no total instead of a bound (2026-11-22)

- `spec/rust-checked-arithmetic` (RCA-DECL-6, RCA-IN-6): `effort::totals` returns `Option<EffortTotals>`, `None` when a total
  of the stored minutes does not fit an `i64`; `GET /api/plans/{pid}/effort` then answers `500` instead of a total at
  `i64::MAX`. One test now asserts `None` (it asserted the bound).
- Not done: `team_utilization` and `group_utilization` still sum with `Figure::total_add` (an overflow there needs a way
  to say "out of range" in `Unavailable`, which the UI maps), and the other roughly 55 `total_add` / `total_mul` sites.
  The `500` is untested end to end (database-gated).

### Changed — checked-arithmetic enforcement: clippy bans, release overflow checks, CI grep (2026-11-22)

- `spec/rust-checked-arithmetic` (RCA-ENF-2, RCA-ENF-4, RCA-ENF-5): `clippy.toml` now bans `core::num::Saturating`,
  `core::num::Wrapping`, `Duration::from_secs_f64` and `from_secs_f32`, `Instant::duration_since` and
  `Instant::saturating_duration_since`; the release profile has `overflow-checks = true`; and CI's API job fails on
  `saturating_*`, `wrapping_*` or `overflowing_*` anywhere in `src`, `domain/src`, `datetime/src` and `migration`
  (the last `wrapping_*` was the property-test generator in `leveling.rs`, now the vetted `schedule_risk::Rng`).
- Not done: `Iterator::sum` and `product` (59 hits in the domain crate alone, RCA-AGG-1), `Option::unwrap_or_default`
  (28 in the domain crate; about 211 in the workspace) and `Ord::clamp` (14 in the domain crate) are **not** banned, because the code
  still uses them and `-D warnings` would fail; that is the module-by-module adoption (RCA-ENF-3). The ENF-5 grep for
  unwrapped checked results, `arithmetic_side_effects`, `as_conversions` and `indexing_slicing` are not enabled.
  `overflow-checks` was not benchmarked. The CI step was not run in CI yet (the grep was run locally and finds nothing).

### Changed — the simulations' generator comes from `rand_pcg`, not hand-written wrapping code (2026-11-22)

- `spec/rust-checked-arithmetic` (RCA-INT-4, RCA-EXC-3): `schedule_risk::Rng` (also used by the cost and joint risk
  simulations) was xorshift64* with a SplitMix64 seed, written with `wrapping_add` and `wrapping_mul`. It is now `rand_pcg`
  0.10 (`Pcg64`) with `rand_core` 0.10, two new direct dependencies of the domain crate that were already in
  `Cargo.lock` (via `rand`), so no new version enters. `cargo deny check` passes.
- **Behaviour change:** a seed gives a different (equally repeatable) stream, so a stored or documented result for a given
  seed will differ slightly. The unit tests that passed before still pass; none pinned a stream.
- Not done: `domain/src/leveling.rs` test code still has a `wrapping_mul` LCG (tests may, RCA-EXC-5); `tba::forecast`
  has its own small generator, not surveyed for this rule. The percentiles were not compared before and after.

### Changed — an invalid numeric setting stops start-up (2026-11-22)

- `spec/rust-checked-arithmetic` (RCA-IN-4, RCA-IN-2): `settings::validate` checks nineteen numeric environment settings
  at `App::context`; one supplied outside its range or not a whole number refuses to start and names the setting
  (service spec SET-1). Before, each reader silently used its default, the nearest bound or "off".
- **Behaviour change:** `BULK_TTL_HOURS=0`, `SCHEDULER_MINUTES=hourly`, `RATE_LIMIT` counts of `0` and the like no longer
  start the service. Blank still means absent.
- Not done: the ranges are mine and wide, and need the maintainers' review. The readers still contain their old
  `unwrap_or(default)`, now reachable only for an absent value; their `filter`, `max(1)` and "unparsable" doc comments
  were not rewritten. String and boolean settings, and settings read with other names (the `*_ENV` constants of other
  modules), were not surveyed. The `unwrap_or` in `ttl()` was not changed. No test starts the service with a bad setting.

### Changed — overflowing guards, periods and counters are errors, not bounds (2026-11-22)

- `spec/rust-checked-arithmetic` (RCA-DECL-6, RCA-IN-4, RCA-P-10): FIG-1 (a total past its type is reported at the bound)
  is withdrawn in the service spec, because a total past its type means its inputs were invalid. Thirteen sites now
  fail instead: the work-limit guards of cost, joint and schedule risk refuse a product past `usize`; the snapshot and
  scheduler tickers stay off, with an error log, when the period overflows; the reindex stops at an offset past `i64`;
  the search page end is an error; the bulk and attachment body ceilings are the cap when cap + 64 KiB overflows; the
  cumulative-flow step ends at the window's end; an idea's vote and a baseline's version answer `422` at their
  maximum; `wpm_bridge::milli_of_centi` returns `Option<i64>` and an overflow is an unknown supply figure.
- Not done: the money, minute and millisecond sums (about 90 `Figure::total_add`, `total_mul` and signed `total_sub`
  calls in the domain and service) still report the bound; each needs its own `Result` or unknown, so they come in
  later slices. The environment readers that fall back to a default for an invalid setting (RCA-IN-4) are untouched.
  Verified: lib tests and clippy; no test of the ticker's refusal, the reindex stop or the `422`s (database-gated).

### Changed — a supplied figure outside its range is refused, not clamped (2026-11-22)

- `spec/rust-checked-arithmetic` (RCA-IN-2, RCA-IN-3, RCA-IN-5, RCA-DECL-6, RCA-P-10): nine `clamp` calls on request
  figures now answer `422` naming the figure and range when the figure is supplied outside it, and take the stated
  default only when it is absent (`controllers::within`): `limit` on email deliveries, webhook deliveries, the issue
  register, announcements and the two verify endpoints; `review_days`; `months` on technology flow and DevOps metrics.
  `trials` of `0` is refused on both forecast endpoints, and the forecasts report a `reason` for out-of-range trials
  instead of clamping. Break-glass `expires_at` returns `None` outside 1 to 240 minutes (`problems` already refused them
  first). **Behaviour change:** `?limit=0`, `?limit=9999`, `?months=99` and the like were answered with a capped or raised
  figure and are now `422`. Two tests asserted the capping (`the_limit_is_clamped_at_both_ends`,
  `trials_are_clamped_rather_than_trusted`, and the `expires_at` cases for 10 000 and -3 minutes); they now assert the
  refusal, as the spec change requires.
- Not done: `clamp` on computed figures (`okr`, `fever`, `prioritization`, `schedule_risk` correlation, `deescalation::window`,
  `bulk::progress_percent`, `product_flow::flow`, `tba::outputs`), on stored or imported values (`earned_value::manual_bp`,
  `mspdi` percent complete, `insights` probability and impact, `value` rank), and the `min`/`max` bounds on external
  figures are still there. The `RCA-ENF-2` `clippy.toml` is not set. The database suites were not run, so the request-level
  `422` (including `tests/requests/oversight.rs`) is untested end to end.

### Changed — totals use declared bounds, not `saturating_*` (2026-11-22)

- `spec/rust-checked-arithmetic` (RCA-INT-4, RCA-NONE-2): about 110 `saturating_add`, `saturating_sub` and
  `saturating_mul` calls in the domain and service crates are now `Figure::total_add`, `total_sub` and `total_mul`
  (`domain/src/figures.rs`), each `checked_*` plus `unwrap_or(bound)` and declared in the service spec
  (FIG-1, FIG-2). `Page::fetch` does the same inline (a `const fn`).
- Not done: this renames and declares the existing behaviour; an overflowing total is still reported at its bound, not
  refused. No figure comes near the bound in practice. `clamp` (about 30 uses), the seeded generators' `wrapping_*`
  (`schedule_risk::Rng`, which RCA-EXC-3 wants from a vetted dependency) and `overflowing_*` are untouched; so is the
  `RCA-ENF-2` `clippy.toml`, which would forbid the old names. Verified: domain (870) and service lib tests, clippy
  `-D warnings`; the database suites were not run.

### Changed — no panicking date, time or duration operators (2026-11-22)

- `spec/rust-checked-arithmetic` (RCA-TIME-3, RCA-DOM-3, RCA-AGG-1): the `datetime` crate no longer has `date + duration`,
  `+=`, `-=`, `*`, `/`, unary `-` or `Sum` for `Date`, `NaiveDateTime`, `Timestamp`, `OffsetDateTime` and `Duration`, nor
  the constructors that panicked past the range. `Duration::weeks`, `days`, `hours`, `minutes` and `seconds` take an
  `i32` (never out of range); `Duration::try_*` take an `i64`; `Date::plus_days` and `minus_days`, `checked_neg` and the
  existing `checked_*` replace the rest. `Timestamp::from_timestamp_nanos` returns an `Option`. The crate now denies
  `unwrap_used`, `expect_used`, `panic`, `unreachable`, `todo` and `unimplemented` for non-test code, like the other three.
- About 75 call sites changed. At the edge of the date range a result is now: a stop in a day loop, a skipped item, an
  absent value (JSON `null`), or `422` naming the figure (`date_offset`, `date_before`, `timestamp_offset`,
  `timestamp_before` in `controllers/mod.rs`). Signatures that became fallible: `break_glass::expires_at`,
  `timesheets::monday_of`, `days_of` and `grid`, `status_updates::standing`, `plan_templates::shift`,
  `retention::cutoff`, `financial_year::year_of`. `Job::interval_minutes` is an `i32`. `email.rs` and `sinks.rs` back-off no
  longer use `saturating_pow`. About 55 test and bench lines were rewritten to the checked forms.
- Not done: the other RCA lints and `disallowed-methods` (RCA-ENF-1, RCA-ENF-2), about 2,100 sites, are not denied; about
  110 `saturating_*`, `wrapping_*` and `overflowing_*` and 30 `clamp` uses remain; release `overflow-checks` is not set;
  fallbacks that now stand in a few places (`Date::MAX` or `Date::MIN` for a window past the range, `unwrap_or(0)` in
  calendar code) do not yet cite a declaration (RCA-NONE-3); the new edge behaviour has no dedicated tests, apart from the
  `year_of` range edge and the `checked_neg` pair.
- Not verified: the database-backed suites (`-- --ignored`) were not run. Run: fmt, clippy `-D warnings` on every target,
  1,402 library tests, and the database-free integration tests (after the licence fix).

### Tests — the licence test allows a README symlink (2026-11-22)

- `tests/licence_files.rs`: each `LICENSES/<id>/` may also hold `README.md`, as long as it is a symlink to `index.md` (the
  repository now carries such symlinks). Any other extra file still fails. It was red since the symlinks were added.
- Not done: `spec/licenses/index.md` does not mention the symlink. Not verified beyond the six `licence_files` tests.

### Security — url 2.5.9 for RUSTSEC-2026-0592 (2026-11-22)

- `Cargo.lock`: `url` 2.5.8 to 2.5.9 and `form_urlencoded` 1.2.2 to 1.2.3 (which 2.5.9 needs). `Url::origin()` on nested
  `blob:` URLs overflowed the stack, and `cargo deny` failed CI on it.
- Not done to the usual rule: both crates were published about 40 hours before the lock, inside the 2-day minimum age
  in the maintainer's cargo config, so the lock used `CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow` for this one
  update, at the maintainer's choice. Not verified: the service tests were not rerun on the new versions (CI does).

### Changed — no panic in production code of the service, domain and migration crates (2026-11-22)

- `spec/arithmetic/index.md`: arithmetic must not panic or wrap. The three crates now deny `clippy::unwrap_used`,
  `expect_used`, `panic`, `unreachable`, `todo` and `unimplemented` for non-test code, and the 62 sites that broke it are
  gone: `Metrics::new` returns a `Result` and `Metrics::global()` an `Option` (callers use `Metrics::with`;
  `/metrics.prom` answers 500 if the set or the encoder fails), `auth::verifier()` is an `Option` (no verifier refuses the
  token), `Cursors::random` and `Cursors::of` return a `Result`, the three HTTP clients return a `Result`,
  `financial_year::year_of` returns an `Option` (the funding section answers 422 for a day at the end of the range),
  a mutex that was poisoned by a panic is recovered in `email.rs`, and `migration/build.rs` checks file names at build
  time. An invalid `PROJECT_PORTFOLIO_MANAGEMENT_HANDLING_MARKS` now refuses to start (`App::context`) instead of panicking at
  first use. Two tests added (`epoch_is_the_first_monday_of_1970`, the `year_of` range edge).
- Not done: the `datetime` crate still has its 27 panicking sites (operators and constructors; removing them touches
  about 200 call sites) and is not denied; about 480 index and slice sites remain in the service, domain and
  datetime crates, with `indexing_slicing` and `arithmetic_side_effects` not yet denied; no panic-catching layer on the
  service; the `rag_counts`-style counters still use a bare `+= 1`.
- Not verified: the database-backed suites (`-- --ignored`) were not run, including the ones that read
  `Metrics::global().unwrap()` after this change; the handling-mark refusal at start-up has no test; the no-verifier,
  no-metrics and no-client branches are not exercised (they are not expected to be reachable).
  Run here: fmt, clippy `-D warnings` over every target, 1402 library tests, the 29 database-free integration tests.

### Tests — coverage expansion in progress (2026-11-20)

- Added focused unit and database coverage across the datetime and domain crates, migrations, authentication,
  caching, automation, relays, streaming, webhooks, truncation, canvas, collaboration, CPM, governance, oversight,
  strategy, scheduled jobs, processes, outbox/audit, live route handling, and the installed operator CLI.
- The latest complete database trace map is **94.11% (50,022/53,154)**; all runners passed. The CLI test was added and
  passed after that measurement. **Not done or verified:** 95% was not reached (475 lines remained before measuring
  the CLI test); the CLI coverage run was stopped during compilation; clippy was not rerun; the database-free
  integration gate's licence census found 18 pre-existing `.claude/worktrees/*/LICENSE.md` files outside `LICENSE/`
  (its other 25 tests passed); no threshold was added; feature-gated, load and mutation tests were not run.

### Security — CF-8: the OKR and skill-gap reads keep a private plan out (2026-11-19)

- The plan guard returns `404` to non-members on `GET /api/plans/{pid}/okr` and `…/skill-gap`. Members and
  administrators get `200`. Linking an objective to a private plan leaves the organisation-wide key-result
  and check-in responses identical. The database test is `private_routes::the_okr_and_skill_gap_reads_keep_a_private_plan_out`.
  Handling marks, canvas promotion and live worker-service calls were outside this verification.

### Security — lettre 0.11.24 for RUSTSEC-2026-0560 to 0565 (2026-11-18)

- `lettre` 0.11.23 had six advisories published on 18 November: a STARTTLS reply injection that lets a man in the middle
  forge SMTP replies, SMTP command injection through a bare CR or LF (missing dot-stuffing), mail for an address with a
  quoted local part sent to a different address, and two denial-of-service panics (an `EHLO` line of white space, and
  CR or LF in a display name). 0.11.24 fixes all six; `cargo deny --all-features check` is clean again.
- **Publish-age exception, approved by the user on 2026-11-18:** 0.11.24 was published 2026-11-17 16:58 UTC, inside the
  2-day minimum. Only `lettre`'s version and checksum changed in `Cargo.lock`; a plain re-resolve would also have
  re-picked `windows-sys`, `socket2` and `getrandom` for unrelated crates, so it was not used. A normal locked build
  accepts the lockfile.
- Tested: clippy (all targets, all features), the email unit tests, `cargo deny`. **Not verified:** sending through a
  real SMTP server, and whether any message was ever affected (the service sends to the addresses its operators
  configure).

### Fixed — the coverage job's database runs get 30 minutes (2026-11-18)

- `tarpaulin-db.toml`'s `timeout` is for a whole run, not one test, and the instrumented request suites took over 10
  minutes on a GitHub runner, so the coverage job stopped at 600 s ("Timed out waiting for test response") on its
  second run, part-way through `requests::`. The two database runs now have 1,800 s. The tests themselves passed in the
  `api-db` job. **Not verified:** the next run's time.

### Changed — the codes and fields a screen reads (NC-1 slice 12 part a, 18 November 2026)

Service spec, "Codes and fields a screen reads (NC-1 slice 12, part a)", is the contract for each item.

- **`threshold_kind` on every delivery exception** (`GET /api/exceptions` and the other answers built the same way):
  `confidence_red_packs`, `forecast_past` or `p80_cap` for one a threshold opened or joined, null for one opened by
  delivery confidence. The column was stored (EX-7) but not returned. Tests: `tests/organizations.rs`,
  `tests/delivery_confidence.rs`. **Not changed:** there is still no `GET /api/exceptions/{pid}`.
- **Each refusal its own code.** `POST /api/scorecards`: 409 `conflict` becomes `scorecard_name_taken` (a name taken)
  or `tracker_scorecard_taken` (another scorecard is the tracker's). The proposal pipeline: 422 `unprocessable` becomes
  `proposal_status_refused` (wrong status, on `submit`, `review`, `approve`, `reject` and `promote`) or
  `tradeoff_required` (approving an external ask with no named trade-off; the rule is now
  `governance::needs_named_tradeoff` in the domain crate). Statuses and `detail` text are unchanged.
  `POST /api/proposals/{pid}/approve` gains a hand-written OpenAPI operation naming both. Tests:
  `only_an_external_ask_needs_a_named_tradeoff`, `tests/organizations.rs`. **Breaking** for a client that matched
  the old codes; none in this repository did. **Not changed:** the other 422s of the proposal routes (a bad body,
  `PUT …/tradeoff`'s refusals) keep `unprocessable`.
- **`start_refused` carries its reasons as fields.** The 422 from `PUT /api/plans/{pid}/phase` adds the problem's
  `errors` member, `{ refusals, queue_position }`, in the shapes of `GET /api/plans/{pid}/start-check` (`limit_reached`
  with `in_delivery` and `limit`; `constraint_pool_over` with `pool` and `months`); the English `detail` is unchanged
  and now built by `start_control::Refusal::message` in the domain crate. Tests:
  `a_refusal_carries_its_reason_as_a_code_and_its_numbers`, `tests/organizations.rs` (the limit case). **Not
  verified:** the `constraint_pool_over` case through the route (the domain test covers its shape).
- **The de-escalation tracker names who acted.** `GET /api/deescalation` returns `set_by` on the level and the level
  history, and `recorded_by` and `recorded_on` on criterion evidence, as stored. Checked first: both people columns are
  in `governance/personal-data-inventory.csv` and covered by the data-subject tools, and other reads already return
  such references (an exception's `opened_by` and `decided_by`). The director pack's copy of the tracker
  (`pack_section`) removes them. Test: `tests/organizations.rs`. **Not done:** the references are token subjects, not
  names; the service holds no directory to turn one into a name, so a screen shows the reference (the same limit as a
  confidence assessment's assessor).
- **A KPI made from the scorecard template keeps the measure's key.** Migration `20261118000116_kpi_template_key` adds
  `kpis.template_key` (nullable, checked to a lower-case key; a down file drops it); `from-template` stores it, and every
  KPI answer returns it (`GET /api/kpis`, `/api/kpis/{pid}`, `/api/scorecards/{pid}`, the tracker). Chosen over
  translating the template in the service: the service answers in English, a client names a measure from its own
  catalogue by key, and the column is the small honest fix. Tests: the domain template test checks every key fits,
  `tests/organizations.rs` reads the key back. **Not done:** KPIs made from the template before this migration have
  no key (nothing is backfilled: a name match could be wrong); the template answer's `name` stays English; the plan
  templates' starter names and text are English too (BR-13), untouched.
- **The ledger trace's untraced reason as a code.** `money.untraced_reason_code` (`no_readable_line`, `not_on_a_line`,
  `lines_over_plan`, or null) beside the English `untraced_reason`, both from `ledger::untraced_reason` in the domain
  crate. Tests: `untraced_money_says_why_as_a_code`, `tests/organizations.rs` (`not_on_a_line`). **Not verified:** the
  other two codes through the route (the domain test covers them).

### Added — test coverage with cargo-tarpaulin, and its baseline (2026-11-18)

- **Tool and engine.** cargo-tarpaulin 0.37.6 (published 2026-11-05, past the two-day publish age; installed with
  `--locked --version`), LLVM engine on macOS and Linux: macOS has no other, the figures then compare, and the
  `own_process!()` suites run tests in child processes, each of which LLVM's runtime profiles (`%m-%p`) where ptrace
  would need `--follow-exec`.
- **Configuration.** `tarpaulin.toml` (read by `cargo tarpaulin` itself): two runs merged into one report, `--workspace
  --lib` and `--test main`. `tarpaulin-db.toml` (`--config`): the same and the two database runs split as `api-db`
  splits them (`requests:: --ignored --test-threads=1`; `--ignored --test-threads=1 --skip requests:: --skip
  load_test::`). Every run builds into `target/tarpaulin` with `skip-clean` (tarpaulin's default deletes
  `target/debug` before each run). Left out of the denominator, each with its reason in a comment: `tests/*`,
  `domain/tests/*`, the three `benches/` directories, `fuzz/*`, `migration/build.rs`, the generated
  `src/openapi_bodies.rs`, the unit-test module files `src/auth/tests.rs`, `src/auth/area_tests.rs`,
  `src/tba/tests.rs` and `src/datetime/golden.rs`, and `target/*`. Reports (HTML, lcov, JSON) go to
  `target/coverage/`.
- **Commands.** `make coverage` and `make coverage-db` (this directory's `Makefile`), each followed by
  `../scripts/coverage-summary.py` (totals by crate; `--least N` for the least-covered files, `--markdown` for CI).
- **CI.** A `coverage` job in `ci.yml`: Postgres 18 as in `api-db`, `cargo tarpaulin --locked --config
  tarpaulin-db.toml`, the summary printed and added to the job summary, `target/coverage` uploaded as `coverage-api`.
  No `fail-under`; not in `ci-ok` (COVERAGE.md says why). Actions pinned by SHA as the other jobs are.
- **Test.** `tests/coverage_config.rs` (DB-free, in `tests/main.rs`): every run section of both files sets the LLVM
  engine, `skip-clean` and `target/tarpaulin`, and excludes exactly the same files, and every excluded path but
  `target/*` exists.
- **Baseline** (`COVERAGE.md`, 2026-11-18, macOS, a throwaway database): with the database suites 91.9% (48,968 of
  53,272 lines; domain 96.3%, service 91.2%, controllers 92.0%, migration 88.3%, datetime 73.8%); without them 33.7%
  (controllers 3.8%). `make coverage` took 4 minutes with the instrumented build, `make coverage-db` 9 minutes 46
  seconds after it.
- **Not done:** a threshold; the tests COVERAGE.md says are most needed; coverage of the `keycloak` and `fluvio`
  features, the container and broker suites, `load_test` and doctests; branch coverage (tarpaulin has none). **Not
  verified:** the CI job itself (not yet run on GitHub), and so its run time on a runner.

### Changed — the benchmarks where their code lives, and the datetime crate's calendar arithmetic cheaper (2026-11-18)

- **Bench layout.** Before: `benches/service_bench.rs` (the request path) and `benches/calculation_bench.rs` (the
  engines, the row structs' JSON and the date work), both in the service crate, so measuring a pure engine compiled
  axum, axa, sqlx and the whole service. After:
  - `domain/benches/calculation_bench.rs` (`cargo bench -p project-portfolio-management-domain --bench
    calculation_bench`): `schedule_risk`, `cost_risk`, `leveling`, `schedule_health`, `mspdi`, `earned_value`, and the
    `timestamps` rows of the domain modules (Jira and flexible date parsers, ISO weeks, months, business-day index,
    report schedules, financial years, absence expansion). Dates are read with `Date::parse_from_str(s.trim(),
    "%Y-%m-%d")`, exactly what `plan_templates::full_date` (a service function) does, so the fixtures are unchanged.
  - `datetime/benches/datetime_bench.rs` (`cargo bench -p project-portfolio-management-datetime --bench
    datetime_bench`): `timestamps/decode_iso_dates_1000`, `encode_iso_dates_1000`, the two `rfc3339_instants_1000`
    rows and `full_date_1000` (moved), and the new `date_ops` and `duration_ops` groups: weekday, day steps inside
    and across a month, `Date - Date`, `monday_of`, the seven days of a week, `from_isoywd_opt`, `iso_week`, month
    steps, `from_ymd_opt`, a month's last day, ordinal, `succ_opt`/`pred_opt`, comparison and a holiday lookup, each on
    one date and on a thousand, with jiff's own weekday, day step and difference beside them for attribution.
  - `benches/service_bench.rs` gains the `timestamps` group of `plans`, `tasks` and `audit_logs` row JSON.
  Every benchmark ID is unchanged. `criterion` 0.8 (locked at 0.8.2, `html_reports`) is a dev-dependency of the
  domain and datetime crates too; `[[bench]]` entries moved with the files. The raw-pool census (`src/db.rs`) now also
  reads `domain/benches` and `datetime/benches`. The Dockerfile copies `domain/` and `datetime/` whole, so their
  `benches/` come with them (its comment says so).
- **Faster calendar arithmetic, nothing observable changed** (`datetime/src/date.rs`). `Date::weekday` reads jiff's
  weekday (computed from year, month and day) instead of going through a Hinnant day number; the private day number,
  `days_since` and the cross-month branch of `add_days` use jiff 1.0's day numbers (Neri-Schneider) through
  `duration_since` and `checked_add`. A step jiff refuses because it is longer than jiff's range of day numbers (from
  -9999-01-01 across the whole range) is retried through the absolute day number, so it still lands. Measured old
  and new alternately (BENCHMARKS.md): `weekday` 0.30 times its old time, a cross-month step 0.50, `from_isoywd_opt`
  0.62, a month's last day 0.30; in the domain functions, `report_schedules::next_after` monthly 0.38, the
  business-day index 0.56, `calendars::expand_absences` 0.64, an ISO week to its days 0.85.
- **Tests.** `jiff_day_numbers_agree_with_the_algorithms_they_replaced_on_every_date` keeps the old Hinnant
  algorithms as references and checks the day number, `from_epoch_day`, the weekday and `days_since` on every one of
  the 7.3 million dates from -9999-01-01 to 9999-12-31, day steps of ±1, ±7, ±30, 365, -366 and ±10,000 on every
  eleventh date and every date within 20,000 days of either end, and steps off both ends. It takes about 7 seconds in
  a debug build. The golden tests (`src/datetime/golden.rs`) and the crate's other tests pass unchanged.
- **Not done:** the same-month step is about 0.4 ns a date slower in the new build (inlining; `days_of_week` 1.12,
  `add_one_day` 1.22), and an ISO week to its seven days is still about twice chrono's. The service's
  `service_bench` still holds groups (`cpm`, `validation`, `merge`, `capacity_rollups`, `public_roadmap`,
  `dhcw_import`) that reach only domain code; they were left where they are, as the request path. **Not verified:** on
  a quiet machine (load 10 to 20 for every run); against chrono on the new code (chrono is no longer in the tree).
- **Fixed on the way:** `Date::checked_add_days(Days::new(i64::MAX as u64))` panicked with an overflow in a debug build
  (the same-month check added unchecked); it is `None`, as a release build already gave.

### Added — a milestone's `signoff` names every required organization (EX-4, 2026-11-18)

- The `signoff` object on `GET /api/milestones` and `GET /api/milestone-signoffs` gains `required`: every organization
  the milestone requires (`organization_pid`, `name`, `signed_on`, null while outstanding), in the stored order.
  `PUT …/signoff-required` replaces the whole set, and `outstanding` drops an organization once it signs, so until now
  no client could show the set or replace it without dropping one that had signed. Spec, "Milestone sign-off by partner
  organizations (EX-4)"; the OpenAPI description says it. Tests: `the_required_set_is_kept_whole_signed_or_not`
  (domain), and `tests/organizations.rs` checks the set once one has signed.
- **Not changed:** the order is the stored order, which is not the order the request gave (the set is de-duplicated
  through a hash set). **Not verified:** the field on `GET /api/milestones/{pid}`, which is built the same way.

### Changed — from `chrono` and `chrono-tz` to `jiff` 1.0, with nothing observable changed (2026-11-17)

- **Why:** RUSTSEC-2026-0543 (chrono) and RUSTSEC-2026-0555 (chrono-tz), unmaintained. The service's own code, sqlx's
  `chrono` feature, schemars' `chrono04` feature and `chrono-tz` are gone; so are `phf` and `phf_shared`, which only
  chrono-tz used. `cargo tree -i chrono -e normal` prints nothing; with `--all-features` it prints only `fluvio`.
- **A fourth workspace crate, `project-portfolio-management-datetime` (`datetime/`),** holds the types, over jiff:
  `Timestamp` (was `DateTime<Utc>`), `OffsetDateTime` (was `DateTime<FixedOffset>`, the `timestamptz` column type, so
  `models::_entities::DateTimeWithTimeZone`), `Date` (`NaiveDate`, and the `Date` alias), `Duration` (`TimeDelta`),
  `Days`, `Months`, `Weekday`, `IsoWeek`, `NaiveDateTime`, `NaiveTime`, `LocalResult` and `Tz` (`chrono_tz::Tz`). They
  keep chrono's method names where the service called them, so 215 files changed mostly in their imports. The service
  and the domain crate both name them `crate::datetime::…` (the service's `src/datetime/mod.rs` and the domain's
  `lib.rs` re-export the crate); the domain crate uses it without its `sqlx` feature, so it stays free of sqlx (root
  spec §8.3c). Service spec §8, "Dates and times", is the contract.
- **Golden tests first.** `src/datetime/golden.rs` (14 tests, written on chrono 0.4.45 and chrono-tz 0.10.4 and
  committed before any type changed) passes unchanged on jiff; only its helpers, the lines that name the types, were
  edited.
- **The serde helpers and readers** (`datetime/src/`): `instant.rs` and `date.rs` serialize as chrono did (`Z` for a
  zero offset for both instant types, the fraction in groups of three, the offset to the minute rounded to the
  nearest, years outside 0..=9999 with a sign) and give the same `Display`, `Debug`, `to_rfc3339`, `to_rfc3339_opts` and
  serde `expecting` messages; `parse.rs` is a port of chrono's relaxed RFC 3339 reader (request bodies, `str::parse`),
  its strict one (`parse_from_rfc3339`, query parameters), its `NaiveDate` reader and its `%Y %m %d %H %M %S %.f %#z`
  patterns (`%Y-%m-%d`, `%d/%m/%Y`, the database's text form), with chrono's order of checks and its error messages;
  `format.rs` writes the `%Y %m %d %H %M %S` patterns the service uses; `schema.rs` gives the inline
  `{"type":"string","format":"date-time"}` / `"date"` schemas of schemars' `chrono04` (its `jiff02` feature is for jiff
  0.2); `postgres.rs` (feature `sqlx`) encodes `timestamptz` (microseconds since 2000, sub-microsecond digits dropped
  toward zero) and `date` (days since 2000) as sqlx's `chrono` feature did, by OID, with the same text decoding;
  `zone.rs` reads zones only from jiff's bundled database (`TimeZoneDatabase::bundled()`) and matches names exactly.
- **Checked against chrono in a scratch crate outside the repository** (depending on chrono 0.4.45, chrono-tz 0.10.4
  and this crate, so chrono is not a dev-dependency here): 28.4 million comparisons, no unexplained difference.
  Random and mutated text through every reader (relaxed, strict, date, the three patterns, serde, non-string JSON);
  random instants with random offsets through JSON, `to_rfc3339`, `to_rfc3339_opts` (every form, with and without
  `Z`), `Display`, `Debug`, the seven patterns, unix counts, sub-second parts, fields and round trips; date arithmetic
  (months both ways, days both ways, a duration's whole days, differences, weekdays, ordinals, ISO weeks and
  `from_isoywd_opt`, days from CE both ways, `succ`/`pred`, `with_day`/`with_month`, leap years); durations (every
  count, `Debug`, `Display`, `*`, `/`, `to_std`, `abs`); and every zone's offset at 2,900 instants from 1800 to 2100
  and its civil-time lookups (gaps and folds). Two bugs this found were fixed before commit (an ISO week's `Debug`
  padding, and a day count past 2.9 million days that jiff takes in one step).
- **Where behaviour could have differed, and what was chosen:** month arithmetic clamps the day, as chrono did (ported,
  not jiff's spans); a `Duration` added to a date moves it by whole days toward zero; `Date - Date` is whole days;
  `num_days`/`num_hours`/… truncate toward zero; `timestamp`, `timestamp_millis` and `timestamp_micros` round down
  before 1970 (jiff's `as_millisecond` truncates; floor is computed instead); a `Duration` keeps chrono's range
  (`i64::MAX` milliseconds) and its `/` keeps chrono's rounding of a sub-nanosecond quotient; `OffsetDateTime`
  compares and hashes by instant, across both types, as chrono did; a zone gap is `LocalResult::None` and a fold is
  `Ambiguous(earlier, later)`, as chrono-tz gave (`planner::day_window` walks a gap in 15-minute steps as before);
  zone names are case-sensitive (jiff's lookup is not); a zone's `Debug` and `Display` are its name and its parse error
  is `failed to parse timezone`, as chrono-tz's; `Weekday`'s `Display` pads like chrono's. Each is pinned by a test in
  `datetime/src/` or `src/datetime/golden.rs`.
- **The unavoidable differences** (jiff cannot represent them; documented in service spec §8): a leap second (`:60`) is
  read as `:59` with its fraction (chrono kept `:60`); a year outside -9999..=9999, or an instant within about a day of
  those ends, is out of range (chrono went to ±262,143), and `NaiveDateTime::and_utc` saturates there rather than fail,
  so `?to=9999-12-31` still means "to the end"; a stored date or instant outside that range (`infinity`) is a decode
  error, where chrono panicked. **The zone data:** chrono-tz 0.10.4 carries tzdb 2025b, jiff-tzdb 1.0.0 tzdb 2026f
  (rearguard form). Compared zone by zone, 1970 to 2099 differ: from late 2026, `America/Vancouver`, `Edmonton`,
  `Winnipeg`, `Inuvik`, `Yellowknife`, `Rainy_River` and their `Canada/*` aliases (2026f keeps them on daylight time),
  `America/Havana` and `Cuba`, `Africa/Casablanca` and `El_Aaiun`; and `America/Tijuana` (with `Ensenada`,
  `Santa_Isabel`, `Mexico/BajaNorte`) in some 1970s summers. Before 1970, `EST5EDT`, `CST6CDT`, `MST7MDT`, `PST8PDT`
  (separate zones in rearguard data, links in 2025b) and `Europe/Dublin` around 1925; from 2100, chrono-tz stops
  applying daylight saving rules and jiff does not. The two accept the same 597 names; jiff-tzdb also lists `Factory`,
  which is refused, as before. A caller in those zones now gets the newer rules' "today" and slot times.
- **Dependencies:** removed `chrono` and `chrono-tz` (service and domain), sqlx's `chrono` and schemars' `chrono04`
  features, `phf`, `phf_shared`. Added `jiff-tzdb` 1.0.0 (the bundled zone database: the reason the image needs no
  `/usr/share/zoneinfo`); `jiff` 1.0.0 was already in the lockfile through axa, now with `default-features = false`
  and `std`, `tzdb-bundle-always`, `tz-fat`, `perf-inline` (no `tz-system`). No other crate moved.
- **`deny.toml`:** the RUSTSEC-2026-0555 (chrono-tz) exception is removed; RUSTSEC-2026-0543's reason is narrowed to
  axum-test's `expect-json` (tests only) and the optional `fluvio` feature; RUSTSEC-2026-0542 (humantime, fluvio)
  stays. `governance/security-policy.md` §16.4 says the same.
- **Guards:** `clippy.toml` bans jiff's ways to the process zone or its global database (`ZonedDateTime::now`,
  `TimeZone::system`, `TimeZone::try_system`, `TimeZone::get`, `tz::db`, and `in_tz` on `Timestamp`, `Date` and
  `DateTime`) in place of `chrono::Local`; `tz.rs`'s source guard keeps the chrono needles and adds the jiff ones and
  `Timestamp::now().date_naive()`, and both its guards also read `datetime/src`.
- **Tested:** `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --all-features -- -D warnings` (and
  without `--all-features`); `cargo test --workspace --lib` (455 service, 849 domain, 16 datetime, 7 migration); `cargo test --test main` (25, 325 ignored);
  the database suites as CI runs them, each on a throwaway database (`requests::` 232; the rest, without `load_test::`, 92); the UI's `npx vitest run` (1236, 3 skipped), as its tests read two changed domain files; `cargo deny --all-features check` (advisories, bans, licences and
  sources ok). `openapi.json` and `asyncapi.json` are unchanged (their pinning tests pass; `git diff` shows no change),
  and `python3 scripts/generate-openapi-bodies.py --check` passes. `benches/calculation_bench.rs` compiles and runs
  unchanged, its fixtures too; its `timestamps` group, chrono and jiff back to back (`BENCHMARKS.md`): JSON encoding a quarter to a third faster, instants written in under half the time, the date parsers about 45% faster, and calendar arithmetic (business-day index, ISO weeks, report schedules, absence expansion) 2 to 3 times slower, 14 to 40 ns more per date. A first build was up to three times slower than chrono on the serde paths; the writers now fill a stack buffer, the two common patterns use fixed steps, day moves within a month and ISO weeks avoid jiff's checked arithmetic, dates compare as one packed integer, and the small methods are `#[inline]` across the crate boundary.
- **Not verified:** the container image build (not run; the `Dockerfile` copies `datetime/`); the real-token test
  binaries outside `tests/main.rs`, the Keycloak and Fluvio container tests and the load test (not run); a request
  against a running service, a log line from one, or a PDF/CSV/MSPDI export byte-compared with the chrono build
  (covered only by the unit, golden and database tests); the tzdb differences above against any source but the two
  databases themselves.

### Changed — axa 0.20 and axa-test 0.11 (2026-11-17)

- `axa` 0.19 to 0.20, `axa-test` 0.10 to 0.11; nothing else in the lockfile moved. axa's Zstd support is now behind a
  `zstd` feature, off by default; the service leaves it off (nothing in the service, its specs or tests uses Zstd), so a
  `zstd` request body is a `415` and a `zstd`-only `Accept-Encoding` gets an uncompressed answer. Gzip, Brotli and
  deflate are unchanged. Upgrade notes: `operations/upgrade-and-migration.md`.
- **Publish-age exception, approved by the user on 2026-11-17:** axa 0.20.0 and axa-test 0.11.0, published minutes
  before, resolved with `CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow`; nothing else was added.
- **Not verified:** a client that sends Zstd against a running service.

### Fixed — every HTTP client installs the TLS provider first (2026-11-17)

- `reqwest` is built with `rustls-no-provider` and `ring` was installed only in `App::context`, so 14 unit tests and 2
  integration tests (anything that builds a client without booting the app: `workers_client`, `wpm_bridge`, webhooks,
  the PASETO key fetch, the OTLP and trace tests) panicked with "No rustls crypto provider is configured". Each place
  that builds a client (`workers_client`, `wpm_bridge`, `webhooks`, `auth::oidc`, `auth::verifier::fetch_or`, and the
  integration tests that make their own) now calls `app::install_tls_provider()` first; it is idempotent, so the boot
  call is unchanged. Tested: `cargo test --workspace --lib` (1,297), `cargo test --test main`, `keycloak_guard`.
  **Not verified:** the Keycloak container and Entra broker tests (they need containers) and the load test.

### Changed — the pure rules move to a crate of their own, `project-portfolio-management-domain` (2026-11-17)

- A pure refactor: no route, answer, OpenAPI or AsyncAPI document, migration or test result changes. 121 top-level
  modules of `src/` (about 47,300 lines with their tests), the ones that, with everything they import through
  `crate::`, use none of `axum`, `axa`, `sqlx`, `AppContext`, `crate::db`, the controllers, the models or `app`
  (comments ignored), move to `domain/src/`, a new workspace member: package `project-portfolio-management-domain`, lib
  `project_portfolio_management_domain`, 0.2.0, edition 2024, `rust-version` 1.98, the service's licence, authors and
  lints, `publish = true` as the service. Among them `cpm`, `evm`, `earned_value`, `schedule_risk`, `cost_risk`,
  `leveling`, `schedule_health`, `tolerances`, `prioritization`, `fever`, `buffers`, `ledger`, `cutover`, `mspdi`,
  `validation`, `currency`, `tz`, `csv_cell`, `privacy`, `merge`, `governance` and `openapi_more`. The layering rule is
  root spec §8.3c: the domain crate may not depend on the service, `axum`, `axa`, `sqlx` or `tokio`.
- `src/lib.rs` re-exports every moved module under its old name (`pub use project_portfolio_management_domain::{…}`),
  so `crate::cpm` in the service, `project_portfolio_management::cpm` in `tests/` and `benches/`, and doc links are
  unchanged; no call site was edited. No `pub(crate)` item needed to become `pub`: nothing restricted in a moved module
  is used from the service.
- The domain crate's dependencies: `serde`, `serde_json` (with `float_roundtrip`, as the service), `schemars`, `chrono`,
  `chrono-tz`, `uuid`, `sha2`, `zip`, `roxmltree`, `url` and the matcher; `tempfile` for its tests. `sinks` parses
  destinations with `url::Url`, the type `reqwest::Url` re-exports, so the crate needs no HTTP client. The service
  drops `zip` and `roxmltree`, which only the moved `extract` and `mspdi` used (`cargo machete` clean).
- Guards that read the source tree read both crates: the raw-pool census in `src/db.rs` (also `domain/tests`), the two
  audit censuses in `models::audit_logs`, the extractor guard in `src/lib.rs`, the live-event census in `asyncapi`; the
  moved time-zone and CSV-escaping guards in `tz` and `csv_cell` read `domain/src` and the service's `../src`.
  `clippy.toml`'s `chrono::Local` bans reach the domain crate (clippy reads the file from the parent directory; a
  probe use of `chrono::Local::now` in a domain module was refused). The golden meeting PDF moves to
  `domain/tests/fixtures/` with its only test; the DHCW roadmap fixtures stay and the domain test reads them from
  `../tests/fixtures/`. 24 doc links from domain modules to service items (`crate::controllers::fever` and so on) are
  plain code spans now, as they cannot resolve from the domain crate.
- Tooling: `scripts/generate-openapi-bodies.py` looks for `JsonSchema` request types in `domain/src` too (without that
  its `--check` reports `openapi_bodies.rs` stale); `scripts/generate-status.sh` counts `domain/src` tests (the counts
  are unchanged, 1,652 and 329 ignored); CI's `api` job, the `Makefile` and the documented gates use `cargo fmt --all`,
  `cargo clippy --workspace` and `cargo test --workspace --lib`; the `Dockerfile` copies `domain/`.
- **Left in the service, and why.** Pure but tied to a service module: `blueprint_sync` and `starter_templates`
  (through `plan_templates`), `plan_templates` and `task_bulk` (through `workflow`), `workflow` and `metrics`
  (through `tba`), `openapi_schemas` (through `openapi`); `compliance` and `openapi_bodies` use the models and
  controllers directly. Pure by the rule but kept on purpose: `live` and `content_check` (a `tokio` broadcast channel
  and a `tokio` TCP client: I/O, not domain rules), `asyncapi` (its tests read the service's own sources and
  `asyncapi.json`), and the empty `data` and `initializers` extension points. The controllers, models, `db`, `app`,
  `auth`, `search`, `tba` and the rest stay.
- Build times, on one machine with a warm build, before and after, touching one file (a comment appended):
  the machine was never quiet (load average 100 to 285 on 16 cores, from other agents' builds; Cargo runs through
  the `kache` wrapper, whose daemon does much of the compiling, so `user` time undercounts). Wall time, with `user`:

  | Touched | Before: `cargo build` | Before: `cargo test --no-run` | After: `cargo build` | After: `cargo test --no-run` |
  | --- | --- | --- | --- | --- |
  | `src/controllers/fever.rs` (two runs) | 9 m 43 s (3 m 18 s); 1 m 15 s (30 s) | 7 m 54 s (10 m 53 s); 2 m 10 s (2 m 42 s) | 10 m 24 s (2 m 34 s); 3 m 39 s (31 s) | failed (kache daemon `EAGAIN`); 3 m 45 s (2 m 55 s) |
  | `cpm` (one run) | 2 m 05 s (32 s) | 3 m 29 s (2 m 54 s) | 3 m 13 s (53 s) | failed (kache daemon `EAGAIN`) |

  At this load the numbers do not show the gain, or a loss: the spread between two runs of the same build is larger than
  any difference. What did change, from Cargo's own output: after a controller edit Cargo recompiles only the service
  crate, whose `src/` is now about 105,500 lines instead of about 152,800, and the domain crate stays fresh; after an
  edit to a domain module it recompiles the domain crate (about 47,300 lines) and then the service. A measurement on a
  quiet machine is still to do.
- Tested: `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --all-features -- -D warnings`;
  `cargo test --workspace --lib`: 441 (service) + 849 (domain) passed, 1 ignored, which is the 1,290 passed and 1
  ignored the service library ran alone before, plus the migration crate's 7; `cargo bench --no-run --all-features`;
  the database suites on Postgres 18 (`tests/mod.rs` 232 passed, and every real-token binary as CI's `api-db` job runs
  them: 61 binaries in all, `mod` included, 324 passed, none failed); the DB-free binaries; `cargo deny --all-features check` (advisories, bans, licences, sources
  ok); `cargo machete`; the docs checks. The container image was **not** built with Podman: at that load a release build in the Podman machine was not practical; the `Dockerfile` change (one `COPY` of `domain/`) is checked by reading only.
- **Not verified:** the CI jobs on a GitHub runner; `cargo publish` of the domain crate (it is not published, and the
  service's `publish` would now need it on crates.io first); the release workflow's per-crate SBOM step with a third
  workspace member; `cargo doc` was not run as a gate (none exists).

### Changed — the integration tests are one binary (2026-11-17)

- **`tests/main.rs` is the one integration-test binary** (`autotests = false`, `[[test]] name = "main"`). The 69
  `tests/*.rs` files stay where they are and are its modules; the old `tests/mod.rs` root is gone and `tests/requests/`
  is the module `requests`. `tests/change_requests.rs` is the module `change_request_rights`, so that the filters
  `requests::` and `change_requests::` each select one module (a libtest filter is a substring). `otlp_collector` is
  one shared module. Run: `cargo test --test main` (database-free), `cargo test --test main requests:: -- --ignored
  --test-threads=1`, then `cargo test --test main -- --ignored --test-threads=1 --skip requests:: --skip load_test::`;
  one former binary is a module filter (`approvals::`).
- **Process isolation is kept where it was needed, without a second binary.** `own_process!()` (`tests/own_process.rs`),
  the first statement of 89 tests in 60 modules, re-runs this same executable for that one test (`--exact
  --include-ignored --test-threads=1`) and fails unless the child reports exactly one test run and passed. Why each
  needed it: the auth posture (`REQUIRE_AUTH`) and the ABAC policy are `OnceLock`s read once per process, and most
  real-token suites turn enforcement on while the request suites need it off; `handling_marks` and `public_reader` set
  different mark schemes; `webhook_redelivery` the MAC key; `outbox_audit` and `fluvio_relay` the event transport;
  `oidc_provider` and the `keycloak_*` suites their verifiers; `hardening` the rate limits and CORS list;
  `trace_span_concurrency` and `otlp_middleware` install a global `tracing` subscriber, which is what they test (a
  thread-local `set_default` would not reach the runtime's worker threads); and all of them set environment variables.
  Not isolated, as nothing of theirs outlives a test: `requests`, `matching`, `licence_files`,
  `personal_data_inventory`, `public_files`, `load_test`, `otlp_export` (already `with_default`), `migrations` (its own
  scratch databases) and `sqlx_layer`. No test kept a binary of its own. Nothing in `src/` changed.
- **Counts unchanged:** 354 tests before and after (26 not ignored, 328 ignored), the same names, the same count in
  every former binary (`mod` 232 ignored, `issue_configuration` 19, `private_routes` 11, `migrations` 7, …).
- **CI:** `api` runs `cargo test --test main` (it ran seven named DB-free binaries; `public_files`, 6 tests, ran nowhere
  before, since the `db` loop passed `--ignored`, and now runs here); `api-db` runs the two commands above instead of a
  loop over `tests/*.rs` (the same exclusions: `load_test`; `keycloak_container`, `keycloak_entra_broker` and
  `fluvio_relay` build only with their features); `restore` seeds with one filtered run and drills `requests::`.
- **Measured on a shared 16-core Mac** (other agents' builds kept the load average at about 40 for the baseline and
  130 to 170 for the second run, so the wall times do not compare): after a warm build and a comment appended to
  `src/controllers/tba.rs`, `cargo test --no-run --all-features` took 196 s wall, 466 s user, 66 s sys before and
  498 s wall, 251 s user, 11 s sys after. Test executables: 69 (12,861 MiB) before, 1 (267 MiB) after, plus the lib
  and bin unit-test executables in both.
- Tested: fmt, clippy (all targets, all features), `cargo test --lib`, `cargo test --test main`, `keycloak_guard` with
  `--features keycloak`, `cargo deny --all-features`, and both database commands on a throwaway database: 92 of 92
  and 231 of 232. **Not verified:** `requests::scale::capacity_views_do_not_fan_out_with_scale` failed once in that run
  (4 statements at 5 plans, 5 at 60) at a load average near 300 and passed when rerun alone; it counts statements, and
  a background ticker probably ran one during the window; the suite set in that process is the same as the old `mod`
  binary's, so the fold is unlikely to be the cause, but it was not shown. Not run: `keycloak_container`,
  `keycloak_entra_broker`, `fluvio_relay` (container or broker), `load_test` (a running service), the restore drill,
  and the old binaries' database suites as a baseline. The wall-time saving is not shown on a quiet machine.

### Changed — axa 0.19 and axa-test 0.10 (2026-11-17)

- `axa` 0.17 to 0.19 (through 0.18), `axa-test` 0.8 to 0.10; with them `axa-postgres-job-queue` 0.5.1 to 0.6.0. The job
  queue's times are `jiff` inside axa, stored and scheduled in UTC as before: no migration, no setting. axa no longer
  brings `chrono` (through `croner` or its `sqlx` features); the service's own use remains until its move to `jiff`.
  No service code named the changed types. Upgrade notes: `operations/upgrade-and-migration.md`.
- **Publish-age exception, approved by the user on 2026-11-17:** axa 0.19.0, axa-postgres-job-queue 0.6.0, axa-test
  0.10.0 (published that day) and jiff, jiff-core, jiff-sqlx and jiff-static 1.0.0 (published 2026-11-15) were
  resolved under the 2-day minimum with `CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow`; nothing else was added.
- Tested: fmt, clippy (all targets, all features), `cargo test --lib`, the database suite, `cargo deny --all-features`.
  **Not verified:** the real-token binaries other than `mod`, and the job queue under load.

### Changed — axa 0.17 and axa-test 0.8 (2026-11-17)

- axa 0.15 to 0.17 and axa-test 0.6 to 0.8, before the three-day minimum package age with the owner's approval;
  `rust-version` 1.98 here and in the migration crate, as axa 0.17 needs. `App::run` answers the new `health` command
  with `axa::cli::health` before building the configuration, and the final `match` covers it. The queue's listener
  takes one more pooled connection. `Cargo.lock` gains `ppp` (PROXY protocol, pulled in by axa).
- Tested: clippy (all targets and features) and `cargo fmt --check`; `cargo test --lib`, 1,290 passed; the database
  suite on Postgres 18, 232 passed. **Not verified:** `service health` against a running server; the listener under load.
- **Fixed after the push:** clippy had been run before `rust-version` was raised, and at 1.98 its `map_unwrap_or` lint
  asks for the new `Option::map_or_default`, so CI's clippy failed on 41 `.map(..).unwrap_or_default()` calls. They are
  rewritten by `cargo clippy --fix` (33 files, the same behaviour). `cargo fmt` then shortened `run_export` below
  clippy's length limit, so its `#[expect(clippy::too_many_lines)]` went unfulfilled and is removed. Clippy, run after
  the formatter, is clean and the library tests pass again.

### Changed

- **axa 0.15.0 and axa-test 0.6.0 (2026-11-16)**, with the owner's exception to the minimum package age. The job
  queue adds its new columns at boot; no migration. See the root `CHANGELOG.md` and
  `operations/upgrade-and-migration.md`.

### Fixed

- **`GET /api/portfolio-money` no longer reads each plan's forecast on its own (RG-18, 2026-11-15).**
  `controllers::financials::forecasts_of`; regression test `requests::scale::portfolio_money_does_not_fan_out_with_programmes`.
  See the root `CHANGELOG.md`.
- **A dropped connection under concurrent requests (2026-11-13).** `observability::trace_mw` held a `Span::enter` guard
  across an `.await`. The `tracing` registry then panicked in the connection task, about once in a thousand requests,
  and the client's connection dropped. It now uses `Instrument`. Regression test: `tests/trace_span_concurrency.rs`.
  See the root `CHANGELOG.md`, 13 November.

### Added

- **Organization short names and names in other languages (RE-7, 2026-11-16).** Migration
  `20261116000115_organization_names`; `controllers/organizations.rs`; the public reader serves them. Spec FR-16e18.
  See the root `CHANGELOG.md`.
- **Benchmarks for the critical path, the guard, cursors, the roadmap rules and the DHCW import (RG-17,
  2026-11-15).** `benches/service_bench.rs`; results in the root `BENCHMARKS.md`.
- **Product family colours (RE-5, 2026-11-15).** Migration `20261115000113_roadmap_families`;
  `controllers/roadmap_families.rs`. Spec FR-16e27. See the root `CHANGELOG.md`.
- **The DHCW import's apply step (RE-5, 2026-11-15).** `src/dhcw_apply.rs`, task `dhcw_roadmaps_apply`,
  `dhcw_import::parse`, `public_roadmaps::insert_item_keeping`. Spec FR-16e26. See the root `CHANGELOG.md`.
- **The editors' list of roadmaps (RE-5, 2026-11-15).** `GET /api/public-roadmaps`, paged. Spec FR-16e25. See the
  root `CHANGELOG.md`, 15 November.
- **A dry run of the DHCW roadmap spreadsheet (RE-5, 2026-11-14).** `src/dhcw_import.rs`, task
  `dhcw_roadmaps_dry_run`, fixtures in `tests/fixtures/dhcw-roadmaps/` (MIT, DHCW's notice kept).
- **Publishing a roadmap as one change set (RE-2, 2026-11-14).** `controllers/roadmap_publish.rs`. Spec FR-16e24.
- **Old slugs redirect (RE-8, 2026-11-14).** Migration `20261114000112_public_roadmap_slugs`. Spec FR-16e23.
- **The public roadmap reader, off by default (RE-4, 2026-11-14).** `controllers/public_reader.rs`,
  `tests/public_reader.rs`. Spec FR-16e22.
- **Freshness of a public product roadmap (RE-3, 2026-11-14).** `PUT …/roadmap/reviewed`,
  `GET /api/public-roadmaps/stale`, `PROJECT_PORTFOLIO_MANAGEMENT_ROADMAP_STALE_DAYS`. Spec FR-16e21.
- **The public product roadmap, with translations marked for review when their source changes (RE-1, RE-6,
  2026-11-14).** Migration `20261114000111_public_roadmaps`; `src/public_roadmap.rs`; `controllers/public_roadmaps.rs`;
  module `roadmap`. Spec FR-16e19, FR-16e20. See the root `CHANGELOG.md`.
- **Organization codes, a national scope and roadmap categories (RE-7, 2026-11-14).** Migration
  `20261114000110_roadmap_lists`, the first after the freeze; `/api/roadmap-categories`. Spec FR-16e18. See the root
  `CHANGELOG.md`, 14 November.
- **`tests/load_test.rs` (2026-11-13):** a read-only load test against a running service (`#[ignore]`d; not in CI).

### Changed

- **axa 0.14 and axa-test 0.5 (2026-11-15).** Migration `20261115000114_axa_outbox_tenant` (one way, in
  `migration::REFUSED`); `tenant: None` on every outbox event; `log_tenant: false` in the rate-limit test's
  `config::Http`. See the root `CHANGELOG.md`.
- **axa 0.13 and axa-test 0.4 (2026-11-14).** Feature `postgres-sqlx`; the cross-site write guard, with a listed
  CORS origin let through by `http_security::cors_mw`; `tests/requests/cross_site.rs`. See the root `CHANGELOG.md`.
- Replaced Loco with axa 0.1: see the root `CHANGELOG.md`, 5 November (Loco replaced with axa).

### Added

- **Role permissions, plan membership, field rules and plan types (OC-2 to OC-6, OC-9, 2026-11-05).** Migrations 101 to 104:
  `organization_roles.permissions`, `plan_role_members`, `workflow_states.field_rules`, `plan_issue_types`, and `labels` on types,
  roles and states. `/api/plans/{pid}/role-members`, `/api/plans/{pid}/issue-types`, `GET` and `PUT /api/workflows/{pid}`. A role can
  only narrow what a token allows. `?status=` confirms no hidden plan's word. A private plan's issues left the audit feed and
  `/api/plans/{pid}/audit`. `/api/workflows` answers `404` for a plan the caller cannot read. Not built: see
  `spec/issue-configuration.md`.
- **Organization-defined issue types, statuses and roles (OC-1, 2026-11-04).** `issue_types`, `organization_roles`,
  `issues.status_category` and `workflows.issue_type` (migration 100), `/api/issue-types`, `/api/organization-roles` and
  `GET /api/plans/{pid}/issues/options`. An issue follows the workflow in force for its type, and "open" and "overdue" read
  the status's category. A role in the catalogue grants nothing. Registering or withdrawing an issue workflow needs an
  administrator, and the migration withdraws issue workflows registered before. Changing an issue's type under a workflow that
  restricts moves needs an administrator. A `PUT` that omits `kind` keeps it. `GET /api/workflows` leaves out a plan the caller
  cannot read. Not built: see `spec/issue-configuration.md`.
- **Rustdoc on every private item, and on the request structs' fields (2026-11-03).** About 1,600 private functions, structs, fields and constants now say what they do, what an absent value means and which route, guard or audit entry they serve (`clippy::missing_docs_in_private_items` reports none). The request and query structs' field docs also flow into `openapi.json` as property descriptions (574 added), so the API reference now states units and what absent means. Broken intra-doc links were repaired, so `cargo doc --document-private-items` is clean under `-D warnings`. Comments only: no code changed.
- **The personal-data inventory is current again (2026-11-02).** 30 columns added since it was last updated now have a row with a class, purpose and retention class (escalations, frameworks and their versions, lessons, status updates, task transitions, peer-pool links and others). `framework_versions.created_by` is now in the subject-access and erasure tools. `tests/personal_data_inventory.rs` reads tables made by raw SQL (`idempotency_keys`), which have no entity file. CI does not run this test file; run it with `cargo test --test personal_data_inventory`.
- **Withdrawing a figure from the workforce service (FB-5, 2026-10-30).** A demand total that rounds to zero is now sent to WPM as `fte_centi: 0` (WPM withdraws its `ppm` claim) instead of being recorded `not_sent_zero`; every peer-demand send carries `sent_at` (RFC 3339, the time of the write); unlinking a pool, or changing its link, withdraws best effort every figure sent to the old WPM pool, each recorded, listed in `peer_demand_withdrawals` on the peer-link answer; `GET /api/capacity-commitments` shows a recorded send even after the pool is unlinked. `src/wpm_bridge.rs` (`plan_demand`, `demand_body`, `send_demand`), `src/controllers/capacity_heatmap.rs`, OpenAPI text and `openapi.json`, entity spec §8.5a rules 5 and 6. Tests: a unit test against a stand-in WPM (exact bodies of a figure and its withdrawal, `sent_at`, the duplicate), `tests/wpm_bridge.rs` (the zero sent and recorded, the unlink withdrawal to the old pool under the caller's token, a changed link with no URL recorded `not_configured`, linking withdraws nothing). **Not verified:** against a running WPM, which is building its side of this contract in parallel (FB-8); whether WPM refuses a zero for a pool it has already unlinked (then recorded `refused`). **Not done:** no retry of a withdrawal that was not sent or not answered; at most 2 400 withdrawals for one unlink; no interface shows `peer_demand_withdrawals` on `/skill-pools`.

- **People impact in from the workforce service (FB-4, 2026-10-30).** `GET /api/plans/{pid}/people-impact[?months=1..36]`: WPM's answer passed through unchanged with `source: "wpm"`, the plan's full `target_date` sent as `ends_on`, `unknown` with a reason when not configured, no token, unreachable, slow, unreadable or refused; nothing kept. `src/wpm_bridge.rs`, `src/controllers/people_impact.rs`, `tests/wpm_bridge.rs`. **Not verified:** against a running WPM (FB-8): every test uses a stand-in answering with the shape read from WPM's `controllers/capacity/people_impact.rs`; the stand-in's answer is not checked against WPM's real output, so a later change to WPM's shape would read as `unknown` (unreadable) or pass through unnoticed for fields PPM does not check; CI.

- **The bridge to the workforce service (FB-1 to FB-3, 2026-10-30).** `PUT /api/skill-pools/{pid}/peer-link`; WPM's supply for a linked pool on `GET /api/capacity-heatmap` with its source, time and status, never added to what was entered here; demand commitments on a linked pool sent to WPM under the caller's token, outcome recorded (`peer_demand_sends`, migration 99). `src/wpm_bridge.rs`, `tests/wpm_bridge.rs`. **Not built:** people impact in (FB-4), withdrawing a figure (zero is not sent, FB-5), retries, the UI (FB-6). **Not verified:** against a running WPM (a stand-in on a local port answers with the shapes read from WPM's code).

### Changed

- **Kept WPM supply figures are keyed by caller (FB-2 fix, 2026-10-30).** `src/wpm_bridge.rs`: the in-process store is keyed by caller (subject, else the SHA-256 of the bearer token, never the token), pool and month; when WPM cannot be reached the heatmap recalls only the figure this caller's token fetched; bounded at 1 000 callers × 2 400 figures. The director pack, drum, pipeline and start check make no call and now show `unknown` for a linked pool rather than any kept figure. Unit tests and `tests/wpm_bridge.rs` (a second caller with WPM down sees `unknown`). **Not verified:** against a running WPM (FB-8); a drum over a linked pool (no test); the same `sub` from two issuers would share figures; CI.

- **The mounted routes are written to `api-routes.txt` (CQ-9, 2026-10-22).** `openapi::tests::api_routes_file_is_current` fails when the file differs from the router (regenerate with `UPDATE_API_ROUTES=1 cargo test --lib api_routes_file`); the UI's tests read it to check the client's paths.

- **Request bodies can no longer go undocumented unnoticed (CQ-8, part, 2026-10-22).** Of 260 documented writes (`post`, `put`, `patch`), 227 have no `requestBody` in the OpenAPI document. They are now listed in `openapi::tests::WRITES_WITHOUT_REQUEST_BODY`, and `every_documented_write_has_a_request_body_or_is_listed` fails on a new write without one and on a listed write that gained one, so the list can only shrink. Not done: no body was documented; some listed writes take no body at all (approvals, POST twins of deletes) and are not told apart from real gaps; response bodies are not checked.

- **Availability ranges are checked and stored under a lock per person (CF-3, 2026-10-21).** `POST /api/availability` read the person's ranges, checked the overlap and inserted, with nothing stopping a second request from doing the same in between. It now does all three in one transaction holding `advisory_lock("availability", person_ref)`; `advisory_lock` takes any displayable key. A database exclusion constraint was not used because it needs the `btree_gist` extension. Verified: clippy, the request suite (189), `availability_acl`, and a request test that sends two overlapping ranges together and gets one 200 and one 409. **Not proven:** that test passes without the lock too, because the in-process test server runs the two requests one after the other; the race itself is not reproduced.

- **Goals can be edited safely by position (CF-2, 2026-10-21).** A goal has no id and is addressed by position, so a concurrent delete could make a later edit or delete hit the wrong goal. Every goals answer now carries a weak `ETag` of the list, and `PUT`/`DELETE …/goals/{index}` with an `If-Match` that no longer matches is `412 precondition_failed` and changes nothing; without `If-Match` nothing changes for existing callers. The paging layer used to drop every `ETag` from a list; it now drops it only when the page leaves rows out. Request test: two readers, the first deletes goal 0, the second's delete with the old tag is 412 and deletes nothing. Verified: clippy, `cargo test --lib`, the request suite (189) and the `list_paging` census. Not done: the check and the write are not one transaction (a write between them is not caught); the UI does not send `If-Match` yet; OQ-5 (a whole-plan `PUT` racing a goal write) is unchanged.

- **Fewer queries in loops, and an earned-value race closed (CQ-11, 2026-10-21).** `POST /api/plans/{pid}/earned-value/snapshot` looked up today's row and then updated or inserted it, so two at once could hit the `(plan_pid, currency, as_of)` unique index and answer 500; it is now one `INSERT … ON CONFLICT … DO UPDATE` per currency. The budget-baseline list loads every baseline's periods in one query instead of one per baseline, and scenario create checks its named plans and proposals with one query each instead of one per member. The request test fires two snapshots at once and still finds one row. Verified: clippy, `cargo test --lib`, the request suite (189). Not done: query counts are not asserted by a test; `thresholds.rs`, `includes.rs` and `task_get.rs`, named by the research pass, were not reviewed; the two concurrent requests are not guaranteed to have overlapped in the test.

- **Unused dependencies removed (CQ-16, 2026-10-21).** `regex`, `include_dir` and `futures-util` (no reference anywhere in `src`, `tests`, `benches` or `migration`), sea-orm's `sqlx-sqlite` feature (nothing uses SQLite; `libsqlite3-sys` is no longer compiled) and the second `sha2` under `[dev-dependencies]`. Verified: `cargo clippy --all-targets --all-features`, `cargo test --lib`. Not done: `serde_json`'s `arbitrary_precision` was kept (it changes how every number parses, and nothing yet shows it is not needed); no `cargo machete` job in CI.

- **Search-index writes run on the blocking pool (CQ-10, 2026-10-21).** `streaming::index_best_effort` and `deindex_best_effort` took tantivy's writer lock and committed (an fsync) on an async worker thread; they now run in `spawn_blocking`, and the request still awaits them, so a plan is searchable as soon as its create answers, as before. A panicked index task is logged like a failed one. Verified: clippy, `cargo test --lib`, the request suite (189, which searches for plans it has just created). Not done: the latency effect was not measured (`BENCHMARKS.md` not updated); searches (reads) and the reindex task still run inline.

- **SQL parameters bound, no database text in a 409 (CQ-12, 2026-10-21).** The seven advisory locks (`sandbox` ×2, `handover`, `hammock`, `document` ×3) go through `controllers::advisory_lock`, which binds `'<scope>:<pid>'` as `$1` and hashes the same string as before, so the locks still exclude each other. Retention binds its cut-off date as `$1` (`Rule::condition()` no longer takes it). The data-subject tool refuses a table or column that is not a plain identifier (`subjects::is_plain_identifier`) and no longer puts the database's error text in its 409 (it is logged). Unit tests: identifiers in `RULES` and `COLUMNS`, the condition text, the identifier check. Verified: clippy, `cargo test --lib`, the request suite (189), `controlled_documents` and `finance_gate`. Not done: none of these was injectable before (all inputs were fixed or UUIDs); this removes the pattern, not a known hole.

- **Controller helpers defined once (CQ-7, 2026-10-21).** `controllers/mod.rs` gains `unprocessable_entity`, `parse_pid`, `find_live_plan` and `find_live_task`; 38 local `unprocessable`, 20 `db_err`, 7 `find_plan`, 4 `find_task` (including `engineering::find_task`, now a re-export) and 89 hand-written `Uuid::parse_str(..).map_err(|_| Error::NotFound)` are gone. Checked while merging: every copy applied the same live-record filter and the same 404; the local `db_err` used `Error::string` and the shared one `Error::Model`, which loco renders as the same generic 500 and logs alike, so no response changed. A unit census in `controllers/mod.rs` fails on a new copy (five `db_err`s that map a named constraint to a 409, and governance's `validation` 422, are listed as different, with the reason). Verified: clippy, `cargo test --lib`, the full database suite (189). Not done: the two 422 codes (`unprocessable` ×7, `unprocessable_entity` the rest) remain, pending plan §70 question 3; the one-line `is_admin` wrappers from CQ-2 remain.

### Security

- **The pack's external asks leave out a private plan's ask (CF-5, 2026-10-21).** The `external_asks` section listed every external ask of the period; one already promoted to a plan that the pack leaves out (private or marked) named that plan's work. `governance::asks_section` now takes the pack's included plans and drops such an ask; an ask with no plan yet stays (it is portfolio-wide). `tests/organizations.rs` promotes the ask, makes its plan private and drafts another pack: none listed (and one listed with the filter removed). The role drill-down (`GET /api/resource-plan/role-tasks`) already filtered private plans but had no test: `tests/private_aggregates.rs` now shows a non-member resource manager the public task and not the private one, and an administrator both. Not done: the first run of `private_aggregates` failed once on a database pool timeout at boot and passed on the rerun (not investigated).

- **The privacy guard no longer fails open (CQ-6, 2026-10-21).** In `privacy_mw`, an error looking up whether a plan is private skipped the check, so a non-member's request reached the handler. It now answers `503 unavailable`. Every fail-closed visibility lookup (privacy settings, handling marks, break-glass grants, readable plans) logs at error level and increments the new `visibility_lookup_failed_total`. Database test: with the privacy table renamed for one request, `GET /api/plans/{pid}` is 503 and counted, and 200 again afterwards. Not done: the aggregates still answer 200 with what they could check (hidden-when-unsure), not 503, because 57 callers take a set, not a result; the break-glass audit and log paths were not tested under failure.

- **No audit error is discarded silently (CQ-3, 2026-10-21).** 226 calls in 75 files wrote the audit row as `AuditModel::record(..).await.ok()`, so a failed insert left a kept write with no audit row and no trace. They now call `AuditModel::record_or_log`, which logs at error level (entity, action, error) and increments the new `audit_write_failed_total` counter; the 70 calls that already passed the error on are unchanged. A unit test fails on any `Model::record(..).ok()`; a database test aborts a transaction and sees the failure counted once. Verified: clippy, `cargo test --lib`, the full database suite (188). Not done: the writes are still kept when their audit fails, and audits written after `commit()` were not moved into their transactions; both wait for plan §70 question 2 (refuse or keep).

- **Missing claims never grant with login on (CQ-2, 2026-10-21).** Nine checks (hard constraints, availability, resource detail, cutover co-signing, milestone sign-off, de-escalation, e-mail deliveries) read "no claims" as a pass so that everyone may act with login off; with login on they would also pass a token that expired or lost its key between the guard and the handler. They now go through `MaybeAuthUser::holds_or_open`, which passes no claims only when enforcement is off; the six `is_admin` copies use one `auth::has_attr`. Unit test of the rule and a source census against the old spelling; the 47 database tests on those routes pass. Not done: the race itself was not reproduced in a request test; the remaining raw attribute reads elsewhere are CQ-7.

- **CSV formula defusing everywhere (CQ-1, 2026-10-21).** Plan export (`/api/bulk` CSV), the auditor evidence pack, timesheet and report CSVs, and the RACI matrix wrote a cell like `=HYPERLINK(…)` as is, so a spreadsheet would run it; only the access review defused. One `src/csv_cell.rs` now writes every CSV cell (the four hand-written escapers are gone, and a unit test fails on a new one), and the plan import strips the prefix so a round trip is exact. Changed behaviour: the access review no longer prefixes a plain number such as `-1`. Not done: CSV the UI builds in the browser was not reviewed; no spreadsheet application was run against the output.

### Added

- **`GET /api/plans/{pid}/task-link-counts` (LT-8, 2026-10-21).** Live link count per task of a plan. Request test extended. (Corrected 2026-10-21, CQ-25: this entry said it does not check plan privacy; it does, through `privacy_mw`, like every `/api/plans/{pid}/…` route, and `every_link_route_is_behind_the_privacy_guard` proves it.)

- **`tolerance_escalations` task (FR-54, 2026-10-21).** Raises a tolerance escalation for each red dimension with none live and none raised in the last 7 days, as `system:tolerance-escalations`; `controllers::tolerances::raise_all_needed`. Request test covers once, not while open, quiet period, and again after 10 days. Not scheduled by the service; no notification; the quiet period is fixed.

- Schedule tolerance (FR-53): a fifth dimension `schedule`, the slip against the latest schedule baseline's finish (migration `m20261021_000085` widens the tolerance and escalation dimension checks).
- Task links (LT-8): `plan_links.task_pid` (migration `m20261021_000084`, replaces the uniqueness index); `POST/GET /api/plans/{pid}/tasks/{tpid}/links` and `DELETE`/POST-twin removal in `controllers/plan_links.rs`. API only; no screen.
- Escalation notifications (FR-54): `controllers/escalations.rs` `tell` writes an in-app `escalation` notification to the raiser and `owner_ref` on each step (not to the actor); `escalation` added to the notification kinds. No email; no opt-out test.
- Escalate red tolerances (FR-54): `POST /api/plans/{pid}/tolerances/escalate` raises one `tolerance` escalation per red dimension with none live, at the first governance-path level; idempotent; a person asks, nothing raises one on its own. `controllers/escalations.rs` gained a shared `insert`. Not done: automatic raising, notification.
- Project escalations (FR-54): `POST/GET /api/plans/{pid}/escalations`, `GET …/{epid}` (with history), `POST …/{epid}/acknowledge|raise-level|resolve|withdraw`, `GET /api/escalations`. Raised at a level of the governance framework's escalation path (own, else the nearest ancestor's); an append-only history protected by a trigger. Tolerances report `open_escalations` and `escalation_needed`. Migration `m20261020_000083_escalations`. `controllers::frameworks::in_force` and `escalation_path` expose the framework in force to other controllers.

- Tolerances (FR-53): `GET /api/plans/{pid}/tolerances`, `PUT` and `DELETE`/`POST …/delete` on `…/tolerances/{dimension}`, `GET /api/tolerances`. Per-plan limits on time, cost, risk and resources (own, else the nearest ancestor's), measured from the schedule, budget baseline, risk register and bookings and shown as red/amber/green; a limit that cannot be measured is `unknown`, never green. Migration `m20261020_000082_plan_tolerances`. The nearest-ancestor rule moved from `frameworks` to a shared `inherit` module.

- Links into work-tracking tools: a plan link may be a `tracker` (a project or board) or a `ticket` (one issue) in Jira, Trello, Asana, Linear, monday.com, ClickUp, Azure DevOps, GitHub or `other`, with the system's own `external_id` (migration `m20261020_000081_link_systems`). A hosted system's link must be on its own domain; Jira, GitHub and `other` accept any host (self-hosted). `GET /api/plans/{pid}/links` takes `?system=` and `?kind=`. Nothing is fetched or synced.

- Ways of working and governance frameworks (FR-52): named, reusable records, organisation-wide or owned by a plan, that a plan follows (`PUT /api/plans/{pid}/ways-of-working` and `…/governance-framework`) or inherits from its nearest ancestor (resolved on read). `POST/GET /api/ways-of-working`, `/api/governance-frameworks`, `GET/PUT/DELETE …/{pid}`. Migration `m20261020_000080_frameworks` (`frameworks`, `plan_frameworks`); one implementation for both families (`src/frameworks.rs`, `controllers/frameworks.rs`).

- Control action to issue (T-26): `POST /api/actions/{pid}/convert?to=issue` raises an issue on the control's plan (kind `concern`, severity `med`, owner and due date from the action, the description as title and in the text) and records `converted_issue_pid`; the default and `?to=task` are unchanged, and an action converts once, to one or the other. Test: the existing convert request test, extended.

- Role drill-down (PJ-12): `GET /api/resource-plan/role-tasks?role=` lists each person whose primary role it is with their open tasks, in plans the caller can read (others counted in `omitted_unreadable`). Admins and resource managers only (403 otherwise); the unclassified row is refused (422).

- MS Project export (PJ-10): `GET /api/plans/{pid}/export/mspdi` writes the plan as MSPDI XML (`mspdi::write`, `controllers/mspdi_export.rs`): outline in sibling order, dates, business-day durations, constraints, deadlines, notes, done as 100 percent, dependencies (plan links with kind and lag, `precedes` relations as finish-to-start) and the plan calendar. Imported tasks keep their UID. Refused above 5000 tasks. Audited as `mspdi_export`. The file lists what it does not carry in a comment.

- Sibling order of tasks (PJ-12): `PUT /api/plans/{pid}/task-order` with `{parent_task_pid?, order: [pids]}` sets the order of one parent's children (migration `m20261020_000079_task_sibling_position`, column `tasks.sibling_position`). The body must name exactly the live children once each (`409` if not, `422` for an unknown parent or a repeat), so concurrent reorders cannot drop a task. Task lists order positioned siblings first, then by id; `sibling_position` is in the task view. Audited as `task_order_set`.

- Blocked reasons (`spec/time-based-analysis.md` §17): `PATCH /api/plans/{pid}/tasks/{t_pid}` accepts an optional
  `blocked_reason` on a move into `blocked` (`waiting_on_person`, `external_dependency`, `awaiting_decision`,
  `awaiting_resource`, `other`), stored on the transition (migration `m20261019_000078_blocked_reason`, with a `CHECK`).
  The task time analysis reports `blocked_by_reason` and the `blocked_time` finding names the split.

- Goals under a plan (FR-12): `GET` and `POST /api/plans/{pid}/goals`, `PUT` and `DELETE /api/plans/{pid}/goals/{index}`
  and the POST twin `…/{index}/delete`. A goal has no identifier, so it is addressed by position (a delete shifts the
  later goals down). Writes go through the plan update path (validation, audit row, event). One request test, OpenAPI
  entries, listed in the paged lists.

## [0.1.0] - 2026-10-19

The version number was reset to 0.1.0 before the first crates.io release; the service and the operator interface
are both 0.1.0. This is a lower number than the 0.4.0 that was tagged and released on GitHub (`v0.4.0`, 2026-10-18),
which was never published to crates.io. No code changed.

## [0.4.0] - 2026-10-18

The service and the operator interface are versioned together from this release. The interface changes in this release (Lily widgets, table export, the strict style policy) are in the repository `CHANGELOG.md`.

### Added — the portfolio ledger (EX-12, 2026-10-11)

A funding allocation (source, amount, date) that budget lines draw on, traced in one query to the lines, gates, milestones met and benefits validated, with untraced money stated with its amount; a map from finance cost codes to budget lines; and a read-only reconciliation of a CSV ledger export that lists unmatched codes. Migration 77.

### Added — the outcome scorecard and the de-escalation tracker (EX-10, 2026-10-11)

A named set of KPIs read by finished quarter, an optional starter set of measures with no targets, and a de-escalation tracker: the escalation level as the sponsor set it, criteria with evidence per quarter, and the consecutive quarters met. A quarter with a missing reading breaks the run and says why; nothing ever changes the level. Migration 76.

### Added — go/no-go for safety-critical cutovers (EX-6, 2026-10-11)

A cutover decision with stop criteria that are published before it opens and cannot be edited afterwards (a new version is made instead), criteria marked met or not with evidence, and co-signatures from configured roles. A go needs every criterion met and every co-signature; a no-go or a delay for safety is a decision in its own right and the director pack shows it as such, not as slippage. Migration 75.

### Added — deployment-date change control (EX-5, 2026-10-11)

In a programme delivered as a central platform with local deployment, moving a deployment's go-live is a request: the knock-on to other deployments is computed from the schedule network when it is asked, its labour cost is recorded against the requester, and a named approver (a person or a role such as the escalation board, never the requester) approves or refuses with a reason. Nothing changes until it is approved. Migration 74.

### Added — start control (EX-8, 2026-10-11)

A limit on programmes in active delivery and a capacity check on the constraint pool: a programme moving into executing is refused with the reason and joins a queue, or starts with a recorded, audited override. Paused programmes do not count. Migration 73.

### Added — a sender trait and a delivery row per recipient for email (2026-10-11)

`src/email.rs` defines `Sender` (SMTP via the configured mailer, none, or a recording sender for tests) and the retry rules; `email_deliveries` (migration 72) holds one row per message per recipient with status, attempts, last error and sender; `controllers::email_deliveries::deliver` sends through the sender in force and never sends the same message to the same recipient twice; `GET /api/email-deliveries` lists them for administrators. The notification sinks of kind `email` now send through it. The service was not tested against the bundled Stalwart server.

### Added — triage and pause, reset and stop thresholds (EX-7, 2026-10-11)

Programmes can carry a dated triage and up to three thresholds (red confidence for N issued packs, forecast past a date, P80 cost over a cap). A sweep opens an exception for each crossing; a person records pause, reset, stop or an override with an expiry. Nothing is ever paused automatically; the director pack counts the decisions. Migration 71.

### Added — an optional Stalwart mail server in the compose file (2026-10-11)

`podman compose --profile mail up -d mail` runs Stalwart v0.16 (SMTP, IMAP, JMAP) on loopback ports, with its data in volumes and a pinned bootstrap administrator password; the API gains `SMTP_*` and `EMAIL_FROM` passthrough in the compose environment. First-time setup is by hand ([operations/email-with-stalwart.md](../operations/email-with-stalwart.md)); delivery from the service to a mailbox was not tested.

### Added — the key-person register (EX-11, 2026-10-11)

`/api/key-persons`: single points of failure (a person or a role), the successor and how ready they are, and who is contingent labour; resource managers only, 404 for anyone else. The director pack carries counts and the contingent share of each skill pool, and no name. Migration 70.

### Added — watermelon measures (EX-9, 2026-10-11)

Each director pack carries the watermelon measures, read from the pack and the previous issued pack as stored: self-against-independent gap, late discovery, milestones met with sign-off, and red without a decision, each null with a reason when it cannot be measured.

### Added — register completeness (EX-1, 2026-10-11)

`GET /api/register-completeness` scores each programme's register and names each missing field; the director pack's data-quality panel lists the incomplete ones. An optional deployment switch refuses a budget-line release or a firm allocation on an incomplete programme, naming what is missing; with it off the action goes ahead and the warning is audited.

### Added — named trade-offs for external asks (EX-13, 2026-10-11)

A proposal tagged as an external ask cannot be approved until it names what it displaces (`PUT /api/proposals/{pid}/tradeoff`); the director pack lists the period's asks and trade-offs. Migration 69.

### Added — the reporting method per programme (EX-14, 2026-10-11)

`PUT /api/plans/{pid}/reporting-method`: evm or product. A product programme shows burn-up and throughput in the director pack in place of earned value, or says it has no tasks yet; a change is audited.

### Added — the delivery-model typology (EX-2, 2026-10-11)

`PUT`/`GET /api/plans/{pid}/delivery-model`: central product, central platform with local deployment, or a local programme under central standards, and the organization that owns the delivery. The portfolio map and the director pack show both, and a local programme is shown as not delivered by the organization. Migration 68.

### Added — milestones met only with partner sign-off (EX-4, 2026-10-11)

A milestone can require sign-off from organizations; delivered and met are separate dates, a withdrawn sign-off (with a reason, audited) makes it outstanding again, and `GET /api/milestone-signoffs` and the director pack report the met share and the delivered-not-met gap. Migration 67.

### Added — partner organizations (EX-3, 2026-10-11)

`POST`/`GET /api/organizations` and `PUT /api/organizations/{pid}`: delivery, partner, sponsor and supplier as records. A capacity commitment can name one; an organization can be a director pack audience (`org:<pid>`); a caller whose token has the `organization` attribute reads the packs addressed to it and only its own commitments. Existing partner labels became partner organizations. Migration 66.

### Added — the drum and the pipeline (CC-5, 2026-10-11)

`PUT`/`GET /api/portfolio-drum` (a named skill pool, else the most overloaded) and `GET /api/portfolio-pipeline`: projects needing the drum at once are proposed a staggered start with a capacity buffer and an explanation, over the plans the caller may read. A proposal only; no date is changed. Migration 65.

### Added — buffer management (CC-4, 2026-10-11)

`POST`/`GET /api/plans/{pid}/buffer-plan` freeze the chain and buffers as planned; `GET …/buffer-management` reads each buffer (chain completed, consumed = forecast slip over the buffer, zone from the fever chart's lines), alerts naming a red chain, snapshots as history, and recovery actions that are recorded, audited and closed once. The fever chart now reads a frozen buffer plan in place of a declared buffer and the baselined critical path. Migration 64.

### Added — project, feeding and resource buffers (CC-3, 2026-10-11)

`GET /api/plans/{pid}/critical-chain-buffers`: the schedule at aggressive estimates, the project buffer and a feeding buffer per joining chain sized from the safety removed (cut-and-paste or root-sum-of-squares, printed), a feeding buffer that would push the chain flagged rather than absorbed, and resource buffers as readiness alerts. Advice only; no chain or an unestimated chain task gives `no_buffers` with the reason.

### Added — aggressive and safe estimates (CC-2, 2026-10-11)

`PUT /api/plans/{pid}/tasks/{t_pid}/ccpm-estimate` and `GET /api/plans/{pid}/ccpm-estimates`: each task's aggressive and safe figure, taken from what was recorded, else the schedule-risk range, else (only under the chosen rule) a derivation, with the source printed. A task with a figure missing is listed, never given one. Migration 63.

### Added — the critical chain (CC-1, 2026-10-11)

`GET /api/plans/{pid}/critical-chain`: the longest chain through dependencies and resource links on a schedule levelled for people's time (critical tasks may move, so the finish may), returned beside the critical path and never blended with it. `no_critical_chain` with a reason when nobody is assigned. Advice only; nothing is stored.

### Added — the monthly rhythm of the director pack (DP-12, 2026-10-11)

A schedule per audience drafts the pack for the month that just ended and never issues; the portfolio office records a review (needed before a schedule-made draft can be issued); a person issues; subscribers are notified with a link and never the body. Drafts that stop short of their period are marked stale. `director_pack_schedule` task, `POST /api/director-pack-schedules/sweep`, `/api/director-pack-subscriptions`. Migration 62.

### Added — the director pack as a PDF (DP-11, 2026-10-11)

`GET /api/director-packs/{pid}/pdf`: the stored pack as a deterministic PDF made from the JSON alone, readable by the same audiences; English words only (the writer is Latin-1). `DirectorPack` in the OpenAPI schemas now matches what `GET /api/director-packs/{pid}` returns (`pack` and `body`).

### Added — the capacity heatmap by skill pool and month (DP-10, 2026-10-11)

Skill pools (a role in at most one), partner capacity commitments, and `GET /api/capacity-heatmap` plus the pack's `capacity_heatmap`: demand, own and partner supply, and the gap per pool and month, each cell with a word, a shape and a colour, "no supply recorded" instead of zero, and a table twin. Partner organizations are labels until EX-3; their names are hidden unless the deployment shows them. Migration 61. The pack now lists no section as not yet built.

### Added — validated benefits, per year and non-financial (DP-9, 2026-10-11)

Benefits gain a recurrence, a yearly amount, a classification and a KPI; independent validations (append-only, with evidence) turn a claim into a validated figure, and a validator who is a member of the programme is refused. `GET /api/portfolio-benefits` and the pack's `benefits` section show planned, claimed and validated per programme and in total without adding recurring to one-off, and non-financial benefits by KPI status or "not measured". Migration 60.

### Added — portfolio earned value over the threshold (DP-8, 2026-10-11)

`GET /api/portfolio-earned-value` and the pack's `earned_value` section: each programme's roll-up per currency, from the same code as the plan roll-up, with a configurable BAC inclusion threshold (printed), "below EVM threshold" and `no_baseline` stated rather than blank, and the AC source and EAC variants named. The roll-up endpoint's rows gain `ac_source`, `state` and `eac.variants_used`.

### Added — the buffer fever chart (DP-7, 2026-10-11)

A declared (or rule-given) project buffer per programme, append-only; the pack's `buffer_fever` section and `GET /api/buffer-fever`: chain completed % against buffer consumed %, zones from two configurable sloped lines printed in the pack, edge-plotted recovery and overrun with the true figure, a table twin, and the trail from the last issued pack. The chain is the baselined critical path (the critical chain is not built). Migration 59.

### Added — OpenAPI request and response schemas for the director-pack work (2026-10-11)

`src/openapi_schemas.rs` defines sixty schemas (change requests, the pack summary and pack, delivery confidence, exceptions, aims, the portfolio map, gates, programme status, funding, money, the fever chart) and attaches request bodies and response content to thirty-nine operations already documented. Tests check that every reference resolves, every schema is used, every attachment names a real operation and status, and no name is defined twice. Sections of the pack body that are free-form (exceptions, issues, change-request counts) are documented as objects, not field by field.

### Added — funding sources and financial-year money (DP-6, 2026-10-11)

A funding-source list and an optional source on each budget line; `GET /api/portfolio-money` and the pack's `funding` section group programme money by source, class (capex is capital, opex is revenue) and currency for the financial year, with the existing forecast beside it; a line with no source is counted and listed; classes are never summed unless asked; currencies never. Migration 58.

### Added — gate decisions, planned gate dates and programme status (DP-5, 2026-10-11)

Planned gate dates per plan and gate; the pack's `gate_decisions` lists gates passed, failed and deferred (a hold, or a planned date that passed with no review) and programmes paused and stopped. Programme status changes only by a recorded decision (reason, decider, date, link to a gate review or exception); stopped is terminal, enforced by the service and by a database trigger; a pause counts the programme's allocations and deletes none. The map shows each programme's status. Migration 57.

### Added — delivery confidence, exceptions and the portfolio map (DP-2, DP-3, DP-4, 2026-10-10)

Stated delivery confidence (append-only, self or independent) beside the derived RAG; exceptions that open at amber-red or red, keep their clock and close only on a decision, with a breach task; strategic aims, primary aims and `GET /api/portfolio-map`. The director pack now carries the map (with trend against the previous issued pack) and the exceptions. Migration 56.

### Added — the monthly director pack, first version (DP-1, 2026-10-10)

`/api/director-packs`: drafted once into stored text, issued by a person, then frozen by the database; reissue with a change note; read by audience; a confined partner reader sees only the packs. Holds issues and change requests so far and lists the sections not yet built. Migration 55.

### Added — response cache for the critical path (2026-10-10)

`src/response_cache.rs`: entries keyed by caller and a write epoch that any successful non-read request replaces, 30-second lifetime as a backstop; the privacy gates run before it. Used for `GET /api/plans/{pid}/cpm` on plans of up to 5,000 tasks. `config/test.yaml` now has an in-memory cache so the tests exercise it.

### Added — issues and change requests for the director pack (IR-6, 2026-10-10)

`GET /api/director-pack/issues-and-changes`: counts over the plans the caller may read, with a sentence when nothing is recorded and `available: false` when no plan is readable.

### Changed — the production cache is Redis (2026-10-10)

Loco's `cache_redis` is enabled and `config/production.yaml` uses it (`PROJECT_PORTFOLIO_MANAGEMENT_REDIS_URL` required, pool size `..._REDIS_POOL`); `compose.yaml` gains a password-protected `redis` service with no volume. `/_readiness` is 503 when Redis cannot be reached. Development, tests and `container-dev` keep the in-memory cache. The critical-path answer uses it (see below).

### Changed — a ceiling on the full critical-path answer (RG-16, 2026-10-10)

`GET /api/plans/{pid}/cpm` for a plan of more than 5,000 tasks (`PROJECT_PORTFOLIO_MANAGEMENT_CPM_FULL_MAX_TASKS`) answers `413` unless `?only=critical` or `?full=true` is given. Smaller plans are unchanged.

### Added — change requests (IR-4, IR-5, 2026-10-10)

`/api/plans/{pid}/change-requests` with draft, edit, submit, review, decision, implement, withdraw, links, preview and baseline, and `GET /api/change-requests`. One named approver who is not the requester decides, with a reason; the database enforces the same. A request may carry what-if edits whose forecast equals the sandbox's own answer; a baseline because of one is taken by a person, never automatically. Migration 54.

### Added — handling marks (RG-7, 2026-10-10)

`PROJECT_PORTFOLIO_MANAGEMENT_HANDLING_MARKS` configures an ordered scheme; `GET /api/handling-marks`, `GET`/`PUT /api/plans/{pid}/handling-mark`. A plan above a caller's `clearance` attribute is 404 to them (administrators included) in the guard layer and the shared hidden scope; every plan response carries `X-Handling-Mark`. Migration 53.

### Added — break-glass access to private plans (RG-10, 2026-10-10)

`/api/break-glass`: an eligible person opens a private plan for up to four hours with a stated reason and a named second person, who is told in the same transaction (no notice, no grant). Visibility only; every request it opens is audited; revocable by the holder or an administrator; five a day at most. Migration 52. Also hardened: the plan's issue list is capped at 5,000, the retention periods have a ceiling (an absurd value used to overflow the date arithmetic), strict outbound mode re-checks the resolved address at send time, spreadsheet exports defuse a leading tab or carriage return, and the content check is fuzzed.

### Changed — critical path on large plans (RG-16, 2026-10-10)

`GET /api/plans/{pid}/cpm`: the per-task lookup of a person's calendar is a map and not a scan (the answer was quadratic in the plan's size); new `?only=critical` returns the critical and near-critical tasks and the dependencies between them, with `nodes_total` and `only` in the answer.

### Changed — the plan's task list pages (RG-15, 2026-10-10)

`GET /api/plans/{pid}/tasks` takes `limit` (default 100, at most 500) and `offset`, sets `X-Total-Count`, `X-Limit` and `X-Offset`, and adds `total`, `truncated`, `limit`, `offset` to the body. `counts` are computed over every matching task. Without paging parameters the first 2,000 tasks are returned and `truncated` says whether more exist (before, all of them, however many).

### Added — attachment content checks and a virus-scan hook (RG-8, 2026-10-10)

An upload's bytes must match its declared type, and programs and scripts are refused whatever they claim to be. `ATTACHMENT_SCAN_ADDR` (a `clamd` over TCP) streams each file to the scanner before anything is stored; an infected file is refused and audited, and a scanner that cannot answer refuses the upload (503).

### Added — the access review (RG-9, 2026-10-10)

`GET /api/access-review`: the grants that stand today from the access ledger, oldest first, with age in calendar days and a `review_due` flag (default 365 calendar days); `?format=csv` for a spreadsheet with a decision column. Administrators only; plans the caller cannot read are left out.

### Added — data-subject export and pseudonymisation (RG-6, 2026-10-10)

`GET /api/admin/subjects/{ref}` (everything held about a person reference, all three forms: bare subject, `person:`, `worker:`) and `POST …/pseudonymise` (a preview unless `?apply=true`; one transaction; keeps each form's shape; reaches the protected audit trail only inside it). Administrators only; optional secret `PSEUDONYM_SALT`. The column list is kept in step with `governance/personal-data-inventory.csv` by a test.

### Added — controls for regulated buyers (RG-1 to RG-5, 2026-10-10)

Strict outbound mode for operator-configured webhook and worker targets (`OUTBOUND_STRICT`); a database trigger that refuses `UPDATE` and `DELETE` of audit rows outside the retention task (migration 51); `cargo loco task retention_purge` (dry run by default; read notifications, delivery logs, trend snapshots). Backup scripts can encrypt with gpg. See `governance/production-readiness.md`.

### Added — raise an issue from a risk or a blocked task (IR-3, 2026-10-10)

`POST /api/plans/{pid}/issues/from-risk/{risk_pid}` (kind risk, severity from exposure: 20 or more critical, 12 high, 6 med, else low; owner and text copied) and `POST …/issues/from-task/{task_pid}` (blocked tasks only; kind blocker, owner is the assignee). The source is never changed; one open issue per source, `409` otherwise.

### Added — the issues register across plans (IR-2, 2026-10-10)

`GET /api/issues`: every issue in the plans the caller can read, most serious first then oldest; filters `plan`, `status`, `severity`, `owner`, `open`, `min_age_days` (calendar days); a summary by severity and status, the overdue count and the oldest open issue; capped at 500 rows with `truncated`.

### Added — issues register, plan-scoped (IR-1, 2026-10-10)

`/api/plans/{pid}/issues` (list, raise, read, replace, soft-delete): an issue is something that has happened; kind, severity, status, owner, raised and due dates, a resolution (required to close, enforced by a database check as well), `resolved_on` kept by the service, age in calendar days and an overdue flag. Rules in `src/issues.rs`; migration 50; audited; part of the `risks` module. Request test `tests/requests/issues.rs`; five columns added to `governance/personal-data-inventory.csv`.

### Changed — secure by default (HD-3, HD-4, HD-5, 2026-10-09)

**Breaking.** Login enforcement is now **on** unless explicitly turned off with `PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH=false` or `settings.require_auth: false` in the loco config (the shipped `development.yaml` and `test.yaml` do; the variable wins). The service **refuses to start** when the loco environment is `production` and enforcement is off, and when enforcement is on with no token verifier and no key URL. `GET /metrics.prom` now needs a token. Every response carries `X-Content-Type-Options`, `Content-Security-Policy` (`default-src 'none'; frame-ancestors 'none'`, relaxed for `/swagger-ui`), `X-Frame-Options`, `Referrer-Policy`, `Permissions-Policy`, `Cross-Origin-Opener-Policy` and `Cross-Origin-Resource-Policy`, plus `Strict-Transport-Security` only when the request arrived over TLS (`PROJECT_PORTFOLIO_MANAGEMENT_HSTS`, `…_TRUSTED_PROXIES`). CORS is an explicit allow-list (`PROJECT_PORTFOLIO_MANAGEMENT_CORS_ORIGINS`, exact origins; unset means same-origin only) instead of the framework default. Requests are rate limited per caller (a token bucket per bearer credential, else per client address), tighter for expensive routes and for failed authentication; `429` with `Retry-After` and `RateLimit-*` headers (`PROJECT_PORTFOLIO_MANAGEMENT_RATE_LIMIT*`; off in the development and test configs). New modules `http_security`, `rate_limit`, `trusted_proxy`; tests `tests/hardening.rs` (real router) and unit tests in each module.

### Changed — Oxford spelling and explicit day units (NFR-10, NFR-11, 2026-10-09)

Spelling is Oxford (`-ize`) everywhere, including identifiers, routes and stored values: `GET /api/prioritization` (was `/api/prioritisation`), the risk status `materialized` (migration `m20261009_000049_oxford_spelling` rewrites stored rows), `materialized_risks`, `utilization`. Every duration in days now says "calendar days" or "business days" ("working days" became "business days").

### Added — licence files (HD-1)

The licence texts live in the root `LICENSE/` directory; `tests/licence_files.rs` keeps the manifests and the files in step.

### Fixed — a forecast could miss what had just happened

The throughput forecasts (`GET /api/proposals/forecast`, `GET /api/plans/{pid}/forecast`) bucket history over a half-open window ending at "now", so an event stamped in the same millisecond as the request was dropped — intermittently, and only when the request followed the event closely. The window now ends one millisecond after "now" (`tba::history_window`), so everything recorded up to and including it is counted; the number of periods is unchanged.

### Changed — simulation inputs are returned by the lists

`GET …/risks` now includes `task_pid`, `schedule_impact_days`, `probability_percent`, `cost_impact_minor` and `cost_currency`; task views and `GET …/cpm` nodes include `duration_optimistic_days` and `duration_pessimistic_days`.

### Added — cost-risk and joint Monte Carlo (CR-1..2, 2026-10-05)

`GET /api/plans/{pid}/cost-risk` and `GET /api/cost-risk` (portfolio) simulate final cost per currency from budget lines (low / planned / high, never below what is spent) and register risks with a cost impact. `GET /api/plans/{pid}/joint-risk` simulates cost and schedule together, with delay cost and a joint confidence; a risk with both effects strikes once. Inputs: `PUT …/budget-lines/{id}/estimate`, `PUT …/risks/{id}/cost-impact`.

### Added — milestones as a concept (MS-1..3, 2026-10-05)

`GET /api/milestones` (portfolio view with status, critical-path forecast and slip), `GET /api/milestones/{pid}`, `PUT …/milestones/{m_pid}/tasks` (the tasks a milestone waits for; a linked one is achieved when they are all done), `POST …/milestones/{m_pid}/reopen`. Completing a linked milestone over open tasks needs a reason; every reschedule is kept in an append-only history (optional `reason` on `PUT …/milestones/{m_pid}`).

### Added — KPIs, and the OKR portfolio view (KO-1, KO-2, 2026-10-05)

`/api/kpis` (+ readings): standing measures with a target and a red line; status, trend and staleness derived on read, `no_data` when unread. `GET /api/okrs` lists objectives with derived scores (unmeasured last); objectives and key results can now be edited and deleted (the baseline stays fixed).

### Added — float for the worker (SC-10, 2026-10-05)

`GET /api/me/tasks` gives each task a `schedule` block with its own critical-path total float (and `critical`, `late` flags), or `null` with a `schedule_reason` when there is no schedule data.

### Added — schedule health self-check (SC-9, 2026-10-05)

`GET /api/plans/{pid}/schedule-health` runs fourteen DCMA-style checks (missing logic, leads, lags, relationship types, hard constraints, high and negative float, high duration, invalid dates, resources, missed tasks, critical path test, CPLI, BEI), each with count, threshold, pass and offenders by pid. A check that cannot be computed is `pass: null` with a reason, never a pass. A self-check, not a DCMA compliance assessment.

### Added — schedule-risk Monte Carlo (SC-8, 2026-10-04)

`GET /api/plans/{pid}/schedule-risk` runs a seeded simulation over the task network: P10/P50/P80/P90 finish, the chance of meeting the CPM date, a criticality index and a sensitivity per task, and a finish histogram. Inputs: `PUT …/tasks/{pid}/estimate` (optimistic and pessimistic business days) and `PUT …/risks/{pid}/schedule-impact` (task, business days, probability). Inputs are treated as independent, and the response says so.

### Added — portfolio resource management (SC-7, 2026-10-04)

`GET /api/resource-plan` gives demand against supply by role (or skill) and week or month, in FTE, across plans; `/hours` planned against actual hours. Role-only placeholders (`POST …/allocations {placeholder: true, role}`) are resolved with `POST …/allocations/{a_pid}/resolve`; `PUT /api/resource-roles` sets a person's primary role.

### Added — resource leveling (SC-6, 2026-10-04)

`GET /api/plans/{pid}/leveling` proposes start delays that remove over-allocation within float (advice only); `POST …/leveling/apply` applies confirmed moves through the bulk edit with one audit entry per moved task. `POST /api/tasks/bulk` can now set `start_date`.

### Added — EVM analytics (SC-5, 2026-10-03)

`/api/plans/{pid}/earned-value/forecast` gives every EAC variant by its formula with ETC, VAC, TCPI and traffic lights; `/series` the S-curve data (earned value and cost only on recorded days, snapshotted daily); `/rollup` per-currency totals beneath a plan.

### Added — earned value (SC-4, 2026-10-03)

`GET /api/plans/{pid}/earned-value`: planned value, earned value and actual cost per currency, with SV, CV, SPI, CPI and earned-schedule SPI(t). Percent complete is physical and its method is chosen per plan and per task; a manual percent needs a note and is always flagged. `/performance` now reports the real ratios.

### Added — RACI matrix (RM-13, 2026-10-03)

`/api/plans/{pid}/raci` and `PUT …/tasks/{pid}/raci`: who is Responsible, Accountable, Consulted and Informed on each task. One Accountable per task (refused otherwise, and enforced in the database); incomplete rows are reported, not hidden; CSV export; R, A and I people are auto-subscribed.

### Added — schedule baselines and variance (SC-3, 2026-10-03)

`/api/plans/{pid}/schedule-baselines` takes numbered, append-only snapshots of a plan's task schedule (a reason is required); `/schedule-variance` shows, in business days, what slipped, was pulled in, was added or was removed since. Added tasks are not slip and removed tasks stay listed.

### Added — proposed vs committed bookings (PJ-4, 2026-10-03)

Allocations can be proposed (hoped for) or committed (firm, the default). A proposal never counts toward utilization; `GET /api/capacity` reports it as its own series. Committing one that would put the person over their per-day capacity needs `?confirm=true`.

### Added — availability over time (PJ-3, 2026-10-03)

`/api/availability`: a person's capacity by date range (part-time, leave, ramp-up). `GET /api/capacity` now reads capacity per day from it; with no ranges nothing changes. A person sets their own; resource managers and admins set anyone's.

### Added — MS Project XML import (PJ-10, 2026-10-03)

`POST /api/plans/{pid}/import/mspdi` reads an MS Project XML (MSPDI) file into a plan: tasks, outline, dates, durations, constraints, deadlines, dependencies (with their types, lags and leads) and the calendar. A dry run is the default; a re-import updates in place. Anything not carried over is listed with its reason.

### Added — calendars and constraints (SC-2, 2026-10-03)

Working calendars per plan and per person (a person's recorded absences count), task date constraints (snet, snlt, fnet, fnlt, mso, mfo) and soft deadlines with negative float. Hard constraints need a reason and a permission.

### Added — critical-path engine (SC-1, 2026-10-03)

`GET /api/plans/{pid}/cpm` gives total and free float, critical and near-critical tasks and every critical chain, for all four relationship types with lag and lead. The plan-level critical path now counts lag (previously ignored).

### Added — task schedule fields and dependency kinds (PJ-1, 2026-10-03)

Tasks gain `start_date` and `duration_days`; dependencies gain a relationship kind (fs, ss, ff, sf) and may carry a negative lag (a lead) and join tasks as well as plans. `PUT /api/plans/{pid}/tasks/{pid}/schedule` sets a task's schedule.

### Added — scheduled report runs (T-28e, 2026-10-03)

`report_schedules`, `POST /api/reports/{pid}/schedule`, `/api/report-schedules`: run a saved report daily, weekly or monthly. Each run is stored as an expiring artifact and audited like an export, even at zero rows. Claim-based, so a missed run runs once.

### Added — attachment text search (PL-8, 2026-10-03)

`GET /api/attachments/search?q=` finds attachments by their text (plain text, CSV, Markdown, JSON, .docx, .xlsx, .pptx). PDFs and images are reported as unindexed, never silently skipped. Results follow the access of the attachment's subject.

### Added — notification sinks (webhook and chat) (LT-6, 2026-10-03)

`notification_sinks`, `sink_deliveries`, `/api/me/notification-sinks`: a person registers a signed webhook or a Slack / Mattermost / Discord / Telegram destination for their own notifications. A notification only enqueues a delivery; a dispatcher sends it with bounded retries. Destinations must be public https hosts and are never returned in full.

### Added — PDF board pack and plan summary (PL-10, 2026-10-03)

`GET /api/board/pack.pdf` and `GET /api/plans/{pid}/summary.pdf`: server-rendered documents. The board pack uses the same data function and authorization as the JSON; the summary is masked and carries no people references; both are byte-identical for fixed data when stamped with `as_of`. Unsigned.

### Added — plan links (LT-8, 2026-10-03)

`plan_links` and `/api/plans/{pid}/links`: typed links (docs, repo, ticket, design, chat, other) from a plan to where its documents live. Only absolute http(s) URLs with a host; the service never fetches or renders them.

### Added — guest access (PL-7, 2026-10-03)

`guest_grants` and `/api/plans/{pid}/guests`: scoped, time-boxed, revocable access for outside collaborators (a token with `role=guest`). A guest sees only the plans they hold a live grant on, masked, plus comments if granted; everything else is 404 and they cannot write or enumerate.

### Added — bulk import / export of plans (T-8, 2026-10-03)

`bulk_jobs` and `review_queue_items` (migrations `…_000017`, `…_000018`);
`POST /api/plans/import` (the raw body; `Idempotency-Key`), `POST
/api/plans/export`, job status / download / error-report routes, the review
queue (`confirm` / `reject`) and an artifact sweep; a loco `BulkWorker`. JSONL
and CSV (every nested field as JSON in its cell) are both lossless. A row is
matched by `pid`, a globally-unique external identifier, or `owner_org_id` +
`code`; keyed rows are created, updated or reported unchanged (re-import is
idempotent); a keyless probable duplicate is held for review, never created or
merged. Counts always reconcile; the error report names the field, never the
value. Exports mask people references by default (`full` and soft-deleted rows
need the destructive right), are byte-stable, and are audited even at zero rows.

### Added — file attachments and the artifact store (LT-5, 2026-10-03)

`artifacts`, `attachments`, `/api/attachments`: attach a file (raw body) to a plan, task, risk, proposal, idea, canvas item, budget line or scenario. Type allow-list and size cap enforced before storage; SHA-256 re-verified on download; downloads re-authorized on the subject and served with `nosniff` and a UTF-8-safe `Content-Disposition`.

### Added — personal planner (PL-4, 2026-10-03)

`planned_slots`, `/api/me/planned-slots`, `/api/me/plan`: block time for a task and see a local day's slots in your own zone. Overlaps are reported as clashes (back-to-back is not one); a slot never changes the task's due date; slots also appear in the calendar feed as timed events.

### Added — live board updates (SSE) (PL-3, 2026-10-03)

`GET /api/plans/{pid}/live`: a server-sent-event stream of task created / moved / updated and comment added on a plan, with `Last-Event-ID` resume from a bounded ring and an explicit `resync` when a gap cannot be replayed. In-process hub: per replica.

### Added — plan templates (LT-2, 2026-10-02)

`plan_templates` and `/api/plans/{pid}/save-as-template`, `/api/plans/from-template/{tpl}`: save a plan tree as a template (no people, no identity, dates as offsets) and create a fresh tree from it with a start date. Tasks restart at the workflow's initial state; every plan goes through the normal create path so events and audit are written.

### Added — REST `include=` (RM-12, 2026-10-02)

`GET /api/plans/{pid}?include=…`: embed milestones, risks, tasks, components, time entries or budget lines in one response. Absent `include` the response is unchanged; a disabled module's sub-resource is omitted and listed rather than silently missing.

### Added — timesheets (LT-11, 2026-10-02)

`timesheet_weeks` and `/api/timesheets`, `/submit`, `/decide`: a person's week as a grid by day and plan (integer minutes, billable and non-billable never merged), submitted by its owner and approved or rejected by an approver; an approved week is locked against new entries.

### Added — bulk task edit, copy and move (RM-9, 2026-10-02)

`POST /api/tasks/bulk`, `/copy`, `/move`: change, copy or re-home many tasks in one call, with a result per task and counts that reconcile. A move re-validates against the target workflow and states any status it had to map; `status` is not bulk-editable.

### Added — private plans (RM-8, 2026-10-02)

`plan_access_settings` and `GET/PUT /api/plans/{pid}/access`: make a plan private for named members. A non-member gets `404` (never `403`) on the plan and everything beneath it; lists, duplicate checks, discussion, watchers, approvals, custom fields, task relations and My work omit it; members and admins see it. **Cross-plan aggregate views still include a private plan's figures.**

### Added — iCalendar and Atom feeds (LT-7, 2026-10-02)

`feed_tokens` and `/api/feeds/calendar.ics`, `/api/feeds/me.atom`: per-user revocable token (only its hash stored). The calendar carries the owner's due tasks plus the milestones and sprint dates of those plans (RFC 5545, stable UIDs); the Atom feed carries their notifications, with ETag / 304. Exempt from the bearer guard; scope is the owner's own work.

### Added — subtasks and the derived roll-up (RM-5, 2026-10-02)

`tasks.parent_task_pid` and `GET /api/plans/{pid}/tasks/{t}/rollup`: a parent's due date, estimate, estimate-weighted progress and spent time derived on read from its subtasks, with null + reason for anything that cannot be derived and unestimated children named rather than counted as zero.

### Added — task relations (LT-10, 2026-10-02)

`task_relations` and `/api/plans/{pid}/tasks/{t}/relations`: related, blocks, precedes, duplicates, copied_from. `blocks` stops the blocked task finishing, `precedes` constrains due dates (also at edit), finishing a primary closes its duplicates.

### Added — approval requests (PL-1, 2026-10-02)

`approval_requests` and `/api/approvals`: ask one named person to approve a plan, task, risk, proposal, idea, canvas item, budget line or scenario. Only that person decides, a decision is final, a rejection must carry a comment, only the requester withdraws. Budget lines and scenarios are now also valid comment / watcher subjects.

### Added — watchers (RM-3, 2026-10-02)

`watchers` and `/api/watchers`, `/api/me/watching`: follow a plan, task, risk, proposal, idea or canvas item. A watcher is told once of a comment or task move, never the actor. Auto-watch on create / assign / comment, switchable off with the `auto_watch` preference.

### Added — per-role workflow transitions (RM-2, 2026-10-02)

`workflow_transitions.roles`: a workflow transition may name the roles allowed to make it (empty means anyone, so every existing workflow is unchanged). A restricted move is refused `403` naming the roles and writes no transition row. Roles are the token's `role` attribute.

### Added — typed custom fields (RM-1, 2026-10-02)

`custom_field_defs` / `custom_field_values` and `/api/custom-fields` (definitions, values, search). Types text, date, bool, integer, list, multi_list; plan fields may be kind-scoped; a required task field blocks task creation; values are stored apart from the plan payload so they never reach the matcher; withdrawing a definition keeps stored values readable.

### Added — task components (PL-11, 2026-10-02)

`components` (migration `m20261003_000002_components`) and `tasks.component_pid`: five routes under `/api/plans/{pid}/components`, a `?component=` filter on the task list, and `/components/summary` whose buckets always sum to the plan's task total (every component, empty ones at zero, plus `unassigned`). A task's component must belong to its own plan; deleting one in use is `409`.

### Added — per-plan feature modules (RM-7, 2026-10-03)

`plan_modules` (migration `m20261003_000001_plan_modules`); `GET/PUT
/api/plans/{pid}/modules`; `POST /api/plans?modules_preset=personal`. A plan
exposes a set of modules (`tasks`, `time`, `risks`, `financials`, `milestones`,
`governance`); a plan-scoped route of a disabled module answers `404
module_disabled`, for every method, from a middleware layer. Disabling never
deletes data. No explicit set means the deployment default (all modules unless
`PROJECT_PORTFOLIO_MANAGEMENT_DEFAULT_MODULES` narrows it), so existing plans
are unchanged. Every change is audited with the before and after sets.

### Added — notification preferences (PL-5, 2026-10-02)

`notification_prefs` (migration `m20261002_000004_notification_prefs`);
`PUT/GET/DELETE /api/me/notification-prefs` and `GET /api/me/inbox?tz=`. A user
may switch a notification kind off (nothing is written for them; everyone else
is unaffected) or set it to a daily digest, which collapses the local day's
events for one subject into a single inbox line listing every member. No
preference means today's behaviour. `models::capabilities::notify` now returns
`Result<Option<_>>`: `None` is a recipient opt-out, reported by the automation
engine as `skipped`.

### Added — "My work" and the time-zone doctrine (LT-3 / LT-9, 2026-10-02)

`GET /api/me/tasks?tz=<IANA>[&as_of=]`: the caller's open tasks in five buckets
(`overdue` / `today` / `this_week` / `later` / `undated`, all always present),
computed in **the caller's** zone. New `tasks.due_date` (a zone-free `DATE`;
migration `m20261002_000003_task_due_date`) accepted on task create and update.
Plans the caller cannot read are omitted and counted (`omitted_unreadable`). A
fixed offset or abbreviation for `tz` is refused 422 (it cannot follow daylight
saving). Doctrine in `src/tz.rs` and spec §7.x: store UTC; dates carry no zone;
the server never reads its own zone (`chrono::Local` banned by `clippy.toml` and
a test); portfolio-wide views stay on the UTC date.

### Added — comments and reactions (LT-4, 2026-10-02)

`comments`, `comment_edits` (append-only) and `reactions` (migration
`m20261002_000002_comments_reactions`); routes `/api/comments[/{pid}[/history]]`
and `/api/reactions`. Subjects: plan, task, risk, proposal, idea, canvas item.
A plan-owned subject applies the owning plan's record-level read check. Only
the author edits or deletes; every edit keeps the previous body; a repeat
reaction is idempotent and every reaction kind is counted, zero included. A
comment notifies the subject's owner and earlier commenters, never the author,
once each.

### Added — strategy canvases (LT-1, 2026-10-02)

`canvases` / `canvas_items` (migration `m20261002_000001_canvases`) and nine
routes under `/api/canvases` + `/api/canvas-templates`. Seven built-in
templates (Lean, Business Model, SWOT, empathy map, logic model, risk, goal)
live in `src/canvas.rs` as box lists, so a new canvas type is data, not a
migration. A canvas may be plan-scoped or free-standing; a rendered canvas
reports **every** box, empty ones at count 0. An item can be **promoted** to
an idea, a risk (plan-scoped canvas only; probability and impact required,
never defaulted) or an objective, in one transaction with an audit row naming
the source item; a second promotion is `409`.

### Added — real-Keycloak container test (2026-10-02)

`tests/keycloak_container.rs` (feature `keycloak`, `#[ignore]`d): Testcontainers
starts Keycloak 26.0 under Podman, imports `tests/fixtures/keycloak/mxi-realm.json`,
and checks authentication, the role map and ABAC through the real guard. New
dev-dependency `testcontainers`. Run instructions: spec §11.2a.

### Added — report grouping (T-28e, first half, 2026-09-20)

`report_definitions.group_by` (migration `m20260920_000001_report_group_by`,
nullable; one of `kind` / `stage` / `status` / `start_date` / `target_date`).
A grouped `GET /api/reports/{pid}/run` returns one entry per group value with
the plan count and the group's budget lines summed **per currency** — never
across currencies (`insights::group_report`); `?format=csv` emits one row per
group × currency. Ungrouped definitions run unchanged. Scheduled runs remain
open, blocked on T-8.

### Added — optional Keycloak bearer acceptance; PASETO is now a feature (KC-1, 2026-09-29)

`keycloak` cargo feature (off by default): the blanket guard and the
`AuthUser` / `MaybeAuthUser` extractors also accept an
`Authorization: Bearer <Keycloak access token>`, verified by
`authentication-verifier`'s `keycloak` module and mapped onto the same
`Claims`, so ABAC, masking and audit are unchanged. Configured by
`PROJECT_PORTFOLIO_MANAGEMENT_KEYCLOAK_URL` / `_REALM` / `_AUDIENCES` /
`_ROLE_MAP[_FILE]` / `_REQUIRE_VERIFIED_EMAIL`; unset URL => off; a malformed
configuration logs an error and leaves Keycloak off (fail-closed, service
still boots). A token beginning `v4.` is a PASETO; anything else is offered
to Keycloak. An unmapped Keycloak role grants nothing. New
`auth::request_claims` and `auth::enforce_request` (async) are what the
middleware and extractors use; the sync `enforce` / `bearer_claims` remain
for the PASETO tests.

PASETO verification (`Verifier`, the boot key fetch, the rotation refresh)
moved behind the `paseto` feature, **on by default**, so a default build is
unchanged. `--no-default-features --features keycloak` builds a service with
no PASETO code. New `tests/keycloak_guard.rs` (DB-free) pushes real RS256
Keycloak-shaped tokens, served by a local OIDC provider
(`authentication_verifier::test_idp`), through the real guard. See
`agents/share/runbooks/keycloak-sso.md`.

### Added — opt-in registration of the four standard controls (T-26, PRO-P33)

`POST /api/plans/{pid}/controls/register-standard`: registers
`gate_readiness` (feedforward, fixed at 100%), `work_in_progress` and
`cycle_time_p85` (concurrent, caller-supplied — no default, since a WIP
limit and a cycle-time SLE are plan-specific commitments this service
has no basis to invent), and `budget_variance` (feedback, defaults to
a 10% tolerance, overridable). **Opt-in and per-plan, never
automatic** — a feedforward control's whole design intent is to be
able to block a write once something enforces that, so silently
registering one on every plan would be an unrequested behavioural
change. Idempotent per metric. Retrospectives are deliberately not
included — no metric exists for "a retrospective happened," and this
endpoint does not invent one. See `spec/13-tasks.md` T-26 for the full
decision record, including the verified (not assumed) fact that no
write path in this service currently enforces a feedforward control's
block at all.

### Added — per-user saved views (T-28l)

`POST`/`GET`/`DELETE /api/saved-views[/{pid}]`: a route-scoped filter/
sort/column preset, keyed by the caller's token `sub` and nothing else
identity-shaped (no email, no name). Gated by the required-auth
`AuthUser` extractor — a saved view with no owner makes no sense —
independent of the blanket `PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH`
flag. Every query is scoped to the caller's own `sub`; another user's
view is `404` on read or delete, not `403` — its existence is not
disclosed across users. `GET ?route=` narrows to one route (a saved
view is never applied outside the route it was saved from); omitted,
it lists all of the caller's own views.

Verified end to end with two real minted PASETO identities in a
dedicated test binary (`tests/saved_views.rs`) — needed because the
`verifier` is a process-wide `OnceLock`, the same reason
`tests/enforcement.rs` has its own binary.

### Added — intake demand forecast (T-28i)

`GET /api/proposals/forecast` answers "how many approved proposals in
the next N periods?" by reusing the exact throughput Monte-Carlo
behind `GET /plans/{pid}/forecast`
(`crate::tba::{throughput_history, forecast_items}`, verbatim, no new
pure logic) over the intake pipeline's own `proposal_approved` audit
events instead of a task board's completions. Same seed determinism,
same refusal below `MIN_THROUGHPUT_PERIODS`, and the response names
the history window (`from`/`to`/`periods`/`period_days`) it drew from.
`arrivals_per_period` (`proposals.created_at`) rides alongside for
context but does not feed the forecast.

`proposals` carries no `approved_at` column, so the approval instant
comes from the audit trail (`audit_logs` rows with action
`proposal_approved`) rather than the table itself. See
`spec/13-tasks.md` T-28i.

### Added — deterministic scenario generator (T-28h)

`POST /api/scenarios/generate` builds a **draft scenario** by scoring
every active plan (Smart Score, reusing the exact `Estate` evidence
gathering `GET /prioritization` already uses) and pricing it (budget
lines summed in the cap's currency), then greedily selecting by score
per unit cost within an optional budget cap. Every candidate gets a
rationale row: included with its score and cost, or excluded with
`no_score` / `foreign_currency` / `over_cap` / `must_include_conflict`.
A `must_include` candidate is force-included even when it alone
exceeds the cap — never silently dropped. The generated scenario is an
ordinary `draft`, so `evaluate`/`compare`/`commit`/`rollback` (T-28a)
apply unmodified. The selection itself
(`src/strategy.rs::generate_scenario`) is a pure function, unit-tested
for determinism directly.

Candidates are plans only, never proposals — Smart Score has no
defined evidence trail for a not-yet-promoted proposal. See
`spec/13-tasks.md` T-28h for this and a second scope note found while
writing the test: under the default weights every plan scores via
`momentum` alone (from `updated_at`), so a genuinely `no_score`
candidate needs `momentum` configured to `0`.

### Added — capacity-at-scale regression guard (T-28d)

`tests/requests/scale.rs::capacity_views_do_not_fan_out_with_scale`
seeds 60 plans with allocations across 40 shared people and proves
`GET /capacity`, `GET /capacity/utilization`, and `GET /at-a-glance`
each issue the same, bounded number of SeaORM driver round trips at a
5-plan baseline and at the full 60-plan scale — not timed, counted
directly via a tracing layer over SeaORM's own `#[instrument]` driver
spans (`sea_orm::driver::sqlx_postgres::*`), since no query-counting
test pattern existed anywhere in this repo and `pg_stat_statements` is
deliberately off on the family's test Postgres. Plus
`benches/service_bench.rs::bench_capacity_rollups`, a Criterion bench
over the pure rollup arithmetic (`visibility::summed_percent`,
`effort::utilization`) at the same scale.

This is a **regression guard, not a fix**: all three endpoints were
already query-bounded (confirmed by reading them directly) — the test
proves it and catches a future per-row query creeping in. See
`spec/13-tasks.md` T-28d for the tracing-callsite-caching mechanics the
counter had to account for.

### Added — skill-aware allocation (T-28c)

`allocations.skills_required` (JSONB, short tags) plus `GET
/api/plans/{pid}/skill-gap`, which resolves the assigned person's
skills live against the worker service by `EntityRef`
(`src/workers_client.rs`: lazy verify-on-read, TTL-cached in-process,
never persisted) and reports each required tag `covered`, `missing`,
or `unknown` (with a reason). A non-worker reference, an unconfigured
resolver, or a non-2xx/unreachable worker service all resolve
`unknown`, never `missing`.

The worker service carries no skills endpoint today (confirmed by
reading its `Worker`/`Assessment` models directly), so the resolver is
built against a documented, assumed contract
(`GET {base}/api/workers/{id}/skills`) rather than inventing that
feature inside the worker crate as a side effect of this task. See
`spec/13-tasks.md` T-28c for the full "decided rather than guessed"
note.

### Added — scenario rollback and evaluation provenance (T-28a)

`POST /api/scenarios/{pid}/rollback` un-commits a `committed` scenario
(status → `draft`, `committed_at` → `null`, audited as
`scenario_rolled_back`), refused `409` unless the scenario is
currently `committed` (a new `conflict()` helper). `GET
/api/scenarios/{pid}/evaluate` and `GET /api/scenarios/compare` now
carry `as_of` (when the read ran) and `inputs_read` — every live
`budget_line`/`risk`/`objective_link`/`proposal` row the evaluation
summed, each with its own `updated_at` — so two evaluations of the
same scenario that disagree can say why.

Scoped deliberately narrower than the task's original text, which
described rollback restoring "each member's funding state to what the
commit replaced": `commit_scenario` has never mutated a member's
`budget_lines`/`allocations`/any other row, only the scenario's own
`status`/`committed_at`, so there is no member funding state to
restore and none is invented. See `spec/13-tasks.md` T-28a for the
full "decided rather than guessed" note.

### Added — deadline-shift trigger and rescheduling (T-28g)

Two new automation triggers, narrowed to one field each like
`milestone_due` was: `plan_timeframe_changed` (fires from
`controllers::plans::update`) and `milestone_due_changed` (fires from a
**new** `PUT /api/plans/{pid}/milestones/{m_pid}` reschedule endpoint —
none existed before, a milestone could previously only be created and
completed). Two new actions: `propose_reschedule` (walks direct
`plan_dependencies` successors, computes each one's implied shift, and
writes a notification carrying the proposal — moves nothing) and
`shift_dependents` (applies the same computation instead of only
proposing it, without re-entering the engine).

`src/automation.rs` gains `SuccessorFact`/`ProposedShift`/
`propose_shifts()` (8 unit tests). `src/controllers/automation.rs`
gains `load_successors`/`act_propose_reschedule`/
`act_shift_dependents`; `apply_action` now threads the firing's
`action_index` through (bundled into a new `FiringContext` to stay
under clippy's argument-count lint), so `shift_dependents` can log one
`automation_runs` row per successor actually moved, in addition to the
one row the engine already logs for the action as a whole. 3 new
DB-gated request tests in `tests/requests/capabilities.rs`, including
one proving `shift_dependents` does not cascade into a second rule
watching the successor's own `plan_timeframe_changed`.

Two scope decisions recorded in `spec/13-tasks.md` T-28g rather than
guessed: every successor is proposed the **same** delta as the
predecessor's own shift, regardless of lag (a fixed lag does not change
how a delta propagates through it — lag only matters for the
already-violated check); and `shift_dependents` re-derives the shift
live rather than parsing back a prior `propose_reschedule`
notification, since `notifications.message` carries no structured
payload and re-deriving guarantees the two actions can never disagree.

`cargo test --lib` 406/406, DB-gated suite 88/88 (was 85), clippy
`-D warnings` clean, fmt clean.

### Added — phased budget baseline → EAC/ETC forecast (T-28b)

New pure module `src/financials.rs` (`Baseline`/`BaselinePeriod`/
`Forecast`/`EtcSource`/`ForecastAbsent`, `forecast()`/
`rollup_forecast()`, 10 unit tests) and HTTP surface
`src/controllers/financials.rs`:

- `POST`/`GET /api/plans/{pid}/budget-baselines` — approve a
  baseline version (planned cost per period, one currency, frozen at
  approval); append-only, a re-baseline needs a reason, the
  predecessor stays reproducible from its own version.
- `GET /api/plans/{pid}/financials/forecast` — `EAC = AC + ETC`, ETC
  from the plan's latest TPC cost-estimate-to-complete where
  recorded, else the baseline's own not-yet-elapsed periods; a plan
  with neither reports `null` with `no_currency_signal`, unchanged.
- `GET /api/financials/forecast?plan=&depth=` — the same forecast
  rolled over `parent_ref` (reuses `tba::walk_descendants` verbatim),
  one row **per currency**, never merged into one sum.

`GET /plans/{pid}/performance`'s `spi`/`cpi` stay `null` — a baseline
alone is not earned value — but the reason now distinguishes
`no_baseline` from a new `no_earned_value_signal` once a plan actually
has one, so the message stays true rather than becoming a stale lie.
See `spec/13-tasks.md` T-28b for the two scope decisions this made
explicit rather than guessing (why SPI/CPI still aren't wired, and how
the forecast's own currency is resolved).

Migration `m20260918_000001_budget_baselines`: `budget_baselines` +
`budget_baseline_periods`, both append-only (no `deleted_at`, matching
`phase_transitions`' precedent). 6 new DB-gated request tests in
`tests/requests/financials.rs`, verified against a real Postgres
(`scripts/ci-check.sh test-db`); `cargo test --lib` 400/400, clippy
`-D warnings` clean, fmt clean.

### Fixed — a hardcoded `spent_on` date aged out of its own test's window

`tests/requests/effort.rs::someone_on_leave_reports_null_not_zero_percent`
recorded a time entry at a fixed `"2026-08-20"` and read it back through
`GET /api/capacity/utilization?window_days=28`. That passed for exactly
28 calendar days after the date was written and then failed on every date after
— caught by this PR's own `db` CI job on 2026-09-18, 29 calendar days past the
hardcoded date, unrelated to anything this PR actually changed. Fixed
by computing `spent_on` and the leave period relative to
`chrono::Utc::now()` (mirroring `tests/requests/insights.rs`'s existing
pattern) rather than a fixed calendar date. Verified locally against a
real Postgres: `scripts/ci-check.sh test-db
project-portfolio-management/project-portfolio-management-service-with-rust`,
79/79 passing.

### Added — explainability pin: every derived GET discloses its inputs (T-28j)

`src/openapi.rs`'s test module gains
`every_derived_get_discloses_its_inputs_or_is_exempt_as_plain_crud`: walks
every `GET` operation in the hand-written OpenAPI document (the same
mechanical enumeration `spec_and_mounted_routes_agree_both_ways` already
uses) and asserts each one either carries a substantial description /
known disclosure marker ("null", "unmeasured", "withheld", "as_of",
"reason", "even at zero", …) or sits in a new `NON_DERIVED_GET` register
for a genuinely plain record read — the same register-shrinks-only
discipline `KNOWN_UNDOCUMENTED` already established, backstopped by
`non_derived_get_register_is_accurate`. Running it against the document
as it stood found two real gaps: `/api/plans/{pid}/time-entries` was
correctly plain (moved to the register), and `/api/reviews/consensus`
was a genuine miss (an aggregate verdict with undocumented `null`-on-
no-scores / `null`-on-tie behaviour), fixed with a real `description`
rather than loosening the test. `project-portfolio-management/spec/
02-scope.md` §2.3 gains the "no model-driven assistant inside the
service" refusal this task also calls for, cross-referencing the test
by name.

### Added — rollup attrition record (TBA-12, repo `tasks.md` PA-3)

`GET /api/plans/{pid}/rollup` gains an `attrition` key: a named,
ordered, parent-linked trail (`root_plan` → `walked_plans` →
`tasks_scanned`, then a `finished`/`work_in_progress`/`not_started`
three-way partition) explaining the `combined` figures' denominator
inside the response. `src/tba.rs`: `AttritionStep`,
`RollupAttritionInputs`, `ROLLUP_ATTRITION_STEP_LABELS`,
`ROLLUP_ATTRITION_PARTITION_PARENT`, `rollup_attrition_trail`, 6 new
unit tests. A **reinterpretation** of care-pathway's T-14g CONSORT
attrition trail (`agents/share/time-based-analysis.md` §8), not a
literal port: this endpoint's cohort is reached by a bounded
containment tree walk with a per-plan task-count cap, not a linear
status/window/suppression screen, so the step vocabulary names the
tree walk's own `truncated`/`revisits` and the per-plan `MAX_TASKS`
cap rather than reusing care-pathway's literal labels. See
`project-portfolio-management/spec/time-based-analysis.md` §7.5/§15/§16
for the full account, including why patient-flow's leg of PA-3 was
corrected rather than built (its `time-analysis` endpoint serves one
stay, not a cohort — no denominator to explain).

### Added — outbound signed webhooks as a relay sink (T-28m, root `tasks.md` EV-3)

`src/webhooks.rs`: a `WebhookSink` beside the relay's existing
`LoggingSink`/`FluvioSink`, delivering the outbox envelope to
operator-configured URLs (`PROJECT_PORTFOLIO_MANAGEMENT_WEBHOOKS[_FILE]`,
JSON, per-target event-kind filter). Every delivery is signed
(`X-Mxi-Signature`, HMAC-SHA256 over the exact request body through the
shared `integrity-mac` crate's new `Domain::Webhook`) and carries
`X-Mxi-Event-Id` for receiver-side dedup. A `5xx`/transport failure is
retried with exponential backoff; a `4xx` is not. Delivery is
**best-effort and never blocks the durable bus**: `WebhookSink::send`
spawns each delivery and returns immediately, and `src/relay.rs`'s new
`CompositeSink` keeps the primary sink's failure as the only thing that
leaves an outbox row unpublished. Every delivery's final outcome is
recorded in a new `webhook_deliveries` table. No MAC key configured ⇒
webhook delivery refuses to start (logged, the primary relay is
unaffected) rather than send unsigned deliveries.

Verified live against a real Postgres and three local mock HTTP
receivers, not just unit-tested: the sent signature was independently
reproduced from the root key and the published HKDF derivation; a
`503,503,200` receiver was retried exactly 3 times and a `400` receiver
exactly once, both confirmed in the delivery log; the no-key refusal
left zero deliveries while the primary outbox row still published.
`cargo test --lib` 382/382 (was 366); `cargo fmt`/`clippy --all-targets
-D warnings` clean in this crate and its `migration/` subcrate;
DB-gated suite 80/80. See this crate's `spec/13-tasks.md` T-28m and
root `tasks.md` EV-3 for the full record.

### Fixed — two container-boot defects, found via the T-28o runbook exercise (2026-09-07)

Writing `agents/share/runbooks/first-deployment.md` (shared family guidance, not in this repository)'s
family go-live runbook (root `tasks.md` EV-4) meant actually building
and booting this crate from a fresh container against a real Postgres,
not reading the prior 2026-08-03 "verified end-to-end" claim as still
current. Two real, previously-undiscovered defects turned up:

1. `config/production.yaml`'s dead loco JWT `auth:` block —
   `secret: {{ get_env(name="JWT_SECRET") }}` had no `default` — crashed
   boot with no `JWT_SECRET` env var set, for a value this crate reads
   *nowhere* (`loco-rs` is built without the `auth` Cargo feature; this
   family issues PASETO v4.public, never JWT — `agents/share/jwt.md`).
   loco's own `Config.auth` field is `Option<Auth>`, so the fix is
   deleting the block entirely, not defaulting it. The identical defect
   was found and fixed in organization's, care-pathway's, and case's
   `production.yaml` too.
2. `Dockerfile` never `COPY`'d `benches/` — this crate's `Cargo.toml`
   declares `[[bench]] name = "service_bench"`, and Cargo refuses to
   parse the manifest at all without that path present, even for a
   `--bin`-only build. The identical gap existed in case-service's
   Dockerfile and (independently) in organization-service's.

Both fixed and re-verified: `podman build` from the repo root, `db
migrate` against a real Postgres, `start`, then
`PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH` toggled off→on against the
live container confirming `GET /api/plans` goes `200`→`401` while
`/_health`/`/metrics.prom` stay `200` throughout — exactly what the new
runbook documents. See root `tasks.md` EV-4 and this crate's own T-28o.

### Security — gate the oversight bulk-read endpoints as a privileged read (SEC-PPM-3)

`evidence_pack`, `auditor_trail`, `board_pack`, and `board_investments`
relied solely on the coarse `/api/*` blanket guard, so under the
built-in default ABAC policy any signed-in caller — not just
`svc`/`admin` — could pull the full audit trail or board investment
register. A new `authorize_oversight_read` helper (mirroring
case-service's `authorize_bulk`, SEC-G1) gates all four at
`Action::Destructive`, a no-op when
`PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH` is off. New assertions in
`tests/enforcement.rs` prove `403` for a plain-read-tier token and
`200` for `access=admin`/`svc=true`, verified against a real Postgres.
`cargo test --lib` 368/368; `cargo clippy --all-targets -- -D
warnings` / `cargo fmt --check` clean. See spec/index.md SEC-PPM-3.

### Fixed — doc drift: stale MSRV 1.95/N-3 reference (2026-09-06)

`Cargo.toml` already declares `rust-version = "1.96"` (matching
`ci/msrv.txt` and the repository's current **N-2** policy), but the
`[0.3.0] - 2026-08-26` entry below still says `"1.95"` and
"current-stable-minus-three" — the policy in effect when that entry
was written, since tightened. That entry is left as-written (a dated
record of what was true then); this entry is the correction, matching
the pattern already used for course-service (T-29) and
authentication-verifier (AV-3). No behaviour change — `Cargo.toml`,
`ci/msrv.txt`, and `scripts/ci-check.sh msrv` already agreed on 1.96
before this change.

### Fixed — `list`/`search`/`check-duplicates` could disclose a plan the caller's direct read denies (SEC-PPM-1)

`GET /{pid}` and `GET /{pid}/export` were the only handlers running a
record-level ABAC decision (`crate::auth::authorize_record`); `list`,
`search`, and `check_duplicates` returned every plan's pid/name (or
scored hit) unconditionally. With
`PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH` on and a policy that
**denies** read past some phase gate (`resource.stage`, PPM-3), those
three collection endpoints still surfaced a denied plan's existence and
name — a collection read disclosing more than the equivalent single
read (`agents/share/security.md` invariant 5). A new `readable_refs`
helper filters `list`/`search` rows through `authorize_record` per row
(keyed on the row's own `stage` column), omitting a denied one rather
than erroring the whole call; `check_duplicates` gained a
`MaybeAuthUser` extractor (it took none before) and applies the
identical per-candidate filter before scoring a hit. With enforcement
off (the default) or no deny rule configured, this is a no-op. New
DB-gated test (`tests/list_search_check_duplicates_authz.rs`) advances
one plan through gate 0 and proves a denied caller's
`list`/`search`/`check-duplicates` all omit it while still surfacing an
ungated plan, and that an unrestricted caller sees both everywhere. See
spec/index.md SEC-PPM-1 (including a correction to the task's original
"mask the lead/owner-org fields" framing — `PlanRef`/`ScoredRef` never
carried those fields to begin with, so the real, provable gap was
authorization filtering, not field redaction — the same finding
care-pathway-service's twin task CP-T2 made).

### Security — audit the oversight bulk-read/export endpoints (SEC-PPM-2)

`GET /api/auditor/evidence-pack` (bundles a period's decisions plus up to
2000 audit rows, JSON or CSV) and `GET /api/auditor/trail` (the
estate-wide audit-trail explorer) only ever *read* `audit_logs` to build
their response — neither wrote a row for the act of exporting/reading
it, unlike the posture `agents/share/bulk-import-export.md` §8 ("every
export is audited") and case-service's SEC-B8 require. Both handlers now
write an `audit_logs` row (actor, requested window, and — for the
evidence pack — format) before delivering the response, and a write
failure now refuses the response rather than silently under-recording
the disclosure. New DB-gated request tests
(`tests/requests/oversight.rs`) prove each endpoint writes exactly the
expected audit row, readable back via `GET /api/plans/audit/recent`.
See spec/index.md SEC-PPM-2.

### Added — control action → task conversion (T-26 remainder)

- **Control action → task conversion** (`POST
  /api/actions/{pid}/convert`): converts a `control_actions` row into a
  task on the control's own plan, in that plan's workflow-initial
  state, carrying the action's description as the task title and
  transactionally recording the task's opening transition — the same
  invariant `engineering::create_task` already upholds, so a converted
  task is analysable identically to a hand-created one. Stamps
  `converted_task_pid`; refuses a second conversion of the same action
  and a conversion of a closed one (`422`); an unknown action is `404`.
  Issue conversion is deliberately not offered: this service has no
  `issues` store yet (FR-14, still deferred), and the migration's own
  doc comment says actions convert into work stores that already
  exist, which issues are not — `converted_issue_pid` stays reserved,
  always `NULL`. Verified live against a fresh Postgres: 75/75 request
  tests (was 74, +1 for
  `converting_a_control_action_creates_a_task_on_the_plan`); `cargo
  fmt --check` / `cargo clippy --all-targets -- -D warnings` clean.

### Added — milestone-due date-arrival trigger (T-21, FR-32)

- A new `milestone_due` trigger kind fires when a milestone's own `due`
  date has arrived — the one dated field in the domain with
  unambiguous "arrived" semantics (a task's `due_at`/`start_at`/
  `finish_at` are each ambiguous about which one "the" date-arrival
  trigger would mean, so this ships narrowly on milestones rather than
  guessing a task-date convention).
- Unlike every other trigger, nobody's write makes a due date "arrive"
  — there is no event to hang the rule on — so this needed its own
  **exactly-once claim** rather than the existing fire-on-write path.
  New table `automation_milestone_fires (automation_pid, milestone_pid)`
  (migration `m20260902_000002_automation_milestone_fires`) with a
  `UNIQUE (automation_pid, milestone_pid)` constraint, claimed via
  `INSERT … ON CONFLICT DO NOTHING`. A suppressed conflict surfaces
  from sea-orm 2.0.2's `exec_with_returning` as `DbErr::RecordNotFound
  ("Failed to find inserted item")` — confirmed by running the claim
  twice against a real Postgres, not assumed from the crate source
  (which also defines a `RecordNotInserted` variant used by a
  different insert code path, `TryInsert`, not this one).
- New `POST /api/automations/milestones/sweep`
  (`sweep_milestone_due`): finds overdue, undone, non-deleted
  milestones (capped at `SWEEP_CAP`), and for each enabled
  `milestone_due` rule matching the milestone's plan, attempts the
  claim before applying the rule's actions — so a rule/milestone pair
  fires exactly once, ever, no matter how many times the sweep runs.
  The optional scheduler ticker now calls this sweep on every tick
  alongside the existing `sweep_due`; the endpoint also works
  standalone for a deployment driving both sweeps from external cron.
- `fire()`'s action-application logic is extracted into a shared
  `apply_rule_actions` helper so the write-triggered path and the new
  sweep log multi-action outcomes identically.
- Verified live: a new request test seeds one overdue and one
  far-future milestone, a matching `milestone_due` rule, sweeps twice,
  and confirms `fired: 1, already_claimed: 0` then `fired: 0,
  already_claimed: 1` — with exactly one `automation_runs` row
  throughout and the far-future milestone never firing.
  `cargo test --lib` 360/360 (was 358, +2); DB-gated suite 76/76 (was
  75, +1).
- **Field-change and SLE-breach triggers are deliberately not
  included** — both need a product decision (which fields count as
  "changed"; which SLE source and a once-only notification schema)
  that a mechanical implementation would otherwise have to invent. Left
  open in spec §13 T-21 pending that decision, on the same reasoning
  basis as the PRO-P33 controls-registration deferral.

### Added — multi-action automation rules (T-21, FR-32)

- A rule may now declare **more than one action**, applied in the
  array's declared order, with **each action's outcome logged
  separately**: `automations.action_kind`/`action_value` (one action)
  is replaced by `actions JSONB NOT NULL DEFAULT '[]'`
  (`[{"kind": …, "value": …}, …]`), and `automation_runs` gains
  `action_index` so a firing of an N-action rule writes N run rows
  instead of one silently overwriting the next. A `CHECK
  (jsonb_array_length(actions) > 0)` refuses an empty list even from a
  direct insert; migration `m20260902_000001_automation_multi_action`
  backfills every existing single-action rule into a one-element array.
- New pure `automation::validate_actions` (5 tests): validates every
  declared action with the existing per-kind `validate_action` and
  names the offending 0-based index on failure; capped at 20 actions
  per rule.
- `POST /api/automations`'s body changed from `action_kind`/
  `action_value` to `actions: [{kind, value}]` — a breaking change with
  **no back-compat shim**: there is no front-end consumer of this
  endpoint yet (repo `tasks.md` PRO-P20) and this service is pre-1.0
  with synthetic data only, so a clean cut was chosen over carrying two
  request shapes.
- Verified live against a fresh Postgres: a new request test seeds a
  two-action rule (`add_label` on an already-labelled plan, then
  `assign`) and confirms the first action logs `skipped` while the
  second still applies, proving one action's non-fatal outcome does
  not block the next. `cargo test --lib` 358/358 (was 353, +5);
  DB-gated suite 75/75 (was 74, +1).

### Added — OpenTelemetry OTLP export (PRO-H12 slice 7 of 7)

- Real OpenTelemetry OTLP export (`src/observability.rs`, repo
  `tasks.md` PRO-H12 slice 7 of 7 — the last): a `tracing-opentelemetry`
  bridge over an OTLP/gRPC span exporter, plus an OTLP/gRPC metric
  exporter feeding an `http.server.request.duration` histogram. On by
  default at `OTLP_ENDPOINT` (default `http://localhost:4317`); set it
  to the empty string to disable export and keep only local logging.
  Ported from case-service's slice 6; confirmed rather than assumed
  that this crate, like the other three loco-idiomatic registries, has
  exactly one router-construction surface, so `trace_mw` is layered
  once in `after_routes`. Proved end to end against a real in-process
  OTLP/gRPC collector (`tests/otlp_export.rs`, `tests/otlp_middleware.rs`),
  not merely against in-process SDK state. This closes repo
  `tasks.md` PRO-H12 — every entity registry in the family now
  exports real OTLP/gRPC traces and metrics.

## [0.3.0] - 2026-08-26

The project-management suite (entity spec §13 T-15 … T-27, landed
2026-08-25/26): custom workflows, the OKR engine, effort and time
tracking with per-person utilization, sprint ceremonies, project
phases, Flow Distribution, Total Project Control, the controls
register, and value realization / strategic performance — plus the
time-based-analysis completions (TBA-9/10/11) and the earlier
unreleased hardening below. Nine migrations
(`m20260825_000001` … `000006`, `m20260826_000001` … `000003`); the
embedded matcher moves to 0.2 for the `Plan.phase` wire addition.

### Added — custom workflows (T-15 / FR-26)

Pure `src/workflow.rs`; migration `m20260825_000005_workflows` (three
tables: `workflows`, `workflow_states`, `workflow_transitions`);
`src/controllers/workflow.rs` — `POST`/`GET /api/workflows`,
`DELETE /api/workflows/{pid}`, `GET /api/plans/{pid}/workflow`. The
task **create** and **move** paths now validate against the workflow in
force rather than a compile-time constant.

- **Resolution order:** the plan's own workflow, else the deployment
  default, else the built-in vocabulary — a plan with nothing
  configured behaves exactly as before. **An empty transition set means
  unconstrained**; constraint is opt-in.
- **Schema-enforced:** every state's `category` is `NOT NULL` + CHECK
  (an uncategorized state is impossible even by direct insert), and a
  partial unique index makes two initial states impossible.
- **Two defects found by testing, both fixed:** `done_at` was stamped
  on the literal string `"done"`, so a board whose final column was
  renamed (`shipped`) never stamped it — now stamped from the state's
  **category** on both paths. And the TBA flow classes were keyed on
  status names, so a custom vocabulary arrived with no classification;
  `workflow::default_flow_classes` now derives classes from the
  categories, overlaid with `tba::default_classes()` so the built-in
  `in_review` stays *necessary* non-value-adding rather than silently
  raising every untouched board's flow efficiency (pinned by a test).
- **Not built:** a workflow edit route (withdraw and re-register);
  issue workflows are resolvable but unused (no issues sub-resource).

### Added — the OKR engine (T-16 / FR-27)

Pure `src/okr.rs`; migration `m20260825_000006_key_results`
(`key_results` + `key_result_check_ins`); `src/controllers/okr.rs` —
`POST`/`GET /api/objectives/{pid}/key-results`,
`POST`/`GET /api/key-results/{pid}/check-ins`,
`GET /api/plans/{pid}/okr`.

- **Key results hang off `objectives`, not `goals[]`** — the spec was
  corrected first: `Goal` carries no identifier (addressable only by
  array position, so a `goal_id` binding would be orphaned by any
  reorder), while an objective has a `pid`, a `period` (the OKR cycle),
  and weighted plan alignment through `objective_links`. The plan score
  is weighted by that existing link weight, not a second notion of
  importance invented for OKRs.
- A `decrease` key result starts at its baseline and reads **0%**, not
  100%; a check-in moves `current_value` and leaves `start_value`
  untouched; an unmeasured objective is reported, never scored as
  zero; start-equals-target is refused at write. `maintain` without a
  tolerance and a `currency` metric without a currency code are
  CHECK-refused as well as handler-validated.

### Added — effort / time tracking (T-17 / FR-28)

Pure `src/effort.rs`; migration `m20260826_000001_effort`
(`time_entries`, `working_time_configs`, `non_working_periods`);
`src/controllers/effort.rs` — `POST`/`GET
/api/plans/{pid}/time-entries`, `GET /api/plans/{pid}/effort`,
`POST /api/working-time`, `POST /api/non-working`,
`GET /api/capacity/utilization`. Roll-ups per plan, task and assignee,
every one labelled **asserted**; uncategorized effort is reported
separately rather than folded into `opex` (which would flatter the
capitalizable share); an entry over 1440 minutes for one date is
refused — a day cannot hold more.

### Added — per-person utilization (T-24 / FR-35)

`GET /api/capacity/utilization?by=plan|team|person`, under the five
stated obligations of `agents/share/time-based-analysis.md` §7.1.

- Somebody on leave for the whole window reports `null` with
  `all_non_working`, **never 0%** — leave leaves the denominator, and
  0% would read as measured idleness. No declared capacity is its own
  reason (`no_declared_capacity`): an unknown denominator, not zero.
- Below the suppression floor the figure is withheld with its inputs
  still returned; team utilization sums numerator and denominator
  (never a mean of ratios); at or over 100% is flagged, not clamped.
- Per-person cycle time, throughput and flow efficiency remain
  **absent from every endpoint** — the family-wide refusal stands.

### Added — sprint ceremonies (T-18 / FR-29)

Migration `m20260826_000002_ceremonies` (`ceremonies` +
`sprint_commitments`); `src/controllers/ceremony.rs` — `POST`/`GET
/api/sprints/{pid}/ceremonies`, `POST /api/sprints/{pid}/commit`,
`GET /api/sprints/{pid}/commitment`. The retrospective already existed
as `sprint_notes`; this adds planning, daily and review, and the
commitment snapshot. **The commitment is written once** — a second
`commit` is refused (handler *and* partial unique index), because a
rewritable commitment would let mid-sprint scope look like scope
committed at the outset; the view **names** what was added and removed
afterwards. Every ceremony kind is reported even at zero, so a sprint
that never retrospected is a finding, not a missing row.

### Added — project phases (T-19 / FR-30)

Pure `src/phase.rs`; migration `m20260825_000003_phase_transitions`
(denormalized `plans.phase` with a CHECK, an append-only
`phase_transitions` log, no backfill); `src/controllers/phase.rs` —
`PUT /api/plans/{pid}/phase`, `GET /api/plans/{pid}/phase-history`.

- One-step advancement; a skip is `422` **and names the phase
  skipped**; a backward move needs an explicit reason; an unknown token
  is refused, not coerced. Per-phase durations partition the elapsed
  time exactly and survive unsorted input and clock skew. `DELETE` on
  the history is `405` — append-only expressed as an absent route.
- The matcher gains `PlanPhase` + `Plan.phase` (0.2), informational-only
  and pinned never-scored, following the `PlanStatus` precedent.
- **Known gap, recorded not hidden:** `plans.phase` is not a separate
  field in the integrity pre-image (its authoritative value rides in
  `data`, which *is* covered); closing it means a
  `RECORD_HASH_VERSION` bump that would read as a false tamper alarm
  estate-wide, so it waits for a change that needs one anyway.

### Added — Flow Distribution (T-20 / FR-31)

Pure `src/distribution.rs`; migration `m20260825_000004_flow_type`
(nullable CHECK-constrained `tasks.flow_type`);
`src/controllers/distribution.rs` —
`GET /api/plans/{pid}/flow-distribution` with the subtree rollup.

- **The work type is declared, not derived** — the spec was corrected
  first: the specified derivation read fields that do not exist
  (`tasks` has no `goal_id`; there is no `issues` table), and would
  have classified everything `unclassified` while appearing to work.
- `unclassified` is **not storable** (it is the *absence* of a
  declaration); a declared intended mix produces gaps only for the
  types it names; a malformed intent is warned about and ignored
  wholesale. **A bug the tests caught:** an out-of-range intended share
  produced a gap of ≈ −9.2e18 via unchecked arithmetic — now
  range-guarded where the arithmetic is.

### Added — Total Project Control (T-25 / FR-37)

Pure `src/tpc.rs` — DIPP (EMV / CEC), the progress index, banding, the
stored-vs-computed divergence, and currency-scoped triage; money in
minor units, ratios in basis points, **no float**. Migration
`m20260825_000001_total_project_control` with
`dipp_progress_index_ratio` as a Postgres **`GENERATED ALWAYS`** column
(`NULLIF` denominator, so a zero baseline is `NULL` rather than an
insert-time division error, and the ratio can never disagree with its
own inputs) and a CHECK refusing a negative cost-estimate-to-complete.
`src/controllers/tpc.rs` — `POST`/`GET /api/plans/{pid}/tpc`,
`GET /api/plans/{pid}/tpc/report`, `GET /api/tpc` (triage).

- `CEC = 0` reports `null` **with a reason**, never infinity; a
  negative EMV is not clamped and bands `value_destroying`; triage sets
  aside a foreign currency and an undefined DIPP rather than ranking
  them as zero; two plans with equal remaining value and cost rank
  identically however much has been sunk into either — the property
  the whole metric exists for. Mapping doc:
  `../spec/total-project-control/index.md`.

### Added — the controls register (T-26 / FR-38, FR-39)

Pure `src/controls.rs` — the three timings (feedforward / concurrent /
feedback) and the response each permits, standard validation against
the metrics the service actually produces, four comparators, and the
coverage rollup. Migration `m20260825_000002_controls` (three tables;
CHECKs on `timing`, `comparator`, `verdict`, `kind` — the `verdict`
CHECK keeps `unmeasured` a real third value, so a typo cannot fall
through as "not a fail"). `src/controllers/controls.rs` — `POST`/`GET
/api/plans/{pid}/controls`, `GET /api/plans/{pid}/controls/coverage`,
`GET /api/controls/coverage`, `DELETE /api/controls/{pid}`,
`POST`/`GET /api/controls/{pid}/readings`,
`POST /api/readings/{pid}/actions`.

- An unknown metric is refused at **registration**, not left
  permanently unmeasured; a valueless reading is `unmeasured`, not a
  pass, and is excluded from the pass rate; a failing reading with no
  action and no explicit `accept` appears as **unanswered**; every
  timing appears in coverage even at zero.
- **Open:** action → task/issue conversion (the `converted_*_pid`
  columns exist, always `NULL` today), and registering the controls
  that already exist in all but name (gate readiness, WIP limits, the
  SLE, retrospectives).

### Added — value realization + strategic performance (T-22 / T-23, FR-33 / FR-34 / FR-36)

Pure `src/value.rs`; migration `m20260826_000003_value`
(`business_case_targets`, `value_points`, `adoption_snapshots`,
`satisfaction_responses`); `src/controllers/value.rs` — `POST
/api/plans/{pid}/{business-case,value-points,adoption,satisfaction}`,
`GET /api/plans/{pid}/{value-realization,performance}`.

- **A plan with no value points is `unrealized`, never a total loss.**
  `approved_at` has no update path, and a second first-measurable value
  point is refused by a partial unique index — the Time-to-Value clock
  stops once, and Time to Value is a distribution (nearest-rank
  p50/p85), never a mean.
- Adoption refuses a zero denominator at write and stores its own
  `definition` and `window_days`; investment is actual cost, and
  **mixed currencies withhold the ROI** rather than adding pounds to
  euros (the `budget_lines` shape carries a currency per line). The
  evidence mix (`measured_share_basis_points`) is disclosed.
- Strategic performance: NPS always carries its response count and
  reports `null` with `no_responses` rather than zero; responses store
  a **role, never an identity**; **SPI and CPI report `null` with
  `no_baseline`, never `1.0`** — a plan without a phased budget
  baseline is unmeasured, not on plan. Not built: the phased baseline
  itself, NPV, Strategic Alignment Index, defect density — each needs
  an input the service does not hold.

### Added — `plan_phase_changed` automation trigger (T-21 partial / FR-32)

Wired into the phase controller; deliberately its **own** trigger
rather than folded into `plan_stage_changed` — the gate stage and the
project phase are separate ordered vocabularies, and one rule firing on
both would fire on the wrong kind of change half the time. Phase
filters validate against **phases**, not task statuses (pinned by
test); the phase change commits before the rule fires, so a failing
rule never undoes the operator's move. **Open:** field-change,
date-arrival and SLE-breach triggers, and multi-action rules.

### Added — request tests for the suite (T-27)

Fourteen `#[ignore]`d request tests (`tests/requests/workflow_phase.rs`,
`tests/requests/metrics_control.rs`, `tests/requests/effort.rs`),
taking the DB-gated suite from 47 to 61 — each one a check previously
performed only by hand against a running service, now in CI, with the
assertions chosen for the *refusals*: undefined is not zero, unmeasured
is not a pass, unclassified is not a feature, a skip names what it
skipped. **It immediately found a real gap:** `tasks.flow_type` existed
and Flow Distribution read it, but nothing could set it — the field was
never added to the task-create payload (the manual pass seeded rows
with `psql`). Fixed: `flow_type` is accepted and validated on create,
with `unclassified` deliberately not accepted as an input.

### Changed — embedded matcher 0.1 → 0.2

`project-portfolio-management-matcher` 0.2.0: `Plan.phase` /
`PlanPhase` (an additive, `#[serde(default)]` wire-format field, pinned
never-scored). No matching behaviour changes; stored payloads
round-trip unchanged.

### Added — cross-plan rollup (TBA-9)

`GET /api/plans/{pid}/rollup`: flow across a plan and everything it
contains. This closes the last open TBA task.

**The combined figures are the union of the subtree's tasks, not an
average of the children's ratios.** Averaging ratios weights a
five-task plan equally with a five-hundred-task one — the same error
the item-level analysis already rejects.

**The per-plan table always ships with it, and for a portfolio it is
usually the more useful half.** A rollup mixes boards whose teams mean
different things by `in_progress` — the classification is
deployment-local by design, and nothing forces two teams to agree — so
*which child differs* is a firmer finding than the combined number.
That is what the §17 open question was really asking, and it is now
recorded as resolved.

**The walk is bounded three ways, for three different reasons.** A
visited set, because a cycle in `parent_ref` would revisit nodes and
expand exponentially rather than merely loop: the write path refuses a
cycle, but a rollup that *trusts* that is one bulk import or one direct
`UPDATE` away from hanging the service. A depth cap and a node cap, so
one enormous portfolio cannot become an unbounded response. Neither is
silent — `truncated` reports a cap firing and `revisits` reports
containment that is not a tree, because a rollup that quietly covers
half an estate reads as if it covered all of it.

The walk itself is a **pure function over an adjacency map**, so the
controller loads the containment map in one query rather than one per
level, and the cycle, depth and cap behaviour is unit-tested without a
database — including a self-parent, a diamond, and a 59-deep chain.

### Added — Monte-Carlo delivery forecasting (TBA-11)

`GET /api/plans/{pid}/forecast` answers both delivery questions at
once, because quoting one without the other is how a forecast gets
misread: *how long will these N items take* and *how many will land in
N periods*.

**It samples throughput, not cycle time — and this corrected an error
in our own spec.** §17 had claimed "the cycle-time distribution is
exactly the input a Monte-Carlo 'when will these 20 items be done'
forecast needs". It is not, and it is the standard error in the field.
Cycle time answers a question about **one item** — which is precisely
what the service level expectation already reports. A **batch**
forecast needs the **throughput** distribution: how many items the team
actually finished per period. Building it from cycle times implicitly
assumes items are worked one at a time, so summing twenty cycle times
for a team running five in parallel is roughly five times too
pessimistic. The spec entry is struck through rather than deleted, so
the correction stays visible.

Three properties are load-bearing:

1. **The conservative percentile reverses between the two questions.**
   For *how long*, higher is more conservative — 85% of simulated runs
   finished by the p85. For *how many*, it is the **15th** percentile:
   "at least this many, with 85% confidence". Quoting the p85 there
   would promise the best case while sounding careful, so the field is
   named `at_least_items` for what it means rather than for the
   percentile it came from, and both responses repeat the direction.
2. **It is deterministic.** The seed is an input, fixed unless
   supplied. A forecast that changes every time you reload it is not
   one anybody will act on — and determinism is what made the whole
   simulation testable.
3. **It refuses rather than guessing.** Below six periods of history it
   returns a reason instead of a number; an all-zero history returns
   *"the honest answer is `never`, not a number"*; and a per-trial
   ceiling turns what would otherwise be an unbounded accumulation loop
   into a reported `trials_hit_ceiling`, so a percentile that is really
   a floor says so.

Sampling is with replacement, which is what makes the output a
distribution rather than a replay of the past in its original order. A
zero seed is replaced, since xorshift from a zero state emits only
zeroes and would collapse every trial to the same answer.

### Added — time-based-analysis flow gauges (TBA-10)

A default-off Prometheus gauge family, `ppm_flow_*`: flow efficiency,
p85 cycle time, work in progress, first-pass yield and the over-cap
column count per plan, refreshed by a background loop
(`PROJECT_PORTFOLIO_MANAGEMENT_FLOW_METRICS_SECS`, unset ⇒ the loop
never starts and the family never appears).

**Periodic refresh, not scrape-time computation** — computing on scrape
turns a 15-second scrape into a 15-second full-estate query on an
endpoint that needs no token, and updating on write cannot work because
these figures change as an item sits in a column, with no write to hang
an update on.

**Two bounds, because `/metrics.prom` is on the public allow-list.**
Per-plan series are **capped** (default 50, largest board first), and
small boards are **suppressed** (default floor 5): a flow efficiency
over two tasks describes two people's week, which §12.4 refuses to
measure, and reaching it by arithmetic through an unauthenticated
endpoint is the same thing. Neither bound is silent.

**Per-column occupancy is deliberately not exported.** It would be the
most useful detail and also five series per plan — the single biggest
cardinality contributor here. The over-cap *count* carries the
alertable fact ("a column on this plan is over its limit") in one
series, and the detail is one API call away.

**The p85 gauge inherits the service level expectation's refusal.**
Below `MIN_SLE_SAMPLE` finished items the SLE is null, and the gauge
stays absent rather than re-deciding the question with a number from
noise — rendering it as `0` would turn a refusal to forecast into a
claim of instant delivery.

The label is the plan **pid**, never its name (a rename would fork the
series); labelled series are reset each pass, so a plan that drops out
loses its series rather than keeping a stale value that looks live.

### Added — time-based analysis (TBA-1 … TBA-7)

The time dimension of delivery. `tasks` carried `status_changed_at` (when
the *current* status began) and `done_at`, so the moment a task moved
twice the first interval was gone — and the one question time-based
analysis exists to ask, *of the time this took, how much was somebody
actually working on it?*, could not be answered.

Flow efficiency in knowledge work typically measures **5–15%**, the same
order as Dr. R. C. Barker's finding that value-adding time is **8–14%**
of an NHS patient journey. That figure inverts the usual improvement
instinct: if an item is worked on 6% of its life, making the work 20%
faster improves delivery by about 1%, while removing half the waiting
improves it by nearly half. Velocity, utilization and story points all
measure the 6%. Full contract:
[`spec/time-based-analysis.md`](../spec/time-based-analysis.md).

- **`task_transitions`** — the durable, append-only status-transition
  log, written by the **existing** `POST /api/plans/{pid}/tasks` and
  `PATCH …/{t_pid}` calls, **in the same transaction** as the change
  that caused it. No new recording endpoint, and no edit or delete: a
  method that asks engineers to log hours gets logged hours, not true
  ones, and an editable flow log measures whatever the editor wanted.
- **A labelled backfill** — one synthetic transition per live task, so
  an existing board is analysable immediately, flagged `backfilled` and
  surfaced in every analysis. Writing it without the flag would have
  been the same code and a lie.
- **`src/tba.rs`** — the pure analysis: interval derivation, cycle
  versus lead time, per-status and per-category splits, rework and
  rolled first-pass yield, handoffs, nearest-rank percentiles, the
  service level expectation, constraint ranking, aging WIP, and Little's
  Law. No I/O and no clock read (`as_of` is a parameter), so all 24 of
  its tests run without a database.
- **Endpoints** — `GET /api/plans/{pid}/{time-analysis,constraints,aging-wip,flow,cumulative-flow}`,
  `GET /api/plans/{pid}/tasks/{t_pid}/{transitions,time-analysis}`, and
  `GET /api/flow-classes`. All read-only, OpenAPI-documented, behind the
  blanket guard.
- **`cumulative-flow`** — the board's composition sampled daily, added
  with the front-end view. It is the one figure here that cannot be
  assembled client-side: it needs every task's whole history at once,
  and an API that shipped the log to the browser to re-derive it would
  be sending far more data to compute what the server already indexes.
  Every status band is present at every sample including at zero, so a
  stacked chart never has to decide whether a missing band means zero;
  a task does not appear before it was created, and one whose history
  predates its first recorded transition reads as `todo` rather than
  vanishing and reappearing mid-chart.

Five decisions are load-bearing and pinned by tests rather than left to
comments:

1. **Cycle time and lead time are different numbers, and both are always
   returned.** An item that sat in `todo` for three weeks and was built
   in two calendar days has a cycle time of 2 calendar days and a lead time of 23. Quoting
   the first as "our delivery time" is a tenfold flattering misreport
   and the commonest error in flow reporting, so the API returns them
   together and the response says why.
2. **The statuses partition the lead time, not the cycle time.** The
   backlog dwell is real time the requester waited and has to land
   somewhere — time that belongs to no status is time a report can
   quietly lose. Flow efficiency is still measured against cycle time,
   since the team cannot be held to how long the backlog sat.
3. **An unclassified status counts against you.** A board column nobody
   classified falls back to `unnecessary_non_value_adding`, so adding a
   column cannot silently improve the flow efficiency. The `in_review`
   argument is real and local, so the whole map is overridable via
   `PROJECT_PORTFOLIO_MANAGEMENT_FLOW_CLASSES` — applied whole or not at
   all, and echoed on every response.
4. **Throughput never travels without first-pass yield.** A team whose
   throughput rises while yield falls is not going faster; it is
   shipping work back to itself.
5. **Nothing is per-person.** No per-assignee cycle time, throughput or
   flow efficiency — a stated refusal, not an unbuilt feature. It
   measures the wrong 6%, it is confounded by what the item was and who
   else was needed, and — because collection is a by-product of moving
   the card — it supplies the one reason anybody would have to distort
   the data. Handoff counts describe the item's journey.

There is no business-hours discounting and no clock pause: a weekend in
review really was a weekend in review, and working-hours arithmetic is
the standard way to make queues disappear from a report while the
customer still waits.






### Added — cargo-fuzz harness for the request-path logic (FUZZ-2)

A `fuzz/` [`cargo-fuzz`](https://rust-fuzz.github.io/book/) crate with
three coverage-guided libFuzzer targets. Until now the harnesses covered
only the dependency-light libraries; the services had none, despite
carrying the surface that actually faces the network.

- **`validate_json`** — the real request path: arbitrary bytes →
  `serde_json` → `Plan` → `validation::problems`. Never-panic,
  deterministic, and a **bounded problem report**.
- **`validate_built`** — the validator driven directly, building the
  `Plan` from raw bytes so the fuzzer controls array cardinality and
  entry contents without first having to learn JSON. A run of NUL bytes
  becomes a run of blank entries — the exact SEC-M8 shape.
- **`merge_plans`** — the merge fold over two arbitrary payloads:
  never-panic; the survivor keeps its `name`; deterministic; and
  **absorbing**, so a retried merge cannot inflate the record.

The sub-crate declares an empty `[workspace]` table: this crate is a
workspace root, so `fuzz/` would otherwise be pulled in as a member, and
a cargo-fuzz build needs its own sanitizer flags and lockfile. Nightly
only, so it is exempt from the repo MSRV. See
[`fuzz/README.md`](./fuzz/README.md).

### Fixed — an over-long array produced one `422` problem string per entry (SEC-M8)

`validation::problems` reported an over-long array's cardinality
violation once and then still walked **every** entry, so a payload with
ten thousand blank `keywords` or `tags` came back with ten thousand problem strings — which
the controller joins into a single `422` body. A small request bought a
large response.

Every per-entry loop now walks a new `inspected()` helper, which yields
at most `MAX_ARRAY_LEN` entries. The cardinality problem already rejects
the payload, so inspecting the tail decides nothing; bounding the
**report** is the same input-bounding rule (SEC-M1) as bounding the work.
The helper is named rather than inlined at each call site so a per-entry
loop added later without it reads as different from the ones that have
it. Pinned by a test.

Case landed this first as the reference; this is the roll-out
(repo `tasks.md` SEC-M8b).

Thirteen per-entry loops across `problems` and `push_size_cap_problems`
were involved, which is precisely why the cap is a named helper rather
than thirteen inline `.take(…)` calls.

### Fixed — the search index built a new Tantivy writer on every write

`SearchEngine::index_plan` (and `delete_*` / `clear`) called
`self.index.writer(WRITER_HEAP_MB)` per call. Tantivy's `IndexWriter`
allocates its whole 50 MB arena and spawns merge threads on
construction, so **every create, update, merge, and soft-delete paid
that setup synchronously**, on the request path. Measured at ~155 ms per
indexed document against a fresh index; holding one writer for the
process brings it to ~78 ms, the remainder being the durable commit and
reader reload that indexing-on-write inherently costs.

It was also a concurrency hazard, not only a slow one: an `IndexWriter`
holds the index directory's exclusive lock, so taking and releasing it
per call left two simultaneous writes able to collide on it. One owner
for the process cannot.

The engine now holds a `Mutex<IndexWriter>` created in `new()`. A
poisoned lock recovers the guard rather than failing for ever — the only
operations held across it are `delete_term` / `add_document` / `commit`,
and a permanently dead index would be the worse outcome.

Found by the new benchmark, which is the point of having one.

### Added — Criterion benchmarks

- `benches/service_bench.rs`, covering the CPU-bound halves of a request
  — the part a database benchmark hides behind I/O. Three groups:
  **validation** (every create and update pays it; the `oversized_arrays`
  case exercises the SEC-M1 input caps, because rejecting an abusive
  payload has to be cheap or the caps are not doing their job),
  **merge** (a whole-record fold, with a scaling case showing the cost
  sits in the collections it unions), and **search** (indexing one
  document — what every write pays synchronously — plus exact / fuzzy /
  phonetic retrieval and the `candidates` blocking query a duplicate
  check actually calls, against a populated index). The search group benchmarks the `kind` filter with and without a value, because `kind` narrows **retrieval** only and never gates matching — its cost belongs here and nowhere near the matcher.
- `criterion` is a new dev-dependency; test-only, so it is not in any
  release artefact.

### Added — declared MSRV (Rust 1.95)

- `Cargo.toml` now declares `rust-version = "1.95"`, the repository's
  **current stable minus three** floor
  (`spec/rust-msrv-n-minus-3/index.md`). Sourced from `ci/msrv.txt` and
  enforced by `scripts/ci-check.sh msrv`, which asserts the declared
  value matches that file and then compiles the crate — `--all-targets`,
  so benches and tests count — against the 1.95 toolchain. Behaviour is
  unchanged; what changes is that the floor is now a checked claim
  rather than an unstated assumption.

## [0.2.0] - 2026-08-05
### Added — pagination on the five operational sub-resource lists (PG-1, 2026-08-05)

Closes the sub-bullet left open when `GET /api/plans` gained pagination
(2026-08-01): `automations`, automation runs, the deadline queue,
delegations, and one inbox were still hard-capped at `LIST_CAP = 200`.

- **`GET /api/automations`, `GET /api/automations/runs`,
  `GET /api/scheduled-actions`, `GET /api/reviews`, and
  `GET /api/notifications` now take `?limit=`/`?offset=`**, reporting
  `X-Total-Count`/`X-Limit`/`X-Offset` (`agents/share/restful.md`) —
  the identical contract `GET /api/plans` already carries. Bodies stay
  bare arrays. Defaults reproduce the old cap (`LIST_CAP` = 200 on all
  five), `limit` clamps to 500, and an `offset` past 10 000 is a `400`.
- **The deadline queue's soonest-first `due_at` order holds under
  paging** — a page is a contiguous slice of the full sorted order, not
  a reshuffled one; a dedicated test assertion pins this rather than
  just re-checking the total count.
- **`controllers::pagination`** (new `src/controllers/mod.rs` module) —
  the `Page` struct and `with_page_headers` helper, promoted out of
  `controllers/plans.rs` so all six paginated collection reads (the
  original `/api/plans` + `/api/plans/search`, plus these five) share
  one implementation. `controllers/plans.rs` now imports from the
  shared module instead of carrying its own private copy; behaviour is
  unchanged (its own `list_and_search_are_paginated` test still passes
  untouched).
- DB-gated: two new tests in `tests/requests/capabilities.rs` —
  `automation_lists_are_paginated` (covers all three automation-side
  endpoints, including the soonest-first-under-paging pin) and
  `collaboration_lists_are_paginated` (delegations + one inbox).
- Front-end: `project-portfolio-management-ui-with-svelte` wires
  the consuming routes to `ApiClient.getPage()`/`listPage()` — see that
  crate's own `CHANGELOG.md`.

### Added — Durable event bus, real-broker sink (BUS-3, following BUS-1's case-service reference, 2026-08-03)

`FluvioSink` (`src/relay.rs`) — the Phase-3 relay's real-broker
`EventSink`, behind this crate's own `fluvio` Cargo feature (off by
default; `fluvio` 0.50). One producer per topic, partitioned by record
`pid` per `agents/share/event-bus.md` §7. New env vars:
`PROJECT_PORTFOLIO_MANAGEMENT_FLUVIO_ENDPOINT` (unset ⇒ unchanged
`LoggingSink` default) and `PROJECT_PORTFOLIO_MANAGEMENT_EVENT_TOPIC`
(default `mxi.plan.events` — the `plan` streaming-entity token, per
`src/streaming.rs::ENTITY`, not the `portfolio` token `src/auth.rs`
uses for ABAC action naming). An endpoint configured without the
`fluvio` feature refuses to start the relay rather than silently
falling back to `LoggingSink` — that fallback would mark outbox rows
`published_at` without ever reaching the broker the operator asked
for. `compose.fluvio.yaml` + `Dockerfile.fluvio-cli` provision a local
SC+SPU broker (`mxi-project-portfolio-management-fluvio-*` container
names) for opt-in manual runs (not part of any automated CI stage);
`tests/fluvio_relay.rs` is a feature-gated, `#[ignore]`d live-broker
round-trip, verified by compiling under `--features fluvio` rather
than an actual execution (no broker is stood up in this repo's CI).
This crate carries no `compliance/soup.tsv`, so no SOUP register
update was needed (unlike case).

### Added — Privacy: field masking + GDPR export (2026-08-02)

Repo tasks.md P-4 (as P-1/organization; lower sensitivity). The
thinnest of the four privacy modules in the family: most of a `Plan`
(`name`, `code`, `goals`, `status`, dates, `identifiers`, `tags`,
`relationships`, `parent_ref`) is operational content, not personal
data.

- `src/privacy.rs` — `mask_plan` + `export_plan`. `lead_ref` (the plan
  lead, a `person:`/`worker:` `EntityRef` — the most directly personal
  field on a `Plan`) is **dropped entirely** rather than partially
  shown: unlike a phone number or a provider name, a partial UUID has
  no "still recognizable" value when the plan is already identified by
  its `name`/`code`. `owner_org_id`/`owner_org_name` (the sponsoring
  organization — institutional, not personal, but still worth an
  obligation-driven redaction) are masked to their tail, the same
  treatment organization gives `telephone`/`email` and care-pathway
  gives `provider_name`/`provider_id`.
- `GET /api/plans/{pid}` was previously **unguarded** — no caller
  parameter, no ABAC check of any kind, even though `auth::authorize_record`
  + `auth::plan_resource_attrs` already existed and were wired into
  `PUT /{pid}` (PPM-3, the phase-gate `stage` attribute). Now honours
  the `mask` obligation the same way the other three entity services'
  `GET /{pid}` do.
- New `GET /api/plans/{pid}/masked` (always-redacted, no policy needed)
  and `GET /api/plans/{pid}/export` (the GDPR envelope, audited via the
  plain `AuditModel::record` — this crate has no HIPAA-style disclosure
  module, unlike case/care-pathway, so it follows organization's
  posture instead).
- DB-gated: `tests/masking.rs` (new, its own test binary from the
  start — case's P-3 found out the hard way that two masking-flavoured
  tests cannot share one binary's `policy()`/`require_auth()`
  `OnceLock`s) + 2 new tests in `tests/requests/plans.rs`
  (`masked_view_and_export_are_served`,
  `masked_view_and_export_are_404_for_unknown_pid`) + 6 new DB-free
  unit tests in `src/privacy.rs`.
- No SOUP register change (no new dependency; this crate carries no
  `compliance/soup.tsv` at all).
- **P-1 through P-4 are now complete** — every entity service in the
  family that carries personal or institutional data has field masking
  wired to the ABAC `mask` obligation.

### Added — Tantivy full-text/fuzzy/phonetic search (2026-08-02)

Repo tasks.md S-4: transfers the care-pathway/case Tantivy pattern
(S-2/S-3) whole — index module, streaming seam, reindex task with a
boot rebuild, duplicate detection blocked on the index instead of
scanning a capped 1000 rows. Portfolio adds one new wrinkle: the
optional `kind` label.

- `src/search/` — `PlanIndexSchema`/`PlanIndex` (`pid` STORED;
  `name`/`alternate_names`/`name_phonetic`/`identifiers`/`keywords`/
  `tags`/`goals`/`owner_org_name` TEXT; `code`/`owner_org_id`/`kind`/
  `status`/`active` STRING) and `SearchEngine` (`search_page`,
  `candidates`). A plan's defining attribute is what it is trying to
  achieve — goal titles are now searchable, alongside tags, the owner
  org, and every identifier scheme.
- `GET /api/plans/search?q=` is now Tantivy-backed with `?fuzzy=true`,
  `?phonetic=true`, and a new `?kind=` filter; `X-Total-Count` comes
  from Tantivy's `Count` collector rather than a SQL `COUNT(*)`.
  Replaces the Postgres `ILIKE` name search.
- **`kind` is a search filter, never a dedup gate.** `kind` is indexed
  as an exact-match field so `?kind=project` narrows a *search* — but
  `check-duplicates`' blocking query (`SearchEngine::candidates`)
  deliberately never applies it. The matcher is kind-agnostic by design
  (`project-portfolio-management-matcher` AGENTS.md: "do not reintroduce
  a kind gate — two plans with different kind labels may still be the
  same identity"), and this service's own golden rule 5 says the same:
  dedup / check-duplicates / merge are not scoped by kind. Gating the
  blocking query by kind would have silently reintroduced exactly the
  per-kind collection boundary the data model unification removed.
  `search::tests::candidates_ignore_kind` and the DB-gated
  `check_duplicates_blocks_on_identifier_alone_and_ignores_kind` pin
  this: a `Program`-labelled stored plan and a `Project`-labelled query
  still block against each other.
- `POST /api/plans/check-duplicates` now scores a **blocked** candidate
  set (fuzzy name, exact identifier, phonetic name — up to 200) from the
  index instead of an in-memory scan capped at 1000 rows. (The identical
  cap still backs `governance.rs`'s separate proposal-duplicate scan,
  which has no index of its own yet.)
- Both endpoints respond `503` (never a silent "no results") when the
  index is unavailable.
- `streaming.rs`'s `*_and_emit` seam indexes/deindexes best-effort after
  every commit, so no write path can skip it.
- `tasks/search.rs` — the `search_reindex` CLI task plus a
  rebuild-if-empty on boot.
- No SOUP register change — this crate carries no `compliance/soup.tsv`
  (personal-data sensitivity here is lower than case/care-pathway; see
  spec P-4).
- `.gitignore` gains `/data/` (the index's default on-disk path) — a
  derived, rebuildable artifact that must never be committed (a lesson
  from S-2, whose own `.gitignore` fix landed alongside S-3).
- DB-gated: `search_reaches_secondary_fields_tolerates_typos_and_filters_by_kind`,
  `check_duplicates_blocks_on_identifier_alone_and_ignores_kind`.

### Changed — loco-rs 1.0.1 (2026-08-02)

- **loco-rs 0.16 → 1.0.1**: sea-orm 1.1 → 2.0, sea-orm-migration → 2.0,
  sea-query → 1.0. No raw-`Statement` or `ExprTrait` fallout in this
  crate — it has neither.
- **loco's `ColType::PkAuto` now generates a 64-bit primary key.** 16
  entities move from `i32` to `i64`: `plans`, `audit_logs`,
  `merge_records`, and the governance/visibility/strategy phase tables
  (`proposals`, `gate_reviews`, `risks`, `budget_lines`,
  `plan_dependencies`, `milestones`, `allocations`,
  `report_definitions`, `ideas`, `scenarios`, `objectives`,
  `objective_links`, `benefits`) — plus the audit code that carries a
  row id (`compliance/audit_integrity.rs`'s `mismatched: Vec<i64>`, the
  `record_integrity.rs` test fixture). The 11 tables whose migrations
  write raw SQL (`id SERIAL PRIMARY KEY`) instead of the loco schema DSL
  — `event_outbox`, `insight_snapshots`, `reviews`, `automations`,
  `automation_runs`, `scheduled_actions`, `notifications`, `sprints`,
  `tasks`, `sprint_notes`, `devops_events` — stay `i32`.
- Also fixed three pre-existing `needless_borrows_for_generic_args`
  clippy findings unrelated to the width change but surfaced by the
  same `cargo clippy` run (`controllers/mod.rs`, `controllers/oversight.rs`
  passing `&reason` where `ErrorDetail::new` now takes it by value).
- No behavioural change; verified with the full DB-gated suite (38
  tests, unchanged count) against a freshly migrated Postgres 18.

### Added — pagination on the plan collection reads (2026-08-01)

- **`GET /api/plans` and `GET /api/plans/search` take `?limit=` and
  `?offset=`**, reporting `X-Total-Count` / `X-Limit` / `X-Offset`
  (`agents/share/restful.md`). Bodies stay bare arrays. Defaults
  reproduce the old caps (100 / 50), `limit` clamps to 500, and an
  `offset` past 10 000 is a `400`.
- **The `?parent=` scope reaches the count as well as the page**, so a
  child listing's total describes that parent's children rather than
  every plan. `list_paged` and `count_for` build the same predicate for
  exactly this reason — a total counting a different set from the page
  would be worse than no total.

**Still capped, not yet paged:** the operational sub-resource lists
(`automations`, automation runs, the deadline queue, delegations,
approvals) keep their `LIST_CAP` of 200. They are per-plan working
lists rather than the entity collection, and pagination there wants the
front-end screens that consume them; recorded in tasks.md PG-1 rather
than half-done here.

### Added — key rotation and policy hot-reload without a restart (2026-08-01)

AU-2, the loco-style half of the rollout (case was the reference; the
five axum-style services landed the same day as AU-1).

- **The verifier and the ABAC policy are now reloadable holders**
  (`ReloadableVerifier` / `ReloadablePolicy`) that the blanket guard
  **and** the bearer extractors read per request. They were boot-only
  `OnceLock` snapshots, so a rotated key set or an edited policy could
  not have reached a running process at all.
- **`spawn_key_refresh`** re-fetches `PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS_URL` every
  `PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS_REFRESH_SECS` (default 3600; `0` disables; a no-op
  when the URL is unset). A failed fetch **keeps the current key set** —
  a transient auth-service outage must not lock every caller out.
- **`spawn_policy_watcher`** polls `PROJECT_PORTFOLIO_MANAGEMENT_ABAC_POLICY_FILE`'s mtime every
  15 s and calls `reload_policy()`; a malformed edit falls back to the
  built-in default rather than leaving the service unprotected.
- **`tests/enforcement.rs`** — the activation proof, new here and in its
  own binary: `401` without a token, `403` for a valid token the default
  policy denies a write to, `200` for `access=write`.
- New environment variable: `PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS_REFRESH_SECS`.

### Fixed — the DB-gated suite ran for the first time (2026-08-01)

Both failures were in the tests; the service behaved correctly in each
case.

- **The workflow-automation test indexed an object as an array.**
  `GET /api/plans/{pid}/tasks` answers `{ "tasks": [...], "counts": {...} }`,
  so `moved[0]["assignee_ref"]` was `Null` and the assertion read as "the
  automation never fired". It had: the rule logged an `applied` run and
  the row carried the assignee. Now reads `moved["tasks"][0]`.
- **The burndown test hard-coded a sprint window that drifted into the
  past.** Burndown counts `done_at` stamps falling on or before each day
  in the window; the test completes a task *now*, and once "now" passed
  the fixed `ends_on` (2026-07-26) the completion stopped counting — the
  final point read 2 remaining instead of 1. The window is now relative
  to today (−6 / +7 calendar days), keeping today inside a sprint of 14 calendar days.

  Suite: 36/36 green vs Postgres 18; crate enrolled in
  `ci/db-suites.txt` (family CI list, not in this repository).


### Added

- 2026-07-22 — **Collaboration, automation, and prioritization
  capabilities** (spec §9.4a). Migration
  `m20260722_000001_capabilities` adds `reviews`, `automations`,
  `automation_runs`, `scheduled_actions`, and `notifications`.
  - **Collaborative review** — `POST`/`GET /api/reviews`,
    `/{pid}/respond`, `/{pid}/submit`, `DELETE /{pid}`, and
    `/api/reviews/consensus`. Reviewers are `EntityRef` URNs, never raw
    emails; `reviewer_scope` records the internal/external disclosure
    decision explicitly. Only a reviewer who **accepted** may submit, so
    an unanswered invitation never becomes evidence; consensus requires
    a **strict** majority (a tie or plurality reports none) and always
    reports what is still outstanding.
  - **Assignees** — `POST /api/plans/{pid}/tasks/{t_pid}/assign`
    (`null` unassigns, notifies the assignee) and
    `GET /api/assignees/workload`, which surfaces the `unassigned` pile
    rather than dropping it.
  - **Workflow automation** — `POST`/`GET /api/automations`,
    enable/disable, delete, and `GET /api/automations/runs`. Rules fire
    from a Kanban move and from a submitted plan review. Action shapes
    are validated at write time; a failing rule is logged as a `failed`
    run and never undoes the operator's move; actions are applied
    without re-entering the engine, so automations cannot cascade.
  - **Set and forget** — `POST`/`GET /api/scheduled-actions`,
    `/sweep`, and cancel. The sweep **claims** each due row with a
    conditional update, so a deadline fires exactly once even if the
    optional ticker (`PROJECT_PORTFOLIO_MANAGEMENT_SCHEDULER_MINUTES`,
    default off) races a manual sweep. Sweeps are capped and say so.
  - **Data-driven prioritization** — `GET /api/plans/{pid}/smart-score`
    and `/api/prioritization`. The Smart Score is a renormalized
    weighted average over seven components with a full per-component
    breakdown; absent evidence is **dropped and disclosed** (`missing`
    + `coverage`), not scored zero, and a plan with no evidence scores
    `null` / `unscored` and sorts last. ROI is computed only within a
    single currency (no FX conversion, ever). Weights are tunable via
    `PROJECT_PORTFOLIO_MANAGEMENT_SMART_SCORE_WEIGHTS` (a complete
    10 000-basis-point map; anything else is warned about and ignored).
  - **Bird's-eye visibility** — `GET /api/lifecycle` and
    `/api/plans/{pid}/lifecycle`. Every phase is reported even at zero,
    items in an unresolvable phase are counted separately, and
    readiness is a five-check checklist that names each blocker.
  - Every mutation writes an `audit_logs` row; all four rule modules
    (`collaboration`, `automation`, `prioritization`, `lifecycle`) are
    pure and DB-free with 56 unit tests, plus six `#[ignore]`d request
    tests and OpenAPI coverage.
  - **Not built:** email / push transport (notifications are in-app
    only), a `votes` Smart Score component (a plan carries no link back
    to its originating idea), and record-level ABAC on the new
    endpoints — they sit behind the blanket guard only.

- 2026-07-22 — **Five new `kind` labels: `Practice`, `Process`,
  `Purpose`, `Pathway`, `Proposal`.** `parse_kind_label` accepts the
  singular and plural spellings of each (`practice`/`practices`, …), the
  OpenAPI `Plan.kind` enum lists them, and the `kind_target` /
  `collection` validation messages on `/api/proposals`,
  `/api/ideas/{pid}/convert`, and `/api/reports` name them. Matching is
  unchanged — still kind-agnostic. (The `Proposal` **label** on a plan is
  unrelated to the `proposals` intake pipeline resource.)

### Changed — BREAKING: work items unified into one recursive `plan` collection (2026-07-20)

- **`WorkItem` → `Plan` rename.** The registered entity is now a **plan**.
  The embedded matcher exposes `Plan`, `PlanKind`, `PlanIdentifier`,
  `PlanRelationship`, `PlanStatus`, and `MatchingEngine::match_plans`
  (was `match_work_items`); `Plan::new(name)` leaves `kind` `None`. The
  service DTO, controller (`controllers/plans.rs`), and model
  (`models/plans.rs`) follow.
- **Four collections → one `/api/plans` collection.** The four REST
  collections (`/api/portfolios`, `/api/projects`, `/api/products`,
  `/api/programs`) are replaced by a single `/api/plans` collection; the
  `{collection}` path segment is gone. Plan-scoped sub-resources moved to
  `/api/plans/{pid}/...` (tasks, sprints, milestones, allocations,
  gate-reviews, risks, budget-lines, objectives, benefits, schedule,
  governance, audit).
- **`kind` is now an optional label — the kind gate is removed.** `kind`
  is `Option<PlanKind>`, an optional Portfolio / Project / Product /
  Program descriptive/grouping label; it no longer fixes a collection and
  no longer gates matching. The matcher's hard kind gate ("R-GATE") is
  gone — **any two plans may match** regardless of kind
  (`MatchBreakdown.kind_gate_blocked` remains only as a vestigial,
  always-false field).
- **General containment via `parent_ref` + cycle check.** `portfolio_ref`
  is renamed `parent_ref`: any plan may contain any other plan (a
  recursive tree). A `parent_ref` that points a plan at itself or at one
  of its descendants is now rejected `422` (new containment-cycle check).
- **Schema.** One `plans` table (was `work_items`) with a **nullable**
  `kind` column and a `parent_pid` column (was `portfolio_pid`);
  migration `..._000001_plans`.
- **Merge is unscoped.** Merge is no longer collection/kind-scoped — any
  two plans may merge; it returns `422` only on a self-merge (equal pids)
  and `404` on an unknown pid (the former cross-kind rejection is gone).
- **Proposals.** The proposal `kind_target` is now an optional descriptive
  label (blank = none), validated via the `parse_kind_label` helper.

### Added — engineering moderate fits (2026-07-20)

- Story points on tasks + `GET .../velocity` (team-local; real
  completions only); env-configured WIP limits enforced on board moves
  (`PROJECT_PORTFOLIO_MANAGEMENT_WIP_LIMITS`); sprint retro/feedback
  notes with once-only action/feedback → task conversion; DevOps event
  ingest (`/api/devops/events`) + DORA-style metrics derived only from
  ingested events (MTTR over linked pairs; declared-cause change
  failure) + the deploy-event release register.

### Added — engineering-team features (2026-07-20)

- The spec-§13 **tasks** sub-resource (Kanban statuses, PATCH board
  move with true flow stamps — `status_changed_at` per move, first
  `done_at` kept; PUT refuses status changes), **sprints**, and the
  honest **burndown** (real completions only, derivation served).
- The last-24h **standup digest** (audit-derived) and the estate
  views: blocked-work aging, the `moscow:<band>` scope cut, the
  delivery-links panel (external tracker identifiers), and the
  milestone calendar (`milestones.kind`:
  milestone/demo/release/checkpoint).
- Migration `m20260720_000001_engineering`; tasks/sprints never feed
  the matcher (the partition rule).

### Added — oversight areas: board / auditor / compliance / CRO / CISO / regulator (2026-07-20)

- Thirteen derived-view endpoints (`controllers/oversight.rs`) + the
  `insight_snapshots` table: the period board pack + investments +
  stored trend snapshots (explicit POST or env-gated ticker), the
  audit-trail explorer + segregation-of-duties findings + evidence
  pack (JSON/CSV), compliance/security risk registers + conformance
  findings, the CRO heatmap (posture, concentration, hygiene, declared
  risk appetite or an honest absence), and the deliberately coarse
  regulator extract honouring the ABAC `mask` obligation.

### Added — executive moderate fits (2026-07-19)

- **Stage-gated funding tranches**: `budget_lines.gate` + `released_at`
  (migration `m20260719_000002`); a gated line is held (actuals `422`)
  until the work item's stage reaches the gate and the new
  `POST …/budget-lines/{line_pid}/release` succeeds (fail-closed
  `gate_reached`; audited). `financials/exposure` reports per-currency
  `held_minor`.
- **Technical-debt register**: `risks.category` (validated closed set)
  + `GET /api/technology/debt` — `tech_debt` risks, exposure-sorted.
- **Delivery-flow metrics**: `milestones.done_at` stamped on complete +
  `GET /api/technology/flow` — throughput/month + median lead time in calendar days;
  pre-stamp completions counted but never timed.
- **Strategic-alignment coverage**: `GET /api/executive/alignment` —
  aligned/unaligned per collection, unaligned spend per currency,
  ranked unaligned items (largest single-currency planned; disclosed
  heuristic).
- **Scenario comparison**: `GET /api/scenarios/compare?a=&b=` — two
  live evaluations side-by-side with per-currency deltas (b−a).

### Added — executive insight areas: CEO / CFO / CTO (2026-07-19)

- Seven read-only derived views over existing tables (no new
  migrations), ETag-conditional with `as_of`:
  `/api/executive/health` (per-portfolio RAG briefing),
  `/api/executive/decisions` (gate reviews, scenario commits, decided
  proposals, merges), `/api/executive/benefits` (per-currency target vs
  realized; honest null ratios), `/api/financials/variance` (by
  collection / category / portfolio; minor units; currencies never
  merged), `/api/financials/exposure` (per-currency totals, no FX),
  `/api/technology/dependency-risk` (fan-out / cross-portfolio /
  red-predecessor edges), `/api/technology/radar`
  (`tech:<name>[:<ring>]` tag convention, majority ring vote).
- Pure derivations live in `src/insights.rs` with DB-free unit tests;
  the RAG derivation is shared with `/at-a-glance`.

### Added

- 2026-07-18 — **PPM Phase C: strategy** (T-PPM-C; PPM-2/4/5/11).
  The idea funnel (capture / vote / dismiss / convert into a draft
  proposal, `provenance=idea` — completing idea → proposal → work
  item); what-if scenarios evaluated over live budgets, open risk
  exposure, and OKR alignment (per-currency saturating sums, budget
  cap + must-include violations; **infeasible commits refused**, the
  committed evaluation audited); the OKR objective registry with
  weighted (1–5) per-pair-upserting item mappings and
  per-collection alignment rollups; benefits with minor-unit
  financial targets or non-financial notes, accumulate-realize, and
  per-currency **ROI in basis points** against recorded budget
  actuals. Pure rules in `src/strategy.rs`; 3 unit + 4 DB-gated
  request tests vs Postgres 18.

- 2026-07-18 — **PPM Phase B: visibility** (T-PPM-B; PPM-6/7/8/9).
  Cross-item finish-start dependencies (cycle-refusing) + the
  portfolio schedule view (violations, memoized critical path,
  undated members); milestones with overdue flags; resource
  allocations over `person:`/`worker:` URNs + the per-person
  capacity rollup (summed percent over a window, > 100 % flagged);
  saved report definitions run synchronously as JSON or CSV
  (RFC-4180 escaping, row cap 1000); the ETag-conditional
  `/api/at-a-glance` dashboard (per-collection RAG — documented
  heuristic over materialized risks / overdue targets / budget
  overrun / exposure / schedule violations — stage distributions,
  and site tiles). Pure rules in `src/visibility.rs`; 7 unit + 5
  DB-gated request tests vs Postgres 18.

- 2026-07-18 — **PPM Phase A: the governance core** (T-PPM-A;
  PPM-1/3/10/12 from the entity roadmap). Work-intake `proposals`
  pipeline with matcher-backed duplicate-demand detection and
  promote-to-work-item (`provenance=intake`); strictly ordered
  phase-gate reviews (g0_concept…g5_benefits) advancing an
  operational `work_items.stage`, gate-lockable via the new
  `resource.stage` record-level ABAC (`auth::authorize_record`);
  risks (1–5 × 1–5 exposure, escalation); budget lines in integer
  minor units + ISO-4217 with per-currency planned/actual/variance;
  the per-item `/governance` summary. Pure rules in
  `src/governance.rs`; every mutation audited; OpenAPI `governance`
  tag; 4 unit + 5 DB-gated request tests, verified against
  Postgres 18.


### Fixed

- 2026-07-18 — **Unknown-pid reads returned 500, not 404.** loco 0.16's
  `IntoResponse` catch-all maps an unmapped `ModelError::EntityNotFound`
  to a 500, so `GET /…/{pid}` with an unknown pid crashed instead of
  404ing (the organization service was immune — its `http_err` helper
  already mapped it; the copy-adaptors dropped it). Controller lookups
  now route through a `model_not_found` mapping. Family-wide fix with
  per-crate request-test pins.


### Changed

- 2026-07-18 — **Subproject renamed**: `portfolio` →
  `project-portfolio-management` (directory, crate/package name, lib
  ident, env-var prefix `PORTFOLIO_*` → `PROJECT_PORTFOLIO_MANAGEMENT_*`,
  database names). The **domain language is unchanged**: the work-item
  kinds (portfolio / project / product / program), the `work_items`
  table, the API routes, and the matcher's `WorkItem` type keep their
  names — the rename repositions the *subproject* as a project
  portfolio management (PPM) product; see the feature roadmap in
  `../spec/15-roadmap.md`.


### Fixed

- 2026-07-18 — **Fresh-database `db migrate` failure.** The
  `…_000004_event_outbox` migration used the loco `create_table`
  helper, which pluralizes table names (`event_outbox` →
  `event_outboxes`); its own index DDL then failed and rolled back
  the entire fresh migrate (zero tables). Rewritten as explicit SQL
  creating exactly `event_outbox`; verified against a fresh
  Postgres 18 (all migrations apply, correct table names). Family-wide
  fix (case, care-pathway, organization, portfolio; patient-flow
  shipped with the explicit-SQL form).


### Security

- **SEC-G6: trailing slash can no longer downgrade a destructive POST.**
  `derive_action` classified `/merge` / `/deduplicate` / `/import` via
  `path.ends_with`, so a trailing slash (`POST …/merge/`) fell through to
  `Write` — a non-admin `access=write` caller could reach a destructive op.
  The path is now `trim_end_matches('/')`-normalized first. Test extended.

- **SEC-B6: relay claims outbox rows with `FOR UPDATE SKIP LOCKED`.** The
  Phase-3 relay drained via a plain unlocked `SELECT … WHERE published_at IS
  NULL`, so with more than one instance every relay would **double-ship** the
  same rows. `drain_once` now runs in a transaction and `unpublished` claims
  rows with `FOR UPDATE SKIP LOCKED` (a second relay skips locked rows; the
  lock releases on commit). Delivery stays at-least-once (consumers dedupe on
  `event_id`).

### Security — SEC-M1: input-size caps on the validation entrypoint (2026-07-13)

- `src/validation.rs` now rejects oversized `WorkItem` payloads before the
  record is stored or matched, closing a CPU/memory denial-of-service
  vector: the matcher runs `O(n·m)` string similarity (Jaro-Winkler /
  Soundex) and Jaccard over the payload's text fields and arrays, so a
  single huge string or huge array is a DoS (amplified by the
  check-duplicates scan). New named caps enforced (all problems collected,
  never aborting early, surfaced as `422`): `MAX_TEXT_LEN = 1024`
  Unicode scalar values per scalar text field (`name`, `code`,
  `owner_org_id`, `owner_org_name`, `lead_ref`, `portfolio_ref`,
  `start_date`, `target_date`, `in_language`); `MAX_ARRAY_LEN = 256`
  entries per array (`alternate_names`, `goals`, `keywords`, `tags`,
  `identifiers`, `same_as`, `relationships`); `MAX_ITEM_LEN = 512` per
  string entry inside an array (each entry, plus `goals[i].title`,
  `identifiers[i].value`, `relationships[i].work_item_id`). The `kind`
  discriminator is an enum, not free text, so it is not capped. New unit
  tests cover oversized single field, oversized array, oversized array
  item, and a within-caps large-but-valid record.

### Changed — event bus: audit now joins the outbox transaction (2026-07-09)

- Under the `outbox` transport, the `audit_logs` write now rides the
  **same transaction** as the entity mutation and its `event_outbox` row
  (`agents/share/event-bus.md` §3 — the three "can never disagree"). It
  was previously a best-effort side channel written *after* the
  transaction committed, so a crash or audit failure could leave a
  committed change + event with no audit row. `AuditModel::record` is now
  generic over `ConnectionTrait`; the `create/update/delete/merge_and_emit`
  functions own the audit write (strict/in-txn under `outbox`, best-effort
  logged under `memory`), and the `work_items` controller no longer audits
  separately. New DB-gated `tests/outbox_audit.rs` drives `create_and_emit`
  under `outbox` and asserts entity + event + audit all commit together.
  (The `merge_records` history row stays a best-effort side channel — it
  is merge metadata, not the §3 audit trail.)

### Added — authz: ABAC policy authorization inside the blanket guard (2026-07-05)

- ABAC authorization landed (supersedes the earlier per-crate
  roles/RBAC sketch; family contract:
  `agents/share/authorization-attributes.md`). When
  `PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH` is on, a verified PASETO token is further
  checked by the shared policy engine in `authentication-verifier`
  0.3: the request's action is derived from the HTTP method plus the
  crate's destructive named POSTs (`auth::DESTRUCTIVE_POST_SUFFIXES`
  — `/merge`, `/deduplicate`, `/import`; matched on path suffix across
  all four collections), and the policy is evaluated over the token's
  new `attrs` claim, first-match-wins, defaulting to allow-read /
  deny-mutation.
- New env vars `PROJECT_PORTFOLIO_MANAGEMENT_ABAC_POLICY` (inline JSON) and
  `PROJECT_PORTFOLIO_MANAGEMENT_ABAC_POLICY_FILE` (path); unset or unparsable ⇒
  `tracing::warn!` + the built-in default policy (`svc=true` ⇒
  everything; `access=admin` ⇒ destructive+write; `access=write` ⇒
  write) — the service always boots.
- `auth::enforce` now takes the HTTP method and the policy and returns
  `403` (deciding-rule reason) for a valid token the policy denies;
  `401` remains missing/bad credential. `require_auth_mw` in `app.rs`
  passes the request method and `auth::policy()`. DB-free unit tests
  pin the family §7 matrix. Flag off ⇒ behaviour-neutral.

### Added

- **Boot-time paseto-keys-over-HTTP fetch** (the spec §13 follow-up, done
  2026-07-04). New optional env var `PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS_URL`: when set
  (non-blank), `auth::init` — called from `App::after_routes`, before the
  app serves traffic — fetches the auth-service's published Ed25519 key
  set once over HTTP via `Verifier::from_paseto_keys_url` (the
  `authentication-verifier` crate's `fetch` feature, now enabled). On
  success the fetched key set **wins** over the `PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS`
  env key set (`tracing::info!`); on failure the service logs a
  `tracing::warn!` and falls back to the env path, so it **always
  boots**. Unset/blank ⇒ prior behaviour unchanged (env key set, else
  empty reject-all). Fetch is once-at-boot only — no refresh loop
  (rotation-triggered refetch is tracked in spec §16). The seeding is
  idempotent (`OnceLock`), and the fetch-or-fallback helper
  (`auth::fetch_or`) is dependency-injected (URL / issuer / audience /
  fallback passed in) so tests cover it without the process global: a
  `#[tokio::test]` local ephemeral-port HTTP listener proves a token
  signed by the served key verifies via the fetch-built verifier, and a
  fast-failing URL (`http://127.0.0.1:1/`) proves fallback without
  panic. Existing env-key auth tests unchanged and green.

## [0.1.0] - 2026-06-18

### Added

- **Inaugural spec scaffold (spec-only — no code yet).** Documentation
  set for the loco.rs work-item registry **and** project-management tool:
  - `spec/index.md` — the §1–§18 single-source-of-truth service spec,
    mirroring the care-pathway service shape. Defines the **four matchable
    collections** (`portfolios`, `projects`, `products`, `programs`) — one
    JSONB row table per kind, sharing one parameterized controller core
    (the API DTO **is** `project_portfolio_management_matcher::WorkItem`, persisted verbatim,
    matched with no adapter); **within-kind matching only** (the matcher's
    R-GATE makes a project never match a product); the umbrella hierarchy
    (Projects / Products / Programs carry a `portfolio_ref` to their parent
    portfolio); the operational sub-resources (goals, tasks, issues) in
    their own tables keyed by the parent `(kind, pid)` and **excluded from
    the matcher payload** (goal titles bridge via `data.goals[]`); the
    derived timeline / burndown read views; CRUD + soft-delete + audit;
    embedded probabilistic + deterministic matching (`POST /match` /
    `/check-duplicates` / `/deduplicate`); real-time create duplicate
    detection (`409`) + review queue; record merge (`Replaces` link +
    transferred snapshot + `Merged` event, same-kind only); `ILIKE` name
    search; event streaming (durable-bus Phase 1 envelope); OpenAPI/Swagger;
    per-collection Prometheus metrics; offline PASETO v4.public verification
    + blanket `/api/*` enforcement (off by default, gated by
    `PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH`); cross-service entity links (write side); and
    bulk import/export (deferred).
  - `README.md` — user-facing intro, route table, quick start, status.
  - `CLAUDE.md` — one-line `@AGENTS.md` include.
  - `AGENTS.md` — agent guide (what this is, API surface, MVP scope,
    golden rules incl. four-kinds-one-core, within-kind matching, and the
    matcher-partition rule, intended layout).
  - `index.md` — documentation index + worked flow.
- **Auth model is PASETO v4.public + cookie sessions (spec-only).** The
  intended auth design is **server-side cookie sessions** for the human
  session plus **offline PASETO v4.public** verification for peers
  (verified against the auth-service's published **Ed25519 key**), and a
  **BFF** for the front-end so the browser holds no token. The
  `PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH` flag + enforcement semantics follow the family
  contract. Source of truth:
  `agents/share/authentication-sessions.md` (shared family guidance, not in this repository)
  (RS256/JWKS not used).
- **Adopts the cross-service-linking contract.** Portfolio is a
  participating service with an `entity_links` write-side table and
  `POST`/`GET`/`DELETE /api/{collection}/{pid}/links` emitting `linked`
  / `unlinked`; a work item / goal / task / issue can link to **any** index
  entity. Cross-service links are **not** a matcher signal (separate from
  within-payload `relationships`). Contract:
  `agents/share/cross-service-linking.md`.
- **Adopts the bulk-import/export contract** (deferred §13). Async
  `bg_pg` jobs, JSONL/CSV/Parquet, the five endpoints under
  `/api/{collection}/*`; stable upsert key = a deterministic external PM
  identifier (Jira / Asana / Trello / MS Project / GitHub Project / Linear /
  URI / UUID) or owner-scoped `code` or `pid`; keyless rows → dedupe →
  review queue (within-collection). Lead / person refs are personal data →
  export audited. Contract:
  [`agents/share/bulk-import-export.md`](../spec/bulk-import-export.md).

### Notes

- No Rust / Cargo crate has been generated; every `spec.md §13` task is
  unchecked. Next step is `loco new` (stripped of the auth starter) plus
  the four work-item tables + the shared CRUD MVP.
- The canonical `WorkItem` domain model is owned by the
  [portfolio entity spec §5](../spec/index.md); this crate spec references
  it.
- Copy-adapted from the (deleted) `plan` service template; the headline
  differences are the **four distinct matchable kinds** (vs plan's single
  `plan_type` field), the within-kind match **gate** (R-GATE), and the
  dropped `posts` / `comments` / `members` sub-resources (now deferred
  roadmap).

[Unreleased]: #unreleased
[0.3.0]: #030---2026-08-26
[0.2.0]: #020---2026-08-05
[0.1.0]: #010---2026-06-18
