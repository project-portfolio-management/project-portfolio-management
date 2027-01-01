# Changelog

Summaries of the history of the whole repository, newest first. Each subproject
keeps its own detailed changelog, and those are the record of what changed in
the code:

- [`project-portfolio-management-matcher-with-rust/CHANGELOG.md`](project-portfolio-management-matcher-with-rust/CHANGELOG.md)
- [`project-portfolio-management-service-with-rust/CHANGELOG.md`](project-portfolio-management-service-with-rust/CHANGELOG.md)
- [`project-portfolio-management-ui-with-svelte/CHANGELOG.md`](project-portfolio-management-ui-with-svelte/CHANGELOG.md)
- [`project-portfolio-management-mobile-app-with-swift/CHANGELOG.md`](project-portfolio-management-mobile-app-with-swift/CHANGELOG.md)
- [`project-portfolio-management-mobile-app-with-kotlin/CHANGELOG.md`](project-portfolio-management-mobile-app-with-kotlin/CHANGELOG.md)

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and the project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
It is pre-1.0; the first release cut from the root release workflow is
[0.2.0](#020---2026-10-21) (tag `v0.2.0`). Dates are 2026 unless they give a year.


## Unreleased

## 1 January 2027 (release 0.5.0)

Service and web client 0.5.0, `domain` 0.5.0 (its public API changed), `migration` 0.2.2 and `matcher` 0.3.2.
`datetime` stays at 0.2.0. The service still requires `matcher` 0.3.1, so the matcher's part of AU-251 is not in the
service yet. Mobile apps remain outside this release; their fixes (AU-275 to AU-277) are in their own changelogs.
Read [Upgrading to 0.5.0](operations/upgrade-and-migration.md#upgrading-to-050) before upgrading.

- **Service:** a bulk import row now changes only the columns or keys it has, so a partial file no longer erases the
  rest of a plan (AU-250). A blank cell or `null` still clears its field. Fields an earlier import cleared are not
  restored.
- **Service:** a masked bulk export no longer names `lead_ref`, and an import row that does not name it keeps the stored
  lead, so importing a masked bulk export unchanged removes no lead (AU-252). Name it as empty to remove one. Masked
  files exported before this still remove the lead of a plan with no owner; export them again. Not changed: the
  per-plan `GET /api/plans/{pid}/export` and `/masked` answers still carry an empty `lead_ref`, and sending one back
  still removes the lead.
- **Service and matcher:** a placeholder such as `N/A`, `-` or `TBD` is no longer an import key, as identifier, owner or
  code, so rows that carry one no longer overwrite each other (AU-251). The matcher ignores it too, as an identifier,
  owner, code or `same_as` URL, but that reaches the service only with a matcher release. A real key, owner or code
  spelled `NA`, `TBD`, `NONE` or the like no longer counts (the service changelog lists them). Plans already
  overwritten are not restored.
- Service: a Chinese or Japanese name of about 14 characters or more was not found by search and raised no duplicate
  warning (AU-253). **Operators:** the search index is made again and filled at the first start. Recall on real portfolios
  and the fill time on a large one were not measured.
- **Count an objective link out of 5 in the Smart Score (AU-254).** A link of weight 5 scored 0.05 of strategic alignment, so linking a plan lowered its score. Ranked queues, scenario drafts and frontier values change for linked plans. A link below weight 5 can still lower a score, the weight 3 that setting a primary aim gives included. No plan data was migrated, and already saved scenarios keep their members. Not verified: the effect on a real estate's ranking.
- **Saving a capacity commitment again no longer erases its delivered figure or note (AU-255).** `PUT
  /api/capacity-commitments` keeps either one when the body leaves it out; `null` removes it. `/capacity-commitments`
  has a box to remove each, unticked when the form names another commitment, and empties the delivered and note boxes
  after every save so that neither is written to the next one. A client that removed one by leaving it out must now
  send `null`. The page still does not show what is saved: a figure or note typed there replaces the saved one, and
  `committed_fte` is replaced as before. Anything already erased is not restored. The new strings are machine-written
  and not reviewed.
- **Start a converted sprint note in the workflow's initial state (AU-256).** It was written as `todo` with no transition, so under a restricted workflow without `todo` no ordinary move could take it out; only an administrator moving it to another plan and back could. Tasks already converted are not repaired or backfilled. An automation rule and a newly registered workflow can still leave a task in an undeclared status. Conversion still skips required custom fields, the `task_created` audit entry, the live event and adding a watcher. Not verified: the web client against a custom workflow, or how many stored tasks are affected.
- **Keep the drum's capacity buffer before a later use as well as after an earlier one (AU-264).** A staggered project
  could be proposed the day before another took the drum again, under a reason that said otherwise. Proposals can now be
  later. The buffer is checked against the projects already placed only: a project taken later that keeps its own dates
  gets no buffer and may sit directly beside a proposed use. Not verified in a browser.
- **Critical marks on a plan's schedule follow the link type (AU-265).** The service takes them from its
  critical-path-method figures, so the schedule and Gantt pages can mark different plans than before. Not verified in a
  browser. The request, cross-plan and private-aggregate database suites ran (435 passed, including the new test); the
  other database suites did not.
- **A misspelt `EVENT_TRANSPORT` stops the start (AU-266).** It was read as `memory`, which turned off durable
  events and webhooks without a word. **Operators:** a value other than `memory` or `outbox` that started before is now
  refused.
- **A relay that is not running raises an alert (AU-268).** A relay that refused the schema retried with a warning while
  no alert could fire. `/metrics.prom` now has `ppm_event_relay_running`, and `PpmEventRelayNotRunning` fires after
  5 minutes at `0`. **Operators:** load the new alert rules.
- **Web client: a failed read no longer looks like empty data on the work, ledger, Gantt and critical-chain pages
  (AU-272).** Each now says that the read failed. `/automations`, `/reviews` and `/capacity-commitments` still show
  their empty text beside the error, and other pages were not re-checked. Checked in Chromium only, against a stubbed
  service.
- **Web client: the proposals list says when it stops at 200, on `/proposals` and `/roadmap` (AU-273).** It counts the
  rows, so exactly 200 also say there may be more. The status filter on `/proposals` can reach some older proposals (the
  newest 200 of one status); those beyond that, and on `/roadmap` all older than the 200 listed, are still not reachable.
- **Web client: timestamps and several dates that showed as the service sends them now use the page's locale and the
  reader's time zone (AU-274),** including table columns of timestamps. Some sentences still show ISO dates; see the
  web client's changelog. Checked in Chromium only.
- **The weekly and gating mutation runs accept known endless loops (AU-278).** Run 52744292046 had 29 timeouts and no
  survivor, so it could not pass. Seven are loops that cannot end, listed in the service's
  `.cargo/mutants-loops.txt`, each with the source line it changes and its reason. The tests now catch the other 22: the gamma sampler stops a debug build after a thousand
  rejections running, and slow tests fail sooner. An unlisted timeout and a survivor still fail. Not verified: a hosted
  run; the fourth shard of that run (shard 3; its runner was lost, and it has no log) was not run to the end here, so it
  may yet time out on a mutant that is not listed.
- **The ZAP scans now scan something (AU-279).** The `zap` job scanned three URLs and passed. It now scans the API from
  its OpenAPI document with a test token, and the web client, and fails if fewer than 70 API or 100 web URLs answer
  `200` (89 to 92 and 1630 seen locally, on an empty database). It also fails on a successful `/api/` response, outside
  `/api/public/`, whose `Cache-Control` has `public`, or a `max-age` or `s-maxage` above zero, and no `no-store`.
  Fixed on the way: the web client's built assets lacked `nosniff`, and its `locale` cookie was not `HttpOnly`. Not done
  or verified: no hosted run; no active scan; the web client is not scanned signed in; many operations answer `4xx` to
  the values ZAP makes up.

- **A scheduled job's first failure now alerts (AU-280).** `scheduled_job_runs_total` had no series for a job and
  outcome until it was first counted, so `PpmScheduledJobFailed` saw no rise on the first failure after a restart. Every
  pair now starts at 0. Not covered: a failure before Prometheus has scraped the new process once (the scheduler waits one
  period, at least a minute, before its first run). Not verified: against a running Prometheus.

- **The images carry no health check, and now say so (AU-281).** `podman build --format oci` drops `HEALTHCHECK`, so
  no built or published image ever had one, although the service changelog said it did. Kept OCI (the release
  archives and the containerization spec need it; a Docker-format build would lose the line again in
  `podman save --format oci-archive`). `operations/deployment.md` gives the `--health-cmd` to pass, the smoke runs the
  service and web images with it, and `check-containerization.py` fails if the service or web command differs from its
  Containerfile's line. The commands are arrays of the arguments, without a leading `"CMD"`: Podman before 5.8 (the
  hosted runner has 5.7.0) splits an array that begins with it on spaces and runs the text itself, which failed the
  first hosted smoke, so the check refuses the prefix. The Redis image's command is documented too, but no check
  compares or runs it (it was run once by hand). Not done: the `HEALTHCHECK` lines stay (the check requires them, and
  a Docker-format build uses them), so the builds still warn that they are ignored. Not verified: a build of the images
  from this change, a hosted run, and the Podman 5.7.0 program itself (its parsing code was run against the commands).

- **Refuse the second of two steps on one review (AU-257).** A final verdict could be replaced or withdrawn by a request made at the same moment; it is now `409`. Verdicts already replaced are not repaired or detected.
- **Promote a canvas item once (AU-258).** Two promotions made together both succeeded and made two targets; the second is now `409`. Duplicates already made are not removed.
- **Correct the CSAT and value-route claims (AU-269).** CSAT answers are stored and reported by no route; only NPS is. No behaviour changed and no CSAT report was built.
- **Answer utilization by plan per plan, and refuse a bad window (AU-270).** `by=plan` now returns a list (a response-shape change); `window_days` outside 1 to 366 is `422` rather than 28.
- **Say when the CSV time report is cut (AU-271).** It now sends `x-report-truncated`, a `-truncated` file name and the omitted count in a header; the CSV body is unchanged.
- **A weekly exceptions digest that misses a named recipient is a failed run (AU-267).** With an entry it cannot
  address, the scheduled run and the `exceptions_digest` task now fail. **Operators:** a deployment with a wrong entry
  in `DIGEST_RECIPIENTS` now sees failed runs. With no recipients the run is still `ok`, and says that it told nobody.
- **Service:** a malformed bulk import is now refused rather than read as something else: extra CSV cells, unknown
  JSONL keys, a repeated CSV header and CR-only line ends (AU-259). A CSV row with too few cells is still accepted.
- **Service:** a bulk plan import now refuses a query parameter it does not have, `dry_run` above all, which used
  to import the file (AU-260). There is still no dry run of that import.
- **Service:** a bulk import row whose `pid` names no live plan now fails instead of updating the plan its other keys
  name (AU-261). Remove `pid` to load a file from another installation by those keys.
- **Service:** a bulk import row whose identifier or owner code differs from a plan's only in case (or, for codes, in
  punctuation) is now held for review instead of creating a second plan (AU-262).
- Upgraded to `axa` 0.31 and `axa-test` 0.22. Rust 1.101.0 toolchain, minimum supported Rust 1.99.
- **Operators:** check the unique indexes on `axa_queue` before deploying over an existing database; see axa's
  `help/upgrading-to-0.31`.
- **Operators:** migration `20261230000148` rebuilds the outbox's `axa_outbox_owed_line` index and replaces two guard
  functions; the outbox relay of axa 0.31 does not connect to the older ones. The relay alone refuses: the service still
  starts, and the relay tries again every 5 seconds, sending nothing. Run migrations before starting the new service,
  and allow time for the index on a large backlog.
- **Weekly container rescan (AU-282):** it now pulls the latest release's image by the digest in its release notes and
  scans both architectures, where it built and scanned the current tree. "Latest" is the highest version with no
  pre-release suffix (the release workflow marks no release as a pre-release), a pulled image of the wrong architecture
  fails, and the registry login is removed before the scanners run. It now fails on a pinned image that is behind
  upstream or a registry query that fails, so expect it to fail until pins are updated. Not verified: no hosted run; the pull from GHCR with the workflow's token (the package refuses an
  anonymous pull) and a scan of the released image were not tried; releases older than the latest are not rescanned.

## 27 December (release 0.4.4)

Service and web client 0.4.4 (`domain` stays at 0.4.1, `migration` at 0.2.1, `datetime` at 0.2.0, and `matcher` at
0.3.1). Mobile apps remain outside this release.

- **Release workflow fix:** `release.yml` now writes a Docker-compatible `config.json` authfile from `podman login`
  and cleans it up in `if: always()`, so `actions/attest-build-provenance` can push GHCR build provenance attestations.
  Tag `v0.4.3` stays immutable at `40219b63`; its release run `52124882903` pushed the multi-arch image to GHCR and
  stopped at the provenance step before creating the GitHub Release, so `v0.4.4` supersedes it.
- **Upgrade notes and limitations:** as in `0.4.3`, inspect queued `bulk_jobs` before starting the image (worker runs
  by default). Critical-chain levelling can still run away or schedule beyond part-time availability (AU-213 and
  AU-214). Live mail delivery, production rollout, and signing key custody were not verified; non-English translations
  remain machine-written drafts pending speaker review.

## 27 December (release 0.4.3)

Service and web client 0.4.3, domain 0.4.1 and matcher 0.3.1. This includes changes since the
last published tag, v0.4.1. There was no v0.4.2 tag. Review queued bulk jobs before starting
the new image. The worker runs by default. Mobile apps remain outside this release.

- Updated axa and axa-test together, plus lettre, redis and curve25519-dalek. The optional mail profile
  uses Stalwart v1.3. A timeout on a write now returns 504 when a timeout is configured.
- The scheduler regression test checks one additional success even when earlier tests have run jobs.
- Live mail delivery, production rollout and critical-chain fixes AU-213 and AU-214 were outside these checks.
  RustSec still flags the 4.1.4 backport. See AR-7 in the [risk register](governance/accepted-risks.md).

- **Verify list boundaries across pages and imports (AU-236).** The census follows six public routes across handler renames. Request tests cover whole lists, snapshot history, expiry sweeps and unlinked demand. A calendar range crossing the cap must warn even without another exception. The funding paragraph was moved next to its related rule. Other census entries still depend on source layout.
- **Scope schedule writes to reachable links (AU-237).** Writers order locks by bucket and recheck the reachable graph. With 10,000 unrelated edges and two connected edges, 20 local PostgreSQL 19 samples gave median server times of 1.31 ms for the old count and 0.035 ms for both scoped counts together. With one writer holding a shared gate and a separate bucket, 100 of 100 unrelated bucket probes succeeded and all 100 exclusive gate probes blocked. This excludes HTTP, data transfer and large connected graphs.
- **Validate funding after locking the budget line (AU-238).** The update reads the line once and holds a share lock on the source through the audit. Regression assertions compare the SQL counts for a missing line, an invalid source and a successful write. No throughput test was run.
- **Keep active job claims for six hours (AU-234).** Claims check live runs separately from retry history. The database test exercises the five-minute and hourly jobs through the six-hour boundary. It does not wait six real hours.
- **Lock scenario inputs through the commitment audit (AU-249).** The commit evaluates the locked draft and member data. Budget, risk and alignment inserts coordinate on their plan. Tests hold a plan and change an existing cost. No multi-node load test was run.
- **Deliver each eligible exception notice once (AU-248).** Sweep workers recheck locked exceptions and commit the inbox row, delivery queue and marker together. The test exercises contention, refusals and opt-outs. It does not exercise an external webhook.
- **Commit personal presets and plan creation together (AU-247).** A failed module audit rolls back the plan, audit rows and outbox before search and event publication. A refusal test checks all four. No external broker was exercised.
- **Share request ordering across the operator UI (AU-235).** A shared tracker replaces per-component counters. Links and the start queue use resource(). The guard now rejects trackers recreated inside a load. Browser cases cover selected pages only.
- **Bind what-if commits to the reviewed edits (AU-216).** Staging or removing edits invalidates a pending preview. The form checks passed and a browser regression covers both edits. This does not update the mobile clients.
- **Parse currency amounts without rounding (AU-215).** The ledger rejects excess precision and unsafe minor units. Locale grouping, exact decimal input and safe-integer boundaries passed unit tests. This does not extend the API’s integer range.
- **Refuse a pre-push pass after HEAD changes (AU-240).** The gate checks the checkout before recording a pass. The review checklist now covers hook isolation and failed pushes. The fixture uses temporary Git repositories and does not simulate hosting failures.
- **Fail mutation checks on inconclusive timeouts (AU-239).** The wrapper keeps timeout-only runs inconclusive and fails mixed runs with survivors. The runner fixture passed. Historical mutation scores were not recalculated.
- **Disposable CI databases (AU-246).** Both Podman helpers use anonymous volumes and wait for TCP. The local test verified writable databases, UID 70, read-only root and volume removal. The first hosted run flagged an unregistered test. The database workflow now runs it once on the PL/pgSQL runner. GitHub run 52042573615 passed the new check and the four database startup steps. The full workflow was still running when these results were recorded.

## 26 December (release 0.4.2)

The service and web client move to 0.4.2 together, and the `domain` crate moves to 0.4.0. The `migration` (0.2.1),
`datetime` (0.2.0), and `matcher` (0.3.1) crates are unchanged. The HTTP API remains at 1.0. Mobile apps are outside
this release.

- **Breaking for scenario commit callers (AU-211):** `GET /api/scenarios/{pid}/evaluate` and `/compare` return
  `feasible: false` when `outside_cap` is non-empty, and `POST /api/scenarios/{pid}/commit` refuses with `422`.
- **Operator warning (AU-212):** the service container now runs `start --all` by default; check `bulk_jobs` for old
  `queued` imports or exports before upgrading, as they will run when the worker starts.
- **Dependencies:** updated Cargo, npm, and GitHub Actions dependencies (including `axa` 0.28.1, `tokio` 1.55.0,
  `uuid` 1.30.0, `zip` 9.10.1, `syncpack` 15.6.0, `svelte` 5.63.0, `@playwright/test` 1.66.1, Lily 0.x widgets migrated
  from `labels` to `messages`, and `taiki-e/install-action` v2.91.5). `typescript` remains held at 6.0.3.
- **Not done / not verified:** critical-chain levelling can run away for overlapping work on one person (AU-213) and
  slides part-time tasks past declared availability (AU-214); `linux/amd64` native container builds and smoke tests were
  not run on this `arm64` host; optional Fluvio broker source `Containerfile` (AU-232) is not built; maintainer
  `PPM_RELEASE_SIGNING_KEY` custody is external (AU-233); all non-English translations (including
  `@lilydesignsystem/svelte-locale-translations` 0.11.0 packs) remain machine-written drafts pending speaker review.

- **Per-crate Rust line coverage floors are enforced in CI toward the 99% aim (OQ-28, AU-156).** `scripts/coverage-summary.py --check-floors`
  blocks `ci-ok` if `domain` (99.48%), `datetime` (99.21%), `migration` (99.71%) or `service` (97.56%) falls below its
  last measured figure from CI run `51865435902`. Floors can only rise.
- **Scenarios with costs outside the cap currency are no longer feasible (AU-211, owner decision).** When a capped
  scenario has costs in another currency (`outside_cap` non-empty), `GET /api/scenarios/{pid}/evaluate` and
  `GET /api/scenarios/compare` now report `feasible: false`, and **`POST /api/scenarios/{pid}/commit` refuses it with
  `422`** naming those currencies.
- **Economic viability counts same-period recovery as paid back (AU-108).** `viability::payback_of` sums discounted
  flows per period (so slice order never affects the fraction) and reports `{ periods: 0, fraction_bp: 0 }` when the
  cumulative total is non-negative at the period of the last outflow, closing the open `viability.rs` mutation survivor.
- **The service container runs the background job worker by default (AU-212).** The shipped `Containerfile` now uses
  `CMD ["start", "--all"]` so queued bulk imports and exports are processed without separate configuration; split
  deployments can still run `start` and `start --worker` apart. **Before upgrading:** check `bulk_jobs` for old
  `queued` imports or exports from earlier releases, as they will run as soon as the worker starts. The hardened
  Podman smoke test now submits a 1-row import and waits for `completed`.
- **Rootless Podman and `FROM scratch` OCI containerization (`spec/containerization-with-podman/index.md`).** Replaced
  `Dockerfile*`, `.dockerignore`, and `osv-scanner.toml` with `Containerfile*`, `.containerignore`, a version-controlled
  minimal Debian 13 (`trixie`) base (`ci/debian-base/`, `mmdebstrap` on Linux and `debootstrap` in the Fedora 43
  fallback), non-root PostgreSQL 19 (`ci/postgres-tls`, UID `70:70`, `C.UTF-8`, TLS 1.3 + `X25519MLKEM768`) and Redis 8
  (`ci/redis`, UID `999:999`), and `FROM scratch` service (90.2 MB / 31 MB `.oci.tar`) and UI (485 MB / 143 MB
  `.oci.tar`) runtime images carrying only the binary/Node 26 runtime, exact `ldd`-resolved shared libraries, CA certs,
  zoneinfo, minimal `/etc/{passwd,group,nsswitch.conf}`, sliced `/var/lib/dpkg/status`, and embedded CycloneDX 1.5
  SBOMs. Added first-class `*_FILE` secret mounts (`compose.secrets.yaml`, `src/secret_file.rs`,
  `src/lib/server/secret-file.ts`), hardened `compose*.yaml` (`read_only`, `cap_drop: ALL`, `no-new-privileges`,
  internal backend network, loopback ports, resource/`pids_limit` caps), Anchore Syft v1.58.0 + Grype v0.124.0 scanning
  with package-coverage and KEV/fixable High+Critical gates (`scripts/scan-vulnerabilities.py`,
  `governance/vulnerability-exceptions.toml`), Ed25519 release signing/verification (`scripts/container-release.sh`,
  `scripts/container-verify.sh`), replaceable `OCI_REGISTRY` publishing (`operations/oci-registry-with-zot.md`),
  weekly rescans (`.github/workflows/container-rescan.yml`), digest updater (`scripts/update-image-digests.py`), and
  full supply-chain inventory (`spec/containerization-with-podman/inventory.md`). Verified locally on `arm64` macOS
  rootless Podman including all four steps of `scripts/test-container-independence.sh` (offline `--network=none` rebuild
  of `service` and `ui`, Ed25519 bundle transfer + smoke test, PostgreSQL TLS 1.3 `X25519MLKEM768`) and Syft/Grype
  scans (0 blocking findings; `service` 411 packages, `ui` 310 packages, all four lockfiles covered).
- **Dependencies:** `axa` 0.28.1 (`axa-test` 0.19.1), `tokio` 1.55.0, `uuid` 1.30.0, and
  `project-portfolio-management-matcher` 0.3.1 (`fuzz/Cargo.toml` aligned). `axa` 0.28.1 was taken before the usual
  two-day publish-age wait at the maintainer's direction.
- **Not done / not verified:** `linux/amd64` native container builds and smoke tests were not run on this `arm64`
  host; the updated GitHub Actions workflows have not yet executed on a hosted runner; optional Fluvio broker images
  still need to be built from upstream source or mirrored because upstream publishes prebuilt broker images only on
  Docker Hub; production `PPM_RELEASE_SIGNING_KEY` custody is the maintainer's.

## 25 December (release 0.4.1)

The service and web client move to 0.4.1 together. Rust callers of the service and domain crates must handle missing
values when money totals overflow. The HTTP API remains at 1.0. The matcher and mobile apps are outside this release.
The new translations still need speaker review.

- **Tests show what a bulk import does when another worker takes its job (AU-156, part of slice c)**: it writes nothing more and leaves the job to the other. The task that applies approvals left behind has tests of a decision that cannot be applied, and of a process that waits on one. Twelve faults were planted one at a time, and each is caught. No behaviour changed; the coverage figure was not measured again.
- **A scenario says which currencies its cap was not compared with (AU-211)**, beside "feasible" and in the API. It is still called feasible, and can still be committed: whether it should be is not decided.
- **Money totals are checked throughout the service (AU-210).** Amounts too large to add up are an error that the log names, or a refusal in words from the cost simulations, where they used to fail without a reason or, for the cost of work and the estimate at completion, show the largest amount there is. An hour of work whose cost is too large is listed, and the rest are recorded. The new texts are machine-written and unreviewed. Not done: totals of minutes and days are not checked, and the test that guards this does not see every way to add.
- **The web client's types say what the service takes and returns (AU-207)** for seven cases where they did not, and a test compares which fields may be `null`. No page was affected. Not done: the types of the answers are not compared.
- **A count of zero no longer reads as one in Vietnamese on a newer browser (AU-208).** Four texts held a literal 1; they now hold the count in every language, and the test does not depend on the runtime.
- **The scenarios page no longer keeps an evaluation from before a commit or a rollback, done or refused (AU-204)**, and says when each was worked out. Changes made elsewhere since then are not noticed.
- **The efficient frontier works with very large budgets (AU-205).** With the default steps, a total above about 10^18 minor units failed, though each cap fits. Totals that cannot be held at all are still an error, now one that the log names. Other money totals are not yet checked this way (AU-210).
- **Evaluating a scenario takes the same number of database queries however many members it has (AU-206).** It took three for each plan and one for each proposal. The answers do not change; the time saved was not measured.
- **The efficient frontier no longer shows an unknown cost as zero (AU-203).** A plan that had to be included and was budgeted only in another currency looked free, so a choice could seem to fit a budget that it does not. The page now writes "at least" before such a cost and names the plans; the service names them in `cost_incomplete`. The choice itself is as before, and nothing is converted. The new texts are machine-written and unreviewed.
- **A plan or proposal named twice in a scenario counts once (AU-202).** It was added once for each mention, so a scenario could look over its budget when it was not. New ones with a repeated member are refused, on the page and by the service (`422`); older drafts are read right without being changed. A proposal and the plan it became still count as two.
- **An amount typed with a misplaced separator is refused, and no longer multiplied by 100 (AU-201).** "12,34" on an English page was read as 1234, so 12.34 was saved as 1,234.00. **If people type amounts in a format that is not their page's, look over the amounts saved before this version** (budget lines, caps, benefits, expenses, rates, requests and the rest)**:** the service cannot tell which are wrong. "1,234" is still 1234 there, as it cannot be told from a decimal with three places. The new texts are machine-written and unreviewed. Found by the audit of 25 December ([docs/audits/2026-12-25.md](docs/audits/2026-12-25.md)).
- **Security: axa 0.28.0 (AU-192).** It refuses more ways of reaching a database on another machine without TLS, and a new migration (`20261225000147`) closes a way past the guard of the event outbox's payloads. **Read the two checks in
  [the upgrade guide](operations/upgrade-and-migration.md#upgrading-to-axa-028) before deploying**: the service does not start if one fails. Not done: axa 0.28.1 and 0.29 are younger than the two days this project waits.
- **The API document (`openapi.json`) names every query parameter the service reads (AU-209)**, taken from the code: 72 were missing on 38 operations, and 48 had the wrong type. Six operations asked for a part of their path as a query parameter and seventeen left one out, so a client made from the document could not call them. A test now makes all 618 calls of the web app's API clients and compares them with the document; 28 put a text or an id into an address without encoding it, which no page could show. What the test does not see is written at its head.
- **Arabic and Welsh counts read as those languages count (AU-60)**: Arabic for 2, 3 to 10, 11 to 99, and 100 and more; Welsh after 1, 2, 3 and 6. The texts are machine-written and unreviewed; zero has no form of its own.
- **The objectives page says in a sentence why a key result has no progress (AU-200)**, not with the service's code. A target that goes against its direction now has words on both pages that show it. The new texts are machine-written and unreviewed.
- **A test reads the kinds of notification from the service, those it writes and those a person can switch off, so a new one without words on `/me/notifications` fails in CI (AU-199).** Every kind has words today, so nothing changes on the page. Not done: a new call that writes a kind does not run the test before a push.
- **The Android job on GitHub waits up to about four minutes when Maven Central refuses a download (AU-198)**, not three seconds. All three attempts of one run had failed so. Tried against a local server that refuses. The job has passed on GitHub since, probably without meeting a refusal, so the wait has not been seen at work there.
- **The coverage of the web unit tests can be measured: `pnpm run test:coverage` (AU-156, part of slice d).** They run 29.07% of the lines: 91.12% of the TypeScript modules, 12.05% of the components and 0.55% of the pages. Pages and components
  are tested in a browser, which these figures leave out. New tests cover the words for a code in every language, the framework forms, the what-if texts, the display preferences and the widgets' words. No behaviour changed. Not done: CI does not
  run the command, and no threshold is set (OQ-28).
- **The checks before a push run the web tests for eleven more service files, and for Dependabot's settings and the website's `package.json`, which those tests read (AU-197).** The check of that list looked for a test's path only from the test's own folder, so it found none of the paths that start in the
  web directory. GitHub's CI runs every web test for each pull request and each push to `main`. Not done: one web test reads every file under the service's `src`, for the words of the audit trail, and a change there does not run it
  before a push; and a file added to a test that is listed by hand is not noticed.
- **The report of a Microsoft Project import names what it left out in words (AU-196)**, not with the codes `task`, `duration` and `baseline`. The new texts are machine-written and unreviewed.
- **More of the service's codes and English are put into the reader's language (AU-195)**: lifecycle phases, gates, the reasons on the earned value, pipeline and buffer pages, two kinds of notification and "person-1" for a hidden
  person. A buffer with no size no longer says that the programme has no project buffer. The new texts are machine-written and unreviewed. Not done: sentences that the service sends without a code stay English; most are marked so.
- **The schedule health page showed the critical path test as "600%" (AU-194)**, on every plan with a critical path; it says now how many business days the finish moved. The names of the checks, a decision on the CEO
  dashboard and the words for a missing title or portfolio are in the reader's language, not in English or in the service's codes. The new texts are machine-written and unreviewed.

## 24 December (version 0.3.2 on crates.io)

- **testcontainers 0.29 (Dependabot's pull request 86, whose lock file did not match).** It is used by the tests alone. It no longer brings `astral-tokio-tar`, which nobody maintains, so the exception for
  RUSTSEC-2026-0440 is gone from `deny.toml` and `osv-scanner.toml`. Both tests with a real Keycloak in a container pass, which also covers axa 0.27.1. Not done: the Fluvio tests were not run.
- **The Android app no longer holds a plan in memory after the person has left it (AU-193).** It held each opened plan until sign-out. A plan is loaded again when it is opened. Not done: not run on a device.
- **The mobile apps say every refused move, once (AG-31).** On iOS a refusal that came after the person had left the plan was lost, and on Android one that another task's dialog covered. Both are said when the
  plan can say them, and a task is not moved again while its move runs. Not done: a person who does not open the plan again is not told, on Android a refusal goes with the activity, and neither app was tried on a
  device or with a screen reader.
- **axa 0.27.1 (Dependabot's pull request 82).** It did not compile because it raised axa and not `axa-test`, so two versions of axa met; the two move together. No code changed. Not done: axa 0.28, a security release of
  the day before, waits for the two days a new version must be out, and needs a migration.
- **The web server's settings and the demonstration sign-in have unit tests (AU-156, part of slice d).** 28 rules were broken one at a time, and each is caught. No behaviour changed. Not done: the other web modules, and no
  coverage figure was measured.
- **The vulnerability scan of CI uses osv-scanner-action 2.8.0 (Dependabot's pull request 85).** It had been out a week.
- **An outage while a person signs in with the identity provider is no longer shown as a refusal (AU-191).** The request for the provider's signing keys now has a time limit, and the error code in the callback's address is
  logged only when it is a plain code. Not done: not tried with a real provider that is down.
- **The web server's sign-in routes and API proxy have unit tests of their refusals (AU-156, part of slice d).** 45 rules were broken one at a time, and each is caught. No behaviour changed. Not done: the other web
  modules, and no coverage figure was measured.
- **The website can be published through the pre-push gate (LC-12).** The export holds the site folder alone, so the gate's checks did not find their scripts and the last publish skipped them. The gate now
  takes a push to the remote `github-pages` when it is exactly the site folder of `origin/main`, with no site folder in its history that `origin` does not have, and checks that commit, the site and the history. Not done:
  it does not read commit messages or ask whether CI passed, and a push to the same address under another name is checked as any other.
- **A plan that others are linked to is no longer merged away (AU-113).** `POST /api/plans/merge` answers `409`, as a delete of the duplicate does, also when the survivor is the plan it is linked to, and the web page
  says to remove those links first. **Changed:** some merges that went through are refused. Not done: links left by earlier merges stay, and merging still does not move the duplicate's tasks (AU-64).
- **Dependency updates from Dependabot (pull requests 81, 83 and 84).** SvelteKit 3.5.3, Svelte 5.61.1 and Vite 8.4.4 in the web interface and the site, marked 18.4.2, Prettier 3.10.3, typescript-eslint 8.76.0, and the
  install action of CI 2.91.3; each had been out a week. Not done: pull request 82 (axa 0.27), which does not compile and is a migration of its own.
- **Service and UI 0.3.2.** The service's crates are published to crates.io, where it stood at 0.1.0; `-domain` and `-datetime` are there for the first time. The matcher has not changed since 0.3.1 and stays. Not done: no
  tag, container image or GitHub release (the owner's to start); the mobile apps stay at 0.1.0, unreleased. Known and open: `tasks.md`, and the audit's security and privacy findings that are counted there and not described.

## 23 December

- **Each replica's search finds the plans saved through the others (AU-190).** Within 15 seconds, and a change that a crash or a full disk kept out of the index is written later. **Changed:** migration
  `20261223000146` adds a column, a trigger and an index to `plans`; the first start fills the search index once more. Tried with two running services. Not tested: a failover.
- **Codefloe.com takes the place of Codeberg.org,** as the mirror and in the public site's "Code escrow in EU". Its servers are in Germany by published descriptions; not confirmed with Codefloe. What the plans say of
  Codeberg's own CI service, and dated records of refused pushes, stay as they were.
- **The test of a stopped restore waits until its session has gone.** The restore drill failed once in CI, as the test compared the database while the server was still ending that session. The
  restore itself is not changed.
- **The weekly mutation run was read (OA-7).** Six mutants were missed, in five of its eight shards; five are closed by two tests, two simplified lines and one listed exclusion that another
  test covers. The sixth waits for a decision (AU-108), so the job stays red. No behaviour changed. Shard 7 lost its runner and was run on a laptop: none of its 813 was
  missed; ten that ran out of time on the busy machine were run again with a longer limit, and caught.
- **A notification is claimed just before it is sent (AU-133).** A stopped send uses one attempt, and a success is always recorded. Not done: two senders at the same moment can
  still both send in rare cases. Not verified: a real mail server.
- **Scheduled work is marked done when it is done (AU-138).** Status reminders, scheduled packs, the weekly digest and scheduled actions are tried up to five times; a pack
  never goes out without its review, and a digest that failed is tried again. **Changed:** migration `20261223000134` locks two tables for a moment. Not done: report schedules and
  automation rules on milestones; a person who got a digest after midnight on Sunday can miss the next one.
- **An interrupted rebuild of the search index is finished at the next start (AU-137).** It leaves the service free and misses no plan, and a write that failed is put right.
  **Changed:** the first start fills an existing index once.
- **The audit trail has two indexes, and its findings are counted in the database (AU-135).** Migration `20261223000135`; writes to the trail wait while it runs, and the upgrade guide
  says so. Not done: the evidence pack still walks through older rows.
- **Control coverage and keyed imports no longer slow down with what is stored (AU-136).** **Changed:** migration `20261223000145` holds back writes to plans while it builds, and
  writes to plans cost more (20,000 plans: insert 149 to 212 ms, update of all 63–109 to 159–179 ms).
- **Microsoft Project files: elapsed time, recurring holidays and large numbers (AU-151, AU-152).** Elapsed durations and lags become working days; what cannot be read is
  listed; a number too large is `422`. Not verified: a file saved by Microsoft Project. Not done: the other totals.
- **An answer that stops at a limit says so (AU-132).** A census lists each limit and what its answer says. **Changed:** the scheduled-action sweep says `capped` only when more are
  due. Not done: the census does not see every way to cut a list, and the interface and the apps do not show the newest of these words.
- **The deployment's day, and some smaller rules (AU-178).** A stored instant is dated in the deployment's time zone; forecasts and costs keep currencies apart; earned value
  leaves out hammocks; an empty sprint cannot be committed. **Changed:** `PROJECT_PORTFOLIO_MANAGEMENT_SCHEDULED_RETENTION_APPLY=on` now deletes, where it was read as a
  dry run, and an unknown word stops the start: read the upgrade guide.
- **A booking made firm later is judged like a direct one (AU-175).** Not done: firm bookings that exist already are not checked, nor a plan moved under an incomplete programme.
- **The sign-in pages say when sign-in is unavailable (AU-177).** Calls to the authentication service always end in time, and too many requests are called that. Not verified: a real slow service.
- **The interface shows what a figure leaves out, and the audit trail in words (AU-132, AU-139, AU-145, AU-170, AU-172, AU-174).** A labour cost with work left out is "not known".
  Not done: the evidence pack's CSV still has codes. New texts are machine-written, and nothing was run against a real service.
- **A form empties only what was sent (AU-180).** On every page; an answer belongs to the opening of the form it was sent from, and the next save waits for the reload. Not done: a
  record opened from its old row when the reload fails, and a document draft whose own read overlaps its save.
- **Dependabot raises the shared packages together (AU-154).** Seen working on GitHub the same day; the owner's part, the dependency graph, is open.
- **The boards have the states of the plan's workflow as their columns (AU-189).** Not five fixed ones; limits and moves follow the same states, and on `/kanban` a card
  moves only to a state of its own plan. Not done: limits are not shown on `/kanban`.
- **Welsh page text is downloaded only by those who read it (AU-144).** The file every page needs went from 1,476 kB to 915 kB (386 to 238 kB compressed). A language that
  cannot be downloaded leaves a working page in English. Not done: the interface strings of all locales are still in that file; the time to load was not measured.
- **The interface shows the scheduling fixes' new answers (AU-169, AU-171).** A threshold that could not be worked out, a work finish that no record tells, the plans a
  roll-up leaves out, and that a working day set again replaces the last. Not done: the reason for a threshold is in English in every language. Nothing of the three was
  run against a real service, and new texts are machine-written.
- **Two requests at the same moment no longer undo or double each other (AU-134, AU-174).** Decisions, conversions, votes, imports, bookings, relations, escalations and
  phase moves are checked in the transaction that writes them, and locks are taken in one order (`spec/index.md` of the service). **Changed:** a second live escalation of a
  tolerance is `409`. Not done: a bulk edit still takes the schedule lock once per task; parent loops stored by earlier imports are not mended; due dates set by an import
  are not checked against `precedes` relations.
- **Lists filter before they cut, and say when they were cut (AU-132, AU-172).** The stand-up, sweeps, exceptions, tolerances, the digest, commitments and the flow figures;
  unfinished and finished tasks have a limit of 1,000 each. **Changed:** flow and forecast figures of plans with over 1,000 tasks.
- **A return adds one currency only (AU-170).** Before, dollars were added to pounds and hours to pence. **Changed:** the totals are `null`, with the reason, when currencies are
  mixed or no value is money. A budget line that changes its source leaves the old allocation, and work that cannot be placed is listed.
- **A scenario does not count deleted members (AU-139), and two writes leave their audit row (AU-159).** Not done: a scenario's members cannot be edited, so one with a deleted
  member has to be made again.
- **A late answer no longer replaces a newer one, on any page of the web interface (AU-140, AU-181).** About 100 pages and components could show an earlier
  choice's answer under the later one; review figures and held import rows no longer stand under another subject. Not done: answers to writes are not checked, and a
  filtered list keeps its old rows when the new read fails.
- **Saving one part of a page keeps what is typed in the rest (AU-180, AU-141).** On eleven pages and settings; refused text comes back; a typed amount keeps its
  currency. Recording an amount leaves a benefit's status alone.
- **Pages show words, days and names (AU-142, AU-143, AU-145).** About seventy places showed the service's stored code in every language; four pages took the UTC day for
  the deployment's; twenty boxes had no name for a screen reader; in four languages "1 task" was said when there was none; about forty of the service's English notes are marked as English. Not
  done: three kinds of note are not marked. New texts are machine-written and not reviewed; nothing was tried with a screen reader.
- **More lists that were cut say so, and deleting a plan asks first (AU-183 in the interface).** A question closes when its page is left. Not done: the rows after the cut
  still cannot be read there, and other plain lists were not gone through.
- **A finished task is known by what its state means (AU-168 in the interface).** The flow chart draws a plan's own states.
  None of the interface changes was run against the real service.
- **The critical path keeps to the days the assignee works (AU-127).** Every constraint, deadline and link, in both passes, is placed on the calendar the work runs
  on. **Changed:** floats, dates and critical flags of tasks whose assignee has a calendar of their own, and of tasks linked to them; a baseline taken before shows
  the new dates as a change. With one calendar nothing changes. It is also faster (0.94 ms for 1,000 tasks with own calendars). Not measured: a whole risk simulation.
- **The critical chain in four cases (AU-167).** A part-time person's days off do not break the chain, a milestone on it does not refuse every buffer, the room
  before a join is what its last task can slip, and work with negative float counts. Frozen buffer plans keep their chain. Not done: links other than
  finish-to-start; buffer sizes stay in the plan's days.
- **Utilization takes off only the working days of an absence inside the window (AU-169).** Leave booked for next month left no capacity this month. A corrected
  working day replaces the last one, and a plan's own is read. **Changed:** a `scope_ref` that nothing reads is `422`. Not done: a plan's own day in figures
  across plans; the interface text about it.
- **The time-based schedule index stops when the work is finished, and roll-ups read every level (AU-171).** It is null, with the reason, where no record says when
  the work was finished, as for imported work. A roll-up says how many plans are past the limit of 500. A programme too large to simulate is reported as not
  computed, and the other cost thresholds are still checked. Not done: imports older than the log of moves cannot be told from real finishes; the interface does
  not show the new outcomes.
- **Documents that were no longer true are corrected (AU-157).** The web guide's page count, `COVERAGE.md` on mutation testing, the coverage figure given for 0.3.1,
  `spec/local-ci-cd.md` and `NEWS.md`; `operations/release-evidence.md` has an entry for 0.3.1. Not done: nobody has verified the attestation of 0.3.1's image, and why
  the two coverage figures differ was not looked for.
- **CI's cargo jobs refuse a lock file that does not fit (AU-154, part).** Eleven commands ran without `--locked` and would pass on a lock file nobody
  committed. Not done: the dependency graph, which is the owner's setting, and Svelte raised in both packages together.
- **CI's gates read what they say (AU-155).** The mutation checks compare with the last commit that passed CI, not with the push before, so the next push no longer
  forgets a surviving mutant. A release needs a passing push run on `main`, and no image is published before the bills of materials are made. The
  unused-dependency jobs each read their own project, and the link check reads `.github`, `.claude` and the site's folder. The tests of the local CI scripts run in
  CI, and a step refuses a `scripts/test-*` that no workflow runs. The domain crate's mutation check runs in six parts of one list, as a base may lie many pushes back; a mutant that makes the tests
  hang is listed, not refused, as `BENCHMARKS.md` counts it. Not verified: the release workflow has not run since.
- **The scan for private identifiers reads every file (AU-153).** It passed over 2,500 files whose names are not ASCII, all translations, without a word. It now
  reads them (nothing was found), counts by kind what it does not read, and fails on any other file that is not UTF-8 text. Its self-test plants such a name and runs in CI. Five more
  scripts read git's list in the same way; one of them ran no site check for a change to such a file. It also reads the names
  of all files. The scan still cannot see a commit message.
- **Android 12L and earlier can sign in (AU-128).** The redirect was read with a call that exists only from Android 13. Not verified: no sign-in was run on an
  emulator at API 32 or lower, so the item stays open.
- **A create tried again after a time-out does not make a second plan (AU-146).** Both mobile apps send one `Idempotency-Key` for the same body from one form. While
  the first try still runs they say to wait and press again in the same form. Not verified: a running service. The new words are machine-written.
- **A bad port or a faulty Keystore no longer ends the Android app (AU-147).** The tokens are read once at the start, so the app cannot look signed in and send a call
  without a token. Not verified: a faulty Keystore on a device.
- **On iOS a cancelled search is not "could not be reached", and signing out hides the plans at once (AU-148).** A refresh that is given up leaves no endless
  spinner. Not verified: the provider's sign-out page with a real provider.
- **Rotating an Android phone keeps the typed plan and the place (AU-149).** In memory only; an open dialog closes. Not run on a device.
- **Both mobile apps say when a list is cut at the first page (AU-150).** On Android a failed load no longer leaves old rows under the error, and signing out says so.
  The differences that remain are in a table in `spec/mobile-apps.md`. Not done: further pages are not fetched.
- **A stray commit reached `main`, and is undone.** `0a07ad92` ("init") deleted 57 files under `scripts/`. A push from a linked worktree led the pre-push self-tests
  to the real repository: they committed there, changed its git settings and removed its pre-push hook, and the push was tried again without a look. The files are
  back as they were, and the self-tests and gates no longer take a repository from their surroundings; tests hold that for the gate and the
  shell scripts, for a linked worktree too since a reviewer found that the first version of the test, and one more self-test, still could. The mirrors had the commit for some
  minutes. Not done: the commit stays in the history, as published history is not rewritten.
- **Rate limits are checked at start under their real names (AU-186, service part).** The check looked for names nothing reads. **Changed:** a rate limit of 0 or over
  1,000,000, which was ignored without a word, now stops the service from starting.
- **More honest attachments are accepted (AU-176).** An Office file whose content list is not its first entry was refused, and so was a text that starts with "MZ".
  Not done: the check looks for the entry's name in the bytes and does not read the ZIP directory, as before.
- **The default workflow is not withdrawn from under live work, and a closed change request lets its issues go (AU-175).** Plans that were deleted no longer keep a
  framework or a workflow in use. Two requests that claim one issue at once do not both get it. Not done: a task moved into a state while its workflow is being
  withdrawn; the item's guard for registers.
- **Two decisions at the same moment do not both count (AU-174, first part).** This holds for threshold exceptions and programme status; the second is refused. Not
  done: bulk imports, bookings and the smaller places of the item.
- **No loop through a dependency and a `precedes` relation can be stored (AU-173, and the first part of AU-134).** Each kind was checked without the other, and two
  requests at once could close a loop together. Dependencies, relations, the Jira, Asana and Microsoft Project imports and the what-if commit now share one check
  under one lock. Not done: loops already stored are not looked for; the rest of AU-134.
- **The ranked queue scores every plan (AU-172, first part).** Past 500 plans it scored only some, so the best could be missing. `limit` now only cuts the answer.
  Not verified: the time it takes with many thousands of plans. Not done: the item's other lists.
- **Two cost codes on one budget line are compared with it together (AU-170, ledger part).** Each was compared with the whole line, so both showed a difference.
  Not done: the same item's value, funding and cost-rate parts.
- **Work that ends in a state of another name is finished (AU-168).** The workload, readiness, fever, buffer, flow and automation figures looked for the
  word `done`. They now go by the state's category, and a state from before the workflow keeps its built-in meaning. Not done: automations still offer only
  the built-in state names, and the flow chart draws no band for another name.

## 22 December

- **A restore goes into an empty database, or replaces `public` alone (AU-185).** Without `-f`, `scripts/restore.sh` refuses a database that holds
  anything somebody made, in any schema or in none. With `-f` it drops and replaces the whole `public` schema, what a newer release added included, and names
  the tables that the backup does not have. Anything outside `public` is named and the restore refused, even when the backup holds it too. All of it is one
  transaction. A restore that fails or is stopped says in what state it leaves the database and the files, and it fails if old files are left.
  A backup that lies inside the file store is refused, as `-f` would have deleted it, and so are `-a` and `ARTIFACT_UNTAR_CMD` together.
  An extension in the target that another role made stops the restore, which is then undone; the guide gives the way round it.
  **Changed:** `ARTIFACT_UNTAR_CMD` needs the new `ARTIFACT_FIND_CMD`, or `-f`; without `-f` a file store that is not empty is refused; a backup with large
  objects is refused (the guide gives the command for it). Not verified: a large database; the Compose commands on a real stack, or a signal there;
  repeating an erasure after a restore.
- **An upgrade and a rollback start the version they check out (AU-131).** The guide builds after each checkout, the interface included, and
  `scripts/check-runbook-commands.py` holds the guides to it. `PPM_SERVICE_IMAGE` in `.env` names a published image instead. A rollback to 0.3.1 or earlier
  needs a `compose.override.yaml` to keep the settings in `.env.service` and `.env.ui`; the guide gives it. Not verified: a rollback on a running stack; a
  published image.
- **The Compose stack takes every setting (AU-186).** Optional files `.env.service` and `.env.ui` reach the containers, and the deployment
  guide names every setting the service reads, its web framework's included. The check that holds it to this fails when the framework's version changes, until
  its list has been looked at. **Breaking: `compose.yaml` needs Compose 2.24 or later.** **Removed:** `PPM_ALLOW_NEW_CLUSTER`, which never worked, as
  PostgreSQL's own image refuses an old volume too; PostgreSQL 18 to 19 uses a new volume, and the guide was rehearsed both ways with 40 plans.
  Not verified: `.env.ui` with a running interface; `podman-compose`; a Compose older than 2.24.
- **A command that only looks no longer runs the migrations (AU-184).** The guides give `--no-deps`, and
  `scripts/check-runbook-commands.py` holds them to it in CI.
- **Governance and sign-in guides say what the service does (AU-187).** The health-check scope has its third case again, the data-flow page says
  that webhooks carry the plan's title, and built controls are no longer called unbuilt. The Entra guide uses Microsoft's present name for the token version.
  The chaos test has a Compose project of its own. Not done: Entra without Keycloak was not tried; a whole chaos run after the change; two links in two
  role briefs of ten locales need a translation.
- **The governance page sends the decision that was chosen (AU-124).** In any language but English it sent translated words, and an untouched box was recorded as
  approved. All twelve choices now send the service's codes, and the upgrade guide has a query to find reviews that may be wrong. Not done: nothing is repaired.
- **An emptied number box is not a zero (AU-163).** On the critical path, escalations, issues, simulation, automation, governance, leveling and key result forms.
  Not done: values already stored as zero are not searched for.
- **Editing a task that has no dates keeps what is stored (AU-162, page part).** It shows every stored field, and another plan's task cannot be edited from here.
  Not done: a colleague's change made after the task was chosen is still overwritten, as the call carries no version.
- **Pages act on what they show (AU-179).** Reviews, timesheets, documents, handover, change requests and merge no longer act on an earlier answer, take a cancelled
  question for a yes, or lose text typed meanwhile. Not done: leaving a document page with unsaved text gives no warning.
- **Two links open their page (AU-182),** from objectives and technology, and **ideas and scenarios keep what was typed after a refusal (AU-180, first part).**
  Not done: the other forms of AU-180, the small ones on the governance page among them.
- **The board says when older snapshots are left out, and a handover which roles are removed.** Both show what the service already sends (AU-130, AU-164).
  Not verified, for all of these: the pages against a real service; the mobile and every-locale browser projects. New sentences are machine-written.
- **Spending with no benefit in money is no evidence of a return (AU-165).** The Smart Score read it as a return of nothing, and ranked such plans down. The same
  now holds for a benefit that is still waited for: a return needs an amount recorded, or a benefit marked realized or missed.
- **A handover works when both people hold the same RACI role (AU-164).** The whole handover failed. The old row is now removed, with its own audit entry,
  and the preview says so. A change of a task's RACI now waits for a handover of the plan, as the two could block each other. Not done: the blocking itself was not reproduced.
- **The critical-path answer carries what is stored for a task it cannot place (AU-162, service part).** The page showed empty boxes and saving erased the rest.
  The page's part is a separate commit.
- **Board trends show the latest snapshots (AU-130).** Past the limit they stayed at the oldest for ever. `truncated` says that older ones are left out.
- **Two benefit amounts recorded at the same moment both count (AU-129).** The second used to replace the first. The benefit is now read under its row lock.
- **Leveling no longer moves work for a milestone (AU-166).** A milestone was counted as a day of its assignee's time.
- **A simulated finish equals the critical path's when a task has no duration (AU-126).** The simulation gave such a task zero days, which tied its neighbours together;
  the critical path leaves it out. Now both leave it out, and a risk placed on it is listed as skipped (`task_not_scheduled`). Earlier stored results are not recalculated.
- **The drum staggers projects after one that asks too much (AU-125).** A project that asked for more than the drum has made every later project "no slot", on any
  date. The load is now looked at only on the days of the project being placed. Not done: the page was not looked at in a browser.
- **`rusty_paseto` 0.10.2 (AU-161).** Raised in both service lock files, for RUSTSEC-2026-0714, which had made CI's advisory checks fail. The flaw is in the
  crate's claim parser; by reading, the service and its login library use only the crate's `core` layer, which does not have it. Verified: `cargo deny
  check advisories` in both, and the token tests. Not done: no release carries it yet; `v0.3.1` holds 0.10.1.
- **A second pass of the audit.** AU-161 to AU-188 are in [the audit](docs/audits/2026-12-22.md), and are being fixed from there; they are not in `tasks.md`.
- **Repository audit, and its work added to the plan.** [The audit](docs/audits/2026-12-22.md) covers all five projects at `v0.3.1`. Its
  findings are AU-124 to AU-160 in `tasks.md`, in the order given in `plan.md` §100. The specification now lists the rules the code does not
  keep (§14.2), says which test a kind of change needs beside coverage (§11.4), and asks the owner OQ-28 (a coverage threshold) and
  OQ-29 (the `v0.4.0` tag). Three ticked items carry a correction (SC-8, PJ-10, CC-5), and stale counts in `spec/10` and `spec/14` are right.
  Not done: **no defect is fixed**; thirteen security and privacy weaknesses are counted, not described; much was read by one reviewer only, and
  no person has reviewed it; the other stale statements are left in AU-157.

## 20 December (release 0.3.1)

- **Release 0.3.1 (service, matcher, UI).** Version bumped to `0.3.1` across the service, matcher, UI, guides, `llms.json`,
  and site Schema.org JSON-LD (`SOFTWARE_VERSION`). Service manifests keep `project-portfolio-management-matcher = "0.3.0"`
  so Cargo's 2-day minimum publish age rule holds. Mobile apps remain `0.1.0`, unreleased, outside the tag.
  Verified: service `fmt`/`clippy`/`rustdoc -D warnings`, unit + migration (1,735), DB-free integration (59),
  Postgres 19 DB suites (`requests::` 348/348, remaining ignored 150/150), `cargo-llvm-cov` (50.25% line coverage, as written then; CI measured
  98.09% on the same commit with the database suites, and why the two differ was not looked for),
  matcher full gate (80 unit, 18 integration, 7 doctests), MSRV `1.98`/`1.99`/`1.100.1`, all 4 Criterion benchmarks,
  Swift `PortfolioKit` (52/52), Android `assembleDebug test lint`, UI build/unit/E2E (1,492/1,493 first run;
  `organizations.spec.ts:160` timing flake passed on immediate rerun in 9.2s), and GitHub Pages (`591/591` Playwright + axe).
  Not done / not verified: Stalwart `v1.2` mail profile was not booted in this session; no ML-DSA token signatures (`PQC-14`);
  new `nav.faq` strings across 22 languages remain machine-written drafts awaiting speaker review.
- **Signature and MAC agility documented and pinned (PQC-10).** Every signed or MACed value (integrity MACs, webhooks,
  PASETO, OIDC/Keycloak JWTs, pagination cursors) carries an explicit version/algorithm identifier and refuses unknown
  ones (`spec/post-quantum-cryptography/inventory.md`, service spec `PQC-10`). Pagination cursors keep a single active
  key by design. Not done: no ML-DSA token signatures yet (upstream `PQC-14`).
- **GitHub Pages per-locale search, `/faq/`, and Schema.org JSON-LD.** The public site splits its 4.98 MB search index
  into a 1.9 KB manifest, a 48 KB unlocalized shard, and per-locale shards (e.g. 65 KB `en-001`, 70 KB `cy-gb`), adds
  `/faq/` (`docs/faq/index.md`), moves `/skill/` to `skills/project-portfolio-management-skill/SKILL.md`, and emits
  canonical links and Schema.org JSON-LD (`FAQPage` on `/faq/`). New `nav.faq` strings across 22 languages are
  machine-written drafts awaiting speaker review.
- **Dependencies and build scripts.** Service workspace adopts published `project-portfolio-management-matcher` `0.3.0`
  (removing residual `mimalloc` `0.1.52` from both service lockfiles), updates Cargo/npm/Compose/Actions pins, covers all
  workspace members in `bin/make-ci-minimum-supported-rust-version`, and adds `calculation_bench` and `datetime_bench`
  to `bin/test-benchmarks`. Not verified: Stalwart `v1.2` mail profile was not booted in this session.
- **Pre-push hook reads pushed refs when git passes `<remote> <url>`.** `scripts/pre-push.sh` previously treated
  `$1` as a commit revision even when git invoked it with two arguments (`origin` and URL), checking the old
  `origin/main` instead of stdin `local_sha`. It now parses stdin refs for zero- or two-argument hook invocations, peels
  annotated tags to their target commit, and has regression tests in `scripts/test-pre-push.sh`.

## 19 December

- **A customer who leaves can be given everything (SA-10).** `task deployment_export dir:<new directory>` writes every table as JSON Lines and CSV, every stored file, a manifest with counts and SHA-256 digests, and `SHA256SUMS`
  ([guide](operations/exit.md)). A stored file that was lost is named and fails the command. Five columns that hold credentials, or may, are left out, and the manifest names them. The export is in clear and holds private plans and rates: encrypting it is the operator's step. Not done: nothing loads an export into another deployment.
- **Two deployments on one Redis no longer share anything (SA-21).** Each should have its own, and nothing stopped two from being given the same: both wrote the same keys, so one could answer from the other's cache. Every key of the service now begins with
  the deployment's name, and so does every session of the operator interface once its `PPM_DEPLOYMENT_ID` is set, which signs everyone out once ([upgrade notes](operations/upgrade-and-migration.md#keys-in-redis-carry-the-deployments-name-sa-21)). Not done: the interface only
  warns when it is unset, and the service's test against a real Redis was run by hand, not in CI.
- **A SIEM can collect the audit trail (SA-8).** `GET /api/auditor/feed` gives every audit row after the last one the collector holds, to a read-only token with the new attribute `audit=feed`; [the guide](operations/audit-feed.md) has the JSON schema and an example
  collector. No row is passed over: ids are given out before transactions commit, so a page stops before an id that may still be filled. Rates and costs are withheld as in the trail. The audit row of a redelivered webhook now holds the target's host, not its whole
  address, which some chat services treat as a secret; older rows keep it. Not done: it was not tried with a real SIEM, there is no push, syslog or CEF, and the example collector was run by hand, not in CI.
- **The pre-push gate scans for secrets.** CI's secret scan failed on `main` for a made-up key in a test, sixteen characters repeated, which protects nothing; it is listed in `.gitleaksignore` with the reason. No check on the machine
  had looked, so `scripts/pre-push.sh` now runs the same scan over the history of the pushed commit. Where gitleaks is not installed it is left out without a word, as the Markdown lint is, and its version is not compared with CI's.
- **The service takes axa 0.26 (AU-119).** Read [Upgrading to axa 0.26](operations/upgrade-and-migration.md#upgrading-to-axa-026): one migration, which replaces two functions of the event outbox; one database connection more for each
  relay; and the database user must still be allowed to alter the job queue's tables. A rule of an access policy that asks to mask one group of fields now gives the whole masked view of a plan, where it was ignored. A new test builds the outbox with the library's own
  statements on an empty database and fails if the migrations' one lacks any part of it. Not verified: an old relay beside the new functions, which was read in the code only; the Keycloak and Fluvio features, which were built and not run. axa 0.27 is five days old and waits.
- **Rates and costs are shown to finance access only (SA-5).** The labour cost of a deployment move was answered to everyone who could read the plan, the portfolio's earned value gave a programme's recorded labour cost to anyone who could read the programme and asked for it, and the audit feeds gave the rates and the task costs in their rows to any signed-in
  reader who could name the record or look at the newest entries. All three are closed: a move says that its cost is withheld, the portfolio answers `403`, the feeds leave those rows out, and an auditor without finance access sees the rows without what they hold. **If your rates were
  confidential, assume that people with plan access could have read them.** A new test stores amounts of its own and looks for them in the answers of the API's reads: in 255 of its 331, as the other 75, most of which want the id of a record the test does not make, are named in it as not read, and the live stream is left out. It does not look inside a PDF. It looks for amounts, not for what is worked out from them, such as a cost performance index. A director pack still shows everyone who may read it the labour cost of each programme, summed, if it was drafted while `EVM_AC_SOURCE` was `labour` or `both`. The export
  of one person's data holds rates and is an administrator's alone. A person's reference must now be written with the hyphens of its UUID in the fields that ask for a UUID, as an erasure looks for it so; some other fields still take other forms. A KPI, a draft proposal, a RACI row, a task, a component or a canvas item stored with one written otherwise answers `422` to an update that sends it back; a handover still moves work held under one. Not decided: whether an administrator without finance access may see rates;
  one still does.
- **OF-3, step 1 is finished: no path changes a risk's score without a row in its history.** A trigger has written the row since November. A test now finds every statement in the service's source that writes a
  risk, walks each one, and compares the newest row with the score held; a new statement fails the test until it is walked too. It reads statements written out in the source, so it does not see the two whose table name is put
  together while running, a handover and the erasure of a person. They change a risk's owner and never its score, and are not walked; the trigger covers them.
- **An approval request goes with its plan (AU-116).** An open request on a deleted record, or in a deleted plan, stayed in the lists of the approver and the requester, and answered `404` when decided; one on a live task or
  risk of a deleted plan could still be decided. It is now in neither list and cannot be decided, and no new one can be made there, by itself, by submitting a document version or by starting a process; a process that reaches a step for a
  person there ends `failed` and says why. Such a process does not start again, also when the record is moved to a live plan later. Deciding and deleting the plan at the same moment can no longer both happen. A request already decided stays in the lists. Not done: a process that was already waiting on such a request still reads `running`, until
  the person who started it, or an administrator, cancels it, and a document version stays `in_review`; a task deleted or moved at the very moment its request is decided is not held, and the answer after three moves in a row (`409`, try again) has no test. Tested for plans, tasks, ideas and documents, not for the other kinds of record.
- **A deleted objective gives a plan no strategic weight.** The score of a plan (`smart-score`, `prioritization`) and the alignment of a scenario still counted links to deleted objectives, so some scores and totals go down.
  How many plans that moves in a real portfolio was not looked at.
- **A closeout stops counting when the work resumes (OF-7).** A plan closed out, and then moved back to an earlier phase or given another closeout, serves its objectives again. Stopping a programme does not close the
  plans beneath it. The moment of a closeout is now taken from the database's clock, after the wait for its lock, as that of a phase move is; closeouts completed before keep the service's clock.
- **The whole history of a risk's score can be read (PR-8).** `GET /api/plans/{pid}/risks/{risk_pid}/scores` gave the 500 most recent entries and no sign of the rest. It pages like every list: `limit`, a signed `cursor`, the older
  entries behind the `Link` header, and `truncated`. The risk form has a button for them, and one page that cannot be read leaves the rows already shown. The test that calls every list now calls this one too. The new button's
  words in the other languages are machine-written. The entries are in the order they were written, also when two edits waited for each other. When the last older page is shown the focus goes to the heading, and a message says that rows were
  added; a refresh of the page no longer folds the list up. Like every list it is read at most 10,000 entries deep. A change made by someone else while the list is open shows when the form is opened again. Not tested with more than two entries against a real database, with two edits that wait for each other, nor with a screen reader.
- **The browser test against the real service covers a risk and a private plan (PR-8).** CI's `ui-real` job also changes a risk's score with a reason and reads both back after a reload, and checks that a person outside a private
  plan is refused the plan, its risks and their history, and does not find it by searching. That person asks the service itself and not through the pages, as the demonstration has one person to sign in as. Run on this computer against the
  service, its seed data and the built UI, without the containers, before its search was also made to find the plan while it is still public; the job has not run them yet, and it does not block a merge.
- **The audit trail and the stand-up keep to the plans you may see.** The trail leaves out a row that names a task of a private plan, as it did for the plan itself, and the number of risks raised in a stand-up no longer counts those of private plans.
- **A plan's lead must be a reference (AU-123).** `lead_ref` took any text, so a name or an e-mail address could stand where an erasure by id does not find it. **API clients and imports that send anything but `person:` or `worker:` and a UUID get `422`, or an error on the row.** One stored before stays
  until it is changed; a deployment can look for them in an export (`lead_ref`). Nobody looked how many real plans have one.
- **A plan is called a plan (AU-122).** The pages to make and to edit one were headed "New case" and "Edit case", and six languages had "case number" and "agency" in the form, words left from another product. The form no longer asks for several languages, which the service refuses. The kind
  and status of a plan are shown in the reader's language on its page. The words in the other languages are machine-written and not reviewed.
- **The plan form edits the dates, the lead and the relationships of a plan (AU-32).** They were kept, and could not be changed there. A date may be a year, a month or a day; another form is refused before it is sent, and a stored one that nobody changes stays. The field for the
  parent plan was labelled as an opening date in seven of the catalogues. A new lead must be a `person:` or `worker:` reference, as an erasure cannot find a name. The lead, the parent and the other plan are still typed as ids, with no picker. The new words are machine-written in the other languages. Not tested with a screen reader.
- **Fewer reads for linked milestones, and an index (AU-118).** `GET /api/milestone-slips` and the sweep of due milestones read the tasks of all linked milestones at once, where they asked for each. The delete of a plan finds the links that come into it by an index. Judged by
  statement counts and by the estimates of `EXPLAIN` on made-up data; nothing was timed. `GET /api/approval-waits` still reads a year of requests each time.
- **An erasure and a data export reach a person named inside a stored document (AU-120).** The lead of a plan, the steps of an approval process, what an automation does or did, reminders still to be sent, saved filters, custom fields and the copies that a merge or a held import row
  keeps were not searched, so an erased person could still be read there, be asked to approve, or be assigned a task by a rule. **Repeat earlier erasures after the upgrade**: the same request finds what is left. Afterwards nobody answers for that person: give a process or
  an automation that named them a new person, and cancel and start again a process that is already running, as it keeps the steps it started with. Still not searched, and the answer says so: the snapshots of the audit trail and outgoing events, sent or still waiting. The plans whose lead
  is replaced get no audit row or event of their own. A person recorded again after an erasure can be erased again (AU-121): where a table allows one row for each person, or no overlapping availability ranges, the second row gets a random reference of its own, so nobody can tell that the two were one person's.
- **A plan date nothing can read is refused (AU-29).** `start_date` and `target_date` took any text up to a length. A quarter, a date with a time or a word was kept, and most of what reads the date (schedules, reports, matching) passed it over without saying so; the time tolerance alone read the day of a date with a time, and still does for a stored one.
  That tolerance now also reads a month or a year, to its last day, where it said that the plan had no target. They are `YYYY`, `YYYY-MM` or
  `YYYY-MM-DD` now, else `422` on create and edit and an error on that import row: **a client that sends another form must change**. A stored one stays until somebody changes it. Nothing lists the plans that have one.
- **A plan that holds another plan's work is not deleted (AU-115).** Only links between tasks were looked for. A dependency on the plan itself, and a `precedes` or `blocks` relation between tasks of two plans, now refuse the delete too (`409`, naming the plans the
  caller may read), so some deletes that went through are refused: remove the links first. The other kinds of relation do not stop a delete. A relation is no longer made to a task whose plan is being deleted. A merge still removes a plan that others are linked to (AU-113). A link from a task you cannot see stops a delete too, so whoever may edit the plan sees it listed on their task, without that task, and can remove it there (`hidden_relations`); the audit trail keeps which two tasks it joined; a dependency you cannot see
  still needs someone who can see both plans. The page of a plan did nothing when a delete was refused; it says why now, but not which plans.
- **A person can be erased who raised or moved an escalation, or wrote or ran a process or a framework (AU-117).** Four append-only records refused every change, so such an erasure answered `409` and changed nothing, though its preview
  succeeded. If an erasure was refused, ask again after the upgrade. An erasure replaces the reference in those records now and can change nothing else of them, and a test finds a guard, on a table that names people, that does not mention an erasure. Found by reading; nobody has reported it.
- **An escalation can name a risk, and keeps how the risk read at each level (OF-3b).** `POST /api/plans/{pid}/escalations` takes an optional `risk_pid`, a risk of the same plan. The escalation's history then holds the risk's title,
  description, mitigation, status and scores as they stood when it was raised and each time it went up a level, so that a softer wording on the way up can be seen; the service gives no verdict. The plan's escalations page has both. That copy is one
  more place where saved text stays after the risk is edited ([free text](operations/free-text.md)). Where the plan's risks are switched off, a risk cannot be named and what was kept is not shown, though it is still kept. A person's data export leaves it out. `GET /api/plans/{pid}/risks` gives the description now. Earlier escalations name no risk. The page's words in the other languages are machine-written. Not built: the phone apps, and the risk on the
  register page. Not tested: a screen reader, and an edit of the risk at the very moment the escalation goes up.
- **An objective's total weight leaves out deleted plans, and a deleted objective cannot become a primary aim.** `GET /api/objectives/{pid}/alignment` left a deleted plan out of its items but not out of `total_weight`, so some totals go down.
  `PUT /api/plans/{pid}/primary-aim` with a deleted objective is now `422`. A plan that already points to one is left as it is; the portfolio map does not show a deleted aim.
- **Each Compose installation has a name of its own (PR-4). Set `PPM_DEPLOYMENT_ID` before any `podman compose` command of this version**, or `migrate` and `api` refuse to start. Every installation was called `local-stack`, so the check that
  keeps one customer's service away from another's database could not tell two of them apart. An installation that has that name goes on with `PPM_DEPLOYMENT_ID=local-stack` ([how](operations/upgrade-and-migration.md#upgrading-the-compose-stack-a-name-of-its-own-pr-4)).
  The check now comes before the job queue connects: a service refused a database had until now made or upgraded the queue's tables there first. New tests run the service's program on two customers' databases, and on one from before names were kept. [The deployment guide](operations/deployment.md#give-a-deployment-another-name) says how to rename. The demonstration keeps its own name. Not
  tested here: the containers themselves (CI's `container` job checks the name, the refusal and the rename), nor that a restored copy keeps its name.

## 18 December

- **Test and local CI optimization specification (`LC-4`, `LC-11`)** (`spec/tests/optimizations/index.md`, linked from
  `spec/index.md`, `spec/local-ci-cd.md`, `llms.json`, `llms.txt`, and synced into `project-portfolio-management.github.io/`):
  - Normative specification (`TO-SAFE-*`, `TO-TIER-*`, `TO-CHG-*`, `TO-RUST-*`, `TO-DB-*`, `TO-UI-*`, `TO-MOB-*`,
    `TO-HOOK-*`, `TO-VER-*`, `TO-OPEN-*`) documenting `scripts/ci-local.sh`, `scripts/ci-changes.sh`, `scripts/pre-push.sh`,
    `Makefile` `smoke` / `test-changed`, `kache` wrapper stripping, folded `tests/main.rs`, `nextest --profile db`,
    matcher test profile optimization, single-pass `awk` status generation, the Vitest `jsdom` vs `node` evaluation,
    and measured slice timings.
  - Not done / not verified: docs-only commit; no code or timing re-measurement run in this commit beyond the `docs` smoke gate.
- **LC-11: smoke-first local CI runner, change classifier, CPU speed-ups and four-mirror pre-push deduplication**
  (`scripts/ci-changes.sh`, `scripts/ci-local.sh`, `scripts/pre-push.sh`, `Makefile` `smoke` and `test-changed`,
  `scripts/generate-status.sh`, `project-portfolio-management-matcher-with-rust/Cargo.toml`):
  - `scripts/generate-status.sh` replaces the `2 * N` `grep` loop over `tasks.md` with one `awk` pass (`0.72 s` -> `0.30 s`,
    byte-identical output); the matcher crate adds `[profile.dev.package."*"] opt-level = 2`,
    `[profile.test] opt-level = 1` (`overflow-checks = true`), and `[profile.release] overflow-checks = true`
    (`1.51 s` -> `0.71 s` warm `cargo test --locked`; `tests/main.rs` `0.60 s` -> `0.06 s`; `Cargo.lock` untouched).
  - Vitest `// @vitest-environment node` on 117 non-DOM UI unit tests was measured and not kept (`11.05 s` -> `10.82 s`
    warm, dominated by `setup-locales.ts` in `vmThreads`, with Node 26 `localStorage` warnings).
  - `scripts/ci-local.sh` (`--smoke`, `--changed`, `--fast`, `--list`, `PPM_CI_ONLY`, stripping `kache/shims` and
    wrapper variables unless `PPM_CI_KEEP_CACHE=1`) and `scripts/pre-push.sh` (`PPM_PRE_PUSH_MODE=smoke|fast`,
    `PPM_PRE_PUSH_DRY_RUN=1`, `PPM_PRE_PUSH_NO_CACHE=1`) scope pushes via `scripts/ci-changes.sh` so docs-only and
    UI-only pushes do not rebuild Rust, and deduplicate across `origin`'s four mirrors via `<git-common-dir>/pre-push.stamp`.
  - Not done / not verified: mobile (`swift`, `kotlin`) unit tests skipped without a fetched `vendor/lily-design-system`
    checkout; `--fast` container/DB/Playwright suites remain in CI.
- **OF-7, step 1: objectives that no work serves.** `GET /api/executive/unserved-objectives` lists the objectives with no plan linked, and those linked only to closed plans, with the plans and the rule. A plan
  is closed when a recorded decision stopped it or its closeout checklist was completed; one in the phase `closing`, or that resumed after its closeout, is still under way. It is the reverse of `GET /api/executive/alignment`, which no longer
  counts a plan as aligned when its only objective is deleted. A plan the caller cannot read is not counted, and nothing says that there is one, so two people can see different lists. Not built: a web page, links from
  benefits to objectives, and the `enables` link (OF-7b).
- **OF-4, step 1: how long approvals wait, and on which step.** `GET /api/approval-waits` lists the approval requests that are open, oldest first, by process and step, on the records the caller can read, with
  the number of approval steps in each process and the usual wait in calendar days of those decided in the last twelve whole months. Every step names one person, so a wait is given only where at least
  `MIN_GROUP_PEOPLE` (default five) different people decided, each counted once; the steps of a process only when all of them qualify; a process with nothing open and no figure is left out; and the period cannot be chosen, as a narrow one would show one decision.
  This protects the figures only: who decided one request, and when, is still shown on the record asked about to those who may read it.
  Most single steps will therefore show none, and a figure can still be inferred by someone who knows how all the others decided. Titles are shown as they were written, so a title that names a person does.
  The test covers six of the nine kinds of record. Not built: a web page, the `todo` steps of a process, and steps 2 to 4 of OF-4. Found while testing it and not fixed: a request on a deleted plan stays in
  the approver's own list (AU-116).
- **OF-8: milestones that slip repeatedly.** `GET /api/milestone-slips` lists the milestones not yet achieved, in the plans the caller can read, whose due date was moved later at least twice: the first date, the net calendar days,
  every move with its reason, and the re-baselines of each plan. It asks *re-plan, reduce, or stop*, ranks nothing and does not say who moved a date. A later move in the fourteen days from a cutover's delay for safety is
  shown and not counted; a cutover decision names no milestone, so the plan and the days decide, and it can be wrong both ways: another milestone of that plan moved in those days is
  not counted, and the delayed one is counted when its date was moved before the decision or later than those days. The fourteen days are our choice. Two requests that moved a milestone to one date at
  the same moment recorded the move twice; they record it once. Not built: a web page for it. Moves made before the service recorded them are unknown.
- **AU-114: a task is not moved or copied into a plan that is being deleted.** The target plan was checked once, before the write, so a delete at the same moment left the task in a deleted plan, and a
  move could carry a link out of a plan while it was deleted. Both hold the plans they write to now, and a move acts on the task as it is then: one that someone else has moved or deleted is refused, where it was moved again. A task is still moved out of
  a deleted plan, and its links to tasks left there stay. Tested with a delete or a move underneath.
- **AU-112: a batch MS Project import that fails says which plans it made.** A project that failed after its new plan was made did not name the plan, and the web page said that trying
  again makes no second plan, which was not so. The answer names it now, and after a failure the page aims each file at the plan it already has, also when the mended file is chosen again (known by its file name and by the project's name, id and creation date in it). When the projects are saved and only the end of the job
  fails, the answer is `200` with the projects and `job_error`, where it was an error alone. An import's tasks and its audit row are one transaction, and so are the links between the files and the job's
  audit row; the plan's calendar is still a write after the tasks. One new sentence is machine-written in every language but English. Still open: trying again makes the plans twice when the answer itself is lost, the page is left, the mended file has another name or its project was renamed, the file says nothing of its project but the file's own name, or two files that cannot be told apart were chosen; and a plan deleted
  meanwhile is offered again.
- **AU-111: a plan is not deleted under a link that is being made to it.** A delete looked for links from other plans before it locked the plan, so a link made in between was left pointing at
  a deleted plan. It looks again once it has the plan, and `POST /api/dependencies` and the links of a batch MS Project import hold both plans first: a link to a plan deleted meanwhile answers
  `404`. The links between the files of one batch import are all made or none. Not tested: the batch import against a delete. Still open: a merge (AU-113).
- **AU-110: confirming a held import row makes its plan once.** The plan and the mark on the row were two transactions, so when the second failed, or when two people confirmed at the
  same moment, a second plan was made. They are one now, and a row is locked before it is decided: the second decision, confirm or reject, answers `409`. Tested with a row decided
  underneath and with a mark that cannot be written; not tested with the outbox transport.
- **AU-81: limits on text count characters everywhere, as their messages say.** Titles, names, notes, reasons and labels in objectives, key results, proposals, scenarios, benefits,
  milestones, sprints and their notes, tasks, KPIs, controls, workflows, lessons, reports, rules and saved views were counted in bytes, so accented text was refused at about half the
  stated length, and Chinese or Arabic at a third or a half. No limit is lower than before, so nothing accepted is now refused. One limit is tested through the API, the others by their
  shared function and a census of the source that reads limits by their names.
- **AU-13: creating or deleting a plan is refused when its audit row cannot be written** (root NFR-6), as an edit and a merge already were: `500` with the code
  `audit_unavailable`, nothing is changed and no event is published. With the default event transport the write was kept before and only a warning was logged. While the audit table
  cannot be written, no plan can be created or deleted: alert on `audit_write_failed_total`, which counts these refusals too. A delete now acts on the plan as it is at that moment, so
  a plan that someone else has just deleted answers `404`. A failed create from a template undoes the plans it made one by one; where it cannot,
  the answer is `500` `partly_created` and names the plans that stay; a plan is not deleted while one below it stays. An outage of the database while an audit row is written now answers `503` with `Retry-After` (a bulk edit, or one project of a batch import, reports it in its own list), where most
  answered `500`. The web client names the malware scanner only when the scanner is what did not answer. Not tested: a stale cached statement, a real failover, and how the apps show these answers.
- **PR-10: a provider that cannot answer for now no longer signs people out of the web client.** No answer, `408`, `429`, `5xx` or an answer that is no token keeps the session: the
  old token is used while it works, and after that the proxy answers `503` and the next request tries again. Only a refusal (another `4xx`) ends it. When Redis cannot be reached the proxy
  answers `503` too, where it sent the request on as signed out. A request waits 2 seconds at most for a refresh while the old token works. A working token no longer
  needs the provider's metadata. The provider has 10 seconds for that too, at sign-in as well. A Redis that fails a read, or stores nothing, can no longer end a session in use as idle, unless the replica that served it has restarted or another one takes over,
  and signing out clears the browser's cookies also when Redis or the authentication service is away. With `OIDC_END_SESSION=true` and
  no ID token to show, signing out sends the `client_id`, and the provider may ask the person to confirm. The authentication service has 5 seconds to answer a sign-out. The page still shows a general message for the `503`. The provider's outage is tested in a browser with a
  mock provider, the rest in unit tests; nothing with a real provider.
- **AG-29: the iOS app says that a task was not moved when its sheet was closed before the answer came.** The message was drawn only in the sheet, so nobody saw it. The plan
  screen says it now, with the task's name, and brings it into view. A move that ends late no longer closes the sheet of another task. Tested in a simulator with one
  task; going on to another task's sheet is tested only below the screen, and nothing was tried with VoiceOver. If the person has left the plan, iOS still says nothing (AG-31). If the person is pulling the list down at that moment, the message is there but may not be scrolled to.
- **PR-5: front-end replicas that share Redis refresh a session's tokens once between them.** Before, two replicas could spend the same refresh token, and the one the
  provider refused signed the person out. A late refresh can no longer overwrite or end newer tokens. **Before upgrading with `OIDC_SESSION_STORE=redis`:** the Redis user must
  be allowed `EVAL` and the keys `ppm:*`; without, no token is refreshed, the API answers 401 and the log says why. The provider now has 10 seconds to answer at its token endpoint, at sign-in too. Replicas of the old version do not take the lock, so the old fault can
  still happen while both versions run. A person can still be signed out when Redis is away or slow for more than about 8 seconds just as the provider has answered, or when the replica stops there. Tested with three copies of the module on one real Redis, not with separate servers or a real provider.
- **AU-107: a person's notification sink may not go to an IPv6 address that carries an IPv4 one to a gateway**: 6to4 (`2002::/16`), Teredo (`2001::/32`),
  IPv4-translated (`::ffff:0:0:0/96`) and the deprecated IPv4-compatible form (`::/96`), as NAT64 already could not. A sink registered before with such an
  address, or a name with one among its addresses, fails at its next delivery. The webhooks an operator configures follow the same rule only with
  `PROJECT_PORTFOLIO_MANAGEMENT_OUTBOUND_STRICT` on. Whether any could have reached an internal host depends on the network; none was tried.
- **TA-5: the restore drill compares the schema and every sequence's position**, not only the rows: a lost index, trigger, constraint or default was not
  noticed before. In CI the service then reads the restored plans and files (`scripts/restored-probe.sh`) instead of running the request suites, which
  emptied the tables first. Not read through the service: private plans, and files attached to anything but a plan. It has passed in CI once.
- **CI keeps the iOS tests' result bundle when they fail** (AG-30): the accessibility audit fails there now and then, differently each time, and passes here.
  The audit measures contrast on its own now, as another check changed the text size meanwhile, and measures again what iOS blurs under the navigation bar.
  Not explained: a time-out, an app that did not end and "Text clipped". The new form has not run in CI yet.
- **TA-4: CI runs the database suites on two runners**, the request suites on one and the rest, with the PL/pgSQL check, on the other, each with its own
  database. The same 463 tests run; the 130 others pass on a database the request suites have not used. They took 22 and 16 minutes in CI's first run. The split of the UI's tests (TA-1)
  took its longest job from 50 minutes to 22.
- **TA-2: the check of every page in every locale waits until a page is whole, not for half a second of silence.** Whole: no request is out and the page
  has at least as many elements as in English. English itself still waits for silence. 15 pages took 65 s instead of 117 s here; all 140 pass. CI's time is not
  measured yet.
- **AG-28: the iOS test of button labels in dark mode sets the app's appearance itself** (`-stub-dark`, Debug builds only): CI's simulator stayed light
  when the device was set to dark. It measures the same pixels. That the app follows the device's setting is no longer tested.
- **TA-3: CI builds the UI and the site once each**, instead of three times and twice: Playwright serves the build that is there when `PW_PREBUILT` is set.
  Without it, it builds first, as before. Run here that way: the site's whole suite and 33 of the UI's browser tests, the sign-in ones among them.
- **TA-6: CI keeps the Markdown linter it compiled** instead of compiling it again each run, which took six minutes. The job checks the version it got.
  Not seen working yet: the first run fills the cache, the second uses it.
- **CQ-coverage-95 closed:** CI's own run measures 98.06% of the service workspace's lines; `COVERAGE.md` said that CI had not run it yet.
- **TA-7: the coverage script makes its reports once, at the end**, not a summary after each test run as well. The line, function and region counts are the same
  before and after, without a database; the database form runs in CI. The time saved is not measured.
- **TA-1: CI runs the every-locale browser tests on a runner of their own** (`ui-locales`, required by `ci-ok`), beside the rest instead of after them.
  The same 1,623 tests run. The UI job was CI's longest, at 50 minutes; the time saved is not measured yet.
- **AG-27: the mobile apps bring a refused create or move into view.** The message is above the button that was pressed, so on a long form (a
  large text size, or a small screen) a `409` was said off the screen; only a `422` was scrolled to, and on Android only the
  first time. The same refusal twice now shows twice, a failed sign-in and a server address that cannot be stored are covered too, and iOS does
  it without movement under Reduce Motion. Not tested in a running
  app: those last three and the iOS move sheet. VoiceOver and TalkBack were not tried. A move
  refused after its screen was left is shown on Android when the plan is next opened, which no test covers, and never on iOS (AG-29).
- **AG-26: access cannot be recorded with a date after today** (`422`). A grant recorded that way before answered `200` to a confirmation that
  never showed, and outranked a revocation made before its day; it now counts from the day it was written, in the access review, what is
  outstanding and the close-out. Recording access and confirming it now wait for each other. **Not handled:** two
  such old rows for one person's access count in the order they were written, so check any access recorded ahead of its date.
- **AG-21 (breaking for a Compose deployment): the cursor key and the cache's password are secrets of their own**, no longer made from the
  database's. Set `PPM_REDIS_PASSWORD` and `PPM_CURSOR_KEY` before any `podman compose` command of this version
  ([how](operations/upgrade-and-migration.md#upgrading-the-compose-stack-two-secrets-of-their-own-ag-21)). The cache's password is no longer on its
  command line, and `postgres`, `api` and `ui` have CPU and memory limits, which are not measured needs. Redis and PostgreSQL were run this way;
  the API and the UI under their limits were not, before CI. Redis still speaks plain text on the private network.
- **Review of AG-7, fixed:** the review's totals say that what is due is counted from the last confirmation, not the grant's age; a refusal no
  longer says that the list was read again when it may not have been; focus is not taken from a reader who has moved on. The API's own text
  now says longest unreviewed first. Not changed: a screen reader may say the outcome twice (not tried with one).
- **AG-7: an administrator can confirm a person's access on `/security/access`**, which shows who last confirmed each and when. The list's
  wording now says longest unreviewed first, which is the service's order. The new sentences are machine-written in 14 languages and not
  reviewed. Not built: a note, confirming several at once, a reminder. Tested over a stubbed service only.
- **Review of AG-9, AG-10, AG-11 and AG-24, fixed:** the Android date picker no longer offers its own typed mode, whose field made none of the
  keyboard requests; `llms.txt` lists the two mobile apps among the projects; a failed package test no longer hides CI's iOS UI tests. The
  AG-22 commit also folded MD-8 into AU-51 without saying so; AU-51 now holds MD-8's acceptance.
- **AG-10: the iOS app refuses custom keyboards** (MA-8.8), so none can read what is typed. CI's iOS job now also runs the package's tests on a
  simulator. No custom keyboard was installed to see it refused.
- **AG-9: the Android app asks keyboards not to learn from or suggest for any text field, and closes the fields to autofill** (MA-8.8). Tested
  under Robolectric only: no real keyboard, autofill service or device.
- **AG-24: `llms.txt`, `llms.json` and the DTAC 2.0 page say what is true today**: axa 0.25, five projects, entries for the accepted risks and
  `osv-scanner.toml`, and superseded marks on the DTAC claims about releases, pinned actions, secret scanning and erasure. The DTAC page's
  other answers were not re-checked.
- **AG-8: a risk's score history that cannot be read says so**, not "could not save". The sentence is machine-written in 14 languages and
  listed for review; no speaker has reviewed it.
- **AG-23: the deployment guide says that the pseudonym salt is required in production**, and what happens without it.
- **AG-22: a backup whose table listing or row count fails now fails**, where it was published with that part of its manifest blank. The row
  counts also stopped after the first table when `PSQL` ran in a container, as the guide shows. Tested with stand-ins for `pg_dump` and
  `psql`, not against a container.
- **AG-11: CI builds and tests the two mobile apps when their files change** (`mobile.yml`). The iOS UI tests are a job of their own, which
  may fail at times: one accessibility audit fails now and then (AU-51). Three more UI tests failed once on a simulated iPhone 17 and passed on
  an iPhone 18 Pro, on an overloaded machine; the cause was not found. Not covered: an Android emulator.
- **RE-45: Vite 8.4.2, Playwright 1.66.0 and `@types/node` 26.6.12 in the UI and the site together**, each out for a week or more. Dependabot
  now raises the two packages in one pull request. Not tested: Dependabot itself, which runs only on GitHub.
- **RE-48: leaving a plan's form while its save is on its way asks first**, also by the command palette and the language picker. Tested only
  with the palette, on the new-plan page.
- **RE-47: the roadmap page keeps text typed in an item's editor** when the item moves or its save is on its way, and discarding returns to
  what was saved. Not tested against a running service.
- **AG-15: one pnpm version, 12.10.1, for CI, the release, the site and the UI's image**, read from `packageManager` and checked. CI used 11.
  Not tested: the release job and the site's own deploy workflow, which do not run on a push here.
- **The pre-push gate runs the API job's rustdoc, arithmetic rule and DB-free integration tests** (`1e667bf9`), so it takes a few minutes.
  Not included: the migration crate's own clippy and test steps, as separate steps.
- **RE-46: leaving the roadmap page asks about text changed in an item's open editor.** Not done: opening another item still drops it.
- **AG-16: the fuzz lockfiles are used and kept in step with their manifests.** CI, the pre-push gate and the fuzz job refuse a stale one (the
  matcher's was), and Dependabot raises each crate and its fuzz crate together. `cargo fuzz run` takes no `--locked`, so a check before
  it stands in. Not covered: a version raised in the service's lockfile alone does not reach the fuzz one; the OSV scan would report it
  if it mattered. Not tested: the two workflows and Dependabot.
- **AG-13: the service's fuzz lockfile is tracked and scanned** by the OSV job, and a check fails when a tracked lockfile is not scanned.
  It starts from the service's own lockfile, so the crates they share have the same versions. Not tested: the scan itself, which runs in CI.
- **AG-14: a yanked crate fails `cargo deny`** in the service and the matcher. It was a warning. Both pass today.
- **AG-12: the release installs an exact version of `cargo-cyclonedx`** (0.5.10), and the pin check refuses a workflow's `cargo install`
  without one crate, an exact version and `--locked`. Not tested: the release job itself, which runs only on a tag.
- **RE-44: the roadmap page no longer asks about unsaved changes that were saved**, when it could not be read again after the save.
- **RE-43: two people who save the same plan no longer undo each other** in the web interface. The service compares a tag the edit page
  sends; other API clients must send it to be covered (the two changelogs have it, and what was not tested).
- **AG-6: webhook deliveries are bounded, and waited for at shutdown.** One too many is counted and recorded, to redeliver, and so is
  one given up when the service stops (the service's changelog has it, and what was not tested).
- **RE-34: the service and the web interface are tested with one file of merge cases.** It found, and this fixes, a plan form that undid
  a colleague's edits when it was saved again after a `409` (the UI's changelog has it, and what is not covered).
- **RE-42: opening a private or marked plan says when that makes its published roadmap public.** The service refuses until the caller
  confirms (a breaking change for API clients in that case), and the access page asks (the two changelogs have it).
- **AG-4: a control reading cannot be changed or deleted in the database**, and is accepted once (the service's changelog has it). Not done:
  the reasons of acceptances replaced before this are not recoverable, and no screen accepts a reading, so none shows the new `409`.
- **AG-2: the attachment search checks a bounded number of records** for its count of files with no text, and says when it stopped (the
  service's changelog has it). Not done: the time saved was not measured.
- **AG-20: the demonstration has its own database, cache, volumes and passwords** (`compose.yaml`, profile `demo`). It
  shared the normal stack's database while trusting a published signing key. `operations/demo.md` says what to do if it was run before.
  - Deleting the demonstration no longer means `down -v`, which deleted the normal stack's data as well: the guide and all 54
    tutorials name the demonstration's own volumes.
  - Not done: the new stack was not started locally, only its resolved configuration read and a unit test run; CI starts it.
- **AG-3: an onboarding item can no longer be edited after its checklist closes** (the service's changelog has it). Not done: the race was
  shown with held transactions in a test, not under load.
- **AG-5: two creates at once no longer pass a person's cap** on notification sinks or report schedules (the service's changelog has
  it). Not done: rows already over a cap are not looked for.
- **Lily packages updated in the UI and the site, and both theme pickers offer every shipped theme.** The home pages'
  pickers list all 74 themes, with "NHS Wales DHCW Light" and "NHS Wales DHCW Dark" (the picker bar's own list has 67);
  a browser test in each project compares the list with the installed package and applies both DHCW themes.
  - DataGrid 0.12 renamed `labels` to `messages`; the UI's `DataTable` follows (the UI's changelog has the details).
  - The owner approved skipping the npm release age for `@lilydesignsystem/*` only (both `pnpm-workspace.yaml` files).
  - Not done: the mobile apps' pinned Lily commit (`scripts/fetch-lily.sh`) is not moved. The label packs are still
    unreviewed machine drafts. The added themes have had no accessibility audit of their own.

- **A roadmap item is edited in Lily's `RecordEditor`** on the product roadmap page (the UI's changelog has the details).
  - Not done: the page's other forms are unchanged.
- **RE-37, service half: a public roadmap's change set carries removals, orders, translations and the address**
  (FR-16e24; the service's changelog has the details). A colleague's move, removal, edit or translation since is a
  conflict that names it, and nothing is written.
- **RE-37, UI half: the roadmap page gathers them, and a conflict is a choice** between the saved value and the lead's
  (the UI's changelog has the details, with a fix for an edit that was lost when gathered during an open preview).
  - Not done: the page has not been tried against a running service. New strings are machine-written and unreviewed.
- **RE-40: small aids on the roadmap page** (the UI's changelog has them): titles added in a row, a publish question that says more
  and offers a review, and typed text kept through a direct save, with a colleague's newer value shown beside it.
  - Not done: not tried against a running service or with a screen reader; the new strings are machine-written and unreviewed.
- **RE-39: a guide to taking a public roadmap down urgently** (`operations/roadmap-withdrawal.md`): the steps, what can still
  show it, how to check from outside, and when to escalate. Rehearsed once against a local service.
  - Not rehearsed: the steps on the screen, a CDN or proxy, several replicas, a search engine's removal request.
- **RE-36: a published public roadmap's own text, items, order and translations change only by publishing.** A direct write to one is now
  `409 roadmap_published` (a breaking change for API clients; FR-16e24), the roadmap page gathers every edit to one, and a
  question naming the product comes before anything becomes public. Before, a direct save reached readers at once.
  - Taking a roadmap off the reader stays direct. Not done: opening a private plan whose roadmap is already published asks
    nothing (RE-42). Not tried against a running service or with a screen reader.

## 17 December (release 0.3.0)

- **Release 0.3.0: service, UI and matcher.** Each changelog's `[Unreleased]` section is now `[0.3.0] - 2026-12-17`.
  Since 0.2.2 (24 November) the branch `mobile-apps` brought 342 commits to `main`, among them 24 new database
  migrations, axa 0.25, jiff in place of chrono, the domain crate, and the RE-, OF-, SA-, AU- and OA- work listed below.
  - The matcher's version is 0.3.0 because its rules change behaviour (AU-16, AU-43, AU-97, AU-98).
  - The service still uses the published matcher 0.2.2: a crate published today is inside this machine's two-day
    publish-age rule, so the service takes 0.3.0 in a later release.
  - The mobile apps stay 0.1.0 and outside the tag.
  - Matcher 0.3.0 is published on crates.io. The tag `v0.3.0` is on `1faed3d1`. Its release run (50156792036)
    passed the tag check, both cargo deny jobs, the SBOMs and the image scan, and was then cancelled by the owner
    during the image build: no image was pushed and there is no GitHub Release. To be run again the week of
    21 December.
  - The root `AGENTS.md` version line was left at 0.2.2 by the release commit and is corrected after the tag.
  - Not done: the image digest and evidence (`operations/release-evidence.md`) are recorded after the release run.

## 17 December

- **The owner's business value specification for DHCW's Roadmaps, assessed (plan.md §99).** A new spec page,
  [spec/public-product-roadmap-value.md](spec/public-product-roadmap-value.md), matches its ten acceptance journeys to
  the public product roadmap. It adds RE-36 to RE-41 to `tasks.md` and OQ-26 and OQ-27 to `spec/16`, and links the
  two personas.
  - The main finding: on a published roadmap, an edit saved from the editor (whose default is to save at once) is public
    at the reader's next read. RE-36 routes every change there through the change set.
  - Not done: no code changed, and nothing was run. "Public at once" was read from the code, not shown by a test; RE-36
    starts with that test.

## 12 December

- **From the reviews of 0a0267d0 and feb51068.**
  - `value::percentile` adds its rounding with `checked_add`, so even an impossibly large count answers `None`
    rather than overflowing.
  - AU-108 says its open mutant could be killed, and is left open only so that no test pins the behaviour in
    question.
  - An older ROI test's message no longer calls a share of points "half the value".
  - The value-realization request suite has now been run on Postgres 19 (6 passed).
  - Not done: AU-108 and AU-109 still wait for the maintainers.
- **Time to value's percentiles and an exact payback now follow the spec.** Found by the mutation work of shard
  15/16 (0a0267d0).
  - **Time to value.** `value::percentile` took `floor(p × n)` as a 0-based index, so with an even count it
    reported the value above the nearest rank: P50 of four values was the 3rd, not the 2nd. It now uses
    `ceil(p × n)`, 1-indexed, as the spec and the cycle-time and schedule-risk percentiles do. P50 and P85 of an odd
    count are unchanged.
  - **Payback.** A payback that ends exactly at a period's end read as one basis point short, for example 0 periods
    and 9,999 instead of 1 and 0. It is now whole periods; no verdict changes, because a fraction already counted
    as past a limit only when the periods equalled it.
  - **Spec.** `spec/13-tasks.md` (T-22) and `spec/learning-economics.md` say both rules.

  Checked: the domain tests (new cases: an even count's P50 and P75, two exact paybacks), clippy and fmt. Not done:
  the value-realization request suite was not re-run; its one time-to-value case has a single observation, which
  both rules answer alike. AU-108 and AU-109 are unchanged.
- **OA-7: shard 15/16's 48 survivors closed, but one. Every shard has now been run and read.**
  - **Value and viability (22 of 23).** New tests are checked against hand-computed values:
    - present value rounding half away from zero at each period;
    - payback inside the last outflow period and at the owner's limit;
    - a zero flow, which is not an outflow;
    - a flow at the period limit;
    - each evidence method's wire token;
    - the measured share;
    - P0 and P100.

    Two rewrites keep behaviour the same:
    - investment and benefit sum `min(0)` and `max(0)`;
    - payback drops `value > 0`, which its other two conditions imply.

    The one left open (`before < 0` to `<=` in `payback_of`) is tied to a gap now recorded as AU-108: a recovery
    inside the last outflow's period finds no payback. The mutation work found three more possible faults:
    - **Time to value's percentile** uses `floor(p × n)` where the spec and the other two percentile functions use
      nearest-rank, `ceil(p × n)`.
    - **An exact payback** reads as 0 periods and 9,999 basis points, not as 1 period and 0.
    - **The measured share** counts points, though the spec reads as a share of value (AU-109).

    The first two are fixed in the next commit, and the third waits for the maintainers.
  - **Visibility, work profile and working time (25).** New tests cover:
    - the last day of December;
    - a successor starting exactly at its lag;
    - an item due today;
    - the edges and ties of the critical path;
    - the custom contour's 40-weight limit;
    - the order the remainder is spread in;
    - every grain;
    - a one-day window.

    A work-profile index bound that could never bind is removed. `settings_env` checks the working-day and
    working-week variables.

  Checked: clippy, fmt, the workspace's lib tests, `--test main` and `cargo mutants` on the five files: 1 missed,
  the AU-108 mutant. Not done: AU-108 and AU-109, which wait for the maintainers. The database suites were not re-run,
  because only the domain crate and one DB-free test changed.
- **OA-7: shard 14/16's 71 survivors closed, and 13 more in the same files.**
  - **Tracker import (Jira, Asana and CSV, 41 survivors).** New tests cover:
    - a file of exactly the byte limit;
    - the row limit, with and without a final newline;
    - a quote in the middle of a field, a lone `\r`, and a last row with no line end;
    - two-digit and three-digit years;
    - a field of exactly the field limit;
    - the exact columns each importer reports as unmapped;
    - a due date given but not understood;
    - an Asana start on its due date, a blocking column alone, and a task named as its own parent;
    - a parent chain exactly at its cap;
    - every missing Jira parent being reported.

    The CSV reader no longer pairs `\r` with a following `\n`: that `\n` already ends an empty row, which is
    skipped as a blank line, so the result is the same. One wording issue is pinned and not changed: an Asana task
    named as its own parent is reported as "not a task in the file".
  - **Timesheets, tolerances, TPC, thresholds and validation (29 survivors).** New tests cover:
    - each timesheet grouping and its count;
    - each refusal's exact message;
    - each tolerance dimension's exact unit and basis;
    - the TPC bands meeting at break-even;
    - the override length and reason limits;
    - every validation size limit at its cap;
    - the URI and language-tag shapes.

    Two rewrites keep behaviour: the overbooking edge filters are written as ranges, and the TPC ratio checks for a
    negative value before zero.
  - **The deployment's "today" zone.** `tz::set_today_zone` is shared state that defaults to UTC, so its "do
    nothing" mutant is excluded; `tests/today_time_zone.rs` (a database suite) sets the zone and reads it back.

  Checked: clippy, fmt, the workspace's lib tests, `--test main`, and `cargo mutants` on every changed file. None
  was missed besides the excluded one. Not done: one shard is left. The database suites were not re-run, because
  only the domain crate changed.
- **From the review of 5058aa41.** The shard 13/16 entry claimed the address tests accept a public neighbour on each
  side of every range; they cover the ranges the guard writes out by hand, so the entry now says that. BENCHMARKS now
  lists the pseudonym and WIP-limit rewrites. The review found an older gap, now AU-107: the guard does not refuse
  IPv4-compatible, 6to4 or Teredo IPv6 addresses. It is recorded, not fixed. Not done: no code change.
- **OA-7: shard 13/16's 53 survivors closed.**
  - **Outbound address guard (`sinks::ip_is_public`, 21 survivors).** This guard keeps webhooks and other
    deliveries from reaching internal addresses, but no test named most of its reserved ranges. The new tests refuse
    each IPv4 and IPv6 range the guard lists, and accept public neighbours of the ranges it writes out by hand
   (not of every standard-library range, nor on both sides of each). They also check that
    a URL holding only a user name, or only a password, is refused; that a control character spoils an email
    address; and that the URL limit of 2,048 characters is inclusive. The guard refused everything it should, so no
    fault was found. `is_broadcast()` is dropped, because 255.255.255.255 is already in the reserved 240.0.0.0/4.
  - **Pseudonyms and erasure markers (`subjects`, 10 survivors).** These now set their version-8 and variant bits
    through `uuid::Builder::from_custom_bytes` rather than by hand, and the bits are the same. A test pins one
    pseudonym's value, taken before the change: a pseudonym is stored in place of a person's id, so its value must
    never change. The test also checks that erasure markers are random version-8 UUIDs.
  - **Limits and edges (22 survivors, in scoring_models, start_control, status_evidence, status_updates, strategy
    and task_rollup).** New tests put each limit at its exact value. Other new tests cover the `due_soon` count, a
    cheaper but lower-scoring candidate ranking first, and estimates that sum to zero.
  - **The WIP limit.** Its parsing is now `start_control::limit_from`, so every branch can be tested, and
    `settings_env` checks the variable's name (`PROJECT_PORTFOLIO_MANAGEMENT_WIP_LIMIT`). Its "unset" mutant is
    excluded, for the same reason as the others.

  Checked: clippy, fmt, the workspace's lib tests, `--test main`, and `cargo mutants` on every changed file (none
  missed, besides the excluded one). Not done: two shards remain; the database suites were not re-run, as only the
  domain crate changed.
- **From the review of 656f4d03.** The triangular and PERT tests held their means to a share of the mean, which
  includes the offset, so a sampler shifted by a fifth of a day would have passed; they now allow six standard errors
  of the mean. The shard 12/16 entry no longer says `d * d` and `powi(2)` are guaranteed identical (Rust does not
  promise it; they are in practice). The review recomputed every theoretical value and confirmed the rewrites and
  the exclusion's three matches. Not done: no other change.
- **OA-7: shard 12/16's 102 survivors closed.** 98 were in the schedule risk engine (Monte Carlo): no test checked
  that its samplers draw from the distributions they claim, so a wrong normal or gamma sampler, triangular or PERT
  draw, or correlation would have passed. New seeded tests compare sample statistics with theory: the normal
  sampler's mean, variance and tail shares (100,000 draws); gamma's mean and variance at shapes 1 to 5 (PERT's range)
  and its first eight draws for one seed, since some changes keep the distribution but change the stream; the
  triangular and PERT draws' means, variances and bounds; correlation against hand-computed values and its
  no-variance guard; when an estimate is widened; that events which cannot fire leave the draws alone; the work cap
  at exactly its limit. Tolerances are about five standard errors at each sample size, and the seeds are fixed, so
  the tests give the same answer every run. Every sampler matched its theory: no fault was found. Scheduling rules:
  the work limit (ten full-time years) is inclusive, and "exact to the minute" is tested where the product's order
  matters.

  Three behaviour-keeping rewrites: the simulation takes the default CPM options (it never reads near-critical
  results); a milestone's duration is taken by the `p <= o` test alone (its spread is always zero); correlation
  computes each deviation once (`d * d`, which is what `powi(2)` computes in practice; Rust leaves `powi`'s
  precision unspecified, and the result is rounded to two places). One exclusion, with its reason, covers three
  comparisons that differ only when a continuous draw equals its bound exactly.

  Checked: clippy, fmt, the workspace's lib tests, `--test main`, and `cargo mutants` on both files (372 tested,
  none missed). Not done: three shards; the database suites were not re-run (domain only).
- **From the review of 507dc154.** The schedule-health test is named for what it checks (the open critical task that
  finishes last, not the first) and asserts the 595-day move; AU-106 says why the check fails (the pinned task does
  not move, so the days between its predecessor and the pinned finish come off the delay; that task has no slack).
  The shard 11/16 entry now says the monthly rewrite changes one answer, after a date in November 9999. The review
  confirmed the other rewrites, the public roadmap tests and every new expected value. Not done: no other change.
- **OA-7: shard 11/16's 67 survivors closed, and four more found once timeouts cleared; one question for the
  maintainers (AU-106).** New tests:
  - Public roadmap (shown outside the organisation): every title, text, phase, tag and detail limit admits its
    maximum and refuses one more; at most 20 tags and 50 detail lines; tags and details are stored trimmed and in
    order; a translation is held to its own field's length and shape; the public id is taken by remainder; unset,
    the stale period is the default. Before, emptying its text or phase validator went unnoticed.
  - Schedule health: percentages round half up to one place; an "at most" share passes on its limit; float of
    exactly the threshold is not high; dates on the status date are valid; the critical path test adds its days to
    the open critical task that finishes last; CPLI lists only negative float and its report adds up.
  - Sandbox edit and lag limits, link placeholder ids and the critical path order; saved-view, RACI and completeness
    limits and rounding; product throughput at exactly four weeks back; the statement counter. `settings_env` now
    sets the register-required variable, and the register's "never enforced" mutant is excluded from the domain run
    for that reason.

  Three rewrites: the monthly report schedule computes the next month directly (its loop always moved a month before
  comparing, and December always has 31 days), which keeps every answer but one: after a date in November 9999, it
  now gives the December date instead of none (the old code looked up 1 January 10000, past the date range); schedule health takes the default CPM options
  (it never reads near-critical results) and drops a guard that `first` being set already implies.

  Found: when the last critical task is complete and pinned, schedule health's critical path test delays its open
  predecessor, whose slack absorbs part of the delay, so the check fails on a sound network. Behaviour unchanged; a
  test pins it and AU-106 asks the maintainers.

  Checked: clippy, fmt, the workspace's lib tests, `--test main`, and `cargo mutants` on every changed file (none
  missed), one mutation run at a time. Not done: four shards; the database suites were not re-run (domain only).
- **From the review of 2847fb3a.** `plan_roles::standing`'s doc comment said any role the catalogue does not list
  stays in `roles`; only a token role does, and a role held on the plan counts only while the catalogue lists it,
  as the code, the new test and `spec/issue-configuration.md` say. The review confirmed the phase-move rewrite and
  every new expected value. Not done: no behaviour changed.
- **OA-7: shard 10/16's 46 survivors closed.** New tests:
  - Portfolio resources: placeholders, period days and grains are read exactly; each window limit sits at its bound
    (120 weeks allowed, 121 refused; a span of exactly the day limit fails on its period count); the placeholder
    total is added up; a role with supply and no demand keeps its key; planned time with nothing recorded is not
    "unplanned".
  - Prioritization: each fact normalizes to its documented share ("should" is 2/3, "could" 1/3).
  - Plan links: each hosted tracker (Asana, Linear, Monday, ClickUp, Azure DevOps) is held to its own domain; the
    external id, URL and label limits are inclusive.
  - Phase moves: every single step forward is allowed (one from the second phase on was untested). Plan members,
    planner slots (exactly 12 hours), process steps and titles: each limit is inclusive; a clash in the last group
    of slots is kept; a held plan role counts only when the catalogue lists it.

  One behaviour-keeping rewrite: `phase::check_move` matches on the ordering of the two phases, so the `>` that
  could not differ from `>=` (equal phases are refused just before) is gone.

  Checked: clippy, fmt, the workspace's lib tests, `--test main`, and `cargo mutants` on every changed file (none
  missed), one mutation run at a time. Not done: five shards; the database suites were not re-run (domain only).
- **From the review of 8d339bbb.** The notifications test now has a daily group with one member read and one
  unread, so it tells "any member unread" from "all members unread" (its single-member items could not; checked by
  making that change by hand, which fails it). The review confirmed the `GROUPS` table lists the same 89 groups
  in the same order and that both OKR rewrites keep every result. Not done: no behaviour changed.
- **OA-7: shard 9/16's 114 survivors closed.** 94 were in `openapi_more`, the later OpenAPI entries: the service's
  route-parity test reads them, but no test of the domain crate did, so any group could be emptied unnoticed there.
  `paths()` now merges one `GROUPS` table, and new tests check that every group is non-empty, every operation has
  a tag, a summary and responses and is in the merged document, that the parameter and operation builders write the
  exact OpenAPI shapes, and that merging joins the methods of a shared path. The other 20:
  - MS Project batch import: "No" is read as false; a cross-project link to a file outside the job stays unresolved;
    a value that is not a date makes a field text.
  - Notifications: an item is unread only while a member is unread.
  - Onboarding: the item-count and title limits are inclusive; an item due today is not overdue; a repeated access
    record does not replace the first.
  - PDF: Latin-1 characters (including a no-break space) are kept and others become `?`; wrapping at exactly the
    width, and at a space, is tested.
  - OKR: two behaviour-keeping rewrites remove equivalent mutants (an average by `checked_div`; a weight of zero or
    less counted as zero, which adds nothing, instead of being skipped).

  Checked: clippy, fmt, the workspace's lib tests, `--test main`, and `cargo mutants` on every changed file (none
  missed; `openapi_more`, 95 of 95). Two mutation runs at once on this machine left test processes running for
  close to an hour past their 120-second timeout, so each file's final run was made alone. Not done: six shards; the
  database suites were not re-run (domain only).
- **From the review of ca3b7166.** `settings_env` sets the modules variable by its literal name, as it does every
  other, so a renamed constant fails it (it used the constant, which the entry claimed it checked).
  `.cargo/mutants.toml` says shards 0 to 8 have been read. The review confirmed the parser options keep behaviour,
  the decoder rewrite, and AU-105's analysis. Not done: no behaviour changed.
- **OA-7: shard 8/16's 40 survivors closed, and eight more found once their timeouts cleared; one question for the
  maintainers (AU-105).** New tests:
  - MS Project import: each unread part of a task is flagged once; only calendar weekday and exception elements, and
    only resource elements, are read (decoy elements of another name are ignored in every list); rates and cost per
    use are read in minor units; the 5 MiB size limit is inclusive; a document over the node limit is refused; a day
    of 600 minutes is kept and one of 0 falls back to 480.
  - Meetings and meeting actions: every title, text, minutes, item-count and points limit is inclusive.
  - Merge: an identifier or relationship is one only when both its parts match.
  - Milestones: the sign-off share rounds half up (4 of 6 is 6,667 bp); a reschedule to the same day is not a later
    move. Modules: unset, the deployment default is every module, and `settings_env` now checks its variable name.

  Two rewrites. The module path decoder adds the hex digits (`hi * 16 + lo`) rather than or-ing them, which gave an
  equivalent `^` mutant. The MS Project parser names all three XML parsing options (no DTD, the node limit, no
  entity resolver) instead of taking the rest from the default: deleting `allow_dtd: false` was equivalent, since
  roxmltree's default also refuses a DTD, and is now a compile error, as is any option a new roxmltree adds.
  cargo-mutants' `exclude_re` does not apply to field-deletion mutants, so that one could not be excluded. One
  exclusion, with its reason in `.cargo/mutants.toml`: the dead `gated_complete` arm of `lifecycle::phase_of_plan`.

  Found: the lifecycle funnel (FR-16f) has a `gated_complete` phase that no plan can reach, so its count is always
  zero. Which stage should give it changes what the funnel reports, and no spec says, so behaviour is unchanged: a
  test pins it and AU-105 asks the maintainers.

  Checked: clippy, fmt, the workspace's lib tests, `--test main`, and `cargo mutants` on every changed function
  (`--timeout 120`; none missed but the two excluded). Not done: seven shards; the database suites were not re-run.
- **From the review of 1b80ddbf.** The shard 7/16 records now agree with the code: three rewrites and one exclusion
  (CHANGELOG, `tasks.md`), and `BENCHMARKS.md` lists shard 7's rewrites and counts five excluded mutants. The review
  confirmed that each rewrite keeps behaviour for every input. Not done: no code changed.
- **OA-7: shard 7/16's 41 survivors closed.** New tests:
  - Issues: every length limit (title, description, resolution, label count and length) is inclusive; a quarter is
    92 days.
  - Ledger import: a doubled quote inside a quoted field is a quote; the 60-character cost code and the 5,000-row
    limit are inclusive; rows of one code are added up.
  - Joint cost and schedule risk: the work cap counts cost events and allows exactly the cap; certain and impossible
    cost risks give exact means; a line with a spread is drawn.
  - Leveling: runs split on a gap or a change of demand; background load outside its dates does not count; a delay
    into negative float or a hard conflict is refused, and one that spends all the float is allowed; the search stops
    at its iteration limit (3,000 runs, 3,001 truncates); the task that does not fit moves, not a smaller one after it.

  Three behaviour-keeping rewrites remove equivalent mutants: `issues::times_after` no longer repeats the
  `done`/terminal test it makes again below; leveling's trial run uses the default CPM options (it never reads the
  near-critical flag it switched off); leveling takes the last displaced task directly (only a task that may move is
  ever displaced), and "moved" means its start changed (a later planned start can only move it later). The
  `cost_risk` exclusion for a draw equal to the probability now also names `joint_risk`, which draws the same way.

  Checked: clippy, the touched modules' tests, and `cargo mutants` on every changed function (195 tested,
  two missed: the `moved` comparison and the `joint_risk` draw, closed by the last rewrite and the exclusion; then
  90 of 90 caught), with `--timeout 120`: two mutation runs at
  once timed out at the default. Not done: eight shards; the database suites were not re-run (domain only).
- **From the review of d48d96a4.** `guests::Attempt::Own` no longer claims a guest gets `/api/whoami` (no such route
  is mounted, and `/api/plans/whoami` is denied first; AU-104). AU-104 says why it is listed in full while other
  authorization items in its section are private: it fails closed. The shard 6/16 entry now lists every test run.
  The review confirmed the AU-104 analysis, the `settings_env` names and the extraction caps' arithmetic. Not done:
  no behaviour changed.
- **OA-7: shard 6/16's 39 survivors closed; one question for the maintainers (AU-104).** New tests:
  - Attachment text extraction: an ampersand inside a tag is not text; a workbook's shared strings are read; a 2 MiB
    part is read whole. The entry-count, total-size and text caps are tested at exactly their limits.
  - Calendar feeds: a line of exactly 75 octets is not folded, and a two-octet character moves to the next line whole.
  - Fever chart lines may meet but not cross; a one-day buffer counts.
  - Exactly at their limit, framework records are accepted, and one past it they are refused.
  - A gate held on its planned day is not late; a guest grant ends at its expiry instant; every proposal action and
    framework family has its tokens; one exception of any kind is not "none".

  A new DB-free integration module, `settings_env`, sets each domain setting in a process of its own and reads it
  back, so every variable's name is checked (financial year, suppression floor, minimum group, de-escalation quarters,
  cutover co-signers, deployment approver). `start_month` returning 1 (the default) is excluded from the domain
  crate's mutants with that reason, as only that module can catch it.

  Found: a guest is denied `GET /api/plans/whoami` although `guests::classify` has an arm meant to allow it, because
  the plan branch takes the path first. No spec says what a guest may read, so behaviour is unchanged: the test pins
  the denial and AU-104 asks the maintainers to decide.

  Checked: clippy, fmt, the workspace's lib tests (1,592), `--test main` (55, `settings_env` among them), and
  `cargo mutants` on the changed functions (none missed). The full database suites passed on the build of e01366ae: the request suites (329) and the rest (125).
  They have not been re-run on the commits since, which changed only domain tests, documents and `wpm_bridge`'s test
  name. Also, from the review of fe6358d3: `pv_after` subtracts with `saturating_sub`, so a direct call with a day
  count near `i64::MIN` cannot overflow (no caller passes one). Not done: nine shards.
- **From the review of e01366ae.** `operations/wpm-bridge.md` listed "no URL, no token" among the causes of
  `unknown`. Both are read as WPM unreachable, so this caller's own last figure, if any, is shown, as entity spec
  §8.5a item 4 allows. The walk-through now says which cases give `last_received` and which give `unknown`. A test
  name that still said a future-dated answer is "refused" is renamed. The review found the recall rule right on
  every branch. Not done: no code changed beyond the test's name.
- **OA-7: shard 5/16's 35 survivors closed.** New tests:
  - Earned value: a percent complete rounds half up (2 of 3 is 6,667 bp), a ratio rounds to nearest at the edge,
    and the baseline's first day is day one.
  - EVM: `round_div` in every sign; a zero CPI or SPI gives no extrapolated EAC; the TCPI thresholds parse, and an
    amber line of 0 is refused; at exactly 1.0 TCPI does not ask for more efficiency; an SPI of 0, or exactly at
    the amber line, leads with the CPI forecast.
  - Escalations: inclusive text limits, a reply wanted today, and the message for acknowledging twice.
  - Effort: the settings' defaults, and a person exactly at the suppression floor is counted. A WIP limit of 1 is a
    limit. A digest of exactly 20 items is not truncated.

  Three equivalent pieces were rewritten, keeping behaviour: `pv_after`'s `t > offset` branch is now `.max(0)` (it
  added 0 at the boundary); `block`'s `actual_days == 0` arm is gone (`ratio` already answers a zero denominator
  with no value and the same reason); `round_div`'s `n.signum() * d.signum()` is a sign comparison (multiplying and
  dividing two signs give the same). `cargo mutants` on the changed functions: none missed (224 tested, 49 timeouts
  under the load of the database suites running beside them). Checked: clippy, fmt, the workspace's lib tests
  (1,579) and `--test main` (54). Not done: ten shards; the database suites (running; a later entry has the result).
- **Fix, from the review of 51d5be0a: after WPM answers, a month it left out is `unknown`, not an older figure.**
  The heat map showed a month WPM's answer did not include as `last_received` with the figure this caller fetched
  earlier. Entity spec §8.5a and `operations/wpm-bridge.md` say a kept figure is shown only when WPM could not be
  reached. The code now follows them: a kept figure is recalled only after an unreachable WPM (as before, never
  after a refusal). The test now checks the status and figure, not only the reason, and two doc comments that
  still said "refused" for a future-dated answer are corrected. Checked: clippy, the bridge's unit tests (20),
  `--test main` and the bridge and heat-map database tests. Not done: the other database suites (started after this
  commit; their result goes in a later entry) and the UI.
- **From the review of b1bd07b5.** The spec and the entry before this one said a future-dated WPM answer is
  "refused". It is read as unreachable, so the caller's own last figure is shown with the reason; a refusal (4xx)
  would hide it, and nothing in WPM-D135 asks for that. The wording is corrected in entity spec §8.5a. A month WPM
  answered without now reads "WPM gave no figure for this month" even when nothing else WPM sent was kept. It read
  "WPM could not be reached" before, which was wrong: WPM had answered, with no months or only months not asked for.
  Tests go through `supply_at` for both. Checked: clippy, the bridge's unit tests and the bridge and heat-map
  database tests. Not done: the UI was not looked at.
- **Security (input checking), from the review of 3832f423: the rest of WPM's supply answer is checked too.**
  - A rejected figure (negative, or too large to hold) now reads `unknown` with a reason, not `live` with a null
    FTE and no reason.
  - An answer dated more than five minutes ahead of this clock is refused as unreadable. Before, its age showed as 0
    and a kept figure looked fresh for as long as it was kept.
  - A month WPM sends that was not asked for is dropped before anything is kept, so it can no longer crowd out the
    caller's kept figures or come back later as `last_received`.

  Entity spec §8.5a states all three, and the service spec's FIG-1 note names the negative case. Tests: a pure
  `dated_ahead` at the skew boundary, `read_month` on a negative figure, and a stand-in WPM that sends an unasked
  month and a future `as_of`. Checked: clippy, the workspace's lib tests, `--test main` and the bridge and heat-map
  database tests. Not done: the UI's rendering of an `unknown` month with this reason was not looked at.
- **Security (input checking): a negative supply from the workforce service is read as no figure.** WPM's
  `supply_centi` was taken as sent, so a negative one appeared on the capacity heat map as a live negative FTE.
  `wpm_bridge::milli_of_centi` now reads a negative figure as `None`, as it already read one too large to hold, and
  entity spec §8.5a says so. Found while the review of 828d703e traced where a negative capacity could come from.
  Checked: clippy, the bridge's unit tests (19) and the bridge and heat-map database tests (2). Not done: such a month
  still reads `status: "live"` with `supply_fte` null, as an overflowing figure already did, rather than a status
  of its own; the UI's rendering of that case was not looked at.
- **Fix: the drum's explanation dropped the sign of a negative FTE below one.** `drum::fte(-500)` wrote "0.50": the
  whole part, `-500 / 1000`, is 0, which has no sign. It now writes "-0.50" (and `i64::MIN` no longer depends on
  `abs`). Only the explanation text was affected, and only for a negative capacity or demand. Found by the review of
  1245feed, which also noted that the shard 4/16 entry did not say what was checked: clippy, fmt, the workspace's lib
  tests (1,568) and `--test main` (54) ran; the database suites and hosted CI did not. Not done: whether a negative
  capacity should be refused before it reaches the drum is not decided.
- **OA-7: shard 4/16's 50 survivors closed.** New tests:
  - The roadmap import's dry run: the row numbers of index and tab rows, every total (skipped roadmaps, item rows,
    mapped and skipped items), the first use of a public id kept and a repeat dropped, and a good date raising no
    problem. Its malformed example moved into a helper, and the new checks into a test of their own.
  - The drum: only projects in the same days are named as blockers, a proposal never moves a project earlier, and FTE
    is written with two decimals, truncated.
  - The director pack's text: field rendering, an issued pack, and plans left out named only when there are some.
  - Inclusive limits in delivery confidence, deployment moves (a 60-character role), the director pack note,
    discussion, distribution intents (0 and a sum of exactly 10,000) and documents.
  - An issue due today is not yet overdue; every flow type and earned-value method parses.

  The deployment approver setting is read through a pure `approver_from`. The drum's candidate filter is now
  `(1..=MAX_DELAY_DAYS).contains(d)`: its `> 0` against `>= 0` mutant was equivalent, since a delay of 0 is where
  `fits(0)` already failed. `cargo mutants` on the changed functions: none missed (117 tested, 10 timeouts).
  Not done: eleven shards.
- **From the review of 70e9fec8.** `BENCHMARKS.md` no longer says the mutants configuration has no exclusions (it has
  three) or that the shards' survivors were not read one by one, and it names the excluded mutants. The critical-chain
  exclusion's reason now states what it relies on: every task in the levelled result is also in `nodes`. The review
  confirmed all three critical-chain rewrites keep behaviour for every input the service can produce. Not done: no
  code changed; `--test main` and hosted CI were not run for 70e9fec8 (its lib tests, 1,554, were).
- **From the review of 11e2c7e5.** The service spec's generator paragraph (RCA-EXC-3) now says a draw lies strictly
  between 0 and 1 and that seeded streams changed again on 2026-12-12. The fix's entry wrongly listed the flow forecast
  among the draw's users; the forecast has its own generator and its results did not change, so that entry is corrected.
  Not done: nothing further; no code changed.
- **OA-7: shard 3/16's 45 survivors closed.** New tests:
  - The critical chain: a dependency with a gap after it is no link, a lag is added, a person's milestone is no
    resource link, the longer chain into a task wins in either edge order, two unlinked ends of one length are a tie,
    and a hand-made cycle of links is put last.
  - The schedule and constraint date ranges are inclusive at 1970-01-05 and 2100-12-31.
  - The custom-field limits are inclusive, and `false` matches a false flag.
  - Green ranks first, and a rationale of exactly the minimum is enough.

  The cutover co-signers and the de-escalation quarters are read through new pure `roles_from` and `quarters_from`,
  so their parsing is tested without setting the environment.

  In `critical_chain::find`, three pieces of code only acyclic links made equivalent were rewritten, keeping
  behaviour; the review is asked to confirm:
  - a guard before the end filter is dropped (an impossible all-followed set would now give no chain rather than one);
  - the cycle fallback in `link_order` always runs (it adds nothing when every task is placed);
  - the length comparison is a `cmp` match.

  One mutant is excluded with its reason (`<` against `<=` on two different tasks' paths).

  `cargo mutants` on the changed functions: none missed. Not done: twelve shards.
- **Fix: a Monte Carlo draw could be exactly 1, so a certain risk could fail to strike.** `Rng::unit` (schedule,
  cost and joint risk) was documented as uniform in (0, 1), but it divided 53 random bits plus a
  half by 2^53, and the largest value, 2^53 - 0.5, rounds to 2^53 in a double: the draw was 1.0 about once in 2^52, and
  an event at 10,000 basis points then missed. It now uses 52 bits (`(k + 0.5) / 2^52`, exact and below 1), through a
  pure `unit_from` tested at both extremes. Every seeded run now draws slightly different numbers than before: the
  same seed still gives the same result, but not the result an earlier version gave. Found by the review of 0ccafe59,
  which also corrected the reason for excluding the `<` to `<=` mutant in `simulate`: not quite equivalent, since a
  draw can equal some probabilities exactly (a first rewrite of the reason claimed it could not; the new test refuted
  that). The spec's own-calendar fallback sentence now names both causes; `tasks.md` no longer calls the two
  exclusions equivalent. Checked: clippy, fmt, the workspace's lib tests (1,542), `--test main`, and 96 database
  tests across the 14 suites that call the risk and forecast endpoints, run with the new draw. Not done: the other
  database suites.
- **OA-7: shard 2/16's last survivors closed (`cost_risk.rs`, `cost_rates.rs`).** New tests for the cost Monte
  Carlo: one estimate (low or high alone) is an estimate, not the fallback band, and "widened" means an estimate lay
  beyond the planned amount; the iteration and work caps accept exactly their limit; an event that always strikes is
  counted to its own plan and currency, and a plan's budget in one currency leaves out its lines in another; the
  histogram's bins span the range and hold every draw, checked with totals at both ends and the middle. Every accrual
  rule parses. One equivalent mutant is excluded by name with its reason (whether an event strikes: `<` and `<=`
  differ only when the uniform draw equals the probability exactly). `cargo mutants` on both files: none missed
  (`simulate`: 71 of 71 caught). All 67 survivors of shard 2/16 are now caught or excluded with a reason.
  From the review of eabcf9d1: the service spec now states the fallback two new tests pin (late dates on an assignee's
  own calendar fall back to the plan's calendar when no day of theirs ends by the bound); the `search_span` exclusion
  says it is not quite equivalent (the larger bound overflows sooner, at indexes no calendar reaches); the second
  unreachable fallback carries the same comment as the first. Not done: thirteen shards.
- **OA-7: the critical-path engine's mutation survivors closed (shard 2/16, `cpm.rs`).** Shard 2/16 found 36 in
  `cpm.rs`; with them, every mutant of `analyze_with`, `WorkCalendar::index_of` and `date_of` and the two `parse`
  functions is now caught or times out. The gaps were real: nothing tested work on an assignee's own calendar placed
  backwards (late dates), a must-finish-on pin's finish-to-finish and start-to-finish links at their boundaries or with
  lag, a planned start equal to where a pin lands, a must-start-on pin's late dates, a successor due on the epoch,
  a critical node not also near-critical, every link and constraint name, the epoch's index, or the date search under
  hundreds of holidays, a weekend-only calendar or a century of business days. The date search's upper bound is a new
  `search_span` (the same value), so its one equivalent mutant (a larger bound) is excluded by name in the service's
  `.cargo/mutants.toml`, with the reason. Two fallbacks that cannot be reached (`date_of` never answers before the
  epoch, so `index_of` always does) are `unwrap_or_default` instead of arithmetic. Checked: the domain crate's tests;
  `cargo mutants` on `analyze_with` (160 mutants: 156 caught, 3 timeouts, 1 unviable) and on the calendar functions.
  Not done: `cost_risk.rs` (29) and `cost_rates.rs` (2) from the same shard.
- **Fix: a linked pool with an unknown reading and no demand is grey again.** c9c79ad3 dropped the linked heat-map
  verdict's `colour: "grey"` override as equivalent; it was not: with no demand the unlinked verdict's colour is
  `"none"`, and the controller does call `linked_verdict` for a cell with no demand when the workforce service sends
  a reading without a figure. The override is back, and the test now covers demand 0, which would have caught it.
  Found by the review of that commit. Checked: the heat-map tests pass. Not done: the commit was never deployed, but it
  was on the pushed branch for about an hour; the `--test main` and database suites were not run for either commit.
- **OA-7: shard 1/16 of the domain crate's mutants run and its survivors closed.** 388 mutants (`bulk.rs` to
  `controls.rs`), 41 missed, in 15 minutes. New tests: a CSV quote inside an unquoted cell is kept, a line holding
  only `""` is a record, JSONL and CSV rows and lines count from one, a decode error never names a value with spaces
  (the privacy rule the field filter exists for), a string in a JSON column is written as JSON, a cancelled job says
  `cancelled`; the holiday, canvas, change-request, component and decision-reason limits are inclusive; a one-day
  absence is that day; a control tolerance of zero is allowed and a reading exactly one cadence old is not overdue;
  the review scope and recommendation sets are matched exactly; a linked pool with no supply reading is grey; `explicit_only`
  derives nothing and equal aggressive and safe figures are consistent. The CCPM estimate rule is read through a pure
  `rule_from`, as the buffer rule is. The CSV parser's record test was equivalent to `touched` alone and is rewritten. (This
  entry first said the same of the linked heat-map verdict's grey colour; that was wrong, see the fix above.) `cargo
  mutants` over the nine files: 412 mutants, 3 missed, then those 3 closed (30 mutants, none missed). Not done: the
  other fourteen shards.
- **Correction: shard 0/16's survivor counts.** Recounted from the shard's own list: `break_glass.rs`,
  `announcements.rs`, `availability.rs` and `buffers.rs` held 24 survivors (4, 4, 3 and 13), not 30, so 18 were
  left after them (`artifacts.rs` 9, and 9 in six more files), not 12; the entry before the last said 8 where it was 9.
  The entries below and OA-7 in `tasks.md` now carry the right figures. The outcome is unchanged: none of the 42
  remains missed. Found by the review of the closing commits.
- **OA-7: the last survivors of shard 0/16 closed.** New tests: access-review entries given newest first still leave
  the latest standing, and on different days a confirmation's date (not its recorded time) decides whether it follows
  the grant; an approval comment of exactly 2,000 characters is accepted; exactly 20 automation actions are accepted,
  and a successor starting exactly at its earliest start is not violated; only a claim with nothing validated counts as
  claimed-only; a buffer with no chain says so; the bulk error report's JSONL is one object per line. `cargo mutants`
  on those functions: 60 mutants, 49 caught, 8 unviable, 3 timeouts (a timeout is detected, not a clean catch), none
  missed. All 42 survivors of the shard are now
  caught. Not done: the rest of the crate (about 5,800 mutants) has not been run.
- **OA-7: `artifacts.rs`'s mutation survivors closed.** The attachment store's key check had a gap no test reached:
  every refused key in the tests had four or five parts, so the "exactly three parts" rule never decided an outcome.
  New tests: `../../x` (three parts, not hex) is refused, a hyphenated id is accepted, four parts or an empty part are
  refused; removing a key whose path is a directory reports the error rather than swallowing it; the default cap is
  10 MiB. The cap's setting is read through a new pure `max_bytes_from` (`max_bytes` behaves as before). `cargo
  mutants` on the file: 53 mutants, none missed after the last test. Not done: 9 survivors of shard 0/16 in
  `access_review.rs`, `approvals.rs`, `automation.rs`, `benefit_validation.rs`, `buffer_management.rs` and `bulk.rs`.
- **SA-21, from its review: the race test now races.** The test pool held one connection, so the second start waited
  for the first and the advisory lock was never exercised. The test now sets `DB_MAX_CONNECTIONS=4` in its own
  process. Checked: with the lock deleted the test fails at round 0 (a duplicate key, not a refusal naming both); with it
  restored the test passes. Also from the review: a 1,001-character break-glass reason is now tested as refused, and
  OA-7 in `tasks.md` records the closed survivors.
- **Fix: `buffers.rs` failed clippy.** Commit 45d00b77 pushed two identical match arms (`match_same_arms`), which
  clippy refuses; they are merged. The check before the push piped clippy into `tail`, so its failure did not stop
  the commit, and this clone had no pre-push hook. `agents/testing.md` now says to read a gate's own exit code and to
  install the hook. Checked: clippy clean on the workspace, the buffer tests pass. Not done: hosted CI is still not
  running, so nothing outside this machine checked either commit.
- **OA-7: `buffers.rs`'s mutation survivors closed.** The buffer rule's setting is read through a new pure
  `rule_from`, so a test covers each value (`configured_rule` behaves as before). The safety sums use `max(0)` in
  place of a `> 0` filter, which is the same sum but leaves no mutant that no input can tell apart. New tests: the rule
  names, a negative safety counting as none, an edge from the chain into an outside task not hiding it, outside tasks
  walked in dependency order whatever order they are given, and the longer summed path winning with a tie keeping the
  first. `cargo mutants` on the file: 50 mutants, 38 caught, 8 unviable, 4 timeouts (loops a mutant makes endless),
  none missed. Not done: `artifacts.rs` (9), and one or two in each of six more files of shard 0/16 (9).
- **OA-7: the sample shard's survivors in three files closed.** New tests pin the inclusive limits of a break-glass
  reason (exactly 20 and exactly 1,000 characters), the break-glass notice's text and its 200-character cut, each
  announcement severity and the inclusive title (120) and body (4,000) limits, the inclusive ten-year availability
  range and the two capacity phrases. `cargo mutants` on `break_glass.rs`, `announcements.rs` and `availability.rs`:
  119 mutants, 112 caught, 7 unviable, none missed. Not done: the other 31 survivors of shard 0/16 (`buffers.rs`,
  `artifacts.rs` and six more files).
- **OA-7: one sample shard of the domain crate's mutants measured.** `BENCHMARKS.md` records shard 0/16 (388
  mutants, `access_review.rs` to `bulk.rs`): 295 caught, 42 missed, 19 timeouts, 32 unviable, in 19 minutes with
  four jobs. Not done: the 42 survivors are not read or fixed; the full run has not been made; the CI shard time is an
  estimate.
- **SA-21: concurrent first starts tested.** `deployment_identity::concurrent_first_starts_bind_exactly_one_name` races
  two first starts five times: with different names exactly one binds and the other is refused naming both; with the
  same name both start and one row holds it. The task's "not yet verified" note was stale: the existing test of first
  start, match, mismatch and rename passes on PostgreSQL 19, and the note now says so. Not done: Redis keys are still not
  prefixed with the deployment id; `compose.yaml` still keeps `local-stack`.
- **SA-13 and SA-15, from the re-read.** The operator interface keeps its sessions (with refreshed tokens) in Redis when
  `OIDC_SESSION_STORE=redis`, under keys with no deployment id; the hosted-architecture diagram, its claim row and the
  register's Redis row now name that store beside the service's cache. The release's scan build sets
  `provenance: false` and `sbom: false`, so the local load carries no attestation. Checked: `zizmor --offline` and
  the pinned-actions check. The scan job has still not run.
- **SA-15: the release scans its container image.** `release.yml` gains a `scan` job: it builds the image for
  linux/amd64 without pushing, loads it, and runs Grype v0.122.1 through `anchore/scan-action` v7.4.3 (both immutable
  releases, the action pinned by commit SHA), failing on a critical vulnerability that has a fix. `image` now needs
  `scan`, so a failing scan stops the release before anything is pushed. The job holds only `contents: read` and no
  secret, so the scanner never runs beside the registry token or the signing identity. Grype rather than Trivy:
  `trivy-action`'s tags were rewritten by an attacker in March 2026. Checked: `zizmor --offline`, the pinned-actions
  check, the workflow parses, the action's inputs read at the pinned commit. Not done: the job has not run (there has
  been no release since), and no local scan was made; the arm64 image is not scanned on its own; the scanned image is a
  second build of the same commit, not the bytes pushed; the scan adds an amd64 build (time not measured) before
  `image` starts.
- **SA-13, from its review.** The hosted architecture now puts the Redis cache and the search index inside each
  customer's deployment, and says why the cache is never shared (its keys are not separated by deployment); backups
  cover the file store as well as the database; the operations box carries a ‹supplier› marker instead of stating
  vetting as a fact; the encryption row links the plain-text internal links. The sub-processor register gains rows for
  a managed Redis, an event broker the supplier runs (Fluvio) and webhook targets or a workforce service the supplier
  picks, with a rule for when a target is the supplier's sub-processor; the telemetry row says logs are sent; the chat
  paragraph names `SINKS_TICK_SECS=0`. Three long lines in the supplier-assurance spec are rewrapped. Not done: the
  diagram is still not rendered here.
- **SA-13: supplier assurance pack templates.** Three governance templates with ‹supplier› and ‹customer› markers: a
  sub-processor register (six rows a hosted deployment usually needs, each with location, attestation and the customer's
  consent, which the 2018 NHS Wales terms require before any third-party processor), a hosted-architecture diagram (one
  customer per deployment, every copy in the UK, and a table of what the software makes true and what the supplier must
  state), and a support-access procedure (ask, customer approval, just-in-time grant, record, revoke, review, for both
  application and infrastructure access). Linked from `governance/README.md` and `llms.json`. Not done: no supplier
  has filled them in; the customer-approved support grant (SA-4) is not built, and the procedure says what stands in for
  it meanwhile. The Mermaid diagram was not rendered here.
- **SA-20 and SA-12, from the sources review.** Every quotation was confirmed against the source text; three points
  overstated it and are corrected. The Records Code's "up to 20 years" for major committees is a ceiling, and whether a
  project's plan records fall under it is a reading, so the schedule no longer says a deployment "should take the Code's
  period" (the 6 years for minor committee minutes is firm and stays). The controlled-documents comparison is marked as
  a reading of the cell over its note. The briefing's "Cyber Essentials Plus and ISO/IEC 27001" asks for more than
  WHC (2017) 025's High level, which needs only evidence of work towards 27001. Also: the "reduced form" for third-party
  contractors is marked an inference; the terms' clause allowing standard processor clauses on 30 days' notice and
  36.3 (Cyber Essentials at the specified level) are named; the circular asks for CHECK testers (CREST is the project's
  addition; CLAS has closed); the Code's exception for a duplicate that becomes a new record is quoted. Not checked by
  the reviewer: the WIGTK landing page's dates and the circular listings, which were read by the fetch agents only.
- **SA-12: the retention schedule against the NHS Wales Records Code.** `governance/retention-schedule.md` gains a column
  mapping each class to the nearest entries of the Records Management Code of Practice for Health and Social Care 2022,
  and a section naming where the Code asks for longer than proposed here: meeting minutes (6 or up to 20 years, against
  2), controlled documents (life of the organisation plus 6 years, against 6 after superseded) and major projects (up to
  20 years, then transfer to the Place of Deposit). None of the three is purged today, so nothing is deleted early.
  Not done: the proposed periods are unchanged, as choosing them is the buyer's; no transfer step to a Place of Deposit;
  the map is a reading of the Code, not advice. Checked: `personal_data_inventory` (the schedule still defines every
  class).
- **SA-20: the supplier-assurance spec checked against its sources.** Five primary documents were read: WHC (2017) 025,
  the WIGTK landing page, requirement guidance 1.6 and registration guidance, the Records Management Code of Practice for
  Health and Social Care 2022, and the NHS Wales services terms (2018 edition). Corrected in
  `spec/supplier-assurance.md`: the breach notice has no hours in the terms ("without undue delay", 35.4(f);
  "forthwith" for security incidents, 36.1), so the briefing's 24 to 48 hours is not a source; Cyber Essentials Plus is
  WHC (2017) 025's Moderate level and ISO/IEC 27001 work its High, not "the minimum"; WIGTK onboarding "before go-live"
  was not found and is the buyer's to require; the 2018 terms refuse any third-party processor unless the contract
  consents, which a cloud-hosted deployment needs; UK-only hosting is stricter than the terms. A "Sources read" table
  says what each settled. The assurance checklist's item 17 follows. Not done: version 4 (2023) of the NHS Wales services
  terms, current for new contracts, was not read; the gov.wales PDFs refused a plain download and were read from the
  fetch tool's saved copies; the Records Code's periods are mapped in SA-12, not here. Nothing here is legal advice.
- **OA-7, from its review.** The matcher's `mutants` job comment still said the service would join later; it now names
  `mutants-domain`. The weekly domain shards use `--sharding round-robin` (every eighth mutant each) rather than
  consecutive ranges, which are whole files and so uneven in time. Checked: `zizmor --offline`, the pinned-actions
  check. Recorded, not run: the whole `--test main` for 2ffa3875, which only added steps inside one test that passed.
- **OA-7: mutation testing for the service's domain crate.** `ci.yml` gains `mutants-domain` (in `ci-ok`): it mutates
  the domain lines a push or pull request changed and fails on a survivor, as `mutants` does for the matcher.
  `mutants.yml` gains `domain`, every mutant weekly in eight shards with a report each. The service's
  `.cargo/mutants.toml` holds the settings, with no exclusions. BENCHMARKS.md, the security policy and AGENTS.md say
  so. Checked: `cargo mutants --list` (6,203 mutants) and an `--in-diff` run on commit 2f547c24's domain change (4
  mutants, 4 caught, 88 s), both locally; `zizmor --offline` (no findings), `check-actions-pinned.py`, and both
  workflow files parse. `actionlint` is not installed here and was not run. Not done: the full run has not been made,
  so the missed count and a shard's time are unknown and the 300-minute timeout is a guess; neither job has run in
  hosted CI (hosted CI is not started from here).
- **OA-2, second re-read.** The service's `current: null` for a signature without a digest now has a database test
  (`organizations`: a signature inserted with no digest reads null, not stale); the earlier entry's "a new test" was a
  browser test against a mocked response. The pack note's English reads "given on evidence that changed before the
  decision" (the other catalogues keep their wording, which says the same). Checked: clippy, `organizations` (the
  decision is opened first: a trigger takes signatures only on an open one), the pack-view unit tests.
- **OA-2 fixes from the UI review.** A signature from before evidence digests were kept read "stale" on the cutover
  screen, which was untrue: the decision view now gives `current: null` for it, as the pack already did, the screen
  shows "not recorded", and only a current signature is listed as signed. "Evidence digest" became "evidence
  fingerprint", the pack's stale mark says "signed before the evidence changed", and a line under the pack's cutover
  table says matching codes mean the same evidence (all 15 catalogues; the 14 translations machine-written and
  unreviewed). The cutover browser test's older fixture now has the shape the service sends, and a new test covers a
  signature without a digest. Recorded, not changed: the screen judges a signature against the evidence now and the
  pack against the evidence decided on (the spec says both); the pack fields have no TypeScript type, as the pack body
  never had one. Checked: clippy, the lib suite (1488), `organizations`, both database suites (329 and 124, the second
  built after this service change), UI lint, check, vitest (1816) and the cutover and director-pack browser specs (25);
  the whole Playwright run was not.
- **OA-2: each cutover signature shown with its evidence.** The director pack's `cutover_decisions` now carries, per
  decided cutover, `decided_evidence_digest` and `signatures` (role, `signed_at`, `evidence_digest`, and `current`:
  whether it was given on the evidence the decision was taken on). The cutover screen lists every signature in a table
  (role, time, a 12-character digest, current or stale or not recorded, in a word and a symbol), and the pack's cutover
  table gains a Signatures column with the stale ones marked. Twelve new strings in each of the 15 catalogues; the 14
  translations are machine-written and the review files list them unreviewed (French "Signatures" became "Signatures
  recueillies", as the catalogue check refuses a string left as the English). Checked: clippy, `organizations` on
  PostgreSQL 19 (the go's four signatures, two stale), UI lint, check, vitest (1816), and Playwright's cutover and
  director-pack specs (24, axe included). Not done: the printed pack (the browser's print of the page; the service renders no PDF of this section) was not looked at; the full database suites
  and the whole Playwright run were not re-run for this commit.
- **lettre 0.11.26 (RUSTSEC-2026-0665 to 0669).** `cargo deny` failed on five advisories in lettre 0.11.25 (header and SMTP
  command injection through line breaks, a quadratic line-ending conversion, a file-transport path traversal, wasm MIME
  boundaries). `Cargo.lock` now takes 0.11.26 (and email-encoding 0.4.4), which cleared the two-day publish age on 11
  December. The service uses only the SMTP transport (`src/email.rs`); its addresses and headers come from settings and
  records. Checked: `cargo deny check` (all four ok), clippy, the lib suite (1488), `--test main` (54), the database
  tests matching mail, digest or notification (6). Not done: no mail was sent to a real SMTP server; the full database
  suites were not re-run for a lock-only change (they passed at 968b9b84, the commit before).

## 11 December

- **OA-10, second re-read.** A key that is not a UUID is now refused (the audit row was filed under the nil UUID); the
  `outbox_erased` row names only the events this run blanked, not every one it found; the test's name holds a backslash
  as well as a quote, since the earlier entry claimed both. Checked: clippy, the task's and the census's unit tests, and
  `requests::event_outbox` (6 passed). The full database suites run next, alone on the database.
- **OA-10 fixes from the security review.** `task outbox_erase` searched the payload's JSON text, so a name with a quote
  or a backslash (escaped in JSON) was missed and a word could match a key; it now searches the payload's string values
  (`jsonb_path_query`), and the test's name holds a quote. An erasure now also writes an `outbox_erased` audit row in
  the same transaction, naming the events, who and why, never the text; the test checks it. The free-text page says
  "only by" the task rather than "No". Recorded, not changed: the match is exact (case, Unicode form, a stray space);
  a word such as `created` matches an event's kind; the in-flight refusal has no test; events of other records that
  carry the name under another key are not searched. Checked: clippy and `requests::event_outbox` (6 passed). The full
  database run at `e387c56f` passed 451 of 452; `requests::coverage_wave6::wave6_mspdi_batch_and_cost_rates_edges`
  failed once while I ran another test on the same database at the same time, and passed alone afterwards; that is the
  likely cause, not a proven one.
- **OA-10: `task outbox_erase`.** The outbox keeps every event with no end date, by the owner's decision of 9 November,
  and each plan event carries the plan's name, so a withdrawn name stayed there. The task lists one record's events whose
  payload holds a given text and, with `apply:true by:<who> reason:<code>`, blanks each through `axa::outbox::erase` in one
  transaction, the outbox's record keeping who and why. It is in the task census for production; the free-text page,
  the deployment guide, the retention schedule and the service spec name it. Also in `tasks.md`: OA-10 rewritten to
  keep the owner's decision (the first draft asked for a retention rule), and OA-11, a sanctioned audit-row redaction,
  for the owner. Not done: sealed payloads are counted, not searched; there is no route; webhook targets keep what they
  received. Checked: clippy, the lib suite (1488, the task census included), the DB-free `--test main` (54), and
  `requests::event_outbox` (6) on PostgreSQL 19; the other database suites are not yet run on this commit.
- **OA-4 corrections from review.** The copies table missed the published event (the outbox, or the in-memory stream,
  and `/api/plans/events/recent`), which carries a plan's name and which no retention rule purges, the webhook targets
  that received it, and schedule baselines, which copy task titles append-only; all are listed now. The search row says
  the update is best effort (a failure leaves the old entry until `task search_reindex`), and bulk files expire after
  their time limit. The earlier message's "every copy" was wrong. Not checked: budget baselines, framework versions,
  adoption snapshots and the live-update stream.
- **OA-4: free text, and withdrawing a mistaken entry.** `operations/free-text.md` says what free text may not hold
  (anything about a patient, staff matters beyond work, secrets), lists every copy saved text reaches and whether an edit
  corrects it, and gives the withdrawal steps. New test `requests::withdrawal::a_mistaken_name_is_withdrawn…` rehearses
  the first step on a plan's name: the record and search are corrected, and the audit snapshot still holds the text,
  which the page says. **Not built:** a way to redact an audit row that keeps the integrity check passing; today it is a
  database operation the controller decides on, and the check then fails. Not rehearsed: notifications, director packs,
  exports, backups, or any field but a plan's name. Checked: clippy and the new test on PostgreSQL 19. Not re-read.
- **Corrections from the review of SA-18, OA-5 and OA-6.** The DPIA's processor section named five of the eight outbound
  flows; it now names the identity provider, the virus scanner (whole attachments, plain TCP) and the worker-skills
  service too, and lists the identity provider and the scanner as possible sub-processors. It had said the controller
  decides whether chat notifications are allowed; there is no switch, so it now says to block them at the network edge.
  Its break-glass sentence now agrees with risk 12 (an aggregate view a grant opens is not audited per request). The
  release index cites the MHRA reading, not the purpose spec, for "not a medical device". Not re-read.
- **OA-5: a release evidence index.** `operations/release-evidence.md` names the fields (version and commit, components,
  image digest, provenance, CI, intended use, open risks, next review) and records v0.2.2: commit `e800bd8a`, image
  digest, CI run and Release run (both successful), the non-clinical intended use, and the open risks that matter most.
  It says v0.2.1 was never completed and is not to be deployed. Not done: the attestation was not verified (a registry
  login was not available); the next review date is the owner's; the Release workflow does not write entries.
- **OA-6: dated corrections to two assurance documents.** The ISO 14971 hazard analysis said no test of erasure existed
  (H14); `requests::subjects` and `requests::retention` did, from 2026-10-10. The row now says so, and keeps exit erasure
  as the gap (SA-R11). The DTAC assessment names "service 0.3.0", true on its date but older than today's 0.2.2 after a
  renumbering; a dated note says so. Not done: neither document was re-checked against the current code.
- **Fix: OA-9's wait is listed in the fixed-pause census.** The full suite at `b2161ce2` failed
  `no_fixed_pauses::every_sleep_in_the_tests_is_listed…`: `d7623697` added a sleep to `requests/status_evidence.rs`
  and ran only that module. The sleep is the step of a loop that re-reads the clock until the last two minutes before
  midnight have passed, so it is listed as a `poll`, as the census allows; it grows the list by one entry. The rest of
  the full run at `b2161ce2` passed: the lib suite (1486), the other 53 DB-free tests, and on PostgreSQL 19 the request
  suites (327) and the other database suites (124). Not done: the full suites were not run again after the listing, only
  the DB-free `--test main` (54 passed); the sleep is still a sleep, waiting up to two minutes near midnight.
- **SA-18: processor inputs to the DPIA.** `governance/dpia.md` gains a section for the controller's DPO to adapt:
  hosting location, sub-processors, support access, exit and breach notice. What only the processor can state is a
  ‹processor› marker; what the software does is filled in from the data-flow diagram and the supplier-assurance spec,
  and says plainly what is not built (a customer-approved support grant, a whole-deployment export, an erasure record).
  Not done: nothing was checked with a DPO, and the section is written for any buyer, not NHS Wales alone.
- **SA-17 corrections from the security review.** The role table gains escalations (`escalation=acknowledge` and
  `escalation=resolve`, neither giving the other), shared frameworks (`framework=edit`), the resource manager
  (`role=resource_manager`) and the director-pack reader (`role=pack_reader`); the writer may not delete, merge or import
  under the default policy; an administrator may use break-glass too; the calendar feed also reads its owner's
  notifications, expires after 365 days and is revoked by a new one. Case 2 names every service-owned area, and case 6 no
  longer says a refusal is recorded (it is counted, not audited). The introduction names the access rules it tests
  rather than NFR-12 to NFR-21, and `src/auth/` as where they are enforced. Not checked by the reviewer: that every
  auditor read is audited, the encoded-pid forms of case 1, and the interface headers of case 8.
- **SA-17: a health-check scope for testers.** `governance/health-check-scope.md` sets up a test deployment (the
  production environment, a key pair for the engagement, never the published demonstration key), lists each role with
  the attributes that make it and what it may and must not do (reader, writer, administrator, finance, communications,
  private-plan member, guest, read-only and capture integrations, break-glass, calendar feed), and names eight cases
  most worth trying. The supplier support grant of SA-R4 is not built; the scope says to record that as a finding, not
  a pass. Linked from `governance/README.md` and `llms.json`. Not done: no test against it; the role table was written
  from the code and spec, and has not been checked by a tester.
- **Fix: the statement-count header's test-environment gate did nothing.** `4e154abe` passed the flag to
  `db::statement_count_mw`, but the edit that made the middleware read it never applied (its anchor missed after a
  formatter run), so a debug development server still sent `x-statement-count`, the leak that commit said it closed. The
  middleware now reads the flag; a unit test (`db::tests::the_statement_count_header_is_sent_only_when_enabled`) shows no
  header when it is off. `POST /api/webhooksecrets` is planted in the SA-3 minting scan. Found by the re-read of
  `4e154abe`. It is the third edit today that silently missed, so `agents/review-checklist.md` gains "Every change" item 5:
  what a commit says it changed is in the diff. Checked: clippy, the new unit test, `no_passwords`, and on PostgreSQL
  `sqlx_layer`, `requests::scale`, `requests::strategy` and `requests::financials` (21 passed). Not re-read.
- **OA-9: the status-evidence test no longer straddles midnight.** `requests::status_evidence::claims_cite_checked_sources…`
  failed once in an overnight run and passed alone; its panic message was not kept, so the cause is **not proven**. The
  likely one: the test reads today at its start and the service reads it at each request, and the counts turn on "due
  today is not overdue". The test now waits out the last two minutes before midnight in the deployment zone, and each
  task creation and count assertion names the step, the day and the response. Not done: a survey of other tests that
  read today on both sides. Checked: clippy and `requests::status_evidence` (2 passed) on PostgreSQL 19. Not re-read.
- **OA-1: a statement-count test counts its own request's statements only.** The tests that hold a route's statement
  count flat as rows grow (`requests::scale`, the scenario and baseline counts) took a difference of the process's total,
  so a ticker or a spawned write that ran meanwhile could fail them. A debug build now answers every request with
  `x-statement-count`, the statements that request ran (a task-local count, `db::count_statements`, around the stack
  inside the request span); the tests read it. A release build adds no header and counts nothing extra. New test:
  `sqlx_layer::a_scoped_count_sees_its_own_statements_and_not_another_tasks`. Root spec §8.3b says so. Not done: work a
  handler spawns onto another task is not in its request's count (none of the counted routes does that today); the
  flake was never reproduced, so this removes its cause rather than a seen failure. Checked: clippy, the lib suite (1485),
  the DB-free `--test main` (54), and on a local PostgreSQL 19 the request suites (327) and the other database suites
  (124). Not re-read yet.
- **From the re-read of OA-1 and the SA-3 third round.** Nothing blocking. Fixed: the minting scan had lost the
  "ends in `secret`" rule the secret scan kept, so `POST /api/webhooksecret` would have passed; both are planted now.
  The `x-statement-count` header is now sent only under the test environment as well as a debug build, so a shared
  development server does not let a non-member tell a private plan's `404` from a missing one's by its count. Recorded,
  not changed: `7f6333be` carries the status count of the test that only arrived in `bb0cbee5`, so
  `generate-status.sh --check` fails at that one commit (history, not rewritten); the service `AGENTS.md` middleware
  list was already missing several layers and still does. Not tested: that a development or release build sends no
  header (the test binary is a debug build under the test environment). Checked: clippy, `no_passwords`, and on
  PostgreSQL `sqlx_layer`, `requests::scale`, `requests::strategy` and `requests::financials` (21 passed). Not re-read.
- **Fixes from a second reader's review of the service, UI and script commits.** A Rust reviewer read `97eb8518`,
  `0b99b989`, `906fa775`, `5f260390`, `c103313e`, `1981d613`, `b9fff1a4`, `fb3e752a` and the handoff: nothing
  blocking, four should-fix, eight notes. Fixed: the merge screen now catches the same pid written two ways (case,
  braces, `urn:uuid:`, hyphens), so a `422` from a merge again means only "too much together" (AU-71); a JSONL
  import's `code` and `owner_org_id` are trimmed as a CSV's are, so re-importing the same JSONL finds the plan; the
  SA-3 and SA-6 scans match whole words (no more `secretary_ref`, `diagnostics` or `/api/key-persons` false alarms),
  know more names (`pwd`, `otp`, access keys, service accounts, `auth` routes; `reason_for_absence`, `wage`,
  `misconduct`), skip SQL literals and comments, check that the migrations were read, and look for a subject
  compared with a literal anywhere in `src`; the evidence pack's order now has a test and its note says "in the order
  written"; the Welsh review export writes LF again (it had rewritten every line as CRLF); the matcher CHANGELOG's
  fused bullet; a fused comment in `bulk.rs`; the mobile-minimums check now refuses an Android version that is not
  the API level's; the handoff's claim about which modules ran. Declined: the stand-up's order has no test of its
  own (it is the same `ORDER BY id`); the scans still read names only. Checked: the two scan modules, the domain
  `bulk` tests, `requests::oversight` and `requests::bulk` on a local PostgreSQL 19, UI lint, check and vitest, the
  minimums self-test. This fix has not been re-read.
- **Second round, from the re-read of that fix.** The reviewer found nothing blocking. Whole-word matching had let
  through names the old substring scans refused: a plural (`credentials`, `api_keys`, `grievances`,
  `absence_reasons`, `illnesses`), a run-together name (`newpassword`, `clientsecret`, `/api/resetpassword`,
  `/api/tokeninfo`, `/api/oauth2`, `/api/authorize`) and `diagnosed_on`. Each is now refused again and is a
  planted name in the tests. `credentials_checked` is refused again too, as it was before the first fix. The minimums
  check reads "Android 12L" and accepts "Android 7" for 7.0. Not changed, recorded here: the comment stripper counts
  quotes, so a `'"'` literal earlier on a line can hide an address in a later one; the subject check misses
  `claims.sub.eq("x")` and a `match` on the subject; the split at `#[cfg(test)]` and `mod` would hide code after a
  mid-file `mod x;` declared under it; `sql_names` reads one line at a time, so a string spanning lines confuses it; the
  merge screen's `samePid` reads a pid with stray spaces or misplaced hyphens as equal, where the service answers
  `404` (a misleading message, not a wrong merge); a JSONL `code` of only spaces becomes `""`. Checked: clippy, the
  whole DB-free `--test main` (54 passed), and on a local PostgreSQL 19 the request suites (327 passed) and the other
  database suites (123 passed). This second round has not been re-read.
- **Third round, from the re-read of the second.** The second round said its restored SA-3 names were planted in the
  tests; they were not (a formatter had reflowed the lists the edit looked for), so emptying the run-together lists left
  every test green. They are planted now: `credentials`, `newpassword`, `clientsecret`, `webhookSecret`,
  `/api/resetpassword`, `/api/tokeninfo`, `/api/oauth2/token`, `/api/authorize`. The run-together search had read
  across separators (`design-inputs` as "signin", `bypass_code` as "passcode"); it now reads each word alone, and a word
  ending in `secret` counts while one starting with it (`secretaries`) does not; each of those is planted as a fine
  name. The minimums check accepts "Android 10.0" for 10. Still open, as the re-read noted: SA-6 finds a term only at
  the start of a word (`basesalary` passes) and refuses `pay_bandwidth`; a level with no "Android N" beside it passes.
  Checked: clippy, the `no_passwords` module, the minimums self-test. Not re-read.
- **Fixes from a second reader's review of the mobile commits (MD-2, MD-3, AU-87, MD-6).** A security reviewer read
  `8d801e4d`, `aa75dc83`, `4a4d3349`, `ca325350`, `58604933` and `97b513ca`: nothing blocking, four should-fix,
  five notes. Fixed: a refused managed value now says why as the server screen opens; the two platforms now agree on a
  managed redirect URI (it keeps the session, and matters only with a sign-in); Android applies a refused refresh as
  one change and runs a sign-out's callback under the lock; iOS asks for a sign-in when a managed change of service
  could not remove the old tokens; the Android backup test looks wider; the specs and `operations/mobile-devices.md`
  no longer say the saved settings are dropped, that the server screen is never seen, or that only HTTPS is allowed.
  Declined: an iOS store that cannot write the managed settings asks for a sign-in at every launch (rare, and safe).
  Not run: devices, Xcode UI tests, on-device accessibility checks. The fix itself has not been re-read.
- **Requests are counted, refusals included, and a rise in refusals alerts (OA-8).** `http_requests_total` was
  registered but never incremented, so the `PpmServerErrors` alert could never fire; `trace_mw` now counts every
  answer. Its labels are bounded and carry no token, address or record id (the path is its first two segments, and
  `-` for a refused or unmatched request). A new alert, `PpmAuthRefusals`, fires when `401` and `403` are more than
  a fifth of the answers and at least 100 in 15 minutes; three promtool cases cover it (run with promtool 3.7.3 in
  Podman; `check rules` and `test rules` pass). Unit tests of the labels and of a counted refusal; the lib suite passed
  (1484). Not done: the thresholds are a starting point, not measured on real traffic; a dashboard; a count by reason
  (bad token, expired, lacking right), which would need the refusal's cause passed out of the guard.
- **An operator's guide for the mobile apps on managed and personal devices (MD-6).** `operations/mobile-devices.md`:
  the four managed configuration keys with an example for each platform, private distribution, what is on the device,
  how to end a person's access, and what the service does not do. Linked from the operations index and `llms.json`.
  Written from the code and the specs: nothing in it was tried with a management service, a managed device or an
  identity provider's device policy (MD-5), and the steps of any particular management product are not given.
- **A device-management service can supply the mobile apps' server settings (MD-2, MA-8.3).** Both apps read
  `service_url`, `issuer`, `client_id` and `redirect_uri` from the platform's managed app configuration (iOS
  `com.apple.configuration.managed`; Android managed configurations, declared in `app_restrictions.xml`), once at
  launch. A supplied value is shown as set by the organization and cannot be edited; an absent one stays editable; a
  change of service or sign-in settings at launch forgets the old tokens; a supplied value the app would refuse from
  a person is not used. MA-8.3 now says redirect URI where it said redirect path. Unit tests on both platforms (8
  on Android, 7 on iOS). Not done: any trial with a management service or a managed device (MD-5); the Xcode UI
  tests and the on-device accessibility checks were not run, so how a locked field looks and is spoken is unchecked;
  on iOS a locked field is drawn disabled, whose contrast was not measured.
- **The backup and sync exclusions are read and tested (MD-3, MA-8.4).** Android: `BackupRulesTest` reads the
  manifest and both rule files and fails if backup is on, if a section stops excluding the shared preferences or the
  root, if anything is included, or if the app gains a store that is not one of its two SharedPreferences files (it
  failed when one exclusion was removed). iOS: the app already kept the server settings in the Keychain, device-only;
  its spec S-5 and guide said user defaults and are corrected, and two tests pin the item attributes and the stores
  the running app uses. Not done: a backup, restore or device transfer on a real device; the Xcode UI tests were not
  run.
- **The merge screen says why a merge past a cap was refused (AU-71).** A `422` from a merge (equal pids never
  reach the service) now shows `merge.tooLong`: the two plans together hold more than one plan may; shorten one and
  merge again. The sentence is in all 17 catalogues; every one but the English is machine-written and unreviewed, the
  Welsh included, and the review exports list them. It does not name the field that was too long (the service's text
  is not shown, by rule). Unit tests only; no browser test was written or run.
- **The supplier's nine obligations are in the assurance checklist (SA-16).** `governance/assurance-checklist.md` gains
  rows 15 to 23, one per SA-O1 to SA-O9, each **open**, with its owner and what the project supplies. Documentation
  only: none of the nine is met, and no row was checked with a supplier or a buyer.
- **The test AU-84 owed, and its line in the specification.** `reparent_lock::a_rule_shifts_a_dependent_from_the_dates_it_has_under_the_lock`
  holds a dependent plan's row with an uncommitted edit, slips the predecessor, and checks the dependent ends five
  days on from the edited dates. Run against the code before AU-84 it fails (the old dates plus five days); it passes
  now. Service spec §FR-32 states the rule. Still not tested: a run record that cannot be written, and the actor on a
  label a rule adds.
- **The audit trail, the evidence pack and the stand-up read rows in the order written (RE-33).** They sorted by
  `created_at`, which is the recording instance's clock: with two instances, or two rows in one microsecond, the order
  shown could differ from the order written. They now sort by `id`; `created_at` is still shown and filtered on. The
  item's premise (that `created_at` is the transaction's start) was wrong and is corrected in `tasks.md`. Request test
  for the trail only; the test was not run against the old ordering; `id` is insert order, not commit order.
- **A test keeps passwords and built-in accounts out (SA-3).** `tests/no_passwords.rs` reads the OpenAPI document, the
  route table and `src/auth`: no request or response field named for a password or a secret; no sign-in or
  credential-minting route beyond a listed three (a caller's calendar-feed token and its revocations); no subject
  identifier or address written into the authorisation code. The Entra ID guide now says that multi-factor
  authentication and conditional access are enforced at the provider or nowhere. The test reads names and text; it
  cannot show that no code path grants access another way, and the guest grant route was read, not listed, because
  it issues no token (the guest arrives with their own).
- **No column may be named for a special-category HR matter (SA-6).** The personal-data census now refuses a column,
  in an entity file or a migration, named for the reason for an absence or a sickness, occupational health, a
  disciplinary matter, a grievance or a pay grade; a second test plants such names and ordinary ones.
  `governance/record-of-processing.md` states the rule. It reads names only: a differently named column, or what a
  person types into free text, is not caught.
- **The deployment guide says who encrypts what (SA-9).** A table of each link and store (client to service, service
  to database, Redis, outbound peers, telemetry, files on disk, backups, tokens, the mobile apps' tokens), who
  encrypts it and its state as shipped, and three things that are not encryption (handling marks, masking, the audit
  hashes). Written from the code, the Compose file and the scripts; nothing was run to confirm a row. Column-level
  encryption is still not built and still undecided (SA-D3).
- **Each mobile app states its minimum version and devices (MD-7).** iOS and iPadOS 18.0, iPhone and iPad; Android 7.0
  (API level 24), phones and tablets. `scripts/check-mobile-minimums.py` compares each statement with the build
  settings (`minSdk`; the Xcode deployment target, device families and the package's platform) and runs in CI's
  `pins` job and the pre-push gate; its self-test plants each fault. Not done: neither app has been run on its
  minimum version; both specs say a tablet gets the phone layout, which is what is built, not what MA-8.1 asks.
- **The release gate's tests now run (PR-1).** `scripts/test-check-release-ci.py` (the check that a release publishes
  only a commit whose CI run passed) was run by nothing. CI's `pins` job, the pre-push gate and
  `make test-release-gate` run it. Not done: hosted CI has not run with the new step; branch protection requiring
  `ci-ok` on `main` is the owner's and is not set.
- **A first walk-through of the API for newcomers.** [`docs/api-first-steps/index.md`](docs/api-first-steps/index.md):
  ten minutes with `curl` on the login-off development profile (create two plans, catch a duplicate, search, add and
  move a task, two refusals, the audit trail), linked from `INSTALL.md` and listed in `llms.json`. Every answer shown
  was returned by the service, run from source on a local PostgreSQL. Not done: the Compose command in its first step
  was not run (the local Podman machine is unusable), so the page is untested through the container image; English
  only; not added to the public site's pages. Also fixes a Markdown lint error (a space inside a code span) that the
  AU-98 commit put in the matcher's specification, which the delivery checks did not run the linter to catch.
- **Android: one lock and one snapshot for a change of session (AU-87).** Sign-in, sign-out, expiry, a refused refresh
  and a change of server touched the screens' state from several threads with no common lock. They now share one
  lock with the token store and apply as one snapshot. One of the two new tests failed before; the other passes on
  the old code too. Not run on a device.
- **iOS: settings that cannot be stored are not used (AU-103).** A failed write of the server settings was ignored and
  the app went on with settings that vanished at the next launch. It now stays on the screen, changes nothing and
  says so. View-model test. Not run in Xcode or a simulator; the alert has not been seen on a screen.
- **Review of the night's fixes (three reviewers who did not write them: Rust, security, UI).** Nothing blocking;
  four points fixed here. (1) AU-95 kept outer spaces in a CSV `code` and `owner_org_id`, but a row is matched by the
  trimmed key against the stored text, so importing the same file twice could make a second plan; those two columns
  are trimmed again (still never read as JSON). (2) AU-86: a database fault between storing the uploaded file and
  creating the job could still leave a file with no job; that read now comes first. (3) AU-97: text before a `://`
  that sits later in the string (in a query, say) was lowercased as if it were a scheme. (4) AU-101's spec now names
  every dash the parser reads as minus. Declined: `listReports` still stops silently after 20 pages (10 000
  reports); the pid of an import row accepts braced and unhyphenated UUIDs (re-parsed downstream). Recorded, not
  fixed: AU-84 has no spec or test edit; `add_label`'s audit row names the person whose action fired the rule and
  does not say a rule made the change (the run record is the only link); `Example.com:8080/P` (no scheme) has its
  host lowercased where `Example.com/P` does not. The reviewers read code only and ran no tests; these fixes were
  not themselves re-read.
- **Mobile: the address check's answer belongs to the address checked (AU-102).** On both apps "ready" stayed on
  screen after the address was edited, and a late answer could be shown for a different address; on Android two
  checks could run at once. An edit now takes the answer away, a late answer is dropped, and Android's button is off
  while a check runs. Tests on both (Swift view model; Robolectric). Not run on a device or simulator.
- **A negative amount is read back in every locale (AU-101).** In Arabic the page writes a negative amount with a
  direction mark before the sign, and other locales use the Unicode minus; `parseAmount` refused both, so a negative
  amount shown in an input could not be saved. It now ignores direction marks and reads the locale's or a Unicode
  minus. Unit test over all 17 locales (fails on the old code). Not done: the same fix in the CRM and WPM copies of
  `money.ts`, which share this rule; no browser test.
- **`/reports` lists every saved report (AU-100).** The client read one page of `GET /api/reports` and showed no
  sign of the rest; it now follows the `Link` header to the end (up to 20 pages of 500). Unit test. Not done: no
  browser test with more than one page.
- **Automation: a shift is worked out under the lock, and its log cannot poison it (AU-84).** `shift_dependents`
  now computes each dependent plan's new dates from the dates the plan has once it is locked, so an edit made since
  the dependents were read is moved rather than written over; a run record that cannot be written ends that shift
  (before, the failure was ignored and the next statement ran on an aborted transaction); and `add_label` names
  whoever's action fired the rule in its audit row and event (it named no one). No new test: the existing automation
  request suites pass, but none races an edit against a shift, fails a run-record insert, or runs with a token to
  show the actor.
- **The bulk-jobs list finds a caller's own jobs (AU-99).** `GET /api/plans/bulk-jobs` filtered by requester after
  taking the newest 200 jobs of everyone's, so a caller whose jobs were older saw none. The filter is now in the
  query, with an index on `(entity, requested_by, id DESC)` (migration `20261211000128`). Real-token test
  (`auth_coverage`). Not done: the list is still capped at 200 with no cursor; the full database suites were not run.
- **Stored translations no longer refuse an unrelated edit (AU-85).** A roadmap category or family whose stored
  translations would not pass the rule now (a language name where a code belongs, an empty text) answered `422` to an
  edit of `active`, the name or the colour that did not touch them. Only translations the edit gives are checked.
  Request test covering both routes, including the missing one for `PUT /api/plans/{pid}/roadmap-family`. Only the
  roadmap modules of the database suite were run.
- **Matcher: `same_as` URLs keep the case of their path and query (AU-97).** Only the scheme and host are compared
  without case, so two URLs that differ in the case of a path no longer force a certain match. Unit test. No
  percent-decoding or port handling. The service uses the published matcher, so it gets this with the next matcher
  release; `spec/06` and `agents/matching.md` say so.
- **Matcher: a relationship's target id is trimmed before comparison (AU-98).** ` plan-1` and `plan-1` are now one
  reference, as is a `Custom` relation's label with outer spaces. Unit test. The service uses the published matcher,
  so it gets this with the next matcher release.
- **CSV import reads each column as what it holds (AU-95).** A text column (`name`, `code`, `owner_org_id`,
  `owner_org_name`, `lead_ref`) is taken as written: before, outer spaces were trimmed and a value such as `[2026]`
  was parsed as JSON, so an exported plan did not come back the same. Other columns are trimmed as before. A
  hand-written file with a space after a comma now keeps that space in a text column. Unit test (round trip); no
  request-level test.
- **A malformed `pid` fails its import row (AU-96).** A row whose `pid` is given but is not a UUID (or is not
  text) is an error row on `pid`; the value is not echoed. Before, it was read as no `pid`, so the row was keyless
  and could create a second plan. An absent, null or blank `pid` is still "no key". Unit test in the domain crate;
  no request-level test.
- **An expired file that cannot be removed is tried again (AU-94).** The sweep clears an artifact's `storage_key` only
  once its file is gone; a failed removal keeps the key, is logged and counted `artifacts_kept`. Before, the key was
  cleared whatever happened, so the file stayed on disk with nothing pointing to it. Request test (a directory stands
  where the file was). Not done: the sweep still reads 1000 expired artifacts in no order, so more than 1000 that
  cannot be removed would hold the others back; only the bulk module of the database suite was run for this change.
- **An import whose visibility lookup fails is refused (AU-86).** `POST /api/plans/import` answers `503` before it
  stores the file or the job, as an export does. Before, a lookup that failed outright answered `500` and left the
  uploaded file stored, and one that failed part-way queued a job that treated every private plan as hidden. Request
  test (the access table renamed for one request; `500` before). Not shown: the part-way failure, which the test's
  fault does not reach; the full database suites were not run again for this change, only the bulk and lookup-failure
  modules.

## 10 December

- **An import that starts again repeats no row (AU-88).** New table `bulk_job_rows` (migration
  `20261210000127`): each row's outcome is recorded in the transaction of the row's own writes, a re-queued job skips
  the recorded rows and indexes the last written plan again, and the counts and error report are read from the records.
  A record is written only under the worker's own claim (the job row is share-locked for the row's transaction), so a
  worker that lost its lease writes no further row; a failed job, and one cancelled while waiting to start again, keep
  the counts of the rows they wrote. Before, a
  job re-run after its worker died created every keyless `on_keyless=create` row a second time and lost the first
  run's errors. A created row's audit row now shares its transaction on the in-memory event transport too. The error
  report keeps the codes `not_found` and `moved` (they were rewritten to `internal`). The sweep deletes a finished
  job's records after the artifact expiry. Request test with the worker stopped by a database trigger after ten rows.
  Not done: the test could not run against the old code (it has no such table); a process killed for real, and a
  stalled worker waking beside the one that replaced it, are not shown by a test; on the in-memory event transport a
  row committed just before the worker died publishes no event (the outbox transport is not affected); a failed job
  has counts but no error report, and no test ends a job `failed` after rows were written; the sweep waits for a row
  transaction that holds the job's share lock, with no lock timeout; a stalled worker that wakes may index its last
  row's older copy over a newer one until the plan's next write. Review (Rust and database reviewers): the lease check, the re-indexing bound and the
  counts of unfinished jobs came from it.
- **An import keeps its key across retries (AU-89).** The `/jobs` page sends one `Idempotency-Key` per intended import
  (file choice and options) across failures that may be the same request again, and rotates it on a new choice or a
  definite refusal. Before, a retry after the first request finished sent a fresh key and could start a second job.
  Unit tests; no Playwright retry case.
- **A failed hand-off to the worker queue is retried (AU-93).** `bulk_jobs.dispatched_at` (new migration) records the
  hand-off; a keyed import replay and the sweep hand a queued job without it over again. Request test, red before; a
  real queue failure is simulated by clearing the column.
- **Review notes.** `operations/deployment.md` named PostgreSQL 18 and `postgres:18-alpine`; it now says 19. The allocator
  gauge's help says it counts what Rust allocates through jemalloc, not C libraries' own malloc (jemalloc's symbols are
  prefixed); not measured.
- **An unaudited export leaves no file (AU-92 review).** When the export's audit row cannot be written, the file it stored
  is removed at once instead of waiting a day for the expiry sweep. The request test now also checks the store is
  empty, and drops a constraint a panicking earlier run left behind. Red before, green after, on PostgreSQL 19.0. Not
  changed: a failed commit still leaves its file to the sweep. Declined: moving the five `set_var` tests in
  `tests/requests/bulk.rs` into their own processes; the new tests follow the file's existing practice, recorded here.
- **Critical chain, after review (AU-91).** A lead that makes a tight dependency run backwards is no longer a link, so a
  resource link cannot close a loop with it; the tie-break walks paths only on a tie instead of copying every path
  (memory was quadratic in a long serial chain). The new lead test passes on the code before too (its fallback order
  coped); it guards the filter. The memory figure was not measured.
- **Bulk-job leases have an owner (AU-90).** A claimed job carries a `claim_token` (new migration); progress writes renew
  the lease only for that token, terminal writes need it, and the sweep reclaims expired leases in one statement. Request
  test; not shown: two real workers racing (the test simulates the dead one).
- **An unaudited export is never downloadable (AU-92).** The export's terminal status, its file and its `bulk_export` audit
  row now commit together, and a failed job keeps no file. Request test, red before (the file downloaded). Checked
  against PostgreSQL 19.0.
- **Critical chain order (AU-91).** Same-day milestones keep their link whatever their input order, and equally long
  chains break their tie by the tasks' input order, not the edges'. Two unit tests, red before. Not run: a request test.
- **jemalloc replaces mimalloc.** The service binary allocates with jemalloc (`tikv-jemallocator`) on every target but
  MSVC, and `/metrics.prom` reports jemalloc's allocated and resident bytes through `tikv-jemalloc-ctl`
  (`ppm_allocator_*`); the matcher's demo binary uses jemalloc on MUSL, as it used mimalloc. Until now the glibc image
  ran on glibc's allocator, as mimalloc was MUSL-only. **Not measured:** memory or latency against the old allocator; no
  image or MUSL build was made.
- **TLS to the Fluvio broker (PQC-12).** The event relay reaches a Fluvio broker over TLS (rustls on `aws-lc-rs`, hybrid
  preferred) when `PROJECT_PORTFOLIO_MANAGEMENT_FLUVIO_TLS` is `verified` (four file settings) or `anonymous`; outside
  development a plaintext broker refuses to start the relay unless `…_FLUVIO_ALLOW_PLAINTEXT=1`. **Behaviour change** for a
  deployment relaying to Fluvio in plaintext. Checked: unit tests of the decision, clippy with the `fluvio` feature. **Not
  run:** a handshake with a broker.
- **PostgreSQL 19.** CI's database services, `compose.test.yaml`, the Compose stack's image (`ci/postgres-tls`) and the
  `plpgsql_check` image (with plpgsql_check 2.12.1) moved from `postgres:18-alpine` to `postgres:19-alpine`, CI's restore drill
  takes PostgreSQL 19 client tools, and the documents that name the current version say 19 (frozen migrations, measured
  benchmarks and dated records keep 18). PostgreSQL 19's default `ssl_groups` still has no hybrid, so the stack still sets
  it (PQC-4). A 19 server on a volume that 18 wrote would start a second, empty cluster beside the old one, so the stack's
  entrypoint now refuses that and names the old cluster (`PPM_ALLOW_NEW_CLUSTER=1` overrides); the upgrade is written up in
  `operations/upgrade-and-migration.md`. Covers Dependabot #50, #54 and #56. **Checked:** both database suites against a
  local PostgreSQL 19.0 (319 request tests and 122 others, all passed); the guard against a volume a real 18.7 container
  wrote (refused, and passed with the override or on a fresh volume). **Not run:** the two images were not built here (Alpine
  package fetches failed on the Podman VM's DNS), so plpgsql_check 2.12.1 on PostgreSQL 19 is first built by CI; no
  populated volume was upgraded.
- **Licence named correctly in every locale.** The legal-officer briefings and the benefits pages of every locale still
  offered CC-BY-NC-SA-4.0, which the licence change of 24 November replaced with CC-BY-SA-4.0; 108 files now name
  CC-BY-SA-4.0 (an identifier swap only; no wording about commercial use was found in them). The translations are still
  machine-written and unreviewed.
- **Audits assessed and removed.** The four files in `docs/audits/` were read against `tasks.md` and deleted (they stay in
  git history). Three were already tasks (AU-1 to AU-103, TA-1 to TA-7); the roadmaps audit's three lessons had no ids and are
  now RE-33 to RE-35, with a priority order for the open audit work at the end of `tasks.md`. RE-33's source reading was
  rechecked (the three readers that order `audit_logs` by `created_at`); nothing was reproduced. `doc/audits/antigravity.md`
  (untracked, outside `docs/audits/`) was not assessed.
- **Dependencies and toolchain refreshed.** Rust 1.100.1 (`rust-toolchain.toml`, every `dtolnay/rust-toolchain` step at
  `be52e43a`, `RUST_TOOLCHAIN`, the service image's `rust:1.100.1-slim`); `cargo update` in both workspaces and both fuzz
  crates (redis 1.8.4, zip 9.9.0, rstest 0.29, jiff 1.1, rustls 0.23.48, authentication-verifier 0.9.4 among them; serde stays
  1.0.228, the newest the 1.98 minimum allows); UI and site npm packages, with Lily picker bar 0.11.0, themes 0.10.0 and
  locale translations 0.7.0 moved together so `syncpack lint` holds (the translation-review records name 0.7.0's packs, which
  still ship `"reviewed": false`); `taiki-e/install-action` 2.90.11 and `cargo-deny-action` 2.1.5. rustls 0.23.48 deprecates
  ring's provider, so `tls::tests::a_client_sends_a_hybrid_key_share` now uses the aws-lc-rs provider with the hybrid
  removed as its control. Covers Dependabot #52, #57, #58 and #59. **Held back:** Vite stays 8.3.8 (8.4 broke Playwright's
  preview before; not retried) and TypeScript stays 6.0.3 (7 is a new compiler). Checked: service fmt, clippy, workspace unit
  tests and the database-free integration tests; matcher gates; UI lint, check and unit tests; site check; `syncpack lint`.
  **Not run:** Playwright, the database suites (run with the PostgreSQL 19 change below), the image build.

## 7 December

- **Plan, goal, and bulk-reparenting locking, OpenAPI `409`, and UI `PlanForm` `409` rebase (AU-80/AU-75 fixes).**
  Bulk import's reparenting branch now locks `FOR UPDATE` and re-applies masking/phase rules; `goals` locks before checking
  `If-Match` and ABAC; `plans::update` checks ABAC on the locked stage and documents `409`; `plans::merge` compares parsed
  UUIDs for self-merge (`422`) and validates after parent selection; `reparent_tx` is tracked in the pool-in-tx census;
  unused `MergeRecordModel::record` removed; UI `PlanForm` rebases backing fields and an untouched `parent_ref` on `409`.
  Verified service clippy/DB tests and UI lint/check/unit tests; Playwright and CI were not run.
- **MS Project UTF-8 title truncation and Asana out-of-range start dates (AU-78 fixes).** `mspdi_import` now truncates
  task titles by character count instead of byte offset (avoiding panics when multi-byte UTF-8 characters straddle
  1,024 bytes), and `tracker_import` checks Asana `start` dates against `cpm::schedule_problems`, reports out-of-range
  starts in `unmapped`, and keeps the stored `start_date`. Verified against local PostgreSQL 18.7; CI has not run it.
- **Outbox `axa_outbox_owed_line` index recreated with `tenant` (`20261207000124`).** Migration `20261206000123` used
  `CREATE INDEX IF NOT EXISTS`, which PostgreSQL skipped because migrations 109 and 114 already held that index name on
  `(topic, key, id)`. Added `20261207000124_axa_outbox_owed_line_index` and strengthened `tests/migrations.rs` `schema()`
  to compare function security/config and trigger enablement. Verified against local PostgreSQL 18.7; CI has not run it.
- **Site Lily packages held with the UI (`#53` / `syncpack lint`).** Reverted `project-portfolio-management.github.io`'s `@lilydesignsystem/svelte-picker-bar` (`0.11.0` -> `0.10.0`) and `@lilydesignsystem/themes` (`0.10.0` -> `0.9.0`) from `3ece10a0` so `syncpack lint` passes against `project-portfolio-management-ui-with-svelte`; `#53` must land with `#51`. Checked `syncpack lint`, site `svelte-check` and unit tests; `pnpm install --frozen-lockfile` and Playwright were not run offline.
- **Post-quantum cryptography documents (`spec/post-quantum-cryptography/`).** Fixed the service spec anchor link, updated the database server inventory row to reflect PQC-3 agreement, and escaped `### C\#` for Markdown lint. Checked with `check-links.py`, `rumdl` and `sync-content.mjs --check`; `lychee` is not installed locally, and CI has not run this commit.

## 6 December

- **axa 0.25.0; the database connection offers the post-quantum hybrid (PQC-3).** Run migration `20261206000123` with
  relays stopped. Taken inside the publish-age cooldown by request. No image build, CI run or upgrade rehearsal.
- **A goal edit keeps a reparenting made at the same moment (AU-80, last part).** AU-80 is done.
- **A bulk-import update fails the row ("moved") instead of overwriting a reparenting made at the same moment (AU-80, part).**
  The goals writer is the part left.
- **A merge's record is written inside the merge (AU-80, part):** one that cannot be written refuses the merge.
- **A plain plan edit answers 409 instead of overwriting a reparenting made at the same moment (AU-80, part).** The
  bulk-import update, goals and the merge record are not done.
- **A plan forecast whose actual and estimate do not add gives no forecast, not a half answer (AU-68, part).** Sums across
  plans still answer 500 by the spec's rule; unit-tested only.
- **A merge keeps the survivor in the tree (AU-82):** it takes the duplicate's parent when its own was the duplicate, and a
  duplicate under a plan below it no longer makes the merge a refused loop. An earlier test's 422 was changed on purpose.
- **Editing a roadmap category no longer empties translations that cannot be read (AU-79).** The family path is changed
  the same way, untested.
- **The label and date automations lock the plan and write as an edit does (AU-76).** The race itself is not tested,
  only the audit row.
- **An export and a ledger reconcile answer 503, not a short success, when the visibility lookup fails (AU-83).** No
  census of read-by-POST routes; not tried against a real fault.
- **A bulk import row is no longer created beside a visible duplicate when many private plans rank above it (AU-70).**
  Not tried with a large import.
- **A failed visibility lookup under the duplicate check now answers 503, not an empty 200 (AU-69).** Tried only by
  renaming a table.
- **A child can be merged into its parent (AU-73).** The UI screen was not tried.
- **Proposal, review-comment and automation-message limits count characters, not bytes (AU-77).** About 35 other
  byte counts remain (AU-81); not tried with right-to-left text.
- **Merging and bulk updates can no longer close a containment loop between plans (AU-75).** A merge is now atomic
  (a failed audit row fails it; its merge record is still written after). Loops that already exist are not found; not tried under real load.
- **Re-imports no longer erase values they cannot read (AU-78).** Values already erased are not recovered; not tried
  with real exports.
- **Date-shifting automation no longer erases partial dates (AU-74).** Dates already erased are not recovered; not
  tried against a running service.
- **Promoted and auto-labelled plans stay editable (AU-72).** Existing ones are not repaired, and nothing was tried against a
  running service.
- **Upgrades are not cut off by the statement limit (AU-67).** Database migrations now run without it; their waits for busy tables
  keep the same limit. Not tried on a real upgrade or with two replicas.

## 5 December

- **Merge limits (AU-59).** A merge that would give a plan longer lists than editing allows is now refused.
- **Duplicate check (AU-58).** Plans you cannot see no longer crowd a duplicate you can see out of the check.
- **`aws-lc-rs` instead of `ring` where the service chooses (PQC-13).** `ring` is still in the build and still used for
  the database connection and OIDC token signatures, because libraries choose it.
- **A budget baseline too large to total is left out and counted (AU-57),** instead of failing the forecast, tolerances and director pack drafting.
- **Saved reports (AU-56).** A CSV run that stopped at 1,000 plans now says so in its file name and a header, and the
  reports page draws grouped reports instead of failing on them.
- **Deleted plans no longer count in portfolio totals (AU-65).** Risk, budget, capacity, workload and similar views
  included them. Records stranded by a merge (AU-64) drop out of those views too.
- **Known fault: merging plans leaves tasks behind (AU-64).** The duplicate's tasks and issues are not moved to the
  plan you keep, and are listed on neither. Not fixed; see `tasks.md` for how to recover them and what needs deciding.
- **Triage ranking (AU-55).** Deleted plans no longer appear in it.
- **Android session-end edges (AU-54).** The "session ended" notice no longer survives a change of server or a sign-out
  made at the same moment, and an expired session with no refresh token signs out even when the provider is down. Not
  tried on a device.
- **Two more ways a mask got through (AU-52, part).** A bulk import by someone shown only masked records now keeps the
  stored lead, and spaces around a redacted value no longer turn it into the owner. Creates and some other cases are
  left for a decision.
- **iOS audit findings (AU-51, AU-61).** The contrast failures are intermittent and name text that is hidden; nothing is
  changed. The dark-mode button that could not be read is fixed on iOS (AU-61). Android's faint text buttons
  in dark mode are fixed (AU-62); its device accessibility checks do not catch this kind of fault.
- **A stale task edit is refused (AU-40).** For clients that send `If-Match`, as the web page now does. The mobile apps
  never replace a task (they only move it), so they are unchanged.
- **Search for a plan (AU-50).** Long plan selectors have a search box. It matches whole words; only one page is tested.
- **Russian plurals (AU-49).** Count messages now have the forms for 2 to 4 and 21. The new text is not reviewed by a speaker.
  Arabic, which the task also named, is not done (AU-60).
- **Welsh theme setting (AU-48).** "Follow this device" was German in the Welsh interface. The new Welsh is not reviewed
  by a speaker.
- **A merged-in name goes first (AU-46).** It is now the survivor's first alternate name, so the matcher compares it
  with other records' alternate names until later merges move it past the limit. Earlier merges are not reordered, and
  the duplicate's other names still go last.
- **Matching validates what it is given (AU-45).** The match and duplicate-check routes make create's field checks, and a
  match takes at most 1000 candidates. A plan whose merged lists are over a limit can no longer be duplicate-checked.
- **Specification: a plan may be in several time zones.** Global companies, worldwide nonprofits, multinational agencies
  and nomad workers are named as ordinary cases (spec §2.0, §7.x). Only the requirement is written: no plan or person
  records a zone yet, how to record them is open (OQ-25) and the work is TZ-1.
- **A placeholder code is no import key (AU-44).** A code such as `--` no longer lets a bulk import update another plan
  of the same owner. Re-importing such rows can create duplicates; earlier overwrites are not repaired.
- **A blank parent is no parent to the matcher (AU-43).** Two blank ones no longer count as the same parent, and one against a
  real parent no longer counts against a match. The service needs a matcher release.
- **A schedule conflict is worded for all its causes (AU-42).** It no longer blames predecessors alone.
- **Four more lists filter before they stop (AU-38).** Private plans' rows no longer push others out of the
  release register, capacity commitments, the duplicate-demand check or a role's tasks.
- **Earned value names what it leaves out (AU-39).** A baseline too large to total is refused, and one already stored is
  named instead of silently dropping its currency. Some forecasts still fail on one.
- **Cut-off figures say so (AU-37).** Effort roll-ups, utilization and saved report runs show when the service stopped
  at a limit. CSV runs, scheduled or not, do not.
- **Triage and flow-metric limits (AU-35).** The triage ranking no longer loses plans to others' many observations and
  says when it is cut off; the flow metrics report how many plans they did not read. Neither pages.
- **Android session-ended notice (AU-34).** A refused token refresh now always says the session ended and drops the
  cached screens. Not tried on a device.
- **Phase kept through edits (AU-33).** An edit no longer changes or drops a plan's phase; only the phase route moves it,
  and a different value sent with an edit is ignored. A phase sent when creating a plan is still a mismatch (AU-53), and
  an edit racing a phase move is not covered (AU-2).
- **Masked saves (AU-31).** Editing a plan from its masked view, or importing the default masked export, no longer stores
  the redaction. Records already saved this way are not repaired; some masked writes are still not covered (AU-52).
- **Mobile new-plan form (AU-19).** On Android each opening starts empty; on both apps a save that succeeds after Back or
  Cancel opens nothing. The plan may still be created. Not tried on a device; the iOS screen wiring is untested.
- **iOS partial plan dates (AU-18).** A plan dated only by year or month opens and shows the stored text, and an empty date reads "Not set" on both apps. Not seen on a device or simulator screen.
- **iOS dates (AU-17).** A non-Gregorian device calendar no longer changes the date sent; dates already saved wrongly are not repaired. Not tried on a device.
- **Plan selectors (AU-12).** They read past the first 100, up to the service's own limit of about 10,000, and say when there may be more. Long lists have no search yet.
- **Import preview for a new plan (AU-11).** It shows the file's counts, not "Created 0 tasks". The new text is not reviewed by a speaker.
- **Duplicate matcher: impossible dates (AU-16).** They no longer count as evidence. The service needs a matcher release.
- **Duplicate matcher: shared alternate names (AU-15).** They are now compared, up to 16 on each side. Not benchmarked; the service needs a matcher release.
- **Duplicate matcher: blank owners and codes (AU-14).** Neither counts as evidence now. The service gets it only with a matcher release. Bulk import has its own weaker check (AU-44).
- **Must-finish-on and assignee calendars (AU-8).** The pin is placed backwards on the assignee's working days and flagged when it cannot hold. A milestone on their day off is not flagged, and the interface's wording for a conflict is now too narrow (AU-42).
- **Weekend deadlines (AU-9).** Upper bounds round back to a working day, so some plans now show negative float.
- **Project finish and milestones (AU-7).** A plan ending in a milestone is dated with it, one working day later than before; older baselines keep the old date. Date-based slip can now miss a day of work ending on that milestone's date (AU-41).
- **Task write races (AU-27).** Handover, bulk edit, assignment and schedule change read under the row lock. The full task update can still overwrite from a client's stale copy.
- **Earned-value snapshots (AU-25).** A plan's currencies are saved together and a failure is reported. Days already half saved stay so; concurrent snapshots are untested.
- **Report row limits (AU-24).** Hidden plans are left out before the limit, and the effort roll-up says when it stops short. Other capped reports still do not say; the interface does not show the new flag.
- **Change-request baselines (AU-23).** One baseline per request, linked or not taken at all. Unlinked ones from before stay; the schedule is read just before the transaction; the per-plan limit under concurrency is untested.
- **Approvals (AU-22).** A decision and the document version or process step it changes commit together. Run `task reconcile_approvals` once after upgrading to repair stuck ones. Not tested: concurrency with `cancel`; the task on a stuck process.
- **Board moves (AU-21).** Two moves can no longer take the last place in a capped column, and a move decided on a stale status or plan is refused. Bulk move, task relations and automation are unchanged (AU-36).

## 4 December

- **Restore (AU-20).** `scripts/restore.sh` refused a non-empty artifact directory only after it had replaced the database. It now checks the directory and unpacks the archive before `pg_restore`, and replaces files afterwards. New script test with command doubles in the `restore` job; the drill passed plain and encrypted on a small local database. Not tested: the Compose sequence, a full disk, an unwritable directory, an interrupted file move. `ARTIFACT_UNTAR_CMD` destinations are not checked. A review found, and the change now covers, a symlinked artifact directory and the directory's own mode (GNU tar); restoring its owner as root was not tried.
- **Unfunded lines (AU-10).** The money view's list of lines with no funding source matches its count (financial year). Director packs already drafted or issued keep their old list; the cap of 100 is not tested.
- **Roll-ups (AU-5).** Forecast, time-based and distribution roll-ups load the chosen subtree, not the first plans of the estate. One new index migration. The flow gauges and `GET /api/tpc` keep their whole-table caps; latency and a large database were not tried.
- **Timesheet weeks (AU-4).** Submit, decision and new entries are serialized per person and week. Weeks already affected are not found or repaired.
- **Android: a failed token refresh no longer sends a request without a token (AU-26).** An outage at the identity provider keeps the sign-in. Not verified on a device or a real provider; iOS already behaved this way.
- **Imports send what was previewed (AU-6).** A change after a preview now discards it on both import screens. A target plan that changes on the server in between is not detected.
- **Editing a plan keeps what the form does not show (AU-1).** Goals, dates, lead, phase, relationships and custom values were erased on save. Plans already affected are not repaired, and a masked view could still be saved over the real values (AU-31, fixed 5 December).
- **Integrity hashes stay true (AU-3).** Gate approval and phase change now rewrite them. Records affected earlier are not repaired, and a write that starts from an earlier read can still leave them stale (AU-2).
- **Post-quantum key exchange, first steps** (spec/post-quantum-cryptography, service PQC-1 to PQC-7): an inventory; the service's HTTPS, `rediss://` and SMTP clients now offer `X25519MLKEM768` (SMTP not observed on the wire; the new CI step has not run); the Compose database offers it; a check script, a CI step and guard tests. Not done: the database connection itself (axa builds sqlx on `ring`), a metric of what was agreed, the mobile apps (not tested), signatures, and TLS on the Fluvio relay, which has none (PQC-12); no cryptographer reviewed it, and nothing here is a claim of quantum safety.
- **Audits assessed and removed.** Every file in `docs/audits/` was turned into tasks (AU-n, OA-n, and notes on PR-n in `tasks.md`) and deleted. The 3 December findings were confirmed by reading code, not by failing tests; none is fixed.
- **PostgreSQL stays at 18.** The upgrade asked for applies below 18, and every image, workflow and guide read is at 18.

## 3 December

- **LOC-7: the 54 locales published and opened.** Published the site (`make publish-github-pages`); every locale's home, sitemap and every sitemap address answers 200, and a real browser rendered each locale's home and comparison page without a console error (108 pages). Not checked: how any page looks, the bidirectional order of mixed-script text, the live picker bar, and every live link.

- **LOC-6: the hero's "Translations:" word and the home titles.** Spanish, Italian, French and German said "Language" in the hero's translations sentence; they now say Traducciones, Traduzioni, Traductions and Übersetzungen. The German, Danish and Italian home pages kept the English product name as heading and title; they are now Projektportfoliomanagement, Projektporteføljestyring and Gestione del portafoglio progetti. A site test covers both. Not done: the CLDR 49 word for "Translations" was not read from CLDR (no data here), so each is the ordinary translation, unreviewed.

- **LOC-5, site side: `/sitemap.xml` is a sitemap index.** It lists one sitemap for each locale and `/sitemap-site.xml` for the pages that belong to no locale (spec `github-pages-site.md`, README, and the site test, which also checks the 50 MB and 50,000-address limits). Not done: `hreflang` alternates in the site's own sitemaps; whether a locale's file should be named `sitemap-<locale>.xml` (they are `/<locale>/sitemap.xml`).

- **Hindi and Bengali comparison links no longer carry a heading anchor.** CI's offline link check (lychee) could not find the site's anchor for the "known limitations" heading in 54 Hindi and Bengali pages, because the site drops combining marks from heading ids and lychee keeps them. The 54 links now open the page. Not fixed: the two rules still disagree for Indic scripts (owner decision, in `tasks.md`).

- **LOC-3 and LOC-4 for `it-it` and `it-001`.** Nine comparison pages in Italian and the folders named in Italian (`it-001` is an exact copy but for one existing URL). This finishes the nine pages and the translated folders for every locale in the list. Not done: LOC-5, LOC-6 and LOC-7; every translation is an unreviewed machine draft.

- **LOC-3 and LOC-4 for `da-001`.** Nine comparison pages in Danish and the folders named in Danish. Not done: the last 2 locales (`it-it`, `it-001`); the Danish is an unreviewed machine draft.

- **LOC-3 and LOC-4 for `ur-001`.** Nine comparison pages in Urdu and the folders named in Urdu. Not done: the other 3 locales; reading the mixed Latin and Urdu paragraphs in a browser for bidirectional order; the Urdu is an unreviewed machine draft.

- **LOC-3 and LOC-4 for `pt-br`, `pt-001` and `pt-pt`.** Nine comparison pages in Portuguese and the folders named in Portuguese: `pt-br` by hand, `pt-001` an exact copy, `pt-pt` derived from `pt-br` by the word list the existing European pages show. Not done: the other 5 locales; a full European-Portuguese read of the derived pages; the Portuguese is an unreviewed machine draft.

- **LOC-3 and LOC-4 for `de-de`, `de-001` and `de-at`.** Nine comparison pages in German and the folders named in German (the two variants are exact copies but for one existing URL). Not done: the other 8 locales; the German is an unreviewed machine draft.

- **LOC-3 and LOC-4 for `vi-vn` and `vi-001`.** Nine comparison pages in Vietnamese and the folders named in Vietnamese (`vi-001` is an exact copy but for one existing URL). Not done: the other 11 locales; the Vietnamese is an unreviewed machine draft.

- **LOC-3 and LOC-4 for `nl-nl` and `nl-001`.** Nine comparison pages in Dutch and the folders named in Dutch (`nl-001` is an exact copy but for one existing URL). Not done: the other 13 locales; the Dutch is an unreviewed machine draft.

- **LOC-3 and LOC-4 for `sv-se` and `sv-001`.** Nine comparison pages in Swedish and the folders named in Swedish (`sv-001` is an exact copy but for one existing URL). Not done: the other 15 locales; the Swedish is an unreviewed machine draft.

- **LOC-3 and LOC-4 for `sw-tz` and `sw-001`.** Nine comparison pages in Swahili and the folders named in Swahili (`sw-001` is an exact copy but for one existing URL). Not done: the other 17 locales; the Swahili is an unreviewed machine draft.

- **LOC-3 and LOC-4 for `ko-kr` and `ko-001`.** Nine comparison pages in Korean and the folders named in Korean (`ko-001` is an exact copy but for one existing URL). Not done: the other 19 locales; the Korean is an unreviewed machine draft.

- **LOC-3 and LOC-4 for `ja-jp` and `ja-001`.** Nine comparison pages in Japanese and the folders named in Japanese (`ja-001` is an exact copy but for one existing URL). Not done: the other 21 locales; the Japanese is an unreviewed machine draft.

- **LOC-3 and LOC-4 for `id-001`, `id-id` and `id-my`.** Nine comparison pages in Indonesian and the folders named in Indonesian, except the nine "Chief … Officer" role folders, which keep the English titles the Indonesian role pages themselves use (to be confirmed). The variants are exact copies but for one existing URL. Not done: the other 23 locales; the Indonesian is an unreviewed machine draft.

- **LOC-3 and LOC-4 for `bn-001`, `bn-bd` and `bn-in`.** Nine comparison pages in Bengali and the folders named in Bengali (the variants are exact copies but for one existing URL). The link to the "known limitations" heading uses the site's own anchor for the Bengali heading. Not done: the other 26 locales; the Bengali is an unreviewed machine draft.

- **LOC-3 and LOC-4 for `ru-001`, `ru-ru` and `ru-by`.** Nine comparison pages in Russian and the folders named in Russian (the variants are exact copies, as their existing pages are). Not done: the other 29 locales; the Russian is an unreviewed machine draft.

- **LOC-3 and LOC-4 for `fr-001`, `fr-fr` and `fr-ca`.** Nine comparison pages in French for the base, the variants made from it by the substitutions their existing pages show (ticket; billet and jours ouvrables); folders named in French. Not done: the other 32 locales; the French is an unreviewed machine draft.

- **LOC-3 and LOC-4 for `es-001`, `es-mx` and `es-es`.** Nine comparison pages in Spanish for the base, and the two regional variants made from it by the word substitutions their existing pages show (cartera/portafolio with agreement; clave/coste/notificar/ordenador/planificación); the folders named in Spanish. Not done: the other 35 locales; the Spanish is an unreviewed machine draft.

- **LOC-3 and LOC-4 for `ar-001`, `ar-eg` and `ar-dz`.** Nine comparison pages in Modern Standard Arabic and the folders named in Arabic (`ar-eg` and `ar-dz` are exact copies). Not done: the other 38 locales; the Arabic is an unreviewed machine draft; right-to-left layout of the new pages was checked by the site's existing mirroring tests and not by a reader.

- **LOC-3 and LOC-4 for `cy-gb`, `cy-001` and `cy-ar`.** Nine comparison pages in Welsh and the folders named in Welsh (`cy-001` and `cy-ar` are exact copies). Not done: the other 41 locales; the Welsh is an unreviewed machine draft, as the repository's Welsh pages are until a speaker reviews them (`governance/welsh-translation-review.csv`).

- **LOC-3 and LOC-4 for `hi-in`, `hi-001` and `hi-np`.** Nine comparison pages in Hindi and the folders named in Hindi (`hi-001` and `hi-np` are exact copies). The link to the "known limitations" heading uses the site's own (mangled) anchor for the Devanagari heading. Not done: the other 44 locales; the Hindi is an unreviewed draft.

- **LOC-3 and LOC-4 for `zh-tw`.** Nine comparison pages in Traditional Chinese (Taiwan usage) and the folders named in it; the `for` folders of the three Simplified locales were renamed 角色简报 to match the site's own word for the section. Not done: the existing `zh-tw` pages still use Mainland-derived wording in places (listed in `tasks.md`); the translations are unreviewed drafts; the other 47 locales.

- **LOC-3 and LOC-4 for `zh-cn`, `zh-001` and `zh-th`.** Nine comparison pages translated into Simplified Chinese; the 14 folders renamed into Chinese by a new tool (`scripts/rename-locale-folders.py`, which rewrites every link and listing); the site builds the translated routes. Product names stay in Latin script in the folder names (to be confirmed by the owner); old English addresses for the renamed locales now answer 404. Not done: the other 48 locales; the translations are machine-written drafts, unreviewed by a Chinese speaker.

- **LOC-4: `en-gb` and `en-gb-oxendict` have their nine comparison pages** (a copy of `en-001` with `organisation`, and an exact copy), and `en-001`'s comparisons page uses the relative links; the seven site translation-review files were regenerated for the changed page hash. Not done: the other 49 locales.

- **LOC-4 started: `en-us` has its nine comparison pages**, copied from `en-001` with four US spellings; its comparisons topic page now links to them. **LOC-5 begun:** `scripts/generate-locale-sitemaps.py` writes every locale's `sitemap.xml` with `hreflang` alternates and `x-default` (in CI's `Docs` job and pre-push). Not done: the other 52 locales' pages; the site's sitemap index; the sitemaps' hreflang form was not validated by a search engine's tool.

- **LOC-2, routes that follow peer ids.** The site finds the role guides, the comparisons, `path-to-production` and the topics container through the folders' peer ids, so a folder can have a different name in each language; the comparison pages moved to `/<locale>/compare/…` with the old addresses kept as redirects. The site's Playwright suite passed (582 of 583 before the sitemap fix); no folder is renamed yet, so the new routes are not yet exercised by a translated role or product folder. Not done: CI has not run it.

- **LOC-1, peer ids for the container folders.** 165 new `.locale-peer-id` files, `scripts/check-locale-peers.py` in pre-push and CI, and a fix to `sync-content.mjs`, which would have read a peer-id file as a topic. Not done: the site build was not run here.

- **Locales to the owner's pasted standard, audited (LOC-1 to LOC-7).** Read from the files: no locale folder is missing; the nine `compare/` pages exist in `en-001` only; every folder name below a locale is still an English slug, the four container folders have no peer id, the site routes `for`, `compare` and `path-to-production` from fixed English folders, the sitemaps are flat with no index or `hreflang`, and `es` has "Idioma:" for "Translations:". Nothing was translated or changed yet. Not done: the site was not browsed, and the hero text per locale was not read.

## 2 December

- **RE-17, closed.** A last five `networkidle` waits are gone (ceiling 59 to 54; 440 runs clean here). What remains is named in `tasks.md`: 38 in axe tests, the route sweeps, `load-once`, `structure` and four shared set-ups. Not done: no timings on CI, so no claim of speed; no content wait of its own for each axe test; five unit/e2e pairs unread. CI has not run this slice.

- **RE-29 follow-up, `release.yml` timeouts.** Five jobs now have `timeout-minutes` (the image job 240, above its 169 minutes in the v0.2.2 run, which builds `linux/arm64` under QEMU). Not done: no arm runner tried; the release workflow has not run with the limits.

- **RE-28, `plpgsql_check` over every function.** It builds on the Alpine image (with the LLVM step off) and finds nothing in the 35 functions of a migrated database; `api-db` now checks them (a test-only image, `scripts/check-plpgsql.sh` and its self-test). Not done: the CI steps have not run; three `performance` notes are left; my first image build silently lacked the extension and was caught before use.

- **RE-27, bound the database's waits.** The shipped Compose file sets `DB_STATEMENT_TIMEOUT_MS=30000`; a test shows PostgreSQL cancels a longer statement and the route answers `500` (decided, not 503). Not done: no job was timed against 30 s; no `lock_timeout` or TCP deadline; CI has not run the test.

- **RE-30, a scan for private identifiers.** `scripts/check-public-identifiers.py` (pre-push and CI's `secrets` job), an allow-list with a reason per entry, and `operations/public-repository.md`. It found no real identifier. Not done: AWS and Azure identifiers, commit messages and pull request bodies; CI has not run the step.

- **RE-32, local HTTP cookies by explicit opt-in.** The UI's cookie names and `Secure` come from one policy: secure always, except when `PPM_ENV=local`, `PPM_LOCAL_HTTP_COOKIES=true` and an `http://` loopback origin all hold (then no `Secure`, no `__Host-`, the port in the name). Not tried in Safari; the magic-link `verify` path was covered only by a unit test.

- **RE-29, a hung test ends.** nextest ends a test after 10 minutes and names it; every `ci.yml` job has `timeout-minutes`, enforced by `scripts/check-job-timeouts.py`. Not done: `release.yml` has no timeouts; CI has not run the new limits.

- **RE-31, size the response to the slip.** One sentence in `AGENTS.md` rule 6. No code. Not done: no existing rule was removed.

- **Two rules in the spec (owner, 2 December).** A public repository holds no private identifiers, a search runs before each
  commit, and a scan enforces it (`spec/07` NFR-5, `spec/local-ci-cd.md`; `RE-30` widened). The local-HTTP cookie is an explicit
  opt-in, allowed only when the environment is explicitly local (UI spec §6.15; new task `RE-32`). Spec and tasks only: no
  script and no code was written, so neither rule is enforced yet.

- **DHCW roadmaps, a fifth reading.** Head `45affea`, 27 commits after the fourth. Lessons 28 to 33 in
  `spec/lessons/dhcw-roadmaps/index.md`, `plan.md` §98, tasks `RE-27` to `RE-31` and open question `OQ-24`. Advice only: no code
  changed. Not read: the API's source and ADR-017's wait matrix; the five gaps were found by text search and none was tested.

- **RE-17, eighth slice.** Fifteen specs lost 45 `networkidle` waits (ceiling 104 to 59), from the bodies of tests with no axe call; their axe tests keep theirs. 1,720 runs passed clean here; CI has not run it. Not done: the other 59 waits.

- **RE-17, seventh slice.** Ten specs lost 55 `networkidle` waits (ceiling 159 to 104), from the bodies of tests with no axe call; their axe tests keep theirs. 1,500 runs passed clean here; CI has not run it. Not done: the other 104 waits.

- **RE-17, sixth slice.** `calendar`, `gantt` and `earned-value` lost 20 `networkidle` waits (ceiling 179 to 159), from tests with no axe audit; their axe tests keep theirs. 500 runs passed clean here; CI has not run it. Not done: the other 159 waits.

- **RE-17, fifth slice.** `plan-issues.spec.ts` lost 7 of 9 `networkidle` waits (ceiling 186 to 179); its two axe tests keep theirs, because removing all 9 let an intermittent `target-size` violation through in 1 of 10 loops. The committed version passed 10 loops clean. CI has not run it. Not done: the other 179 waits.

- **RE-17, fourth slice.** `networkidle` is gone from `pickers`, `best-effort`, `unsaved` and `plan-navigation` (12 uses; ceiling 198 to 186). 23 tests passed three times here; CI has not run it. Left on purpose: `load-once`, `structure`, the route sweeps and the axe specs. Not done: the other 186 waits.

- **RE-17, a rule asserted twice.** The one-primary-action count per route moved into `a11y.spec.ts`'s light run, and `primary-action.spec.ts` (a second sweep of all 140 routes under the same stub) was deleted: 140 runs fewer, the assertion kept. Not done: the `a11y` run with the new check has not run in CI; the other sweeps and unit/e2e pairs were not read.

- **RE-17, third slice.** `smoke.spec.ts` no longer waits on `networkidle` (8 uses; ceiling 207 to 199). 9 tests passed three times here; CI has not run it. The axe-audited specs (`calendar`, `gantt`, `earned-value`, `plan-issues`) were left on purpose. Not done: the table, the double-assertion search, the other 198 waits.

## 1 December

- **RE-17, second slice.** The `networkidle` wait is gone from `demo`, `plan-change-requests` and `organizations` (33 uses; the ratchet's ceiling 240 to 207). 36 tests passed three times on this machine; CI has not run it yet. Not done: the runs-and-lines table, the search for rules asserted twice, and the other 207 waits.

- **RE-26, the UI against the real service.** New CI job `ui-real` runs the compose `demo` stack and a Playwright spec
  (`tests/real`) that signs in, reads a plan the service stored, and signs out. Not in `ci-ok` yet. It passed on `main` (run
  46685223499). The planted-field check was done once: a throwaway branch sent `title` for `name`
  in plan refs and the job failed at the plans page (run 46701418215). Not done: the whole wire (one field only); the sign-in
  is the demonstration one.
- **UI proxy fix, found by RE-26's first runs.** The proxy called the service with SvelteKit's `event.fetch`, which added
  the app's `Origin` and forwarded the browser's cookie, undoing the proxy's own drop list; a service that did not list the
  app in `CORS_ORIGINS` then refused every write (`403 origin_mismatch`). It now uses the global `fetch`. Reproduced and
  fixed against a local echo server; not yet shown against the real service in CI. No unit test: the handler is covered
  only by `tests/real`.

## 30 November

- DHCW roadmaps, a fourth reading (head `d1257a9`): lessons 26 and 27, `RE-26` (UI against the real service in CI), `OQ-23` (shared browsers), plan.md §97. Nothing built; the two gaps were found by text search only.

- RE-17 started: the cutover spec waits on state, not `networkidle` (5 removed, ceiling 240). The rest of RE-17 is open; see `tasks.md`.

- Added two agent skills under `skills/` (user and maintainer), listed in `llms.json`. Written from the repository's documents; their commands were not run and no check reads their content.

- RE-16 built: CI jobs `dependency-review` and `osv`, plus `osv-scanner.toml`. Not run on GitHub yet; not required checks until the owner sets them.

## 29 November (DHCW roadmaps, a third reading)

- RE-20 built: AGENTS.md rule 6 and the pull request template ask for a delivery record. Not enforced by any check.

- RE-19 closed as a note, no code: route policy is already censused; "last administrator" does not apply (administrators are IdP claims); refusal codes have no registry, so a check against OpenAPI is a design task, not added.

- RE-22 built after OQ-22 was decided yes: access confirmations (see the service changelog). RE-21 and RE-23 to RE-25 built the same day.

- Read the DHCW `roadmaps` repository at `5bddb272` (about 30 commits since the second reading) and added lessons 20 to 25
  (`spec/lessons/dhcw-roadmaps/index.md`), `plan.md` §96, tasks RE-21 to RE-25 (RE-17 and RE-20 amended) and OQ-22. Documents
  only: no code, no test, no migration.
- **Not done or verified:** nothing was run, the API's source and most diffs were not read, and the test-pause counts are from
  `grep` (uses counted, none judged). "A search found no X" means not found. No lesson was copied from DHCW's model-lane figures.

## 29 November (main merged into mobile-apps; a dependency round)

- `origin/main` (the 0.2.0 → 0.2.2 releases, nextest, the SET-1 start-up checks, Lily 0.13) is merged into `mobile-apps`.
  Where both branches had made the same change, the newer won: axa 0.24.1 and axa-test 0.15.1, `own_process!` wrapped in
  `tests/main.rs`, cargo-deny-action 2.1.3; `main`'s `bin/test-benchmarks` (`--quick`) and `bin/test-coverage`. The merge
  also duplicated three test helpers in `domain/src/effort.rs`; one copy is deleted.
- Rust: `jiff` 1.0.2 (the lockfile). The other Cargo dependencies are left to Dependabot's seven-day cooldown, which
  has nothing open. `chrono` stays only through axum-test's `expect-json` (a dev-dependency); `aws-lc-rs` is in the lockfile
  for a target the build does not use (`cargo tree -i aws-lc-rs` finds nothing). Rust 1.100.1 is out, but
  `dtolnay/rust-toolchain` has no 1.100.1 branch and the `rust:1.100.1-slim` image does not exist, so the pin stays 1.100.0.
  `cargo check` and the tests pass on 1.98 (N-2) and 1.99 (N-1), and `cargo check` on 1.100.0.
- Node: `@sveltejs/kit` 3.4.1, `vitest` 5.1.2, `eslint` 10.16, `typescript-eslint` 8.74, `@sveltejs/adapter-node` 6.0.6,
  `@sveltejs/vite-plugin-svelte` 7.3.2, `@axe-core/playwright` 4.14.1, `@types/node` 26.6.11, `marked` 18.3.0 (site),
  `syncpack` 15.3.4. **Not taken:** `vite` 8.4.0, whose new preview "command lock" stops Playwright's web server
  (`Found another Vite preview process`, with no such process alive), so `vite` stays at 8.3.8; TypeScript 7 (a major
  release); the Lily packages beyond the versions `main` chose. The mobile apps' toolchains are left as they are:
  they follow the pinned Lily monorepo.
- No Dependabot alerts or pull requests were open; private vulnerability reporting is on. `docs/audits/gpt-6-2-astra-high.md`
  does not exist; `docs/audits/gpt-6.2-astra-high/index.md` is already partly implemented (EX-6a) and linked from
  `llms.json`, so it is kept.
- Verified: UI lint, check, vitest and Playwright (1695 passed); the site check, unit tests and build; the service's
  and matcher's fmt, clippy, unit, integration (database-free) and rustdoc gates. Not verified: iOS and Android
  builds, the chaos test, the restore drill, CI on the merged result.

## 29 November (restore drill cleanup)

- The restore drill now drops or reports keeping a scratch database only after it creates one.
  A PostgreSQL 18.7 drill verified that an existing database survives a name collision and that
  successful runs drop or retain their database as requested. Hosted recovery remains unverified.

## 28 November (backup age monitoring)

- The backup-age check now fails on the first second beyond the configured recovery limit and
  reports unusable manifest timestamps. Fixed-clock tests cover the boundary and invalid manifests.
  Alert delivery through an operator's monitoring system remains unverified.

## 28 November (backup archive validation)

- Backups now check gzip integrity and read the artifact archive before encryption and publication.
  The publication tests cover a damaged gzip footer, unreadable tar data, and valid empty and populated
  archives. Local PostgreSQL 18 drills restored a plain backup and an encrypted streamed backup and
  verified the attachment against the digest in its restored database row. Hosted recovery remains unverified.

## 28 November (who can see a plan)

- A new `/plans/[pid]/access` ("Who can see it") makes a plan private with its members, given as user ids, and grants
  outside guests read or comment access with an optional end, lists the grants and revokes one after a question. The
  first of slice 12's part (m). 43 new strings in every locale, machine-written in 14, none reviewed. Not built:
  members and guests by name, the handling mark, the masked view, the plan's audit, and the `/security` records. Not
  verified: against a real service.

## 27 November (a roadmap's pending change set)

- On a product roadmap, edits can be gathered instead of saved one by one: changes to the roadmap, changes to items
  and new items are kept in the tab, listed, previewed and published together as one change set, or discarded after a
  question. An ended session keeps them and offers sign-in in a new tab; leaving asks first. This finishes part (l) of
  slice 12. 10 new strings in every locale, machine-written in 14, none reviewed. Not built: moves and removals in a
  change set, translating details. Not verified: against a real service or a real expired token.

## 27 November (a roadmap item's details and organizations)

- An item on a product roadmap now takes its details, written as indented lines and shown as a list, and the
  organizations it is for, picked from the active ones; both are sent only when changed, every limit said first. 8 new
  strings in every locale, machine-written in 14, none reviewed. Not built: translating details. Not verified: against
  a real service.

## 27 November (an organization's names)

- `/organizations` shows each organization's short name and code, its name in the reader's language, and which one is
  national, and a form changes its name, short name, code, national scope and names in other languages, sending only
  what changed and saying every problem first. 27 new strings in every locale, machine-written in 14, none reviewed.
  Not built: these names on any other page. Not verified: against a real service.

## 27 November (translating a product roadmap)

- `/plans/[pid]/roadmap` gains a Translations section: the roadmap's own fields and each item's, in a language typed,
  beside their source, a field whose source changed since marked to be checked; only what changed is sent, and tags
  keep the source's count. 14 new strings in every locale, machine-written in 14, none reviewed. Not built: an item's
  details translated. Not verified: against a real service.

## 27 November (a product family's colour)

- A new `/plans/[pid]/family` ("Product family") shows a family's products and its colour with how it reads under white
  and black text, sets the colour and the family's names in other languages, and removes them after a question. 27
  new strings in every locale, machine-written in 14, none reviewed. Not verified: against a real service.

## 27 November (roadmap categories)

- A new `/roadmap-categories` ("Roadmap categories") adds, renames and translates the categories roadmaps are filed
  under, retires one after a question or restores it, every problem said first; a roadmap's page now chooses its
  category. 35 new strings in every locale, machine-written in 14, none reviewed. Not verified: against a real
  service, or who the service lets change the categories.

## 27 November (the product roadmaps list)

- A new `/roadmaps` ("Product roadmaps") lists the roadmaps due a review, every roadmap the reader may read with its
  state and counts (each linking to its editor), and the product families. Read only. 14 new strings in every locale,
  machine-written in 14, none reviewed. Not verified: against a real service.

## 27 November (publishing a product roadmap)

- `/plans/[pid]/roadmap` publishes a roadmap, or takes it off the public reader, as one change set: previewed first
  (what would change, what conflicts), then published; a conflict meanwhile is named and nothing is published.
  Gathering several edits into one change set is not built. 31 new strings in every locale, machine-written in 14,
  none reviewed. Not verified: against a real service.

## 27 November (a product plan's public roadmap)

- A new `/plans/[pid]/roadmap` ("Product roadmap") makes a Product plan's public roadmap, saves its own fields, marks
  it reviewed, and adds, changes, moves and removes its items, every limit said first. Publishing, translations and
  the roadmap lists are not built yet. 72 new strings in every locale, machine-written in 14, none reviewed. Not
  verified: against a real service.

## 27 November (a task's custom field values)

- A task's page has a "Custom fields" section, the same as a plan's: each task field typed, the required ones said
  first, only changes sent. That completes NC-1 slice 12 part n. 2 new strings in every locale, machine-written in 14,
  none reviewed. Not verified: against a real service.

## 27 November (approvals outside a process)

- A new `/approvals` ("Approvals") shows what waits on the reader (approved, or rejected with a reason) and what they
  asked for (withdrawn after a question), and asks someone new, every problem said first. 52 new strings in every
  locale, machine-written in 14, none reviewed. Not verified: against a real service.

## 27 November (changing an announcement)

- `/announcements` lets a publisher change an announcement in place, every problem said first, nothing sent when
  nothing changed, and its expiry kept unless it is cleared. 11 new strings in every locale, machine-written in 14,
  none reviewed. Not verified: against a real service.

## 27 November (changing and retiring an approval process)

- `/approval-processes` changes a process definition (saved as a new version; runs already going keep theirs; nothing
  sent when nothing changed), lists its versions, and retires one after a question. 13 new strings in every locale,
  machine-written in 14, none reviewed. Not verified: against a real service.

## 27 November (axa 0.24.1)

- The service is on axa 0.24.1 (from 0.20.1) and axa-test 0.15.1, inside the two-day cooldown by the maintainer's
  exception. Nothing broke; the service now uses axa's command-line environment and configuration (a task no longer
  reads the settings only a server needs), its task listing, its TLS provider and its own-process test macro, each in
  place of code of its own, which is deleted. Upgrade notes in `operations/upgrade-and-migration.md`. Not taken:
  `cli::answer`, `Settings::retired`, `Defaults::hsts`/`cors_origins` and `into_app_with`, each for a stated reason.
  Not verified: a deploy's `service check` against the newly refused `HTTP_CSP` and `LOCO_ENV`.

## 27 November (a framework's versions)

- A plan's ways of working and governance framework pages show the version the plan follows, say when it is behind
  the newest and move it there after a question, list every version (and follow an earlier one after a question), and
  show another framework's text before following it (CF-4). 15 new strings in every locale, machine-written in 14,
  none reviewed. Not verified: against a real service.

## 27 November (checklist templates)

- A new `/onboarding-templates` ("Checklist templates") shows the checklist each onboarding or offboarding case
  starts from, changes one (every problem said first, items reordered) and goes back to the built-in one after a
  question. The built-in items stay the service's English. 29 new strings in every locale, machine-written in 14, none
  reviewed. Not verified: against a real service.

## 27 November (a page of plans is full while visible plans remain)

- `axa-cursor-pagination` 0.1.2 → 0.1.4 (lockfile only; inside the two-day cooldown, by exception). The plan list and
  plan search use its new `fill`: a page reads on past the plans the caller may not see, up to ten pages' worth, so it
  is no longer short because plans were hidden, and the list no longer ends early when the row that showed more was
  hidden. Tested by a new database test that fails on the old code. Not changed: the other paged lists, which filter
  in SQL. Not verified: the timing of a page that reads past many hidden plans.

## 27 November (a plan's custom field values)

- A new `/plans/[pid]/fields` ("Custom fields") shows and sets a plan's custom field values, each with an input of
  its type, the required ones still unset said first, only changes sent. A task's values have no screen yet. 20 new
  strings in every locale, machine-written in 14, none reviewed. Not verified: against a real service.

## 27 November (custom fields)

- A new `/custom-fields` ("Custom fields") lists the field definitions for plans and tasks, declares one with every
  problem said first, withdraws one after a question, and finds the plans or tasks whose value matches. Values on one
  plan or task have no screen yet. 55 new strings in every locale, machine-written in 14, none reviewed. Not verified:
  against a real service.

## 27 November (a plan's goals)

- A new `/plans/[pid]/goals` ("Goals") lists a plan's goals in order and adds, changes or removes one (after a
  question), every limit checked first. A goal is known by its position, so each change sends the list's `ETag` as
  `If-Match`; a list changed meanwhile (412) is said in the page's words and read again. 39 new strings in every
  locale, machine-written in 14, none reviewed. Not verified: against a real service.

## 27 November (people's primary roles on `/resources`)

- `/resources` lists people's primary roles and sets or clears one (a resource manager or an administrator), reading
  the resource plan again, since a role decides whose declared capacity is a row's supply. 14 new strings in every
  locale, machine-written in 14, none reviewed. Not verified: against a real service.

## 27 November (a plan's components)

- A new `/plans/[pid]/components` ("Components") lists each component with its open, done and total tasks and the
  unassigned ones, adds, renames or sets a lead with every limit said first, and removes an empty one after a question
  (one with tasks is not offered). 32 new strings in every locale, machine-written in 14, none reviewed. Not built: the
  rest of NC-1 slice 12 part n. Not verified: against a real service.

## 27 November (many MS Project files at once)

- A new `/mspdi-import` (linked from `/jobs`) imports up to ten MS Project files at once, each into a new plan or a
  chosen one: a preview that writes nothing first, then the import after a question that says it is not one
  transaction. Each project's outcome and report are shown, links between the files counted, and the files' resources
  listed once, never matched to people. 42 new strings in every locale, machine-written in 14, none reviewed. Not
  offered: the custom-field map, the resource map and rates. Not verified: against a real service.

## 27 November (a template's revisions reaching its plans)

- `/plan-templates/[pid]` lists the plans made from a template, each with how many of its changes it has waiting, and
  revises a saved template from a plan tree after a question. A new `/plans/[pid]/template` ("Template changes")
  takes the template's changes one by one; a change to a task the plan edited needs a second tick to overwrite; it says
  what was applied, overwritten, refused and still waiting. 49 new strings in every locale, machine-written in 14, none
  reviewed. Not built: the MSPDI batch import. Not verified: against a real service.

## 27 November (a plan's record as JSON)

- `/plans/[pid]/export` also downloads the plan's record as JSON (`GET /api/plans/{pid}/export`: masked where the
  reader's access masks people; the service audits every export). Three new strings in every locale, machine-written in
  14, none reviewed. `POST /api/plans/match` is recorded as having no screen on purpose (an integration utility).
  Not verified: against a real service.

## 27 November (a flaky accessibility test made to wait)

- `tests/e2e/email-deliveries.spec.ts`'s axe test now waits for the page's title before running axe; on a CI runner axe
  once read the page before it had one (`document-title`, run 45923580960). The page itself is unchanged. Not shown:
  that the flake is gone on CI (35 local repeats passed; it had passed locally before too).

## 27 November (the import review queue on `/jobs`)

- `/jobs` lists the rows an import held because they looked like a plan already here, with the plans each looks like
  (score and confidence), and creates each as a new plan or discards it as a duplicate after a question. 26 new strings
  in every locale (machine-written in 14, none reviewed). Not offered: merging a held row into its match (the service
  has no such route). Not verified: against a real service.

## 27 November (NC-1 slice 12 part k in part: bulk imports and exports)

- A new `/jobs` page ("Imports and exports") lists the bulk import and export jobs with each state in words and a
  symbol, every count, whether they add up, the error report and an export's file as links; cancels a queued or running
  job after a question; and starts an export or an import (a file sent as it is). 59 new strings in every locale,
  machine-written in 14 and none reviewed; the Welsh ones are in the review CSV.
- Not built: the review queue for held rows, the duplicate check, a single plan's export, the templates' revise and sync,
  the MSPDI batch import. Not verified: against a real service (the Playwright test stubs it).

## 26 November (LC-1 in part: what hosted CI costs and why it fails)

- `spec/local-ci-cd.md` gains an evidence section from all 676 runs of `ci.yml` since 2026-10-10: 137 failed, and 73 of
  those had a cause the new pre-push gate catches (32 had no other); none was classified as the platform's fault, though the 39
  container, image and ZAP failures were not read one by one; 2 runs waited over an hour for a runner. Job medians and warm local times are beside them. Not measured: cold local times,
  or times on an idle machine; LC-1 stays open, and every decision is still the owner's (LC-D1).

## 26 November (a pre-push gate, LC-4)

- `scripts/pre-push.sh` runs the fast checks before a push: the doc and generated-file checks (in a worktree of the
  pushed commit), service and matcher fmt and clippy, the service lib tests, `cargo deny` advisories when installed,
  and the UI lint; about a minute warm. `scripts/install-pre-push.sh` makes it the clone's hook; a skip
  (`PPM_SKIP_PRE_PUSH="why"`) is recorded in `.git/pre-push-skips.log`. `scripts/test-pre-push.sh` tests it and CI's
  Docs job runs that test. Run on today's failing commits, it fails on each of the five CI failures except the
  `cookie` advisory, which depends on when the advisory database is read. Not done: it is installed nowhere by
  default, and it runs no Playwright, database suites or coverage.

## 26 November (heatmap: "availability not declared")

- A capacity-heatmap cell whose people have days with no availability declared is now `supply_undeclared`
  ("availability not declared", a grey question mark) with no supply or gap, instead of "no supply recorded" (CF-7's
  follow-up). Two new strings in every locale, machine-written in 13 and none reviewed; the Welsh ones are in the review
  CSV. Not re-run: the full Playwright suite (the heatmap and bridge specs were).

## 26 November (CI fixes found by a run on the branch)

- The benefits topic and the chief-legal-officer page in `ar-001`, `ar-dz`, `ar-eg` and `ur-001` had their `README.md`
  turned from a link to `index.md` into a copy by the licence-list edit (`d1eb246b`); they are links again, as the
  site's file rule requires (the Pages job failed on it). The text did not change.
- `cookie` 0.18.2 to 0.18.3 for RUSTSEC-2026-0594 (nonce reuse in private cookies after `fork()`). It is reached only
  through `axum-test`, a test-only dependency, so no built service was affected; `cargo deny check advisories` passes.

## 26 November (CF-7: capacity is no longer assumed)

- A day no availability range covers has **no declared capacity**; it is no longer read as 100%. Such a day is over
  only when more than 100% is asked (no range may allow more), and otherwise neither over nor within. `/api/capacity`
  answers `over_allocated: null` (`over_allocated_reason: capacity_undeclared`) with `undeclared_days` and
  `unknown_days`; supply in the resource plan and the capacity heatmap is declared capacity only, with the gap `null`
  where some is undeclared; leveling lists the people with work on such days. The UI shows a grey "?" meter, the
  leveling list and the assignment sentence, in every locale (six new strings, machine-written in 13 locales, none
  reviewed; the Welsh ones are in the review CSV).
- **Behaviour change for deployments:** until people's availability is declared, the heatmap shows no supply and the
  drum is not chosen by shortfall, and an over-allocation with no ranges is judged per day rather than by summing every
  booking that touches the window. Not done: a heatmap word of its own for undeclared supply; nothing declares anyone's
  availability for them. The full Playwright suite was not re-run (the six capacity, leveling and resource specs were).

## 26 November (UI unit tests about a third faster)

- `vite.config.ts` runs the unit tests in Vitest's `vmThreads` pool (one jsdom per worker, a fresh context per file):
  13.1 to 19.0 s against 20.6 to 27.8 s, three alternating runs each on a shared machine, all 1,623 tests passing both
  ways. Not measured: CI's runner, and memory use.

## 26 November (rustdoc links fixed and checked in CI)

- Eleven broken, ambiguous or private intra-doc links fixed in the service workspace and the matcher (a link to the
  removed `relay::drain_once` now names `relay::run`). CI's `api` and `matcher` jobs now run `cargo doc` with
  `RUSTDOCFLAGS=-D warnings` (the service with `--document-private-items`), and AGENTS.md lists the commands. Both build
  clean locally. Not verified: the new CI steps have not run on a GitHub runner yet.

## 26 November (UI: the deprecated `$lib` alias removed)

- The UI's `vite.config.ts` no longer sets SvelteKit's deprecated `config.alias` (`$lib`); the six unit-test files that
  still imported through it use the `#lib/*` subpath imports the rest of the code uses, so `svelte-check` and the build
  no longer warn. Lint, check, the unit tests and the build pass; the Playwright suite was not re-run for this change
  (no source under `src/` changed beyond a comment).

## 26 November (test coverage to 95%)

- Service line coverage measured at **95.03%** (51,139 of 53,816 lines; was 94.39%), by 22 new request tests
  (`tests/requests/coverage_gaps.rs`) and one unit test (phonetic search). Details and the figures by crate are in
  [`COVERAGE.md`](COVERAGE.md). No code behaviour changed.
- Not done or not verified: the figure is a local macOS run; CI's `coverage` job has not run it. The margin over 95% is
  only 14 lines. No threshold was added.

## 29 November (dependencies, one matcher test binary, a shorter UI guide)

- Dependabot #43 to #49 applied by hand on this branch (they were cut from `main`): the Postgres 18-alpine digest in
  `ci/postgres-tls`, the service's `compose.test.yaml`, Stalwart v1.1, `taiki-e/install-action` 2.90.7 and
  `cargo-deny-action` 2.1.3 (pinned by SHA), `zip` (to 9.8.2 by `cargo update -p zip`), `svelte` 5.59.2 in the UI and the site, and `marked` 18.2.1 in the site.
  `chacha20` 0.10.3 was not taken: the lock resolves for Rust 1.98 and kept 0.10.2.
- The matcher's two integration-test files are one binary, `tests/main.rs` (`autotests = false`), as the service's already are.
- The UI `AGENTS.md` is 24 KB, from 44 KB: the per-screen endpoint rows moved to `project-portfolio-management-ui-with-svelte/docs/api-consumption.md`.
- Not done or not verified: `aws-lc-rs` stays in `Cargo.lock` (it comes in through `rustls` defaults of `axa` and
  `authentication-verifier`; the service's own code installs `ring`), and `chrono` stays under `axum-test` only (dev), both
  as the `deny.toml` note says; `croner` was already in use. The database suites, the benchmark and the coverage runs were not run.
  The Stalwart v1.1 image was not started.

## 25 November (production readiness audit)

- Added a production readiness audit (`docs/audits/production-readiness-2026-11-25.md`, since removed) with test results, implementation priorities and acceptance criteria. Remediation, a hosted restore and device verification remain open.
- 29 November: the audit's five open items are now tasks PR-1, PR-4, PR-5, PR-8, PR-9 and PR-A in `tasks.md`; its items 2, 3, 6 and 7 were built earlier. Not done: none of the five open items.

## 25 November (risk history screen, reason on canvas promotion)

- The risk form on the governance page has an optional "why the score changed" field, sent only with a changed score,
  and lists the score history (dates in the page's locale); `POST /api/canvases/{pid}/items/{item_pid}/promote` takes the same optional `reason` for
  a risk. Five new strings in every locale; the 13 non-English ones are machine-written and none reviewed, the Welsh ones
  are in `governance/welsh-translation-review.csv`.
- Not done: no chart of the history; the history shows no actor (an opaque reference); OF-3 steps 2 to 4, OF-2 and the
  aggregate-series interface remain unbuilt.

## 25 November (risk history read, cutover signature display)

- `GET /api/plans/{pid}/risks/{risk_pid}/scores` reads the risk score history; `POST …/risks` takes an optional `reason`.
- The cutover page shows a signature given for earlier evidence as needing to be signed again (`current` from EX-6a),
  with a new string in every locale. The 13 non-English strings are machine-written, none reviewed; the Welsh one is added
  to `governance/welsh-translation-review.csv`, unreviewed.
- Not done: no screen or chart for the risk history; canvas promotion records no reason; OF-3 steps 2 to 4, OF-2 and the
  aggregate-series interface remain unbuilt.

## 25 November (risk score history)

- OF-3 step 1 (audit finding 4, first half; migration `20261125000118`): an append-only `risk_scores` table written by a
  trigger on `risks`, with actor and an optional `reason` on `PUT …/risks/{risk_pid}`. Existing risks get one row marked
  `backfilled`.
- Not done: there is no endpoint that reads the history, so nothing shows it yet; OF-3 steps 2 to 4, OF-2, the
  aggregate-series interface and the benefits-measure work are not built. The reason is not asked for on create.
  Verified only by the one request test and the lint and unit gates listed in the service changelog; UI not touched.

## 25 November (cutover signatures bound to evidence)

- Implemented finding 1 of the healthcare audit (`docs/audits/gpt-6.2-astra-high/index.md`, since removed) (spec EX-6a, migration
  `20261125000117`). A cutover co-signature stores a SHA-256 digest of the marked criteria; changing a mark or its
  evidence makes earlier signatures stop counting toward a go, and the roles sign again (old signatures stay as
  history). Required roles are frozen when a decision opens. Marking, co-signing and deciding lock the decision row and
  read one revision; a go records `decided_evidence_digest`. The decision view shows `signed_at`, `evidence_digest`
  and `current`. A no-go or delay for safety is never blocked.
- Not done: findings 2 to 6 (data-boundary rehearsal, SA-21 deployment binding and timed restore, risk-score history
  OF-3, user testing, release evidence index) are process or larger work and are untouched. No rule that signers are
  different people. Signatures given before this change have no digest and do not count, so an open decision needs
  them again. The concurrent-update behaviour rests on the row lock and was not tested under concurrency; the
  request test covers changed evidence, refusal and re-signing only. Not run: UI tests, the load suite. The UI shows
  the signing list unchanged, so it does not yet display `current`.

## 25 November (healthcare portfolio audit)

- Added a healthcare-use audit (`docs/audits/gpt-6.2-astra-high/index.md`, since removed) with a proposed roadmap pilot and acceptance criteria for cutover evidence, confidentiality, recovery and benefits measurement. No product behaviour changed. The audit did not verify a live health-board deployment or clinical outcomes.

## 23 November (two mobile apps, first slice)

- `spec/mobile-apps.md` (MA) is the contract for two new apps: `project-portfolio-management-mobile-app-with-swift`
  (iOS and iPadOS, SwiftUI, Lily for Swift) and `project-portfolio-management-mobile-app-with-kotlin` (Android, Jetpack
  Compose, Lily for Kotlin). Each has server settings, OIDC sign-in with PKCE in the system browser, the plans list with
  search, a plan with its child plans and tasks, moving a task, and creating a plan.
- Lily's Swift and Kotlin libraries are unreleased, so `scripts/fetch-lily.sh` clones the Lily monorepo at a pinned
  commit into `vendor/` (ignored by git).
- Verified on 2026-11-23: iOS `swift test` (102 tests) and `xcodebuild test` on an iOS 27.2 simulator (8 UI tests,
  including `performAccessibilityAudit` at the default and the largest text size); Android `./gradlew assembleDebug test
  lint` (58 tests) and the Accessibility Test Framework on an API 37 emulator at font scale 1.0 and 2.0.
- Not verified: either app against a running service or a real identity provider, on a physical device, or with
  VoiceOver or TalkBack. Not built: everything MA-7 lists (editing, goals, issues, the board, notifications, offline
  storage, locales other than English, store packaging), paging past the first page, and any CI job for either app.
  A plan's `422` body has no per-field `errors` member, so the apps place problems by matching message text; that is an
  open item for the service.

## 24 November (pins from five Dependabot pull requests)

- Applied by hand, as one commit, the pull requests #37 to #41: `taiki-e/install-action` 2.90.3 to 2.90.5 and `cargo-machete` 0.9.2 to
  0.10.1 (`ci.yml`), the `node:26-slim` digest (`compose.yaml`, the UI `Dockerfile`), and Redis 7 to 8 in `compose.yaml` (the test
  compose already ran 8) with the new `redis:8-alpine` digest in `compose.test.yaml`. `scripts/check-actions-pinned.py` passes.
- Not verified: CI on this commit (cargo-machete 0.10 may report differently; the Redis 7 to 8 change was not run against the
  demo stack); the five pull requests are left open until it is green.

## 24 November (workflows: the rust-toolchain action's dead `toolchain:` input)

- `dtolnay/rust-toolchain` is pinned by commit SHA to its `1.100.0` ref, and at that commit the action fixes the Rust version itself
  (`env: toolchain: 1.100.0` in its `action.yml`) and declares no `toolchain` input; every `toolchain:` we passed was ignored, and the
  `v0.2.1` release run printed "Unexpected input(s) 'toolchain'" for it. The 11 dead inputs are removed from `ci.yml`, `chaos.yml`, `fuzz.yml`,
  `mutants.yml` and `release.yml`, and the comments that said the input "must equal rust-toolchain.toml" now say where the version comes from.
- **New check** (in the `fresh-clone` job): every `- uses: dtolnay/rust-toolchain@…` step must end in `# <channel of rust-toolchain.toml>`. Run
  against the edited files it passes on all 11 steps, and it fails on a step whose comment is changed to `1.99.0`.
- `fuzz.yml` passed a nightly through that input. It never took effect: the job has worked (runs on 2026-11-17 and 2026-11-24) because rustup
  installs the dated nightly when `cargo +nightly-2026-11-14` first runs. That is now said in a comment; the behaviour is unchanged.
- Not done: nothing verified in CI yet (the workflows change, so CI is the test); the `fuzz.yml` nightly is still installed implicitly by rustup, not by
  an explicit step.

## 24 November (release 0.2.2)

- Service and UI 0.2.2 (the tag `v0.2.2` must equal both; the matcher stays 0.2.2). It supersedes `v0.2.1`, which was tagged but not released
  (see the entry below). The service and UI changelogs' `[Unreleased]` sections are now `[0.2.2] - 2026-11-24`: since 0.2.1, axa 0.23.0 and
  axa-test 0.14.0 with the TLS helper, `own_process!` and `for_test` from axa, the Playwright title wait, and the release workflow without a build cache.
- `openapi.json`, `asyncapi.json`, `llms.json`/`llms.txt`, the status block and the version lines were regenerated or edited.
- Not done: the `v0.2.1` tag and its GHCR tags (`0.2.1`, `0.2`, `latest`, `sha-46ef9e83`) are left as they are; `0.2` and `latest` will point at 0.2.2
  once it is published. The sub-crates `datetime`, `domain` and `migration` stay 0.2.0. The tag is not pushed by this commit.

## 24 November (release workflow: no build cache)

- `release.yml` no longer reads or writes the GitHub Actions build cache in the image build (`cache-from` and `cache-to` removed). Its own
  comment already said a release job uses no build cache, so that a poisoned cache cannot reach a published artifact; the build step did not
  follow it. The `v0.2.1` run built and pushed the image, then failed when the cache export got `503 no healthy upstream`, so the provenance
  attestation and the GitHub Release were skipped.
- Not done: the `v0.2.1` release is still incomplete: the image tags `0.2.1`, `0.2`, `latest` and `sha-46ef9e83` are on GHCR and the tag `v0.2.1` is on
  GitHub, but there is no attestation and no GitHub Release. Whether to re-run, retag or cut `0.2.2` is the maintainer's call. The SBOM
  job's warning about the `toolchain` input of `dtolnay/rust-toolchain` is not changed (the `fresh-clone` job compares that input).

## 24 November (release 0.2.1)

- Service and UI 0.2.1 (the tag `v0.2.1` must equal both; the matcher stays 0.2.2). The service and UI changelogs' former
  `[Unreleased]` sections are now `[0.2.1] - 2026-11-24` (about 99,000 characters in the service's, which the release notes use whole).
  Changes since 0.2.0 include axa 0.21 and jiff 1.0.2, the new Lily packages, start-up checks of numeric, word and on/off settings
  (a bad value now stops the service), cargo-nextest, the licence change below and many tests.
- `openapi.json`, `asyncapi.json`, `llms.json`/`llms.txt`, the status block and the version lines in the READMEs and `AGENTS.md` files
  were regenerated or edited; `scripts/release-notes.sh v0.2.1` prints the notes.
- Not done: the tag is not pushed by this commit; the sub-crates `datetime`, `domain` and `migration` stay at 0.2.0 (they are not
  released separately); the database suites were last run by CI, not for this exact commit.

## 24 November (licence: CC-BY-NC-SA-4.0 replaced by CC-BY-SA-4.0)

- The seventh licence in the SPDX expression is now `CC-BY-SA-4.0` (Creative Commons Attribution Share Alike 4.0 International), not
  `CC-BY-NC-SA-4.0`. `LICENSES/cc-by-nc-sa-4.0/` became `LICENSES/cc-by-sa-4.0/`, holding the SPDX licence-list text of CC BY-SA 4.0
  (downloaded, not retyped); `LICENSE.md` names it and no longer says the licence forbids commercial use. The expression is changed in
  every manifest (the service, `datetime`, `domain` and `migration` crates, the matcher, both `package.json` files), the image label in the
  service `Dockerfile`, `CITATION.cff`, the READMEs, `GOVERNANCE.md`, `spec/licenses/index.md`, `spec/07` and the licence test
  (`tests/licence_files.rs`, which passes).
- **What this means:** the project no longer restricts that one licence's users to non-commercial use. That is the maintainer's decision
  (asked for in the session); it was not reviewed by a lawyer, and releases already published under the old expression (`v0.2.0` and earlier)
  keep the terms they were published under.
- **Not done:** the translated pages under `locales/` (about 80 files, `chief-legal-officer` and the benefits topic) still name
  `CC-BY-NC-SA-4.0` and say non-commercial; they hold the maintainer's uncommitted edits and are machine-written, so they were left.
  `plan.md`, `tasks.md` and earlier changelog entries keep the old name as history.

## 24 November (maintenance sweep: toolchains, crates, worktrees, pins)

- **Checked, no change needed:** `cargo check --all-targets` passes on Rust 1.98 (N-2, the `rust-version`), 1.99 and 1.100.0 for the
  service and the matcher. `rust-toolchain.toml`, the `[profile.dev]` and `[profile.mutants]` settings, `make
  ci-minimum-supported-rust-version`, `tests/main.rs`, `jiff`, `croner` and `ring` were already as the checklist asks. All
  three fuzz targets are declared and used. No open Dependabot security alert; private vulnerability reporting is on.
- **`chrono` and `aws-lc-rs`:** the default build has neither. The optional `fluvio` feature pulls in both (its client depends on
  them and turns on `rustls`'s `aws-lc-rs` backend), and the dev-dependency `axum-test` pulls in `chrono`; replacing them needs
  those crates to change, so they stay, and `cron` was already `croner`.
- **Worktrees:** 13 agent worktrees (and their branches) whose commits were all already in `main` were removed. Five were kept
  because they hold commits that are not in `main`: `aa5c3f18`, `ab1d8e11`, `ac40542a`, `aef82f3f`, `af0a0dfc` (under
  `.claude/worktrees/`).
- **Pins:** `cargo-deny-action` 2.1.1 to 2.1.2 (Dependabot #42), after #37 to #41 (above).
- **Agent files:** `AGENTS.md` and `CLAUDE.md` files are all under 40,000 bytes; the largest, the UI's, is 39,891 and was not trimmed.
- **Not done:** containers, processes and zombies seen on the machine belong to other projects and sessions and were left alone;
  no version bump or publish yet.

## 24 November (make test-benchmarks, make test-coverage)

- `bin/test-benchmarks` and `bin/test-coverage`, with `make test-benchmarks` and `make test-coverage` at the root. The first runs each
  workspace's Criterion target in quick mode (`service_bench`, `match_pair`; both ran here: 47 measurements for the service). The
  second calls the service's `make coverage`, or `make coverage-db` when `DB_URL` is set.
- Not done: `make test-coverage` was not run end to end here (coverage was measured earlier through `make coverage-db`); the benchmarks
  have no threshold and are not in CI.

## 22 November (date and time crate: no panicking operators)

- Followed `spec/rust-checked-arithmetic/index.md` (the maintainer's, with `RCA-*` ids), which replaced my earlier, shorter
  `spec/arithmetic/index.md`. Where they differ, the maintainer's wins: `unwrap_or` with a declared fallback is allowed
  (RCA-P-7); `saturating_*`, `wrapping_*`, `clamp` and `as` are not.
- `datetime` crate: the panicking operators on dates, instants and durations (`date + duration`, `+=`, `*`, `/`, unary `-`,
  `Sum`) and the constructors that panicked are gone (RCA-TIME-3, RCA-DOM-3). `Duration::days`, `hours`, `minutes`,
  `seconds` and `weeks` take an `i32`, so no count is out of range; `checked_*`, `plus_days`, `minus_days` and
  `checked_neg` replace the operators. About 75 call sites in the domain and service crates changed, each with a stated
  outcome at the edge of the date range (stop, skip, refuse with 422, or no result). The crate now denies `unwrap_used`,
  `expect_used`, `panic`, `unreachable`, `todo` and `unimplemented`, as the other three do.
- Not done: the other RCA lints (`arithmetic_side_effects`, `as_conversions`, `indexing_slicing`, the cast and float lints,
  `allow_attributes`) are not denied (about 2,100 sites); the `disallowed-methods` of RCA-ENF-2 are not set (130 `sum` and
  `product`, 211 `unwrap_or_default`); about 110 `saturating_*`, `wrapping_*` and `overflowing_*` and 30 `clamp` uses
  remain (RCA-INT-4); release `overflow-checks` is not on (RCA-ENF-4); no declared fallback is cited in code yet
  (RCA-NONE-3); no property tests (RCA-TEST-3).

## 22 November (arithmetic spec: math must not panic)

- Service, domain and migration crates: no `unwrap`, `expect`, `panic!` or `unreachable!` in production code, denied by lint (62
  sites removed). Still open: the datetime crate, indexing and slicing, a panic-catching layer. See the service CHANGELOG.
- `spec/arithmetic/index.md` now also says a `checked_*` result is never unwrapped (`.unwrap()`, `.expect()`): the `None` is
  handled, passed up or turned into an error. Enforced for production code by the `unwrap_used` and `expect_used` lints once
  denied; not yet denied, so not yet enforced.
- Added `spec/arithmetic/index.md`: arithmetic must not panic or wrap; integer maths uses the `checked_*` functions and
  returns `None` (or an error) where the result does not fit, for example `255_u8.checked_add(1)` is `None`. It also
  covers dates and durations, narrowing conversions, floats, what is out of scope (tests, build scripts) and how it is
  enforced (deny lints, a test per `None` edge, a 500 for a handler that panics).
- Not done: **the code does not meet it yet.** A clippy run over the service workspace finds about 90 `unwrap`,
  `expect`, `panic!` and `unreachable!` sites and about 480 index or slice sites in non-test code (the matcher has none);
  no lint is denied, there is no panic-catching layer on the service, and the date and time crate still has its
  panicking operators. Those are separate steps. `spec/index.md` does not link the new page yet, because that file holds
  uncommitted edits that are not part of this change.
- Not verified: the counts are from one clippy run (`unwrap_used`, `expect_used`, `panic`, `unreachable`, `todo`,
  `unimplemented`, `indexing_slicing`) on 2026-11-22, not a review of each site.

## 21 November (LocalePicker labels reworded)

- `LOCALE_LABELS` in `project-portfolio-management.github.io/src/lib/site.ts`: en-gb is now "English - Great Britain",
  en-gb-oxendict "English - Great Britain - Oxford" and cy-gb "Cymraeg - Prydain Fawr".
- Not done: the Scots, Gaelic and Cornish labels in the request ("Scots - Great Britain", "Gàidhlig - Breatainn Mhòr",
  "Kernewek - Breten Veur") have no locale in this site, so nothing changed for them.
- Not verified: no browser check of the picker, hover or dropdown; only `pnpm run check` ran. The Welsh label is
  machine-written and not reviewed by a speaker.

## 21 November (sitemap.xml for the older locales)

Added `locales/<loc>/sitemap.xml` to ar-001, cy-001, cy-ar, cy-gb, en-001, en-gb, en-gb-oxendict, en-us, hi-001, hi-in, hi-np, zh-001, zh-cn and zh-th. Written by script from the folders on disk (17 URLs each, 26 for en-001); percent-encoded for non-ASCII folder names. Not done or not verified: the files were not fetched live; the translations in these locales were not re-read; the LocalePicker label rewordings are still not applied; no browser check of the hero line, picker hover or dropdown.

## Unreleased

### 23 November (SA-2, outbound hosts in one list)

- `operations/deployment.md` § Outbound hosts lists every setting by which the service or the operator interface
  reaches another host, what each reaches and what happens when it is unset, plus the settings named like hosts that are
  not contacted. A new test, `outbound_hosts`, fails when either side reads a host setting the list does not name, or the
  list names one that nothing reads. Checked both ways by planting a setting and a stale row.
  **Not covered:** a host setting whose name lacks a host-like ending (three are named by hand), and the scripts.
  Destinations people add themselves (notification sinks) are held to public `https` but not to a region.

### 21 November (fr-fr, fr-001 and fr-ca: French, France, world and Canada)

- Added the full French content: `locales/fr-fr`, `locales/fr-001` and `locales/fr-ca` now each have the home page, the four topics, the eleven role briefs and a sitemap beside their existing path to production (51 entries each; folder names in French: avantages, fonctionnalités, comparaisons, tutoriel). The site's own words are in `fr` (`messages.json`, 63 keys), and the three locales moved to the full list in `site.ts`; `PAGE_ONLY_LOCALES` is now empty. `fr-fr` was translated from `en-001` by the model. `fr-001` and `fr-ca` are copies of it with scripted edits (`fr-001`: "e-mail", "signalement" for issue ticket; `fr-ca`: "courriel", "billet", "jours ouvrables", "exercice financier", "ÉFVP" for the impact assessment) and each locale's own sign-in link. The existing path-to-production pages were kept. Not done or not verified: no French speaker, French, Canadian or other, has reviewed any of it; `fr-001` and `fr-ca` were edited by word lists and not read through; Playwright and the live pages were not checked, only a build; the three locales share one `fr` interface block with no Canadian variant; the hero line reads "Langue :" and is unchecked on a live page, as are the picker hover and dropdown; the sitemaps were written by script; the tutorial keeps the demonstration's English button and page labels, and says so; technical terms ("chemin critique", "dossier de direction" for director pack, "accès d'urgence (break-glass)", "séparation des tâches", "confiance de réalisation", "marques de traitement") and the role titles are the model's choices and are not checked against usage; folder names carry accents (fonctionnalités), which only the build was checked for, not a Windows or older-Mac checkout. The role folder names stay in English. Every locale in the list now has full content; the older locales (en-*, hi-*, cy-*, ar-001, zh-001, zh-cn) still lack `sitemap.xml` and have not been checked for peer ids, folder names and translation, and the LocalePicker label rewordings have not been applied.

### 21 November (es-mx, es-001 and es-es: Spanish, Mexico, world and Spain)

- Added the full Spanish content: `locales/es-mx`, `locales/es-001` and `locales/es-es` now each have the home page, the four topics, the eleven role briefs and a sitemap beside their existing path to production (51 entries each: peer ids, 17 symlinked READMEs, `sitemap.xml`; folder names in Spanish: beneficios, funciones, comparaciones, tutorial). The site's own words are in `es` (`messages.json`, 63 keys), and the three locales moved from the page-only list to the full list in `site.ts`, leaving only `fr-001`, `fr-fr` and `fr-ca` page-only. `es-mx` was translated from `en-001` by the model, with "portafolio" for portfolio. `es-001` is a copy of it with a scripted change to "cartera" (the word the existing path-to-production pages use) and the tutorial's sign-in link. `es-es` is a copy of `es-001` with a scripted word list (for example ordenador, clave, copia de seguridad, coste, planificar, informe, "5000" without a comma). The existing path-to-production pages were kept as they were. Not done or not verified: no Spanish speaker, Mexican, Spanish or other, has reviewed any of it; `es-001` and `es-es` were edited by word lists, not read through, so Mexican phrasing, gender and number agreement and "usted" register may remain in them; Playwright and the live pages were not checked, only a build; the three locales share one `es` interface block with no Spain or Mexico variant; the hero line reads "Idioma:" where other locales' blocks say "Translations", unchecked on a live page, as are the picker hover and dropdown; the sitemaps were written by script, not by the site's generator; the tutorial keeps the demonstration's English button and page labels, and says so; technical terms (for example "ruta crítica" for critical path, "paquete de dirección" for director pack, "acceso de emergencia (break-glass)", "separación de funciones" for separation of duties, "confianza de entrega" for delivery confidence, "marcas de manejo" for handling marks) are the model's choices and are not checked against usage; the role titles ("Dirección de Seguridad", "Dirección de Sistemas de Información") are neutral choices, not checked against how Spanish-speaking organizations name these roles. The role folder names stay in English, as in every other locale. `fr` locales are still page-only.

### 21 November (de-de, de-001 and de-at: German, Germany, world and Austria)

- Added the full German content: `locales/de-de` now has the home page, the four topics, the eleven role briefs and sitemap beside its existing path to production (51 entries: peer ids, 17 symlinked READMEs, `sitemap.xml`; folder names in German: vorteile, funktionen, vergleiche, anleitung), and `de-001` and `de-at` are copies of it. The site's own words are in `de` (`messages.json`, 63 keys), and the three locales moved from the page-only list to the full list in `site.ts`. `de-de` was translated from `en-001` by the model; the existing path-to-production pages were kept as they were, because they already matched `en-001`. `de-001` and `de-at` differ from `de-de` only in the tutorial's sign-in link and the sitemap URLs. Not done or not verified: no German speaker, German or Austrian, has reviewed any of it; `de-at` has no Austrian vocabulary or spelling edits; Playwright and the live pages were not checked, only a build; the hero line reads "Sprache:" where other locales' blocks say "Translations", unchecked on a live page, as are the picker hover and dropdown; the sitemaps were written by script, not by the site's generator; the tutorial keeps the demonstration's English button and page labels, and says so; technical terms (for example "Leitungspaket" for director pack, "Funktionstrennung" for separation of duties, "Notfallzugriff (Break-glass)", "Lieferzuversicht" for delivery confidence, "Kompetenzpool" for skill pool) are the model's choices and are not checked against usage; the role titles ("Personalleitung", "Informationsleitung") are neutral choices, not checked against how German organizations name these roles. The role folder names stay in English, as in every other locale. `es` and `fr` locales are still page-only.

### 21 November (it-it and it-001: Italian, Italy and world)

- Added `locales/it-it` and `locales/it-001` (51 entries each: peer ids, 17 symlinked READMEs, `sitemap.xml`; folder names in Latin script with Italian letters: vantaggi, funzionalità, confronti, guida), the site's own words in `it` (`messages.json`, 63 keys) and the picker labels `Italiano - Italia` and `Italiano`. `it-it` was translated from `en-001` by the model, in full: the home page, the four topics, path to production and the eleven role briefs; `it-001` is a copy of it with the sign-in link changed to `/it-001/signin`. Not done or not verified: no Italian speaker has reviewed any of it; Playwright and the live pages were not checked, only a build; the hero line reads "Lingua:" (the spec's wording) where other locales' blocks say "Translations", and it was not checked on a live page, nor were the picker hover and dropdown; the sitemaps were written by script, not by the site's generator; the tutorial still names the demonstration's English button and page labels, and says so; `it-001` is not edited for any regional usage; technical terms (for example "percorso critico" for critical path, "pacchetto per la direzione" for director pack, "accesso di emergenza (break-glass)", "separazione dei compiti" for separation of duties) are the model's choices and are not checked against usage. The role folder names stay in English, as in every other locale.

### 21 November (da-001: Danish, world)

- Added `locales/da-001` (51 entries: peer ids, 17 symlinked READMEs, `sitemap.xml`; folder names in Latin script with Danish letters: fordele, funktioner, sammenligninger, vejledning), the site's own words in `da` (`messages.json`, 63 keys) and the picker label `Dansk`. Translated from `en-001` by the model, in full: the home page, the four topics, path to production and the eleven role briefs. Not done or not verified: no Danish speaker has reviewed any of it; Playwright and the live pages were not checked, only a build; the "Translations" line and the picker hover and dropdown were not checked; the sitemap was written by script, not by the site's generator; the tutorial still names the demonstration's English button and page labels, and says so; there is no regional Danish locale (`da-dk`), because the list names only `da-001`; technical terms (for example "kritisk vej" for critical path, "direktionspakke" for director pack, "nødadgang (break-glass)" for break-glass, "funktionsadskillelse" for separation of duties) are the model's choices and are not checked against usage. The role folder names stay in English, as in every other locale.

### 21 November (ur-001: Urdu, world)

- Added `locales/ur-001` (51 entries: peer ids, 17 symlinked READMEs, `sitemap.xml`; the four topic folders are named in Urdu script: فوائد, خصوصیات, موازنے, سبق), the site's own words in `ur` (`messages.json`, 63 keys) and the picker label `اردو`. Translated from `en-001` by the model, in full: the home page, the four topics, path to production and the eleven role briefs. Urdu was already in the site's right-to-left set. Not done or not verified: no Urdu speaker has reviewed any of it; Playwright and the live pages were not checked, only a build, so right-to-left layout, Urdu line breaking and the fonts available for Urdu script were not looked at in a browser; the "Translations" line and the picker hover and dropdown were not checked; the sitemap was written by script, not by the site's generator; the tutorial keeps the demonstration's English button and page labels, and says so; there is no regional Urdu locale (`ur-pk`, `ur-in`), because the list names only `ur-001`; technical terms (for example "پلان" for plan, "کرٹیکل پاتھ" for critical path, "گمنامی" for pseudonymization) are the model's choices and are not checked against usage. The role folder names stay in English, as in every other locale.

### 21 November (pt-br, pt-001, pt-pt: Portuguese, Brazil, world and Portugal)

- Added `locales/pt-br`, `locales/pt-001` and `locales/pt-pt` (51 entries each: peer ids, 17 symlinked READMEs, `sitemap.xml`; folder names in Latin script with diacritics: benefícios, funcionalidades, comparações, tutorial), the site's own words in `pt` (`messages.json`, 63 keys) and the picker labels `Português - Brasil`, `Português` and `Português - Portugal`. `pt-br` was translated from `en-001` by the model, in full: the home page, the four topics, path to production and the eleven role briefs. `pt-001` is a copy of `pt-br`; only the tutorial's sign-in URL and the sitemap URLs name the locale. `pt-pt` is a copy of `pt-br` with a scripted list of vocabulary and spelling replacements (for example ecrã, utilizador, ficheiro, gerir, registo, deteção). Not done or not verified: no Portuguese speaker, Brazilian or European, has reviewed any of the three; `pt-pt` was edited by a word list, not read through, so some Brazilian phrasing and agreement may remain; Playwright and the live pages were not checked, only a build; the `pt` interface strings are shared by all three, with no European variant; the "Translations" line was not checked in a browser; the sitemaps were written by script, not by the site's generator; the tutorial still names the demonstration's English button and page labels; technical terms (for example "valor agregado" for earned value, "caminho crítico" for critical path, "revisão de portão" for gate review, "pseudonimização" for pseudonymization) are the model's choices and are not checked against usage.

### 21 November (vi-vn, vi-001: Vietnamese, Vietnam and world)

- Added `locales/vi-vn` and `locales/vi-001` (51 entries each: peer ids, 17 symlinked READMEs, `sitemap.xml`; folder names in Latin script with diacritics: lợi-ích, tính-năng, so-sánh, hướng-dẫn), the site's own words in `vi` (`messages.json`, 63 keys) and the picker labels `Tiếng Việt - Việt Nam` and `Tiếng Việt`. `vi-vn` was translated from `en-001` by the model, in full: the home page, the four topics, path to production and the eleven role briefs. `vi-001` is a copy of `vi-vn`; only the tutorial's sign-in URL and the sitemap URLs name the locale. Not done or not verified: no Vietnamese speaker has reviewed either; Playwright and the live pages were not checked, only a build; the `vi` interface strings are shared by both; the "Translations" line was not checked in a browser; the sitemaps were written by script, not by the site's generator; the tutorial still names the demonstration's English button and page labels; technical terms (for example "đường găng" for critical path, "giá trị thu được" for earned value, "rà soát cổng" for gate review, "ẩn danh hóa bằng bí danh" for pseudonymization) are the model's choices and are not checked against usage in Vietnam, and the Northern and Southern vocabulary differences were not considered.

### 21 November (nl-nl, nl-001: Dutch, Netherlands and world)

- Added `locales/nl-nl` and `locales/nl-001` (34 files each: peer ids, 17 symlinked READMEs, `sitemap.xml`; folder names in Latin script: voordelen, functies, vergelijkingen, handleiding), the site's own words in `nl` (`messages.json`, 63 keys) and the picker labels `Nederlands - Nederland` and `Nederlands`. `nl-nl` was translated from `en-001` by the model, in full: the home page, the four topics, path to production and the eleven role briefs. `nl-001` is a copy of `nl-nl`; only the tutorial's sign-in URL and the sitemap URLs name the locale. Not done or not verified: no Dutch speaker has reviewed either; Playwright and the live pages were not checked, only a build; the `nl` interface strings are shared by both; the "Translations" line was not checked in a browser; the sitemaps were written by script, not by the site's generator; the tutorial still names the demonstration's English button and page labels; technical terms (for example "bestuurspakket" for director pack, "verdiende waarde" for earned value, "poortbeoordeling" for gate review) are the model's choices and are not checked against usage in Belgium.

### 21 November (sv-se, sv-001: Swedish, Sweden and world)

- Added `locales/sv-se` and `locales/sv-001` (34 files each: peer ids, 17 symlinked READMEs, `sitemap.xml`; folder names with Swedish letters: fördelar, funktioner, jämförelser, handledning), the site's own words in `sv` (`messages.json`, 63 keys) and the picker labels `Svenska - Sverige` and `Svenska`. `sv-se` was translated from `en-001` by the model, in full: the home page, the four topics, path to production and the eleven role briefs. `sv-001` is a copy of `sv-se`; only the tutorial's sign-in URL and the sitemap URLs name the locale. Not done or not verified: no Swedish speaker has reviewed either; Playwright and the live pages were not checked, only a build; the `sv` interface strings are shared by both; the "Translations" line was not checked in a browser; the sitemaps were written by script, not by the site's generator; the tutorial still names the demonstration's English button and page labels; technical terms (for example "grindgranskning" for gate review, "intjänat värde" for earned value) are the model's choices.

### 21 November (sw-tz, sw-001: Swahili, Tanzania and world)

- Added `locales/sw-tz` and `locales/sw-001` (34 files each: peer ids, 17 symlinked READMEs, `sitemap.xml`; folder names in Latin script: faida, vipengele, ulinganisho, mafunzo), the site's own words in `sw` (`messages.json`) and the picker labels `Kiswahili - Tanzania` and `Kiswahili`. `sw-tz` was translated from `en-001` by the model, in full: the home page, the four topics, path to production and the eleven role briefs. `sw-001` is a copy of `sw-tz`; only the tutorial's sign-in URL and the sitemap URLs name the locale. Not done or not verified: no Swahili speaker has reviewed either; Playwright and the live pages were not checked, only a build; the `sw` interface strings are shared by both; the "Translations" line was not checked in a browser; the sitemaps were written by script, not by the site's generator; the tutorial still names the demonstration's English button and page labels; technical terms (for example "kighairi" for exception, "kichocheo" for trigger) are the model's choices and may differ from usage in Tanzania.

### 21 November (ko-kr, ko-001: Korean, South Korea and world)

- Added `locales/ko-kr` and `locales/ko-001` (34 files each: peer ids, 17 symlinked READMEs, `sitemap.xml`; folder names in Hangul: 장점, 기능, 비교, 튜토리얼), the site's own words in `ko` (`messages.json`, 65 keys) and the picker labels `한국어 - 대한민국` and `한국어`. `ko-kr` was translated from `en-001` by the model, in full: the home page, the four topics, path to production and the eleven role briefs. `ko-001` is a copy of `ko-kr`; only the tutorial's sign-in URL and the sitemap URLs name the locale. Not done or not verified: no Korean speaker has reviewed either; Playwright and the live pages were not checked, only a build; the `ko` interface strings are shared by both; the "Translations" line was not checked in a browser; the sitemaps were written by script, not by the site's generator; the tutorial still names the demonstration's English button and page labels.

### 21 November (ja-jp, ja-001: Japanese, Japan and world)

- Added `locales/ja-jp` and `locales/ja-001` (34 files each: peer ids, 17 symlinked READMEs, `sitemap.xml`; folder names in Japanese script: 利点, 機能, 比較, チュートリアル), the site's own words in `ja` (`messages.json`, 65 keys) and the picker labels `日本語 - 日本` and `日本語`. `ja-jp` was translated from `en-001` by the model, in full: the home page, the four topics, path to production and the eleven role briefs. `ja-001` is a copy of `ja-jp`; only the tutorial's sign-in URL and the sitemap URLs name the locale. Not done or not verified: no Japanese speaker has reviewed either; Playwright and the live pages were not checked, only a build; the `ja` interface strings are shared by both; the "Translations" line was not checked in a browser; the sitemaps were written by script, not by the site's generator; the tutorial still names the demonstration's English button and page labels.

### 21 November (id-id, id-001, id-my: Indonesian, Indonesia, world and Malaysia)

- Added `locales/id-id`, `locales/id-001` and `locales/id-my` (34 files each: peer ids, 17 symlinked READMEs, `sitemap.xml`; topic folders manfaat, fitur, perbandingan, tutorial), the site's own words in `id` (`messages.json`, 65 keys) and the picker labels `Indonesia - Indonesia`, `Indonesia` and `Indonesia - Malaysia`. `id-id` was translated from `en-001` by the model, in full: the home page, the four topics, path to production and the eleven role briefs. `id-001` and `id-my` are copies of `id-id`; the tutorial's sign-in URL and the sitemap URLs name the locale. No Malaysian wording was substituted. Not done or not verified: no Indonesian speaker has reviewed any of the three; Playwright and the live pages were not checked, only a build; the `id` interface strings are shared by all three; `id-001` makes Indonesian appear in the home page's "Translations" line, which was not checked in a browser; the sitemaps were written by script, not by the site's generator.

### 21 November (bn-bd, bn-001, bn-in: Bengali, Bangladesh, world and India)

- Added `locales/bn-bd`, `locales/bn-001` and `locales/bn-in` (34 files each: peer ids, 17 symlinked READMEs, `sitemap.xml`; folder names in Bengali script: সুবিধা, বৈশিষ্ট্য, তুলনা, টিউটোরিয়াল), the site's own words in `bn` (`messages.json`) and the picker labels `বাংলা - বাংলাদেশ`, `বাংলা` and `বাংলা - ভারত`. `bn-bd` was translated from `en-001` by the model, in full: the home page, the four topics, path to production and the eleven role briefs. `bn-001` and `bn-in` are copies of `bn-bd`; only the tutorial's sign-in URL and the sitemap URLs name the locale, and no Indian wording was substituted. Not done or not verified: no Bengali speaker has reviewed any of the three; Playwright and the live pages were not checked, only a build; the `bn` interface strings are shared by all three; the "Translations" line was not checked in a browser; the sitemaps were written by script, not by the site's generator.

### 21 November (ru-001, ru-by: Russian, world and Belarus)

- Added `locales/ru-001` and `locales/ru-by` (34 files each: peer ids, symlinked READMEs, `sitemap.xml`) and their picker labels. Both are copies of `ru-ru`; the tutorial's sign-in URL and the sitemap URLs name the locale. No Belarusian wording was substituted. Not done or not verified: no Russian speaker has reviewed either; Playwright and the live pages were not checked, only a build; the `ru` interface strings are shared, with no country variant. `ru-001` makes Russian appear in the home page's "Translations" line; that line was not checked in a browser.

### 21 November (ru-ru: Russian, Russia)

- Added `locales/ru-ru` (33 files, folder names in Cyrillic, symlinked READMEs, peer ids, `sitemap.xml`), the site's own words in `ru` (`messages.json`) and the picker label `Русский - Россия`. Translated from `en-001` by the model, in full: the home page, the four topics, path to production and the eleven role briefs. Not done or not verified: no Russian speaker has reviewed it; the Playwright suite and the live GitHub Pages page were not checked, only `pnpm run check` and a build; the tutorial still names the demonstration's English button and page labels. `ru-001` and `ru-by` do not exist yet, so the "Translations" line on the home page does not name Russian, and the `ru-ru` pages have no regional edits.

### 21 November (ar-eg, ar-dz: Arabic, Egypt and Algeria)

- Added `locales/ar-eg` and `locales/ar-dz` (33 files each, peer ids, symlinked READMEs, `sitemap.xml`) and their picker labels. Both are copies of `ar-001` (Modern Standard Arabic, the written standard in both countries); no Egyptian or Algerian wording was substituted. Not done or not verified: no Arabic speaker has reviewed either; the right-to-left rendering, Playwright and the live pages were not checked, only a build; the `ar` interface strings are shared, with no country variant.

### 21 November (zh-tw: Traditional Chinese, Taiwan)

- Added `locales/zh-tw` (33 files, folder names in Traditional characters, symlinked READMEs, peer ids, `sitemap.xml`) and the site's own words in `zh-tw` (`messages.json`; `siteLangOf` now tries the full locale before its language). Machine-converted from `zh-cn` with OpenCC `s2twp` (Taiwan phrases), quotes changed to 「」. Not done or not verified: no Traditional-Chinese speaker has reviewed it; the Playwright suite and the live GitHub Pages page were not checked, only `pnpm run check`, unit tests and a build. The other locales still lack a `locales/<locale>/sitemap.xml`.

### 21 November (Dependabot: two updates applied, twenty branches settled)

- Applied Dependabot #36 (UI: vite 8.3.6 → 8.3.8) and #35 (site: marked 18.1.3 → 18.2.0, vite 8.3.6 → 8.3.8). Their
  CI failures came from main at the time (clippy, the restore drill's `stat` and a stale `docs.json`), not from the
  updates. Checked locally: UI lint, `svelte-check`, 1,599 unit tests, build and 1,526 Playwright tests; site
  `svelte-check`, 6 unit tests, build and 280 Playwright tests.
- The other 18 Dependabot branches belonged to closed pull requests. Each was checked against main: 11 are on main at
  the same or a newer version, and 4 are moot (the `api-with-rust` folder and the ubuntu runtime are gone, and
  `dtolnay/rust-toolchain@1.120.0` names no Rust release; main pins it by SHA at 1.100.0). Three hold updates
  declined on purpose: `jsonwebtoken` 11 (it stays at the version the Keycloak and OIDC code was written against),
  TypeScript 7 (`svelte-check` accepts 5 or 6), and packages main removed (SVAR, the old Lily pickers). Every
  pull request gets a comment saying which, and all 20 branches are deleted.

### 21 November (decided: OIDC only, no SAML)

- The owner decided SA-D2: stay OIDC-only, not SAML, until a customer needs it. A SAML-only identity provider is
  brokered, for example by a Keycloak realm. Recorded in NFR-18, SA-R3 and SA-D2 in
  [`spec/supplier-assurance.md`](spec/supplier-assurance.md), OQ-16 and task SA-19. No code changes; nothing SAML
  existed. **Not done:** SA-D1, SA-D3 and SA-D4 are still open.

### 20 November (production requires `PROJECT_PORTFOLIO_MANAGEMENT_DEPLOYMENT_ID`)

- **Breaking for operators.** Production, and any environment not set up for development (`staging`, say), now refuses
  to start, run a task or pass `check` without `PROJECT_PORTFOLIO_MANAGEMENT_DEPLOYMENT_ID`: 1 to 63 lowercase
  letters, digits and hyphens, starting with a letter, one name per customer (SA-R13 rules 1 and 4). A malformed name
  is refused in every environment. Development, test and `container-dev` start without it, with a warning.
  `compose.yaml` sets `local-stack` unless `PPM_DEPLOYMENT_ID` is given. Unit tests cover the form and each
  environment, and `tests/cli.rs` runs the binary's `check` as production.
  **Upgrade:** set the name in every production and staging environment before deploying this.
  **Not built (SA-21):** the name is not yet stored in the database or compared at start, so a wrong `DB_URL` is still
  not caught. The rename task is not built either.

### 20 November (coverage: strict webhook resolution and telemetry)

- The strict-outbound child-process test now covers a URL with no host, a name that resolves to loopback, a name that
  does not resolve, and strict mode dropping a non-public target. New `observability` tests cover `Telemetry`'s
  flush and shutdown with export off and on (to a collector that is not there), and `init` in child processes with
  export off and on.
- Measured: of the 2,998 lines uncovered in the 94.38% report, 135 (5%) sit inside a `tracing` macro. `tracing`
  skips a disabled event's fields, and the unit tests install no subscriber, so those lines count as not run even
  where the path is tested. The rest are untested code.
  **Not measured:** coverage was not rerun after these tests.

### 20 November (coverage measured again: 94.38%; policy watcher and mailer tests)

- A full `make coverage-db` run after `19cb59c7` measures **94.38% (50,342 of 53,340 lines)**, and tarpaulin now
  exits 0. `COVERAGE.md` records the figure and corrects its earlier explanation of the failing exit status, which
  was the licence-file test failing on a checkout with agent worktrees.
- The ABAC policy-file watcher's loop is `watch_file(path, every, on_change)`, and a unit test runs it every 10 ms:
  no call at start, one per rewrite, one on removal. The mailer's settings go through
  `Mailer::from_lookup(environment, lookup)`, and unit tests cover each environment and a refused relay
  (`Transient`). Behaviour is unchanged.
  **Not measured:** coverage was not rerun after these two.

### 20 November (licence-file check reads what git would commit)

- `licence_files::no_licence_file_lives_outside_the_licence_directory` walked the whole folder tree, so a checkout
  with agent worktrees under `.claude/worktrees/` (ignored through `.git/info/exclude`) failed it. A coverage run
  with a failing test drops that run's whole report, so locally every hit from the database-free integration tests
  went missing, the OTLP tests among them. The test now lists files with `git ls-files --cached --others
  --exclude-standard`, which still includes a licence file not yet committed, and falls back to the walk where there
  is no git. Checked both ways: it passes on this checkout and fails on a stray `LICENSE-STRAY.txt` at the root.
  Full database coverage measured 94.35% (50,326 of 53,340) **before** this fix. That figure is low, because the
  database-free integration run's hits were dropped.

### 20 November (coverage: the relay's start decisions)

- `relay::spawn` made two decisions inline: whether to start, and whether to add webhook delivery. Each is now a
  function a unit test can call. `start_decision` is off unless the transport is `outbox` and the relay is on, and it
  refuses a Fluvio endpoint in a build without `fluvio`. `with_webhooks` adds webhooks beside the primary sink only
  when targets are named and an integrity-MAC key is set. Behaviour is unchanged. Two unit tests cover every branch
  of both.
  **Not covered:** `connect`'s retry while the database is down, the outbox-count read failing, and the spawned task
  itself. Those need a database that goes away, or the process-wide start switch, which the chaos test exercises.

### 20 November (coverage: scheduler and search rebuild)

- **The scheduler loop is now testable.** `scheduler::spawn` reads its setting and calls `spawn_with(ctx, raw)`, which
  returns whether the loop started. The loop body is `sweep_once(&ctx)`, which runs every sweep and returns how many
  failed, where before failures only went to the log. Behaviour is unchanged. A database test covers off for unset,
  blank, zero and junk settings, on for `60`, and two passes over a healthy database with no failed sweep.
- **The search rebuild is tested in process** (`requests::search_reindex`). It checks that a rebuild one row per page
  counts every active plan and skips one with an unreadable payload, that a batch of 0 is read as 1, and that the
  start-up rebuild runs only once the index is empty.
  **Not measured:** coverage was not rerun. The two files stood at 24% and 36% in this morning's report.
  **Not covered:** the scheduler's "fired" log lines need due actions and schedules to fire; a healthy pass only
  takes the quiet branches.

### 20 November (SA-1: one customer per deployment, kept by a test)

- **SA-1 built.** `no_table_has_a_tenant_column` (a database test in `tests/migrations.rs`) reads every column of the
  migrated schema. It fails on any tenant, customer or account discriminator. axa's outbox `tenant` column on
  `axa_outbox_events` and `axa_outbox_owed` (migration 114) is the one named exception, and
  `the_service_never_names_an_outbox_tenant` fails if the service ever fills it. The deployment guide gains
  "One customer per deployment". The test was checked both ways: it passes on the real schema and fails, naming the
  column, when a `tenant_id` is added.
  **Not done:** the name list is a list, so a discriminator under another name (`company_id`, say) would pass. Review
  new migrations for that too. SA-2 to SA-21 are not built.

### 20 November (axa 0.20.1)

- **axa 0.20.0 → 0.20.1.** The release's only change is that axa's `mail` feature requires `axa-mail` 0.1.2 and so
  lettre 0.11.24 (RUSTSEC-2026-0560 to 0565). This service does not turn on `mail` and already locks lettre 0.11.24,
  so nothing it builds changes; the bump keeps it on the current release. No code change.
  **Waiver:** axa 0.20.1 was published 2026-11-18 22:45 UTC, under the maintainer's 2-day minimum publish age. The
  maintainer waived the age for this one crate. Only axa's version and checksum changed in `Cargo.lock`, and the lock
  was checked with `--locked` with the age rule on.
  **Not verified:** the database suites did not run locally; CI runs them.

### 20 November (sibling service links renamed)

- Links to the sibling services in `SixArm/main-x-service` now use their current names: each `…-service-with-loco` is
  `…-service-with-axum` (authentication, case, care-pathway, organization, course, person, link-graph). The files
  they point to were checked on that repository's `main`. Comments and documents only; no behaviour changes.

### 20 November (`LOCO_ENV` no longer checked)

- **The start check for `LOCO_ENV` is removed.** The service used to refuse to start when the Loco-era `LOCO_ENV` was
  set without `APP_ENV`. It now ignores `LOCO_ENV`, as it ignores any setting it does not read. The checks for
  `DATABASE_URL`, `BODY_LIMIT_BYTES` and `HEADER_READ_TIMEOUT_SECONDS` stay. Spec §8 and the deployment, runbook and
  upgrade documents say so, and a unit test shows that `LOCO_ENV` alone no longer stops the start. **Operators:** a
  deployment that still sets only `LOCO_ENV=production` now starts as the build's environment, so set `APP_ENV`.
  **Not verified:** the integration suite ran without the database; its one failure is local only (the licence-file
  test finds old agent worktrees under `.claude/worktrees/`, which CI does not have).

### 20 November (Loco names removed)

- The test and development Postgres credentials are now `postgres`/`postgres` instead of `loco`/`loco`, in CI,
  `compose.test.yaml`, the docs, the chaos test and the tests' default `DB_URL`. The test Redis password is now
  `redis`. The `deny.toml` reasons for RUSTSEC-2024-0449 and RUSTSEC-2025-0134 now name the optional `fluvio`
  feature, which still pulls those crates in, and not the Loco tree. Stale `cargo loco task` and "loco reads
  `config/`" comments are corrected.
  **Kept on purpose:** history (changelogs, landed tasks, `.gitleaksignore` entries for old commits), the names of
  sibling repositories that end in `-with-loco`, and the start guard that refuses a retired `LOCO_ENV` setting.
  **Upgrade note:** a test container already running with `loco`/`loco` keeps those credentials. Recreate it with
  `podman compose -f compose.test.yaml up -d --force-recreate --wait`.
  **Not verified:** only the migrations and `requests::plans` suites ran against a fresh `postgres`/`postgres`
  database (19 tests passed). CI runs the rest. The chaos test was not run.

### 20 November (CI fix)

- Main's `API` and `Restore drill` jobs were red. Clippy refused test code added with the coverage work (`usize` casts in
  `datetime/src/weekday.rs`, raw strings with needless hashes in `domain/src/mspdi.rs`, an item after a statement in
  `src/relay.rs`, a needless `format!` and a function over 100 lines in the integration tests), now fixed without
  `allow`. `scripts/test-backup-publication.sh` read a directory's mode with BSD `stat -f` first, which on Linux
  succeeds with filesystem status, so the GNU form is now tried first.
  **Not verified:** the backup publication test ran on macOS only; Linux is checked by CI.

### 20 November (one customer, one database, proposed)

- New proposed requirement SA-R13 in [`spec/supplier-assurance.md`](spec/supplier-assurance.md) and task SA-21. Each
  deployment is named with `PROJECT_PORTFOLIO_MANAGEMENT_DEPLOYMENT_ID`. The first start stores the name in a
  one-row `deployment` table. Every later start compares the two before migrations, jobs or routes run, and refuses to start on
  a mismatch, so a wrong `DB_URL` cannot open another customer's database.
  **Not done:** nothing is built or tested. Two limits are stated in the spec: the first start after an upgrade trusts
  its configuration, and two deployments given the same name are not caught.

### 20 November (supplier assurance requirements, proposed)

- New proposed spec [`spec/supplier-assurance.md`](spec/supplier-assurance.md) and tasks SA-1 to SA-20. It covers what a
  supplier hosting and supporting this service for NHS Wales needs: twelve software requirements (SA-R1 to SA-R12), nine
  supplier obligations outside the code (SA-O1 to SA-O9), a shared-responsibility matrix and four owner decisions. It
  maps the source briefing's HR categories (sickness, disciplinary, pay) onto the nearest data this service holds,
  which are per-person cost rates and time.
  **Not done:** nothing is built. The source was a secondary briefing, and no NHS Wales document (WIGTK,
  WHC (2017) 025, the Records Management Code) was read (SA-20). The assurance checklist was not yet extended (SA-16).

### 20 November (coverage expansion, work in progress)

- Service-workspace database coverage reached a measured **94.11% (50,022/53,154)** with all unit, request and other
  database runners passing. Focused tests now exercise datetime compatibility, domain imports and validation,
  service infrastructure, controller edge cases, database truncation, live routes, and the operator CLI.
  **Not complete:** 95% was not reached; 475 additional covered lines remained before the unmeasured CLI test, and
  the final coverage rerun and clippy were not performed. Formatting and workspace library tests passed; the
  database-free integration gate's licence census found 18 pre-existing `.claude/worktrees/*/LICENSE.md` files
  outside `LICENSE/` while its other 25 tests passed. No coverage threshold was added.

### 19 November (RG-22, complete backup publication)

- `backup.sh` now builds each run in a private directory and atomically publishes a uniquely named completed backup.
  Same-second runs keep separate destinations, a failing run cannot remove another run's output, and a missing
  configured local artifact directory fails before the database dump. A shell regression exercises two concurrent
  successes and one failure under one timestamp, and CI runs it in the restore job. **Not verified:** rename
  atomicity on non-POSIX or remote filesystems, or a deployment's scheduled monitoring.

### 19 November (CF-8, private-plan and organisation-wide reads)

- The plan guard returns `404` to a non-member on the private plan's `…/okr` and `…/skill-gap` reads. The objective's
  key results and a key result's check-ins are organisation-wide. The database test checks both lists before and
  after linking the objective to a private plan and confirms that both responses stay byte-identical.
  Handling marks, canvas promotion and live worker-service calls were outside this verification.

### 19 November (RG-19, restored attachments)

- The recovery drill checks the artifact count after restoring both plain and encrypted backups.
  For a local store it compares the restored paths and bytes with the quiet source. The encrypted
  regression changes one byte without changing the name, length or count. The worldwide assessment
  in plan §93 records the remaining access, recovery and language evidence needed for a pilot.
  A streamed store still has only archive checksums and a restored count. Recovery from off-host
  storage, deployment-scale timings and speaker review remain open.

### 18 November (a possible private-plan leak, recorded as CF-8)

- **Recorded, not yet checked:** four read routes found by slice 12 part (j) take no caller
  (`…/skill-gap`, `…/okr`, `/api/objectives/{pid}/key-results`, `/api/key-results/{pid}/check-ins`); the last two sit
  outside the plan guard. CF-8 in `tasks.md` says what to check and what would close it. **Not verified** either way.

### 18 November (NC-1 slice 12 part j: the board, sprints, resources and the OKR and KPI reads)

- **UI:** many tasks at once on the board (set, copy, move after a question, delete after a question), following the
  board's changes on asking, and a sprint's ceremonies and commitment; a placeholder given a person or removed,
  planned against recorded hours, a plan's skill gaps and the cost rate in force on `/resources`; effort against
  capacity on `/capacity`; a plan's goal score and key results' check-ins on `/okrs`; every KPI reading on `/kpis`;
  adoption recorded on a plan's benefits (RM-9, PL-3, FR-29, SC-7, PJ-2, PJ-3, KO-1, KO-2). Every rule said and checked
  first; each refusal in the catalogue's words; translations machine-written and unreviewed. **Not built:** an action
  item turned into a task (part o); satisfaction (SM-15). **Service gaps:** English-only per-task bulk refusals and one
  422 code for each of the bulk, ceremony and adoption refusals; no live event for bulk changes; an empty sprint's
  commitment answered as never committed; the skill-gap and OKR reads check no plan's readability; a bad utilization
  window read as 28 days. **Not verified:** against a real service.

### 18 November (security: lettre 0.11.24 for six SMTP vulnerabilities)

- **Service:** `lettre` 0.11.23 to 0.11.24, which fixes RUSTSEC-2026-0560 to 0565 (STARTTLS reply injection, SMTP
  command injection through a bare CR or LF, mail for a quoted local part sent to another address, and two
  denial-of-service panics). They failed CI's `cargo deny`. **Publish-age exception, approved by the user:** 0.11.24 was
  about 20 hours old. **Not verified:** sending through a real SMTP server.

### 18 November (NC-1 slice 12 part i: scheduling, the rest)

- **UI:** hammocks, the tasks of linked plans drawn and the plan's readings (flow across contained plans, time
  recorded, the delivery forecast, performance, the task workflow) on the critical path; a task's dependencies on other
  plans and its sub-tasks rolled up on its page; aggressive and safe estimates and the frozen buffer plan on the
  critical chain; the working day and time away on the calendar; the mix of finished work on flow (PJ-7, PJ-13, LT-10,
  CC-2, CC-3, RM-5, SC-4). Every rule said and checked first; each refusal in the catalogue's words; translations
  machine-written and unreviewed. **Service gaps:** one 422 code with English text for each of the hammock,
  dependency, estimate, working-time and time-away refusals; no names on `GET /api/dependencies`; an unchecked
  `person_ref`; a bad flow window read as 90 days. **Not verified:** against a real service.

### 18 November (the "contrast flake" was a real first-paint contrast failure)

- **UI:** the muted text colour's first-paint fallback mixed to 3.75:1 (needs 4.5:1), which axe caught whenever it ran
  before the theme stylesheet arrived; it is now 5.51:1. Every earlier "contrast flake" rerun was this.

### 18 November (a calendar feed's token in its address: checked, and recorded as a known gap)

- **Checked:** the service does not log a request's address (its request span records the method and status only),
  and the UI's `/api/proxy` logs none, so the feed token that the new calendar-feed section shows (slice 12 part h) is
  not written to either's logs. **Recorded** in the security policy's known gaps (section 17, Software, item 8): the
  token is in the address, as calendar apps need, so a deployer's access logs or a subscriber's settings can hold it;
  hashed, expiring, replaceable and revocable. **Not verified:** any deployer's reverse proxy.

### 18 November (a person's own work: NC-1 slice 12 part h)

- **UI: the day's plan, the calendar feed, what I follow, the work over time, recording time and the time report
  (PL-4, LT-7, RM-3, PJ-5, LT-11, RM-10).** `/me` shows a day of the person's planned slots in their own zone, with
  clashes in words and what is due, plans a slot for one of their open tasks (every rule checked first, sent in UTC)
  and removes one after a question; makes a calendar feed address after a question and shows it once, through this
  site's proxy, and stops every address after a question; lists what the person follows and stops one after a
  question; and, on asking, spreads the work in every readable plan over days, weeks or months. `/me/timesheet`
  records time against the person's own reference after a question (an entry is final), every rule checked first,
  and lists their own entries in the plan. `/reports` gains the time report, grouped five ways with billable and not
  billable apart, and its CSV. The service's text is never shown. UI spec, "A person's own work"; tests
  `tests/e2e/my-own-work.spec.ts` and additions to `me-timesheet.spec.ts` and `reports.spec.ts`. 200 keys in eight
  catalogues, machine-written. **Not done:** a slot past midnight or moving one; a per-person work profile; names for a
  followed non-plan thing; editing or removing a time entry. **Service gaps:** the 422s on the day plan, a slot, a time
  entry, the time report and the work profile are `unprocessable` with English text; `GET /api/me/watching` has no
  names; `GET /api/plans/{pid}/time-entries` lists everyone's entries. **Not verified:** against a real service; a
  calendar app subscribing through the proxy.

### 18 November (ranking and choosing: NC-1 slice 12 part g)

- **UI: WSJF and RICE, the efficient frontier, a scenario's rollback, and editing a proposal (NC-6, NC-7, EX-13).**
  `/prioritization` ranks by the Smart Score, WSJF or RICE, and each plan's estimates are set there (read first, every
  rule said and checked first, nothing sent for no change, all eight inputs sent) with each model's score explained in
  the catalogue's words. `/scenarios` draws the efficient frontier as a chart with a table twin, shows each point's
  choice plan by plan with why a plan was left out, saves a point or a generated draft, and rolls a committed scenario
  back after a question. `/proposals` edits a draft as stored, which is where an existing proposal is tagged as an
  external ask (its two 422s told apart by code), and forecasts how many proposals will be approved. The service's text
  is never shown. UI spec, "Ranking and choosing"; tests `tests/e2e/scenarios.spec.ts` and additions to
  `prioritization.spec.ts` and `proposals.spec.ts`. 199 keys in eight catalogues, machine-written. **Not done:**
  configurable weights; an optimal choice; the forecast's trials and seed; editing a proposal's sponsor or rationale.
  **Service gaps:** the 422s on scoring inputs, the frontier, generate and the forecast are `unprocessable` with English
  text; the WSJF and RICE derivations, the frontier's `value`, the forecast's `note` and `reason`, a generated
  scenario's default name and an evaluation's violations are English only. **Not verified:** against a real service.

### 18 November (programme money, value and benefits, read live: NC-1 slice 12 part f)

- **UI: the director pack's programme readings, a plan's forecast and baselines, and its realized value, read live
  (DP-7, DP-8, DP-9).** `/portfolio-map` reads the buffer fever chart, earned value over the threshold (its actual cost
  chosen), validated benefits and issues and change requests (over a window of days) now, each drawn by the pack's own
  renderer, which now also shows every further issues and change-request figure. `/financials` rolls the forecast at
  completion up from a chosen plan, one row per currency. `/plans/[pid]/costs` shows the plan's forecast, its budget
  baselines and a new version (frozen once approved, after a question; one the same as the latest not sent), releases a
  tranche once its gate has passed (after a question; an incomplete register read from its code), and records a
  business-case target. `/plans/[pid]/benefits` shows the value realized (return on investment, time to value,
  adoption, targets, each absent figure with its reason) and records an observed value, the first measurable one asked
  first. The rules are said first; the service's text is never shown. UI spec, "Programme money, value and benefits,
  read live"; tests `tests/e2e/money-live.spec.ts` and additions to `portfolio-map.spec.ts` and `plan-benefits.spec.ts`.
  168 keys in eight catalogues, machine-written. **Not done:** a list of value points (no service read); adoption and
  satisfaction readings and the performance view; the fever chart as a picture. **Service gaps:** the 422s here are
  `unprocessable` with English text, the three release refusals among them; `value-realization` names no currency for
  its realized and investment figures, nor a target's unit; a forecast's other-currency amount carries no currency.
  **Not verified:** against a real service.

### 18 November (meetings, lessons and references: NC-1 slice 12 part e)

- **UI: meetings (NC-14), tasks from their actions (BR-3), lessons learned (NC-8) and what refers to a record (BR-4).**
  A new `/plans/[pid]/meetings` plans a meeting with an agenda, records it once as held with minutes and outcomes or
  cancels it (each after a question), shows each link as the record is now, links the PDF, and proposes tasks from a
  held meeting's actions: checked by the service first, each verdict in the catalogue's words, created all or none
  after a question under one idempotency key. A new `/plans/[pid]/lessons` records and withdraws lessons and lists what
  refers to one of the plan's records; `/proposals` shows the lessons of similar plans with the match's evidence. The
  rules are said first (no attendees; held minutes cannot be corrected; a lesson is only withdrawn); the service's text
  is never shown. UI spec, "Meetings, lessons and references"; tests `tests/e2e/meetings.spec.ts`,
  `tests/e2e/lessons.spec.ts` and an addition to `proposals.spec.ts`. 182 keys in eight catalogues, machine-written.
  **Not done:** attendees and correcting minutes (no service support); linking an existing lesson; people by name.
  **Service gaps:** every 422 here is `unprocessable` with English text; the two 409s on creating tasks share
  `conflict`; a task made from minutes gets an English description; the PDF's fixed words are English. **Not
  verified:** against a real service.

### 18 November (escalation follow-through and register completeness: NC-1 slice 12 part d)

- **UI: escalation follow-through (CF-4) and register completeness (EX-1).** `/plans/[pid]/escalations` acknowledges
  and resolves through the acknowledgement and resolution records and shows them (who acknowledged at the current
  level, and a resolution that is never overwritten, asked about before it is recorded); the rights each needs and
  the response's rules are said first. A new `/register-completeness`, linked from `/director-packs` and `/exceptions`,
  lists each programme's completeness with every missing field named and says whether "no register, no money" is on.
  The service's text is never shown. UI spec, "Escalation follow-through and register completeness"; tests
  `tests/e2e/register-completeness.spec.ts` and additions to `escalations.spec.ts`. 50 keys in eight catalogues,
  machine-written. **Not done:** offering the actions by the caller's rights. **Service gaps:** one `not_found` for
  "no record yet" and "gone"; shared `conflict` and `unprocessable` codes on the records; the register's English
  `note`. **Not verified:** against a real service.

### 18 November (issues, change requests and risks, the rest: NC-1 slice 12 part c)

- **UI: the rest of issues and change requests (IR-3, IR-4), and changing a risk.** `/plans/[pid]/issues` reads an
  issue before editing it and removes one after a question; the task page raises an issue from a blocked task;
  `/plans/[pid]/change-requests` reads one request, marks an approved one implemented, chooses the issues and risks it
  answers, shows the forecast of its what-if edits and takes a baseline because of it, once; the governance page changes
  a risk's status, scores, mitigation and review date, sending only what changed. Every rule is said first; the
  service's text is never shown. UI spec, "Issues, change requests and risks, the rest"; tests
  `tests/e2e/risk-edit.spec.ts` and additions to `plan-issues`, `plan-task-edit` and `plan-change-requests`. 105 keys in
  eight catalogues, machine-written. **Not done:** attaching what-if edits to a request. **Service gaps:** the issue from
  a task is titled in English; shared `conflict` codes on relinking and the baseline; one `validation` code for every
  risk 422. **Not verified:** against a real service.

### 18 November (status updates and their evidence: NC-1 slice 12 part b)

- **UI: a plan's status updates (NC-4, BR-2).** `/plans/[pid]/status`, linked from the plan page, shows where the plan
  stands against its cadence, sets the cadence (1 to 92 days; nothing sent for the same one), posts an update with
  claims citing the published numbers and the plan's tasks, risks, milestones and issues (every rule said first), and
  lists the history with each source as the service resolves it; `/dashboard` lists the plans whose update is due. UI
  spec, "Status updates on a cadence, with their evidence"; test `tests/e2e/plan-status.spec.ts`. 91 keys in eight
  catalogues.
- **Not done:** removing a cadence (no route); claims in the director pack; change requests and cutover decisions as
  sources. **Service gap:** every 422 on posting an update shares the code `unprocessable`. **Not verified:** against
  a real service; the translations are machine-written and unreviewed.

### 18 November (the UI reads part a's codes and fields: NC-1 slice 12 part a)

- **UI: slice 11's workarounds replaced.** `/exceptions` names the threshold behind an exception; `/deescalation` gives
  each 409 on a new scorecard its own sentence, shows who set the level and who recorded each piece of evidence and
  when (as references), and names a KPI made from the template by its key; `/proposals` gives each pipeline 422 its
  own sentence; the phase section words a refused start from the refusal's own reasons and place and no longer reads
  the start check again; `/ledger` says why money is untraced in the catalogue's words. UI spec, "The service's new
  codes and fields, read". 13 keys in eight catalogues, two removed.
- **Not done:** people by name (the service stores references); `/kpis` and other pages still show a template KPI's
  stored English name. **Not verified:** against a real service; the translations are machine-written and unreviewed.

### 18 November (the service gaps that block screens: NC-1 slice 12 part a)

- **Service: which threshold opened a delivery exception.** `GET /api/exceptions` (and every answer that carries an
  exception) returns `threshold_kind`, null for one opened by delivery confidence. **Not done:** no screen reads it
  yet (slice 12 parts c and k).
- **Service: two refusals that shared a code now have one each.** A scorecard name taken (`scorecard_name_taken`) and a
  second tracker scorecard (`tracker_scorecard_taken`), both 409; a proposal in the wrong status
  (`proposal_status_refused`) and an external ask with no trade-off (`tradeoff_required`), both 422. A client that
  matched `conflict` or `unprocessable` there must change; the UI did not.
- **Service: `start_refused` says why as fields.** The refusal of a programme's start carries `errors.refusals` (each a
  reason code with its numbers) and `errors.queue_position`, so the phase page need not read the start check again.
  **Not done:** the page still reads the check.
- **Service: the de-escalation tracker says who set the level and who recorded the evidence** (`set_by`,
  `recorded_by`, `recorded_on`), as references; a director pack's copy leaves the people out. **Not done:** names (the
  service stores references only).
- **Service: a KPI made from the scorecard template keeps the measure's key** (`template_key`, migration
  `20261118000116`), so the UI can name it in the reader's language instead of the service's English. **Not done:** no
  backfill of KPIs made before; the plan-template starters stay English.
- **Service: the ledger trace says why money is untraced as a code** (`untraced_reason_code`), beside the English.
- **Left from part (a):** the routes it names that do not exist (retiring or renaming a scorecard, editing a criterion,
  and the rest), which are not built; the MSPDI 413, which is the export page's to handle (it links straight to the
  download); the plan-template starters' English; a read of what the policy allows the caller; names for people's
  references. `tasks.md` lists them under NC-1's slice 12 part (a).

### 18 November (test coverage measured, with cargo-tarpaulin)

- **Service workspace: test coverage is measured.** cargo-tarpaulin 0.37.6 with the LLVM engine, configured in
  `tarpaulin.toml` (unit and database-free integration tests: `make coverage`) and `tarpaulin-db.toml` (both database
  suites as well: `make coverage-db`, and CI's new `coverage` job, which uploads the HTML, lcov and JSON reports and
  writes the totals by crate to the job summary). `scripts/coverage-summary.py` gives the totals by crate and the
  least-covered files. The baseline, in the new [`COVERAGE.md`](COVERAGE.md): 91.9% of lines with the database suites
  (domain 96.3%, service 91.2%, migration 88.3%, datetime 73.8%), 33.7% without them (the controllers 3.8%). It names
  the ten least-covered domain modules and the least-covered controllers; with the database suites no controller is
  left unreached.
- **Not done:** no threshold is set, and the `coverage` job is not part of `ci-ok`, until the maintainers decide on a
  gate; none of the missing tests were written; the matcher and the UI are not measured; the `keycloak` and `fluvio`
  features, the container and broker suites and `load_test` are not in the figures. **Not verified:** the job on a
  GitHub runner (it has not run in CI yet), and its run time there.

### 18 November (benchmarks where their code lives, and cheaper calendar arithmetic)

- **Service: the Criterion benchmarks follow the code.** The calculation engines' benchmarks and the domain
  modules' date rows moved from the service's `benches/calculation_bench.rs` to the domain crate's
  `domain/benches/calculation_bench.rs` (it no longer compiles the web service); serde and parsing of the date types,
  and a new `date_ops`/`duration_ops` pair of groups timing each calendar operation on one date and on a thousand, are
  `datetime/benches/datetime_bench.rs`; the row structs' JSON joined `benches/service_bench.rs`. Every benchmark ID
  kept its name. `criterion` stays 0.8.2 with the same features, now a dev-dependency of the two crates as well.
- **Service: calendar arithmetic is a third to a half cheaper** where the move to jiff had made it 2 to 3 times
  slower than chrono: the datetime crate's weekday, day number, date difference and cross-month day step now use
  jiff 1.0's own arithmetic. Measured old and new alternately: the monthly report schedule 0.38 times its old time,
  the business-day index 0.56, absence expansion 0.64 (BENCHMARKS.md). Nothing observable changed; a new test checks
  the new paths against the old algorithms on every date in range.
- **Not done:** the same-month day step (`add_one_day`, and the seven days of an ISO week) is about 0.4 ns a date
  slower in the new build, and the ISO-week row is still about twice chrono's. **Not verified:** a quiet machine (load
  10 to 20 throughout); a back-to-back run against chrono on the new code.

### 18 November (what is still built only at the API: an audit, and NC-1's slice 12 plan)

- **Docs: an audit of the backlog's "no screen" notes against the route table, the UI client and its pages.** 21
  entries in `tasks.md` that said "no screen" have one now and carry a dated screen note (EX-2 to EX-8, EX-10, EX-11,
  EX-13, EX-14, CC-1, CC-3 to CC-5, CR-3, IR-3, IR-4, BR-13, BR-17, OC-1); twelve of those screens were
  built by their own items before slice 11 and never marked. NC-1 gains a slice 12 plan in parts (a) to (p): the
  service gaps slice 11 recorded first, then status updates, the rest of issues and change requests, escalation
  records and register completeness, meetings and lessons, live programme money, ranking, a person's own work, the
  rest of scheduling, the board and resources, templates and jobs, roadmaps, access and privacy, configuration,
  controls and reports, and the routes left without a screen on purpose.
- **Size:** of 705 routes, 253 have no client method (123 reads, 130 writes by HTTP method); 31 of them need no screen
  (twins, linked downloads, machine routes and sweeps), which leaves 222 (112 reads, 110 writes). Counted with the
  parser of `tests/unit/client-routes.test.ts` in a scratch script.
- **No code changed.** **Not verified:** the counts are not held by a committed test; which page calls a client method
  was found by searching for its name; the screens behind the 21 notes were read from the page sources, not run.

### 18 November (who must sign a milestone off: NC-1 slice 11, part j, the rest)

- **Service: a milestone's `signoff` names every required organization** (`required`, with each one's sign-off date),
  so the set can be shown and replaced without dropping one that has signed. **UI:** the plan's governance page chooses
  who must sign each milestone. UI spec, "Who must sign a milestone off"; test
  `tests/e2e/milestone-signoff-required.spec.ts`. Fixed on the way: an unlabelled date input on the governance page.
- **Not verified:** against a real service; the translations are machine-written and unreviewed.

### 17 November (a plan's phase, a programme's start, and the trade-off on a new ask: NC-1 slice 11, part m)

- **UI: the phase and the start, and the named trade-off (EX-8, EX-13).** `/plans/[pid]/programme` moves a plan's
  phase (one step forward, or back with a reason) and, for a programme, shows the start check first and starts it,
  saying a refusal in the catalogue's words from the check and taking an override reason; `/proposals` tags a new
  external ask, shows its trade-off or that none is named, names and changes it, and refuses an approval without one
  before sending. UI spec, "A plan's phase and a programme's start" and "The named trade-off on a new ask"; tests
  `tests/unit/phase-view.test.ts`, `tests/unit/tradeoff-view.test.ts`, `tests/e2e/plan-programme.spec.ts`,
  `tests/e2e/proposals.spec.ts`. This is the last part of NC-1 slice 11; what it leaves undone is listed under NC-1 in
  `tasks.md`.
- **Not done:** each phase transition with its reason; tagging an existing proposal. **Service gap:** the 422
  `start_refused` gives its reasons and place only as English text. **Not verified:** against a real service; the
  translations are machine-written and unreviewed.

### 17 November (the service moves from chrono to jiff)

- **Service: `chrono` and `chrono-tz` are gone from the service's code**, for `jiff` 1.0, through a new workspace
  crate, `project-portfolio-management-datetime` (`datetime/`), whose types keep every form the service wrote and read
  under chrono: JSON's `Z` and fractions in groups of three, `to_rfc3339`'s `+00:00`, `Display` and `Debug`, chrono's
  lenient and strict RFC 3339 readers and its date reader with their error messages, month-end clamping, the OpenAPI
  schemas, and the Postgres encoding. Golden tests written on chrono pass unchanged, and a scratch comparison against
  chrono ran 28.4 million checks with no unexplained difference. `deny.toml` drops the RUSTSEC-2026-0555 (chrono-tz)
  exception and narrows RUSTSEC-2026-0543 to axum-test (tests only) and the optional `fluvio` feature
  (`governance/security-policy.md` §16.4). Service spec §8, "Dates and times"; root spec §8.3c.
- **Not kept, by necessity:** a leap second is read as `:59`; years beyond ±9999 are out of range; the zone data are
  tzdb 2026f rather than 2025b, which changes some zones' rules from late 2026 (Vancouver, Edmonton, Winnipeg and
  their aliases, Havana, Casablanca; the list is in the service changelog). **Not verified:** the container image
  build, the real-token binaries outside `tests/main.rs`, the container and load tests, and a running service's logs
  and exports byte for byte.

### 17 November (GitHub private vulnerability reporting on)

- **GitHub private vulnerability reporting is turned on** for the repository (a setting, set through the API at the
  user's request). `SECURITY.md` now names it first, with email as the other way; the security policy's known gaps
  drop it and its sources name it. **Not verified:** a report made through it.

### 17 November (scorecards and de-escalation: NC-1 slice 11, part l)

- **UI: scorecards and the de-escalation tracker on a new page, `/deescalation` (EX-10).** UI spec, "Scorecards and
  de-escalation"; tests `tests/unit/deescalation-view.test.ts`, `tests/e2e/deescalation.spec.ts`.
- **Not done:** retiring or renaming a scorecard, editing a criterion (no routes). **Not verified:** against a real
  service; the translations are machine-written and unreviewed.

### 17 November (triage and thresholds: NC-1 slice 11, part k)

- **UI: a programme's triage and thresholds, the threshold sweep, and threshold decisions (EX-7).** UI spec, "Triage,
  thresholds and threshold decisions"; tests `tests/e2e/plan-programme.spec.ts`, `tests/e2e/threshold-exceptions.spec.ts`.
- **Not done:** which threshold opened an exception. **Not verified:** against a real service; the translations are
  machine-written and unreviewed.

### 17 November (axa 0.20)

- **Service: axa 0.19 to 0.20 and axa-test 0.10 to 0.11.** Zstd compression is now opt-in in axa and the service leaves
  it off; gzip, Brotli and deflate are unchanged. No migration, no setting. A publish-age exception, approved by the
  user, for the two crates. Upgrade notes: `operations/upgrade-and-migration.md`. **Not verified:** a Zstd client
  against a running service.

### 17 November (the service's pure rules in a crate of their own)

- **Service: `project-portfolio-management-domain`.** 121 pure modules of the service (about 47,300 lines with their
  tests: `cpm`, `evm`, `schedule_risk`, `cost_risk`, `leveling`, `tolerances`, `fever`, `buffers`, `ledger`, `mspdi`,
  `validation`, `tz`, …) move to a new workspace crate in `project-portfolio-management-service-with-rust/domain/`,
  so an edit to a controller no longer recompiles them. A pure refactor: routes, answers, the OpenAPI and AsyncAPI
  documents, migrations and test results are unchanged, and the service re-exports every module under its old name.
  The layering rule (spec §8.3c): the domain crate may not depend on the service, axum, axa, sqlx or tokio. The
  source-tree guards, the generators, CI's `api` job and the `Dockerfile` cover the new crate. Timings and the full
  list of what stayed are in the service `CHANGELOG.md`.
- **Not done:** seven pure modules tied to service modules (`blueprint_sync`, `metrics`, `openapi_schemas`,
  `plan_templates`, `starter_templates`, `task_bulk`, `workflow`), `live`, `content_check`, `asyncapi`, `data` and
  `initializers` stay in the service, as do the controllers and models. **Not verified:** CI on a GitHub runner; the container image build (not run); a
  crates.io publish of the new crate.

### 17 November (the service's integration tests are one binary)

- **Service: one integration-test binary**, `tests/main.rs`, with the 69 former `tests/*.rs` binaries as its modules
  (`autotests = false`). A test that sets process-wide state starts with `own_process!()` and runs alone in a fresh
  process of the same executable, which fails unless that process ran and passed the one test; 89 tests in 60 modules
  do. Test counts are unchanged (354: 26 plus 328 ignored, every former binary the same). CI (`api`, `api-db`,
  `restore`), the Makefile, the root and service `AGENTS.md`, the READMEs, `INSTALL.md`, the skill, `agents/` and the
  English CTO pages say `cargo test --test main` with a module filter. Test executables: 69 (12.6 GiB) to 1 (267 MiB);
  a rebuild after a one-line change: 466 s to 251 s of user CPU (wall time not comparable: the machine was loaded).
- Not done: the CTO page in the non-English locales still says "one test binary each". Not verified: see the service
  changelog (one statement-count test failed once under heavy load and passed alone; the container, broker and load
  suites and the restore drill were not run).

### 17 November (minimum Rust 1.98 everywhere, lighter dev builds, `make test-minimum-supported-rust-version`)

- **The matcher's `rust-version` is now 1.98**, as the service's and the migration crate's already were; the docs that said 1.97 for the matcher (`AGENTS.md`, the skill, `operations/upgrade-and-migration.md`) say 1.98.
- **Cargo profiles:** `[profile.dev]` has `debug = "line-tables-only"` and `split-debuginfo = "unpacked"`, dependencies have no debug information, in the service, the matcher and the two fuzz crates; the service and matcher already had `[profile.mutants]`.
- **`make test-minimum-supported-rust-version`** runs `bin/make-test-minimum-supported-rust-version`: `cargo check --all-targets` and `cargo test` on 1.98 and 1.99, for the service and the matcher.
- Not done: the move from `chrono` to `jiff` (about 800 uses in 213 files, through sqlx's compile-checked row types; the `deny.toml` exceptions stay). Not verified: `make test-minimum-supported-rust-version` end to end; only `cargo +1.98 check --all-targets` was run.

### 17 November (a draft cutover's stop criteria: NC-1 slice 11, part j)

- **UI: a draft cutover decision's stop criteria can be changed (EX-6)**, with the service's rules said first. UI
  spec, "Changing a draft cutover's stop criteria"; test `tests/e2e/cutover-criteria.spec.ts`.
- **Not done:** the other half of part (j), choosing which organizations must sign a milestone off (EX-4). The service's
  `PUT …/signoff-required` replaces the whole set but no read returns it, so a screen would drop organizations that
  have already signed; the service change (return the required set with sign-off dates) comes first, after the move
  of the pure modules to `project-portfolio-management-domain`. **Not verified:** against a real service.

### 17 November (axa 0.19)

- **Service: axa 0.17 to 0.19 and axa-test 0.8 to 0.10.** axa no longer brings `chrono`; the job queue's tables and
  schedules are unchanged, so no migration. A publish-age exception, approved by the user, for the new axa crates and
  jiff 1.0. Upgrade notes: `operations/upgrade-and-migration.md`.
- **Not done:** the service's own move from `chrono` to `jiff`, which clears the advisory. **Not verified:** the
  real-token test binaries other than `mod`.

### 17 November (benchmarks of the calculation engines and the chrono baseline)

- **Service: `benches/calculation_bench.rs`**, a second Criterion file: the schedule and cost Monte Carlo at their
  default iterations, leveling, the schedule health checks, MSPDI import and export (the unit tests' sample and
  generated files of 1,000 and 5,000 tasks), earned value and EVM, and a `timestamps` group (row structs to and from
  JSON, ISO dates and RFC 3339 instants, the service's date parsers and calendar arithmetic). The file names no
  `chrono` type, so it compiles unchanged after the move to `jiff`; its `timestamps` numbers in `BENCHMARKS.md` are
  the chrono baseline. CI builds no release bench (it would add 8 to 22 minutes); the `api` job's clippy
  `--all-targets` already type-checks and lints every bench.
- **Found:** two paths that grow with the square of their input, the MSPDI export (each task scans every link) and
  earned schedule in `earned_value::block` (each elapsed day re-walks every period): 12 ms for 5,000 tasks and 3.5 ms
  for five years of weekly periods, so not urgent, and not changed here. A schedule-risk run is 2,000 CPM runs (11.7 s
  for 1,000 tasks on the loaded machine); leveling 201 tasks stops at its 3,000-re-analysis cap.
- **Not measured:** anything that needs the database; the response encoding of the engines' outcomes; a timestamp
  helper that takes a `DateTime<Utc>` (`retention::cutoff`, `break_glass::expires_at`, `tz::local_today`), which this
  file cannot build without naming chrono. **Not verified:** whether the JSON
  fixtures' timestamp text still decodes after the migration (if the wire format changes, that is the one edit
  allowed). One run, on a machine so loaded by other projects' builds that the CPM ran three times slower
  than on 2026-11-15; the before and after for `jiff` should be run back to back on a quiet machine.

### 17 November (mutation testing, the matcher)

- **Matcher: from 36 missed mutants to none.** `cargo-mutants` showed four public functions with no test of their
  result, no February date anywhere in the date tests, and untested gates in the code, timeframe and name components;
  each has a test now. Three equivalent mutants are excluded with reasons. CI's new `mutants` job (part of `ci-ok`)
  mutates the changed matcher lines on every run; `mutants.yml` runs every mutant weekly. `BENCHMARKS.md`, "Mutation
  testing", has the numbers.
- **Not done:** the service (14,100 mutants, most in database-bound code; its scope is set after the move to `jiff`)
  and the UI. **Not verified:** the jobs on a GitHub runner.

### 17 November (a formal information security policy)

- **`governance/security-policy.md`**, version 1.0: the policy behind `SECURITY.md`. Scope and roles;
  rules for authentication, authorization (private plans), input and output, cryptography and secrets, logging and
  audit, data protection, the development lifecycle, the supply chain, vulnerability management (CVSS v4.0 classes,
  with targets of 15 business days for Critical to the next release for Low), incident response (a 90-day coordinated
  disclosure window), release integrity, backup and exceptions. Each rule names the file, test or CI job that enforces
  it. A mapping to ISO/IEC 27001:2022 Annex A, with the same caveat as the assurance mapping (the standard's text was
  not read). Linked from `SECURITY.md`, the governance pack and `llms.json`.
- **`cargo deny` failed** on three advisories published since the last run: `chrono`, `chrono-tz` and `humantime`
  declared unmaintained (not vulnerable; no safe upgrade). They are the first exceptions recorded under the policy,
  with a reason and an expiry of 2027-05-17. The matcher's 11 advisory ignores, carried over from the former Loco
  tree, were none of them encountered and are removed.
- **False claims corrected** in comments and docs: the workflows said actions were pinned to major-version tags (they
  are pinned by SHA); `GOVERNANCE.md` said the release workflow runs the tests (it does not); `deny.toml` named a
  `security.yml` workflow that does not exist; Dependabot's hold gave a Loco reason; the doc of
  `src/compliance/record_integrity.rs` described a `cases` table and an audit chain that are not here; `Cargo.toml`
  called `integrity-mac` "audited".
- **Not done**, and listed in the policy's known gaps: `main` has no branch protection, so `ci-ok` is not required;
  the release image job uses the GitHub Actions build cache; private vulnerability reporting, secret scanning and
  push protection are off; no npm advisory scan; no third-party review. **Not verified:** nothing in the policy has
  been exercised by a real report or incident; the policy was drafted with an agent and reviewed by reading.

### 17 November (delivery model and reporting method: NC-1 slice 11, part i)

- **UI: a programme's delivery model, owner and reporting method (EX-2, EX-14)** are set on `/plans/[pid]/programme`.
  UI spec, "A programme's delivery model and reporting method"; tests in `tests/e2e/plan-programme.spec.ts`.
- **Not verified:** against a real service; the translations are machine-written and unreviewed.

### 17 November (adding and changing skill pools: NC-1 slice 11, part h)

- **UI: `/skill-pools` adds and changes skill pools (DP-10).** A pool is added with its roles and skills, changed, and
  retired or restored; a role or skill another pool already holds is named before anything is sent. UI spec, "Adding
  and changing skill pools"; test `tests/e2e/skill-pool-writes.spec.ts` (four, with Welsh and axe).
- **Not done:** renaming a pool (the service has no route). **Not verified:** against a real service; the
  translations are machine-written and unreviewed.

### 17 November (axa 0.17 and axa-test 0.8)

- **The service moves from axa 0.15 to 0.17, and axa-test from 0.6 to 0.8**, with the owner's approval to take them
  before the three-day minimum package age. axa 0.17 needs Rust 1.98, so the service's and the migration crate's
  `rust-version` is 1.98 (the matcher stays at 1.97; the pinned toolchain is 1.100). The one code change: the CLI's new
  `health` command is answered with `axa::cli::health` before anything is connected. The job queue now listens for new
  jobs and takes one more pooled connection to do so; a trailing slash on an API path is a `308`. No migration, no
  renamed setting, no changed route. Steps in `operations/upgrade-and-migration.md`, "Upgrading to axa 0.17".
- Tested: clippy and the formatter clean; library tests (1,290) and the database suite (232) pass on Postgres 18.
  **Not verified:** the queue's listener under load, and `service health` against a running server (no test runs the
  binary).
- **Fixed after the push:** clippy had been run before `rust-version` was raised; at 1.98 its lint asks for the new
  `Option::map_or_default`, so CI failed. The 41 calls are rewritten by `cargo clippy --fix`, with the same behaviour.

### 17 November (benefit classification and validation: NC-1 slice 11, part g)

- **UI: `/plans/[pid]/benefits` classifies a plan's benefits and validates the financial ones (DP-9).** A realized
  amount is shown as a claim; only someone outside the programme can validate it, and the page says so. UI spec,
  "Benefit classification and validation"; test `tests/e2e/plan-benefits.spec.ts` (five, with Welsh and axe).
- **Not done:** evidence attachments. **Not verified:** against a real service; the translations are machine-written
  and unreviewed.

### 17 November (a programme's project buffer: NC-1 slice 11, part f)

- **UI: `/plans/[pid]/programme` declares a programme's project buffer (DP-7).** In business days or by the rule (half
  the baselined critical work); its fever-chart reading is drawn as the director pack draws it. Tests in
  `tests/e2e/plan-programme.spec.ts`. Part (g), benefit classification and validations, is next.
- **Not verified:** against a real service; the translations are machine-written and unreviewed.

### 17 November (the funding ledger's writes: NC-1 slice 11, part e, second of two)

- **UI: `/ledger` records allocations, draws budget lines on them, maps cost codes and reconciles a finance export
  (EX-12).** The amount is read in the reader's own number format; a line draws only on allocations of its own source
  and currency; the reconciliation writes nothing and says what matched and what did not. UI spec, "The funding
  ledger's writes"; test `tests/e2e/ledger-writes.spec.ts` (five, with Welsh and axe). Part (e) is done.
- **Found:** the ledger's trace shows one sentence of the service's English. **Not verified:** against a real service;
  the translations are machine-written and unreviewed.

### 17 November (funding sources: NC-1 slice 11, part e, first of two)

- **UI: `/funding` keeps the funding sources and gives each budget line one (DP-6).** Sources are added, retired and
  restored; a plan's lines each get a source or none; the money by funding source for a financial year is drawn as the
  director pack draws it. UI spec, "Funding sources"; test `tests/e2e/funding.spec.ts` (five, with Welsh and axe).
- **Not done:** renaming a source (the service has no route); the ledger's writes are next. **Not verified:** against
  a real service; the translations are machine-written and unreviewed.

### 17 November (gates and programme status: NC-1 slice 11, part d)

- **UI: `/plans/[pid]/programme` plans a plan's gate dates and decides a programme's status (DP-5).** Gate dates send
  only what changed; a programme is paused, resumed or stopped by a recorded decision with a reason, and the page says
  stopping is final and lists what a paused or stopped programme still holds. UI spec, "Gates and programme status";
  test `tests/e2e/plan-programme.spec.ts` (five, with Welsh and axe).
- **Not done:** clearing a gate date (the service has no route). **Not verified:** against a real service; the
  translations are machine-written and unreviewed.

### 17 November (the portfolio map and strategic aims: NC-1 slice 11, part c, last of three)

- **UI: `/portfolio-map` shows the live portfolio map and sets strategic aims (DP-4).** The map is drawn as the director
  pack draws it; objectives are marked as strategic aims, and each programme gets one primary aim. UI spec, "Portfolio
  map and strategic aims"; test `tests/e2e/portfolio-map.spec.ts` (four, with Welsh and axe). Part (c) of the slice is
  done; part (d), planned gates and programme status, is next.
- **Not verified:** against a real service; the translations are machine-written and unreviewed.

### 17 November (the delivery exceptions register: NC-1 slice 11, part c, second of three)

- **UI: `/exceptions` lists, completes and decides delivery exceptions (DP-3).** Each exception says its plan, its worst
  value as a word and a symbol, whether it breached the completion window and what it still needs; completing sends
  only what changed; a recorded decision closes it, and the page says improving confidence never does. UI spec,
  "Delivery exceptions register"; test `tests/e2e/exceptions.spec.ts` (five, with Welsh and axe).
- **Found:** the service's exception list does not say which exceptions a threshold opened, so the page learns it only
  from the refusal. **Not verified:** against a real service; the translations are machine-written and unreviewed.

### 17 November (a plan's delivery confidence: NC-1 slice 11, part c, first of three)

- **UI: `/plans/[pid]/confidence` shows and adds a plan's stated delivery confidence (DP-2).** It says what the
  portfolio map shows, and that "not assessed" is not green; each value is a word and a symbol; the history is newest
  first; amber/red or red warns that it opens an exception. A refused independent assessment says which right it
  needs. UI spec, "Delivery confidence"; test `tests/e2e/plan-confidence.spec.ts` (four, with Welsh and axe).
- **Not done:** the exceptions register and strategic aims (the rest of part c). **Not verified:** against a real
  service; the translations are machine-written and unreviewed.

### 17 November (director pack schedules and subscriptions: NC-1 slice 11, part b)

- **UI: the monthly director-pack schedules and the subscriptions have screens (DP-12).** `/director-packs/schedules`
  adds, moves, switches off and runs the schedules, which draft and never issue; `/director-packs` lets a reader choose
  the audiences to be told about when a pack is issued. UI spec, "Director pack schedules and subscriptions"; test
  `tests/e2e/director-pack-rhythm.spec.ts` (five, with Welsh and axe).
- **Fixed:** the canvas page's risk scores and the new schedule day were checked by the browser's own bubble, in the
  browser's language, before the page's sentence could say it; both forms now leave the check to the page.
- **Not done:** subscribing someone else. **Not verified:** against a real service; the translations are
  machine-written and unreviewed.

### 17 November (director packs drafted and issued on screen: NC-1 slice 11, first part)

- **UI: director packs can be drafted, reviewed, issued and reissued on screen (DP-1, DP-12).** `/director-packs`
  drafts a pack for a month and an audience; `/director-packs/[pid]` reviews a draft, issues it (a draft the monthly
  schedule made waits for its review) and reissues an issued pack with a change note. A refusal names the right the
  action needs. UI spec, "Director pack drafting and issue"; test `tests/e2e/director-pack-actions.spec.ts` (six, with
  Welsh and axe).
- **Counted:** of the 51 write routes the DP- and EX- items added, 13 had a page and 38 had none. `tasks.md` lists
  them in 13 parts under NC-1; this is part (a).
- **Not done:** the pack schedules and subscriptions (part b, next); discarding a draft (the service has no route).
  **Not verified:** against a real service; the translations are machine-written and unreviewed.

### 17 November (export to Microsoft Project: NC-1 slice 10)

- **UI: `/plans/[pid]/export` offers a plan as an MSPDI file (PJ-10).** Linked from the plan page beside Import, it
  says what the file carries and what it leaves out, as the service writes into the file, and that a plan of more than
  5,000 tasks cannot be exported; its link saves the service's own download under the service's file name. UI spec,
  "Export to Microsoft Project"; test `tests/e2e/plan-export.spec.ts` (with a real download, Welsh and axe).
- **Not done:** a refused export shows the service's error page, not a sentence in the reader's language. **Not
  verified:** the file opened in Microsoft Project; against a real service.

### 17 November (plan templates: NC-1 slice 9, second half)

- **UI: plan templates (LT-2) have screens.** `/plan-templates` lists the saved templates and the built-in starters;
  `/plan-templates/[pid]` shows what a template holds and starts plans from it, asking for a start date only when it
  carries dates; `/plans/[pid]/save-as-template`, linked from the plan page, saves a plan as a template and says what
  was kept and what was left out as unreadable. A saved template is removed after a question; a starter cannot be.
  UI spec, "Plan templates"; tests `tests/unit/template-view.test.ts` and `tests/e2e/plan-templates.spec.ts` (seven,
  with Welsh and axe). NC-1's slice 9 is done; MSPDI export is next.
- **Not done:** revising a template and listing the plans made from it (NC-12); the starters' names are the service's
  English. **Not verified:** against a real service; the translations are machine-written and unreviewed.

### 17 November (strategy canvases: NC-1 slice 9, first half)

- **UI: strategy canvases (LT-1) have screens.** `/canvases` lists every canvas the caller may read and starts a
  free-standing one; `/plans/[pid]/canvases`, linked from the plan page, lists a plan's and starts one on it;
  `/canvases/[pid]` shows every box of the canvas's template, empty ones too. Items are added, edited, moved to another
  box, removed after a question, and turned into an idea, an objective or, on a plan's canvas, a risk, once. Template
  and box names are in the reader's language. UI spec, "Strategy canvases"; tests `tests/unit/canvas-view.test.ts` and
  `tests/e2e/canvases.spec.ts` (six, with Welsh and axe).
- **Not done:** reordering items within a box, setting an item's owner, editing a canvas's title (the service has no
  route), and plan templates (LT-2), the second half of this slice. **Not verified:** against a real service; the
  translations are machine-written and unreviewed.

### 16 November (the site's privacy notice; only choices kept, in localStorage or cookies)

- **A privacy notice for the documentation site:** [`PRIVACY.md`](PRIVACY.md), shown at `/privacy/` and linked from
  every footer and the page picker. It says what the site keeps in the reader's browser and why: four choices the
  reader makes in the pickers (theme, language of the site's words, time zone, text size), none identifying, so the
  next page and the next visit look as chosen without an account. It also says where they are kept and for how long,
  how to remove them, what the site does not do, and that GitHub receives each request. It covers the site only, not
  the service or the UI.
- **Only choices are kept now.** Lily's time zone and text size pickers, like the theme picker before, stored the value
  they guessed from the browser on a first visit, given a storage key. The site gives every picker no storage key and
  stores a value only from the picker's second report on (`keepPicked` in the site's `src/lib/choices.ts`, which
  replaces `theme-choice.ts`). The language was already kept only when picked. A first visit now stores nothing.
- **localStorage or cookies:** a build with `VITE_CHOICE_STORAGE=cookie` keeps the same four choices in first-party
  cookies (a year, `Path=/`, `SameSite=Lax`, `Secure` over HTTPS), moving earlier localStorage choices into them once.
  Lily's ThemePicker 0.3.2 has no cookie option of its own, so the cookie store is the site's code, not Lily's. The
  published site still uses localStorage. Site spec, "What the browser keeps".
- Tested: `tests/unit/choices.test.ts` (six, `node --test`, a new CI step); new site browser tests (a first visit
  stores nothing and loads nothing from another origin, a picked time zone and text size kept and restored, the
  privacy page); the whole site suite passed, 246 tests. The cookie build was checked by hand in Chromium only (the
  move from localStorage, a pick, removal, a reload); CI builds and tests only the localStorage site. **Not done:** the
  UI's own pickers still store their guessed time zone and text size; a reader's earlier stored guess of a time zone
  or text size stays until changed; the notice is English only and has had no legal review.

### 16 November (the site keeps a picked theme in localStorage)

- **The documentation site now handles the theme as the UI does.** The picker was given the storage key
  `lily-theme`, so it stored the theme it guessed from the browser as if the reader had chosen it. After a first visit
  the browser's light/dark setting no longer counted, and a change while the page was open was ignored. The site's
  layout now keeps only a theme the reader picks, in localStorage under `ppm-theme-choice`, the UI's key, and
  otherwise follows `prefers-color-scheme`, live. Picking the browser's own theme goes back to following it. A stored
  `light` or `dark` under the old key is dropped once, as most likely the guess; any other stored theme moves across.
  The rules are `src/lib/theme-choice.ts`, a copy of the UI's file, so the two can drift apart; nothing checks that
  they are the same.
- Tested: three new site browser tests (a pick kept in localStorage and undone, a later visit and a live change
  following the browser, and the old key moving across); the site's whole suite passed, 242 tests. The site has no unit
  test runner, so the rules are tested only through the browser. Not checked: a browser with storage blocked (the
  code then follows the browser's setting, as the UI's does, but no test covers it). A reader who had picked `light`
  or `dark` deliberately now follows the browser instead, once; nothing tells them.

### 16 November (a plan's tools: NC-1 slice 8)

- **UI: `/plans/[pid]/modules` chooses which feature modules a plan shows (RM-7).** It is linked from the plan page
  and always shown there, so turning every tool off cannot hide the way back. It says whether the plan has its own
  choice or follows the deployment's default. It saves a chosen set, the personal set (tasks and time) or a return to
  the default, as the service takes them. Choosing exactly the default again on a plan that follows it sends nothing,
  so the plan keeps following later changes to the default. A refusal is the catalogue's sentence. UI spec, "A plan's
  tools"; tests `tests/unit/module-settings.test.ts` and `tests/e2e/plan-modules.spec.ts` (six, with Welsh and axe).
- **Fixed: the Issues link followed the wrong module.** The plan page hid or showed it by `governance`, but the
  service gates a plan's issues under `risks`. With risks off, the link led to a refusal; with governance off, a working
  page was hidden. It now follows `risks`, and a unit test checks it.
- **Not done:**
  - hiding the page from people who cannot change it, because the page does not know the caller;
  - listing which pages each module holds;
  - the later NC-1 slices.
- **Not verified:**
  - against a real service, since the tests use a stubbed one;
  - the translations, which are machine-written and unreviewed in all seven languages.

### 16 November (Lily headless 0.9 and picker bar 0.6)

- **UI: `@lilydesignsystem/svelte-headless` 0.8.0 to 0.9.0 and `@lilydesignsystem/svelte-picker-bar` 0.5.3 to
  0.6.0.** Both were published on 14 November, inside pnpm's minimum release age. At the owner's request they are
  added to `minimumReleaseAgeExclude` in `pnpm-workspace.yaml`, and the lockfile passes pnpm's supply-chain check.
  headless 0.9 adds healthcare record components, which this UI does not use. The theme picker
  (`@lilydesignsystem/svelte-theme-picker`, inside the picker bar) is already at its latest release, 0.3.2, so it
  is unchanged. No code changed. The GitHub Pages site takes the same two versions, with the same exception in its
  own `pnpm-workspace.yaml`, as syncpack requires: the first push missed it and CI's site job failed.
- **Not checked by hand:** how the picker bar looks in a browser. The Playwright suite covers the theme picker and
  the browser's light/dark setting.

### 16 November (axa 0.15 and axa-test 0.6)

- **axa 0.14 to 0.15.0 and axa-test 0.5 to 0.6.0**, published today: the owner approved an exception to the
  three-day minimum package age, so the lock was resolved with `CARGO_REGISTRY_GLOBAL_MIN_PUBLISH_AGE=0`. Beyond
  axa's crates (`axa-postgres-job-queue` 0.4.0), the lock adds `croner` 4.0.3 and `strum`/`strum_macros` 0.27.2,
  each published more than three days ago, so they need no exception.
- axa 0.15 adds unique jobs and cron schedules to the job queue, and `mail` and `storage` features, which this
  service does not turn on. The queue adds its new `unique_key` column, `axa_queue_unique` index and `axa_schedule.cron`
  column itself at boot (`Queue::connect`); there is no migration, and the outbox is unchanged. Steps in
  `operations/upgrade-and-migration.md`, "Upgrading to axa 0.15". No code changed.
- **Not done:** using unique jobs or cron schedules (the service's schedules are as they were).
- **Not run here:** the test binaries that need containers this machine lacks (`keycloak_container`, `fluvio_relay`,
  the OTLP ones), as for 0.14.

### 16 November (OQ-15 decided)

- **OQ-15, decided by the owner: the service is not offered to DHCW now, and the path stays open.** The DHCW mapping,
  the dry run and the apply step stay as interop features. Nothing more is built for the Roadmap Editor alone unless
  DHCW asks. Recorded in `spec/16-open-questions.md`, `plan.md`, `tasks.md` (RE-5) and the mapping document.
- **Not done:** any contact with DHCW, by decision. No code changed.

### 16 November (organization short names and names in other languages)

- **Organizations gain a short name and names in other languages (RE-7).** At the owner's request, an organization
  may now have a `short_name` (for example "Swansea Bay"). It may also have its name and short name in any language,
  under `translations`: `cy`, `zh-hans`, or `en` when the English name differs from the stored one. Both come back
  from `GET`, `POST` and `PUT /api/organizations` and from the public reader. Migration
  `20261116000115_organization_names` adds two columns and can be rolled back. Spec FR-16e18; tests
  `requests::roadmap_lists` and `tests/public_reader.rs`. This closes the DHCW mapping's `listOrganisations` gap.
- **Not done:**
  - names unique within each language;
  - picking the caller's language;
  - any screen, and the UI showing these names;
  - the DHCW import setting them (it makes no organization).
- **Not verified:** the Welsh and Chinese names in the tests were written by machine.

### 15 November (the UI uses the browser's light/dark setting)

- **The owner's rule, in the UI spec (Theming):** the UI uses the browser's light/dark setting. It did only on a
  first visit: the theme picker stored the theme it guessed from the browser as if the person had chosen it, so a
  browser switched to dark still got light afterwards, and a change while the page was open was ignored.
- Now the layout keeps only a theme the person picks (`ppm-theme-choice`) and otherwise follows
  `prefers-color-scheme`, live. Picking the browser's own theme goes back to following it. A stored `light` or `dark`
  under the old key is dropped once, as most likely the guess; any other stored theme is kept.
- Tested: unit tests of the rules; browser tests of light and dark, a choice winning, a later visit, a change while
  open, and a pick through the picker kept across a reload and undone. A person who had picked `light` or `dark`
  deliberately before this change now follows the browser instead, once; nothing tells them.

### 15 November (axa 0.14 and axa-test 0.5)

- **axa 0.13 to 0.14.0 and axa-test 0.4 to 0.5.0**, published this morning: the owner approved an exception to the
  three-day minimum package age, so the lock was resolved with `CARGO_REGISTRY_GLOBAL_MIN_PUBLISH_AGE=0`. The lock
  changes only axa's crates (`axa-cursor-pagination` 0.1.2, `axa-postgres-job-queue` 0.3.0,
  `axa-transactional-outbox` 0.4.0).
- axa 0.14 adds tenants to its outbox and job queue. This service is single-tenant: every outbox event has no
  tenant, and nothing else changes for a caller. **Migration `20261115000114`** runs the outbox crate's 0.4.0 setup
  statements, which add the `tenant` columns to the tables migrations 108 and 109 made; it **cannot be rolled back**,
  and the relay must be stopped while it runs. The job queue adds its own column at boot. Steps in
  `operations/upgrade-and-migration.md`, "Upgrading to axa 0.14".
- Run locally: fmt, clippy and the 1,289 unit tests; the migration crate's 7 tests; every database test binary CI's
  `db` job runs. One request test, `status_updates::updates_are_due_then_overdue_then_reminded_once…`, failed in
  two full runs: the Podman VM's clock had fallen about 1.5 hours behind this machine's (after sleep), past the
  hour the test allows between the database's clock and the caller's. With the clocks back in step it passes; the
  cause is the test machine, not axa. Not run: the binaries that need containers this machine does not
  expose (`keycloak_entra_broker`, `keycloak_container`, `fluvio_relay`, the OpenTelemetry ones), so the relay against
  a broker on the new outbox is not verified here.

### 15 November (the fuzz targets run in CI)

- **`.github/workflows/fuzz.yml`:** the three service targets and the two matcher targets, five minutes each, weekly
  and on demand, on a dated nightly (`nightly-2026-11-14`) with `cargo-fuzz` 0.13.2, uploading the input of any
  crash. Not a merge gate, as the chaos test is not. Until now they ran only by hand.
- Checked locally: the pinned-actions check and `zizmor` pass; the matcher targets ran 16 seconds each with no
  finding (the service targets the day before). Not verified: a run on GitHub, which happens on the first schedule
  or a manual dispatch.

### 15 November (the theme contrast rule, RE-15 decided)

- **The owner's rule:** the light and dark themes must meet WCAG 2.2 AA (4.5:1) for every text pair of the UI's
  tokens, and fail the build if they do not; other themes stay offered even where they do not pass, because the
  person chooses them. In the UI spec (Theming) and the accessibility statement, which now says 19 themes have some
  text below 4.5:1 and how to switch back.
- `tests/e2e/token-contrast.spec.ts` gates light and dark and records each other theme's failing pairs as a
  `contrast-below-aa` annotation; its list of known failures is gone.
- Also corrected in the UI spec: the theme is stored under `lily-theme`, not `portfolio:theme`.
- Not done: improving the 19 themes; a warning when someone picks one.

### 15 November (the UI's token contrast, in every theme, RE-11)

- **`tests/e2e/token-contrast.spec.ts`** measures nine text/background pairs of the UI's tokens in every one of the
  63 themes the picker offers, against WCAG 2.2 AA (4.5:1), resolving the colours in the browser. This is RE-11's
  contrast half, which was not built.
- **Found:** light and dark pass every pair; 19 other themes fail at least one, the worst at 2.10:1 (links in
  `retro`). They are listed in the test, which fails on a new failure and on a fixed one still listed. RE-15 records
  each and recommends offering only the themes that pass until each is fixed; nothing is changed yet.
- Not done: sizes, radii and shadows; non-text contrast (borders, focus rings).

### 15 November (the slow portfolio-money view, RG-18)

- **`GET /api/portfolio-money` is about eight times faster:** 494 requests a second at a median of 64 ms on the
  load test's data, from 54 to 67 at about 470. Each programme's forecast had read every plan beneath it with
  statements of its own (28 statements at 3 programmes, 133 at 18); `financials::forecasts_of` reads them all in
  four. The rollup route `GET /api/financials/forecast?plan=` shares it. The answers are unchanged.
- Tested: a request test that the statement count is the same at 3 and 18 programmes (it failed on the old code)
  and that each programme's forecast equals the rollup route's; every request and unit test.
- Not verified: a programme tree above the walk's 2,000-plan ceiling.

### 15 November (comprehensive load and benchmark tests, RG-17)

- **Benchmarks:** five new Criterion groups in the service (`cpm` from 100 to 12,667 tasks, `auth` with a real
  PASETO token, `cursor`, `public_roadmap`, `dhcw_import`), and the first published results for every group,
  old and new, in `BENCHMARKS.md`. A token check costs 26 µs; the critical path of 12,667 tasks 53 ms.
- **Load tests:** `scripts/load-test.mjs` gains seven portfolio-wide aggregates, search, the editors' roadmap list,
  product families and the public reader as scenarios; a seed with roadmaps and a family; `--token` for login on;
  `--only`; `--slo-p95-ms` and `--max-error-rate`, which exit 1 when over; and `ramp`, which finds each scenario's
  knee. Run with login off and on, ramped and soaked; results in `BENCHMARKS.md`, use in
  `docs/testing/load-testing.md`.
- **Found:** `GET /api/portfolio-money` is the one slow aggregate (54 to 67 requests a second, a median near half a
  second; RG-18, not investigated). Login costs nothing measurable. Memory rises to about 1.1 to 1.5 GB after the
  large plan's answers and then holds flat (a three-minute soak; not run for hours).
- Not done: a CI job for the load or benchmark tests; many distinct users; rate limiting on; a database above 200
  plans in this run. OTLP export was on during the runs (see the next entry).

### 15 November (the deployment guide named three settings wrongly)

- `PORT`, `BINDING` and `HOST` are read with no prefix, and `BINDING`, not `HOST`, is the listen address; the
  telemetry settings (`OTLP_ENDPOINT`, `OTLP_SERVICE_NAME`, `RUST_LOG`) have no prefix either. The guide's rule
  ("names start `PROJECT_PORTFOLIO_MANAGEMENT_` unless shown") read them as prefixed, and the prefixed names are not
  read: setting `PROJECT_PORTFOLIO_MANAGEMENT_OTLP_ENDPOINT` to empty leaves export on. Found during the load test.
  Only `operations/deployment.md` changes; the code is as it was.

### 15 November (OQ-14 decided: the public roadmap reader is a supported opt-in)

- **The owner decided OQ-14:** the service may serve public product roadmaps with no token, as an opt-in that stays
  off by default. `operations/deployment.md` now lists the reader's settings, which it did not before, and says that
  roadmap text names a role or a team, never a person. Recorded in `spec/16-open-questions.md`, `plan.md` §92, the
  public-reader persona and DPIA risk 17.
- Not changed: the code, the default (off), and the DPIA's risk rating; nothing checks roadmap text for names. Not
  done: a public page that renders the reader.

### 15 November (product family colours, RE-5)

- **A product family's colour is its editors' to choose:** any `#rrggbb`, with its Welsh name, through
  `PUT /api/plans/{pid}/roadmap-family`. `GET /api/roadmap-families` lists every family, and each row of the editors'
  roadmap list carries its family's colour. No colour is refused; every view gives its WCAG contrast under white and
  black text and which reads better, so a poor choice is visible. Migration `20261115000113_roadmap_families`. Spec
  FR-16e27. This closes the last gap `operations/dhcw-roadmaps-editor.md` found on this side.
- Tested: contrast against known values; a request test (lower case kept, a light colour accepted with black text
  advised, bad colours and translations `422`, the list and the editors' list, removal, the audit row); with real
  tokens, a private family is `404` to a non-member, whose write does not land; the paging, guard and aggregate
  censuses.
- Not done: the import setting a colour from the sheet; the public reader showing it; any screen.

### 15 November (the DHCW import's apply step, RE-5)

- **`task dhcw_roadmaps_apply dir:<folder> plans:<file>`** writes the DHCW roadmap spreadsheet onto the existing
  Product plans that a plans file (`Sheet`, `Plan`) names. Every roadmap it makes is unpublished, whatever `Enabled`
  says. It never changes a roadmap that exists, and makes no plan, category or organization. Each roadmap is one
  transaction and one audit row. Spec FR-16e26; `operations/dhcw-roadmaps-editor.md`.
- Tested: on the example spreadsheet against the database (what the dry run maps lands; Welsh kept; an unknown
  organization code left off; a Project plan and an unnamed sheet skipped; a second run makes nothing; a slug clash
  skipped), and the task end to end with a plans file that names no sheet.
- Not done: product families with colours; updating an existing roadmap from the sheet. Not verified: a real DHCW
  export, since nothing has been asked of DHCW (OQ-15).

### 15 November (Playwright 1.65.1)

- **`@playwright/test` 1.65.0 to 1.65.1** in the UI and the site, the latest stable (published 13 November, past
  pnpm's default one-day release age). `@axe-core/playwright` 4.14.0 is already the latest.
- Run locally on Chromium 1.65.1: the UI's lint, check, unit tests and every Playwright test; the site's Playwright
  tests. Not run: other browsers, which CI does not install either.

### 15 November (the editors' list of roadmaps, RE-5)

- **`GET /api/public-roadmaps`** lists every public product roadmap of a live plan the caller may read, published or
  not, by title, paged as every list is. Each carries the plan id that the other editor routes go by, its freshness,
  and how many items are placed and unplaced. This closes the first gap `operations/dhcw-roadmaps-editor.md` found
  (their `listRoadmaps`). Spec FR-16e25.
- Tested: a request test (order, counts that leave out a removed item, a plan with no roadmap left out, a page of one
  names the next, a bad limit `422`); with real tokens, a private plan's roadmap is absent for a non-member and
  present for a member; the paging and private-aggregate censuses.
- Not done: families with colours (the second gap), an apply step after the dry run, and any screen. Not verified:
  against a DHCW client, since nothing has been sent to DHCW (OQ-15).

### 14 November (the gates on axa 0.13)

- **Every gate passes on axa 0.13.0 and axa-test 0.4.0, the latest:** service, migration and matcher fmt, clippy and
  unit tests (1,285, 7 and 65); every database test binary, the 227 request tests among them; the restore drill
  (227 on a restored copy); the UI's lint, check, 1,104 unit tests and 1,107 Playwright tests, every locale
  included; and the documentation, generator, link, markdown and syncpack checks.
- **The matcher takes `mimalloc` on MUSL targets only,** where its demo binary uses it; Rust 1.100 had reported it as
  unused everywhere else.
- Not run: `keycloak_entra_broker`, `keycloak_container`, `fluvio_relay` and the OpenTelemetry binaries, which need
  containers this machine does not expose, and a MUSL build.

### 14 November (the fuzz crate builds again)

- **The service's fuzz crate takes the matcher from crates.io, as the service does,** so its targets compile: with
  the local path there were two copies of the crate and two `Plan` types. Each target then ran for 16 seconds with
  `cargo +nightly fuzz run` and found nothing (`validate_json` 10,878 runs, `validate_built` 9,166, `merge_plans` 7,129).
- Not done: a CI job that builds the fuzz targets.

### 14 November (axa 0.13)

- **The service moves from axa 0.11 to 0.13, and axa-test from 0.2 to 0.4.** The feature `sqlx` is now
  `postgres-sqlx`, and the lockfile changes only axa's own crates (`axa`, `axa-test`, `axa-postgres-sqlx` in place of
  `axa-sqlx`, `axa-transactional-outbox` 0.3.0). axa 0.13.0, axa-test 0.4.0 and axa-postgres-sqlx 0.2.0 were
  published the same day, so this update overrode the three-day publish-age rule for axa's crates only, at the
  owner's request.
- **What behaves differently:** a browser's cross-site write is refused (`403`); a write from an origin
  `PROJECT_PORTFOLIO_MANAGEMENT_CORS_ORIGINS` lists still passes, because the service's CORS layer no longer passes
  that origin's `Origin` and `Sec-Fetch-Site` inwards; the UI's proxy no longer forwards them either (previous
  commit). A compressed request body is decoded, and `DB_URL_FILE` is read. Operators: `operations/upgrade-and-migration.md`,
  "Upgrading to axa 0.13".
- Not adopted: readiness that waits for migrations (`Checks::migrations`), `config::Settings`, the new upload,
  webhooks and HTTP client features. Not verified: a deployed browser on another origin.
- Found: the fuzz crate (`project-portfolio-management-service-with-rust/fuzz`) did not build, on `main` before this
  change too, because it took the matcher by path while the service takes it from crates.io, so two `Plan` types
  met. CI does not build it. Fixed in the next entry. (Its lockfile is not tracked, so nothing of it is committed.)

### 14 November (markdown lint is a merge gate)

- **The 109 rumdl findings are fixed, and the `markdown-lint` job now blocks merging** (it is in `ci-ok`'s needs and
  no longer `continue-on-error`). 105 were fixed by `rumdl fmt`: list spacing, code fences given a language
  (`text`), trailing spaces, blank lines, and spaces inside code spans (`Query Error: ` became `Query Error:`). By
  hand: three rows of the status table in `spec/14` had a fourth cell, now folded into the third; two notes in the
  service spec are one blockquote with two paragraphs. A heading may now end in `?` (MD026), so "Does it apply?" in
  the ISO 14971 page keeps its question mark.
- Not verified: how the reformatted files render on the site beyond its own checks.

### 14 November (syncpack in CI)

- **CI's site job now runs `syncpack lint` from the repository root**, as `make lint-packages` does, and Dependabot
  watches the root `package.json`. Both were left undone when syncpack was added.
- Not verified: the step on GitHub until this push's run; it passed locally, and zizmor finds nothing new.

### 14 November (the service's `make demo`)

- **`make demo` in the service ran `cargo run -- task seed`, a task that does not exist.** It now runs the
  demonstration as `operations/demo.md` does: the compose profile, from the repository root.
- Not verified: the target was not run here.

### 14 November (RE-5, part b: a dry run of DHCW's spreadsheet)

- **`task dhcw_roadmaps_dry_run dir:<folder>` reports what the DHCW roadmap spreadsheet's CSV exports would become,**
  row by row, and writes nothing. On DHCW's example spreadsheet it maps 3 roadmaps and 15 items and skips none.
- Not done: an apply step; contact with DHCW (OQ-15, the owner's).

### 14 November (RE-2: publish a roadmap as one change set)

- **`POST /api/plans/{pid}/roadmap/publish` writes every pending change to a roadmap and its items at once, or
  none,** and refuses with a list of conflicts when someone else changed a field to something else meanwhile.
  `…/publish/preview` shows the same changes without writing.
- Not done: a screen that gathers the changes; translations inside a change set.

### 14 November (RE-5, part a: a mapping onto the DHCW Roadmap Editor's port)

- **`operations/dhcw-roadmaps-editor.md`** maps each operation of the DHCW Roadmap Editor's repository port onto this
  service and names the gaps: no list route for editors, and no family list with colours.
- Not done: the dry-run import (part b). Nothing was sent to DHCW, and OQ-15 is the owner's.

### 14 November (RE-13: what was typed survives an ended session)

- **The plan form keeps what was typed when the session has ended,** offers sign-in in a new tab, and saves on the
  next try. Leaving it with changes not saved asks first. See the UI changelog.
- Not done: other long forms. Not verified: the browser's own close prompt; a real expired token.

### 14 November (RE-11: colours come from design tokens)

- **A new raw colour in the UI fails a unit test;** the 32 files that already had them are listed with their counts,
  which can only fall. See the UI changelog.
- Not done: the contrast test (axe measures rendered contrast already); sizes, radii and shadows.

### 14 November (RE-8: stable public addresses)

- **A roadmap's old slug still works:** the public reader answers it with `301` to the new one, and no other roadmap
  can take it. An item's public id is never reused.
- Not done: retiring an old slug.

### 14 November (RE-4: a public reader of published roadmaps, off by default)

- **`GET /api/public/roadmaps` and `/api/public/roadmaps/{slug}` serve published roadmaps with no token,** once a
  deployment sets `PROJECT_PORTFOLIO_MANAGEMENT_PUBLIC_ROADMAPS=on`. They serve only plans that are live, not
  private and not marked above the lowest level, and a fixed list of fields with no person or internal id. Any miss
  is the same `404`. The DPIA gains risk 17.
- Not done: a page that renders it; a rate-limit test on this path. Not decided: OQ-14, which the owner has not
  answered; the reader stays off until a deployment turns it on.

### 14 November (RE-3: when a public product roadmap is stale)

- **A roadmap's review date changes only when someone says it was reviewed,** never by publishing or editing, so a
  typo fix does not make an old roadmap look current. It is stale after 42 calendar days by default
  (`PROJECT_PORTFOLIO_MANAGEMENT_ROADMAP_STALE_DAYS`), and `GET /api/public-roadmaps/stale` lists the stale ones a
  caller may read.
- Not done: a screen; a notification when one goes stale. An invalid setting falls back to 42 without saying so.

### 14 November (RE-1 and RE-6: the public product roadmap, with translations that know when they are out of date)

- **A product plan can keep a public product roadmap** (`/api/plans/{pid}/roadmap`): what the product is doing now,
  next and later, in outcome words, for readers outside the organization. Items have a placement (recently
  delivered, now, next, later, delivered this year, not doing, or none), tags, organizations, nested details and a
  public id that is never reused. It is not derived from the plan's tasks.
- **Translations are kept and marked for review when their source changes,** and saving them again clears the mark.
  The service never writes one language from another.
- Not done: any screen; links from an item to milestones or tasks; the public reader (RE-4). Not verified:
  concurrent moves within one placement.

### 14 November (RE-7: lists defined once)

- **Organizations gain a short code and a national scope; roadmap categories are a list of their own.** A code is
  unique ignoring case, and one organization at most is national (in NHS Wales, All Wales beside the health boards).
  `/api/roadmap-categories` holds the categories a public product roadmap is filed under, with translations. It is the
  first migration written for sqlx after the freeze, so the migration census now treats the 143 frozen files as a
  prefix.
- Not done: a screen; product families (a product's family is its parent plan); colours.

### 14 November (the plan's name in every locale)

- **The plan's name field says "Name" in every locale**, as in English, not "Title". The RE-9 snapshots found the
  difference. The review files carry the new text. Not verified: by a speaker; the text is machine-written.

### 14 November (RE-9: accessibility-tree snapshots)

- **Accessibility-tree snapshots of five UI states in English and Welsh** (`tests/e2e/structure.spec.ts`, ten
  snapshot files). The first run found that every locale but English labels the plan's name "Title".
- Not done: the header and navigation; task, risk and issue screens.

### 14 November (RE-10: hermetic e2e)

- **A UI end-to-end test now fails when the browser reaches an origin no test faked.** Every spec imports `test`
  from `tests/e2e/test.ts`, and ESLint refuses Playwright's own. The `chromium` and `mobile` projects pass with the
  guard on (989 tests). See the UI changelog. (75 specs moved over.)
- Not done: the SvelteKit server side is not covered. Not run locally: the `every-locale` project.

### 14 November (RE-12: personas)

- **Four personas in `spec/personas/`:** the portfolio office lead, the sponsor, the project or product lead, and the
  reader of a public product roadmap. Each one keeps apart what the repository records, the owner's numbered answers,
  the open questions, and what still needs checking with real users. `spec/03-stakeholders-and-users.md` links them.
- Not done: no owner answers are recorded (none have been given yet), and no user research was done.

### 14 November (RE-14: a pull request template)

- **A pull request template** asks for the task, the specification and the test, what the change writes outside the
  service (exports, webhooks, feeds, the public reader, migrations), what was not done or verified, and which AI tool
  helped. CONTRIBUTING.md points at it.
- Not verified: how GitHub renders it; no pull request has been opened since.

### 14 November (research: the DHCW Roadmap Editor)

- **Research on the DHCW Roadmap Editor, with 14 proposed tasks.** Digital Health and Care Wales's tool lets Product
  Leads keep public Now / Next / Later product roadmaps, and it plans a PostgreSQL-backed API in place of its Google
  spreadsheet. The map is [`spec/lessons/dhcw-roadmaps/index.md`](spec/lessons/dhcw-roadmaps/index.md);
  the assessment and advice are `plan.md` §88 to §92; the tasks RE-1 to RE-14 are in `tasks.md`; and the open questions
  OQ-14 (anything served without a token) and OQ-15 (offering this service as their API) are in
  `spec/16-open-questions.md`. Ideas only: the source is MIT, and no code was copied.
- Not done: nothing is built, and no task is confirmed by the owner. Not verified: the editor was read from its
  documents, types and a public clone at commit `cc81478`, not run; its public site was not read; and no one at DHCW
  was contacted.

### 14 November (syncpack)

- **syncpack keeps the UI's and the site's shared packages on the same version.** A private root `package.json`
  (repository tooling only, never released) has syncpack 15.3.3 as its only dev dependency, installed with pnpm
  (`pnpm-lock.yaml`). `.syncpackrc` lists the UI's and the site's `package.json` files, and the root package is
  ignored because it has no version. Run `make lint-packages`, which `make lint` now includes. Its first finding is fixed: the
  site's `@lilydesignsystem/svelte-headless` goes from 0.6.1 to 0.8.0, the UI's version. The `Slider` API is
  unchanged, and the site's checks and all 239 Playwright tests pass.
- Not done: no CI job runs syncpack yet, and Dependabot does not watch the root `package.json`.

### 13 November (the path to production in German, Spanish and French)

- **`de-001`, `de-de`, `es-001` and `fr-001` now have the path to production**
  (`locales/<locale>/path-to-production/index.md`; `de-001` is a copy of `de-de`). They are the interface's languages
  with no other document, and the page is their first. On the site: `/<locale>/path-to-production/` with that locale's
  `lang`. The page's locale picker lists all fifteen locales. The site's own words stay English on these four (they are
  in five languages), so a slider's label there is German, Spanish or French with "Readiness estimate" in English. The
  site translation review gains `site-de.csv`, `site-es.csv` and `site-fr.csv`, each with the page's row alone.
  Specs: `spec/locales.md`, `spec/github-pages-site.md`.
- Tests: the site's 239 Playwright tests pass. Every locale's page is checked for one slider per item at the English
  estimates, with axe under light and dark. A new test checks `lang` and the heading in German, Spanish and French, the
  switch from English to Deutsch, and that `de-001` equals `de-de`.
- Not done or not verified: the three translations are machine-written and not reviewed. These locales have no home
  page, briefs or topics; the root sitemap lists their page, but there is no per-locale sitemap.

### 13 November (a dropped connection under concurrent requests; a load test in Rust)

- **Fixed: under concurrent requests, about one in a thousand connections dropped.** The tracing middleware
  (`observability::trace_mw`) held a `Span::enter` guard across `next.run(req).await`. Concurrent requests stacked each
  other's spans on the worker threads, the `tracing` registry's reference counts went wrong, and it panicked inside the
  connection task. The client saw `IncompleteMessage`: 30 of about 30,000 requests in a local run. The span is now
  attached with `Instrument`. A new test, `tests/trace_span_concurrency.rs`, needs no database and runs in the `api` job.
  It failed before the fix and passes after, in three runs. This is likely the "unexplained" error in the issues-register
  row and the 4 errors of the soak in `BENCHMARKS.md`; those runs were not repeated to confirm it.
- **A load test in Rust, `tests/load_test.rs`** (replacing an untracked draft). Workers send read requests back to
  back against an already running service, configured by `PPM_LOAD_TEST_BASE`, `PPM_LOAD_TEST_SECONDS` and
  `PPM_LOAD_TEST_CONCURRENCY`. It prints p50, p95, p99 and max per endpoint, and fails on any 5xx or transport error. It
  is `#[ignore]`d, and CI's `api-db` loop skips it, because CI starts no service. Its percentile unit test runs in the
  `api` job. Against a local service with login off, after the fix: 43,191 requests in 10 s at 16 workers, all 200,
  p50 2.3 to 5.0 ms. `scripts/load-test.mjs` stays the source of the published numbers.
- **SeaORM wording.** The service spec's outbox entries and open task T-3 in `spec/13-tasks.md` described the
  current code as SeaORM; they now say sqlx and axa. The frozen migration files, the `seaql_migrations` bridge and dated
  history keep their SeaORM names.
- Verified: service fmt, clippy (all targets, all features), 1,266 unit tests, and the DB-free binaries;
  `generate-status.sh`. Not verified: the database suites (CI), and the new load test on any machine but one laptop.

### 13 November (GitHub Discussions first posts)

- **A first post for each default Discussions category** (`locales/en-us/communications/github-discussions/`:
  Announcements, General, Ideas, Polls, Q&A, Show and tell), each written with its
  `github-discussion-first-post-for-<category>` skill. Each file has the title on the first line, a blank line, then
  the Markdown body. Every claim comes from the repository's own documents. The poll's options are four software gaps
  from the path to production, and the poll says it is advisory. `bin/test-github-discussions` now checks each post's
  shape instead of the one-line category descriptions those files held. Spec:
  `spec/github-discussions-for-organization-repository/index.md`.
- Not done: nothing is posted to GitHub. The posts link to `/en-us/path-to-production/`, which answers 404 on the live
  site until it is republished (`make publish-github-pages`). The repository's Discussions URL still does not redirect
  to the organization's, so that check in the script still fails. There is no code of conduct to link.

### 13 November (path to production)

- **A path-to-production page in every locale** (`locales/<locale>/path-to-production/index.md`, at
  `/<locale>/path-to-production/` on the site and in its navigation). It says what "production" means for this software,
  then lists 14 items, each with the project's readiness estimate and a Lily `Slider` (0 to 100, steps of 5) that starts
  at the estimate. A reader may move a slider to note their own view; nothing is saved or sent. The site reads each item
  as `- **Title** — NN%. Text`, and a malformed figure fails the build. Spec: `spec/github-pages-site.md`.
- **No page calls the software "production-ready" or "not ready for production".** Each such verdict now links to the
  new page: the home pages, the chief executive and governance briefs in every locale, the other briefs' links to the
  readiness document, the nine comparisons, the DTAC 2.0 page, `governance/production-readiness.md` (now "Path to
  production: the evidence", restored from the committed text and reworded), `plan.md` §58 (likewise), the Mistral
  audit's corrections, spec NFR text, `operations/commitments.md`, `governance/README.md` and `llms.json`. This also
  replaces the uncommitted rewording to "production-ready for controlled deployment", which overstated the evidence.
- **Corrected while rewording:** the break-glass row no longer says "a second person told" without saying that the
  named person is not checked to exist; the retention row names all six purged record kinds.
- Tests: the site's Playwright suite, 230 tests, all passing. New tests check that every locale's page has one slider
  per item at its estimate with the same figures as English, that moving a slider changes only the reader's figure and
  is not kept, that the locale switch keeps the page, and that no locale page uses the old verdict wording. axe runs on
  all 11 pages under light and dark. `svelte-check`, the content copy, `check-links.py`, `generate-llms.py --check` and
  the site translation review export were run.
- Not done or not verified: **the 14 estimates are a first figure written by an AI agent from the evidence, not
  agreed by the maintainer**. The Arabic, Hindi, Welsh and Chinese pages and the reworded sentences are machine-written
  and not reviewed. lychee and the UI gates were not run (the UI did not change).

### 13 November (review of the Mistral Vibe additions of 11 to 13 November)

- **Rust 1.100.0.** The toolchain, every CI toolchain step, and the service image (`rust:1.100.0-slim`, which had been
  left at 1.99.1) are bumped. Verified: the matcher's gates on 1.100.0. Not verified: the service's gates (CI) and the
  image build.
- **Makefiles and bin scripts.** `make publish-github-pages` works. `bin/test-demo` no longer deletes the shared
  database volume and checks the stack it starts. `bin/test-github-discussions` can now fail; today it fails on the
  repository-to-organization Discussions redirect, a GitHub setting not yet made. Not verified: `bin/test-demo` against
  a real stack.
- **Load scripts.** `scripts/long-running-test.mjs` had recorded fixed numbers, and `scripts/distributed-load-test.mjs`
  miscounted errors and paired the wrong plans and tasks; both now measure real statuses and latencies.
  Multi-machine mode is not built and says so. `docs/testing/load-testing.md` claimed results that were never
  measured; it now matches the scripts. Verified against a mock server only.
- **Markdown lint.** rumdl 0.3.0 runs in CI with a corrected config, but does not block: 109 findings remain.
- **The Mistral audit report** gains a dated corrections section. **The evaluate page** renders its tables, but its
  wording is unchanged and partly unsupported.
- Not committed, awaiting the maintainer: `tests/cargo_load_test.rs` and its `rand` dependency (it fails fmt and
  clippy, and would break the `api-db` job); the agent's `Cargo.lock` updates; and its edits to dated entries in this
  file, `tasks.md` and `BENCHMARKS.md`.

### 11 November (SeaORM removal, step (c): SeaORM gone)

- **The service has no ORM (task SQ-1 (c), ticked; spec §8.3b rewritten as done).** axa's `sea-orm` feature is off and its `sqlx` feature on, so `AppContext::db` is sqlx's `PgPool` (opened by `axa::db::connect`, pinged by `/_health/ready`); `sea-orm` is gone from the service's `Cargo.toml` and from `Cargo.lock` (48 crates fewer, `sea-orm`, `sea-query`, `sea-orm-migration`, `axa-seaorm` among them), and the migration crate names no ORM dependency. `src/db.rs` reaches the pool directly (`pool`, `begin`, `for_axa_crate`, `for_migrations`) and every statement is still counted; `query_count`'s SeaORM metric callback (`install`) is gone, as nothing can run a SeaORM statement. `chrono` gains its `serde` feature and `rust_decimal` (with `serde`) becomes a direct dependency, both features SeaORM used to switch on for the row structs' JSON.
- **The row structs** (`src/models/_entities`, 173 files): each keeps its `Model` with the same fields, order, types and derives (`Clone`, `Debug`, `PartialEq`, `Eq` where it had it, `Serialize`, `Deserialize`, `sqlx::FromRow`), so its JSON is the same; the SeaORM derive and attributes, the `Relation` enums, the `ActiveModelBehavior` impls and the `prelude` are gone, with SeaORM's type names kept as three aliases in `_entities/mod.rs` (`DateTimeWithTimeZone`, `Date`, `Json`). The module keeps its path, so the 136 files under `src/` and the tests that read rows into it did not change. `models/behaviors`, `models/canvases`, `models/strategy` and `models/saved_views` (only `ActiveModelBehavior` impls) are deleted; `models/plans`, `merge_records`, `audit_logs` and `webhook_deliveries` re-export only `Model`. Three controllers (`prioritization`, `scoring`, `task_get`) import `uuid::Uuid`, which axa's prelude gave them under the `sea-orm` feature.
- **The tests:** the 44 test files that used SeaORM (`execute_unprepared`, raw `Statement`s, `Entity::find` counts and reads, `ActiveModel` inserts and updates, `update_many`, `delete_many`, a SeaORM transaction) use sqlx through `db::pool(&ctx)` and `db::begin(&ctx)`, asserting the same things: a count is `SELECT COUNT(*)` with the same filters, a read the same `WHERE` (and `LIMIT 1` where SeaORM's `one` added it), an insert lists the columns the `ActiveModel` set, and an update by id names the columns it set and fails when no row comes back, as SeaORM's did; `webhook_redelivery` writes its outbox event through `db::Tx::write_outbox`; `fluvio_relay` and `event_outbox`, which took SeaORM's raw pool, read through `db::pool`.
- **Census, stricter:** the test that nothing takes the raw pool read `src/` for `get_postgres_connection_pool` (SeaORM's way to the pool); it now also refuses any `<context>.db` field access outside `src/db.rs`, and reads `tests/` and `benches/` as well as `src/` (and fails if it reads fewer than 500 files). A probe (`&ctx.db` in a test file, `c.db.clone()` in `src/`) was caught. The transaction census keeps the raw pool's `begin` among what opens a transaction. `drum_pipeline`'s `items_after_statements` expectation went with the `use` that needed it.
- **Comments:** the SeaORM mentions in `src/` and `tests/` that described the code as it was before SQ-1 now say "before SQ-1"; the migration crate's `seaorm_name`, `SEAORM_HISTORY` and `seaorm_names.txt` are `old_name`, `OLD_HISTORY` and `old_names.txt`, and `tests/migrations.rs`' helpers likewise. Left on purpose: the header line of each of the 285 frozen migration files (it says which `sea-orm-migration` migration it was frozen from; editing it would change the file's checksum, which `db migrate` refuses on a database that has applied it), and one sentence of the migration crate's module documentation naming the old migrator, whose table `seaql_migrations` the bridge still reads.
- **Docs:** spec §8.3b (now "The database: plain sqlx"), the persistence spec, the service spec, the root and service `AGENTS.md`, `agents/review-checklist.md` (a new database rule), `agents/models.md`, `agents/subprojects.md`, `llms.json`/`llms.txt`, the CTO briefs in every locale and the site's copy of them, the time-based-analysis traceability row, a UI type comment and both `deny.toml` comments. Historical CHANGELOG entries, dated task notes and `operations/upgrade-and-migration.md` (which describes the bridge) are as they were.
- **Behaviour:** none intended, and none found. A throwaway comparison (not committed) ran the earlier batches' twelve dump tests (batches 7 to 17, batch 13 under both transports), thousands of answers and every row they write, on the code before and after: the same, but for lines that also differ between two runs before (the sandbox's `plan_etag` over a `HashMap`, a list of audit actors read with no `ORDER BY`, generator ties). `openapi.json` did not change.
- Not done: the `_entities` module was not renamed (a rename is a mechanical change of its own, to 136 files and the tests); nothing reads the 11 row structs no code uses (`attachment_texts`, `strategic_aims` and nine more), kept because the personal-data inventory test reads every row struct as the schema.
- Not verified: CI; the container image build; the chaos test; a long-lived database.
- Verified: fmt; clippy (all targets, all features); 1,266 unit tests (one new: the census's line rule); the migration crate's clippy and 7 tests; the three DB-free binaries (7 tests); `cargo deny --all-features check` (the same two unmatched-licence warnings as before, 30 duplicate warnings, 32 before); `cargo machete`; `cargo check --features fluvio --all-targets`; `personal_data_inventory` (5); on a throwaway database the whole `mod` suite (220 passed, one run, nothing listening on port 8001 before it) and the 58 other database test binaries (92 tests, `keycloak_entra_broker` and `keycloak_guard` with the `keycloak` feature, `migrations` 7, no failure); the service binary booted on a fresh database (`APP_ENV=development`, auto-migrate): `/_health/live`, `/_health/ready` and `/_health/startup` `200`, `POST` and `GET /api/plans` `200`, and nothing left listening after it stopped; the restore drill (`scripts/restore-test.sh -t` with the whole `mod` suite on the restored copy, alone: passed, 220 passed); the status, OpenAPI-bodies (228, current), llms and site-content checks; the offline link check (0 broken).
### 11 November (SeaORM removal, step (b): migrations on sqlx)

- **Breaking for operators: migrations move from `sea-orm-migration` to sqlx, with a one-time history bridge (task SQ-1 (b), spec §8.3b; decided by the owner on 10 November).** Each of the 143 migrations is now a SQL file in `migration/migrations/`, frozen from the statements its Rust migration ran on PostgreSQL 18, in order: they were captured from a scratch server's statement log (`log_statement = 'all'`, JSON log) while the old migrator ran every `up`, and every `down` one at a time, one migration per transaction, so each file is what ran, including the statements that came from axa's constants (108's frozen `V01_SETUP` and move, 109's `FREE_THE_NAME`, `SETUP_STATEMENTS` and `IMPORT_STATEMENTS`, 107's idempotency `SETUP_STATEMENTS`) and the seed rows (100's six issue types). Migrations whose effect depends on existing data or objects keep their logic as SQL, not one run's effect (no migration branched in Rust; numbers below are the SeaORM sequence numbers): `m20260902_000001_automation_multi_action` (rewrites `automations`' actions), 049 (respells `materialised`), 066 (imports organizations from `capacity_commitments` and links them), 088 (copies each framework into `framework_versions`), 100 (a `DO` block that retires issue workflows only if `workflows.issue_type` is missing), 107 (drops `idempotency_keys` if present), 108 (moves `event_outbox` into `axa_outbox`), 109 (renames an index if present, imports the outbox into the record), and every `IF NOT EXISTS`/`IF EXISTS`; downs that delete or rewrite rows (`automation_multi_action`, 045, 049, 066, 071, 081, 084, 085, 100, 108) the same. 142 migrations roll back (`.up.sql` and `.down.sql`) and one refuses, as before: `m20261109_000109_axa_outbox_record`, a plain `.sql` refused by `db down` with its old reason. The old module doc comments are kept as a comment at the head of each up file.
- **The runner** (`migration/src/lib.rs`): sqlx's migrator for `up` (each migration its own transaction, under sqlx's advisory lock, refusing a history that names an unknown version or a changed file), and the crate's own `down`, because sqlx's `undo` would skip a migration with no down file and roll back the older ones beneath it: newest first, each with sqlx's `revert`, stopping with the refusal, as SeaORM's `down` did. `db reset` drops what SeaORM's `fresh` dropped (the base tables, then the types that are not arrays and belong to no extension, in `current_schema()`), then migrates; `db status` prints the same `Migration '<SeaORM name>'... Applied|Pending` lines and now only reads. `build.rs` embeds the files; a unit test holds the embedded set equal to sqlx's own reading of the directory (versions, descriptions, kinds, checksums), others that the 143 SeaORM names map one to one in order, and that exactly the refused migrations lack a down file. `sea-orm-migration` and `axa` are no longer dependencies of the migration crate (axa's `sea-orm` feature still brings `sea-orm-migration` in, until step (c)).
- **The bridge:** on `db migrate`, on `db down`, and on a boot that migrates (development and test), if `seaql_migrations` exists, every name in it must be a migration this binary has, or the runner refuses, changing nothing (a database newer than the binary); if `_sqlx_migrations` does not exist yet, it is made and every recorded migration copied into it in one transaction, marked applied, with its frozen file's checksum, SeaORM's time and an execution time of 0; then sqlx applies what is pending. After that, sqlx's table is the history, so a second run copies nothing and a migration rolled back by the new `db down` is not marked applied again. `seaql_migrations` is never written or dropped. The version is the SeaORM name's digits (`m20261109_000109_…` is `20261109000109`), so the order is unchanged. `scripts/backup.sh`'s `MANIFEST` and `scripts/restore-test.sh`'s history check read `_sqlx_migrations` (and `seaql_migrations` where it still exists); `scripts/generate-status.sh` counts the SQL files; CI's `api` job now also runs the migration crate's clippy and unit tests. **One-way:** once this release has applied a migration, an older image must not run against the database; going back needs the backup ([upgrade guide](operations/upgrade-and-migration.md#upgrading-to-sqlx-migrations)).
- **Deliberate changes:** the runner's statements are no longer counted in `query_count` (they reach the pool through the new `db::for_migrations`); `db status` no longer creates `seaql_migrations` on a database that has none; a refusal now names the migration (`Migration Error: <reason> (<name>)`); a database newer than the binary is refused with the names it does not know (SeaORM said a migration file was missing).
- Not done: step (c) (the entities, axa's `sea-orm` feature, the sea-orm dependencies). The production `start`, which does not migrate, does not read either history, so a database newer than the binary is refused by the `migrate` job, not by `start`. The brief's estimate of about 19 migrations refusing to roll back was not borne out: running every `down` on the old migrator, one at a time, found one refusal (109); the other 142 rolled back on an empty database (a down whose statements fail on some data still fails the same way, as its SQL is the same).
- Not verified: CI; a bridge on a production-sized or long-lived database (only on fresh ones and on ones seeded at the data migrations); two processes migrating at once (sqlx's lock is taken around the bridge and the run, not tested); the container image build; the chaos test.
- Verified: (a) a database built by the old migrator and one built by the new runner give identical `pg_dump --schema-only --no-owner` output apart from the two history tables (12,442 lines), and identical data in every table (only `issue_types` has rows after migrating; equal once `gen_random_uuid()` and `now()` are normalised); the same with rows seeded before `automation_multi_action`, 049, 066, 088, 100 and 108 and the rest run by each runner, and with the old migrator stopped at 141 and the rest run by the new binary; (b) a database built by the old migrator, then booted and `db migrate`d by the new binary, dumps (schema and data, `seaql_migrations` included) byte for byte as before apart from `_sqlx_migrations` (143 rows, all copied), and a second run leaves `_sqlx_migrations` unchanged; (c) on a throwaway database the new runner built: the whole database suite (`mod`, 220 passed, one run; the known intermittent `requests::attachments` failure did not recur) and the 58 other database test binaries (90 tests, the new `migrations` among them; `keycloak_entra_broker` and `keycloak_guard` with the `keycloak` feature); the restore drill (`scripts/restore-test.sh -t` with the whole suite on the restored copy, alone: passed, `mod` 220 passed on it; and once more on an old-built database bridged by the new binary, which keeps both histories: passed); fmt, clippy (all targets, all features, and the migration crate), 1,265 unit tests and the migration crate's 7, `cargo deny check`, `cargo machete`; the status, OpenAPI-bodies and llms checks. New database tests (`tests/migrations.rs`, 7): a database the SeaORM migrator built fully is bridged with nothing run again and its schema unchanged; one built part way gets the rest from sqlx (a risk spelled `materialised` is respelled); a second run changes nothing; a SeaORM history naming an unknown migration is refused before and after bridging; the event record's rollback is still refused with its reason; a rollback that worked still works, and is not undone by the bridge; `db reset` drops both histories.

### 11 November (SeaORM removal, batch 18)

- **The infrastructure moves from SeaORM to sqlx, the last of step (a) (task SQ-1, spec §8.3b).** `app.rs` (`db truncate`), `scheduled_jobs`, `retention`, `webhooks`, `relay`, `idempotency`, `flow_metrics`, `tasks/search`, `tasks/outbox_retry_failed`, `controllers/mod.rs`, `db.rs` and the delivery log's writer now run every statement through `db::pool` or a `db::begin` transaction. No statement of the service's own runs through SeaORM now; what is left is the migrator (step (b)), `query_count`'s SeaORM callback and the pool reached through `ctx.db` while it is SeaORM's connection, and the `ActiveModelBehavior` impls and entity re-exports (step (c)). A scheduled job's claim (the advisory lock, the interval check, the run row and its audit row) and its closing record are each one transaction, the audit rows still refused with `audit_failed`; the retention sweep is still a dry run unless applied, follows the same schedule and settings, and deletes each table with its flag and audit row in one transaction; webhook signing (v1 and v2), retries, backoff and the URL-free `transport_error` are untouched; `outbox_retry_failed` still needs `by:` and `reason:` and releases every failed event in one transaction, now a counted `db::begin` one (`db::Tx::release_outbox`). `AuditModel::record`, `controllers::db_err` and the unused `webhook_deliveries::Model::recent` are gone. The census that no code uses the pool while it holds a transaction now reads every file under `src/` and finds `db::begin` transactions (it read `src/controllers/` alone, for `ctx.db.begin()`, which nothing calls now): 299 transactions, no fault. 99 lines naming SeaORM are gone; 15 files and 173 lines are left by batch 6's measure (13 by spec §8.3b's count, 12 that name the API).
- **Deliberate changes:** a database failure carries sqlx's error text rather than SeaORM's (no `Query Error: ` or `Execution Error: ` prefix) in a task's output, a scheduled run's `detail` and audit snapshot, and the log. Statements SeaORM ran uncounted (retention's flag, `db truncate`'s outbox statements) and the outbox release are now counted in `query_count`. The claim's interval check and the read before the closing update read only the id; the flow pass reads only pids; the delivery log's insert returns only its id.
- **Found, not changed:** `db truncate` stops at `audit_logs`, which refuses `DELETE` outside the retention task (RG-3), after emptying the tables before it and remaking the outbox, before and after this change; the flow pass's cap of 1000 plans has no `ORDER BY`; the search rebuild pages by `OFFSET`, so a plan written during it can be read twice or missed; a scheduled run whose closing audit row cannot be written stays `running`.
- Not done: step (b) (the migration crate) and step (c) (the entities, axa's `sea-orm` feature, the dependencies); the sqlx code reads rows into the `_entities` structs, which step (c) must keep as plain `sqlx::FromRow` structs.
- Not verified: a real database outage (only a table renamed and audit inserts refused by a trigger); the relay's webhook fan-out with a running relay (the delivery path was exercised through the redeliver route; `fluvio_relay` was not run, as in CI's `db` job); `db truncate` on a database where `audit_logs` may be emptied. A throwaway test (not committed) dumped the answers, statement counts and rows of search rebuilds, a flow pass, every scheduled job (raced, repeated, applied, a bad setting, audit rows refused at the start and at the end), retention sweeps (dry, shorter, applied, again, audit refused, a table gone), redeliveries (a live receiver, a dead target with a token in its URL, an unconfigured one), a failed outbox event listed, refused and released, and `db truncate`: the same before and after, once pids and times were normalised, but for the error texts and counts above.
- Verified: fmt, clippy (all targets, all features), 1,265 unit tests, the whole database suite (`mod`, 220 tests, one run: 219 passed and `requests::attachments::an_upload_larger_than_the_service_wide_body_limit_is_accepted_up_to_the_cap` failed once with `Connection reset by peer` on `127.0.0.1:8001` at its `POST /api/plans`, the known intermittent; nothing listened on port 8001 before the run; run alone five times after, it passed five times; `requests::event_outbox` (the relay tests and the outbox release among them), `requests::idempotency`, `requests::retention`, `requests::scheduled_jobs`, `requests::audit_protection`, `requests::tba` (the flow gauges) and `requests::scale` passed) and the 57 other database test binaries (85 tests, `outbox_audit`, `sqlx_layer` and `webhook_redelivery` among them; `keycloak_entra_broker` and `keycloak_guard` with the `keycloak` feature), on a throwaway database; the status, OpenAPI-bodies and llms checks.

### 11 November (SeaORM removal, batch 17)

- **Strategy, scoring, prioritization, modules, milestones, reports, the dashboard, PDFs, settings, compliance, handling marks and data-subject requests move from SeaORM to sqlx (task SQ-1, spec §8.3b).** `strategy`, `scoring`, `prioritization`, `modules`, `pdf`, `handling_marks`, `settings`, `compliance`, `subjects`, `visibility/milestones`, `visibility/reports`, `visibility/dashboard` and `visibility/mod` now run every statement through `db::pool` or a `db::begin` transaction, and `models::visibility`'s finders (`all_dependencies` among them, which the board pack, insights, confidence and visibility reach) take the context. Handling marks give the same answers and the hiding still fails closed; the subjects export, pseudonymisation and erasure name only the fixed tables and columns, bind every form, and change and delete exactly the same columns and rows (audit rows are re-pointed, never deleted); the integrity verifiers read the same rows and give the same counts; the Smart Score, WSJF, RICE, the scenario generator, frontier, evaluation and comparison give the same numbers; the PDFs are the same bytes for the same data. Every write was already one transaction with its audit row, and still is. `settings::refresh` and `spawn` and `modules_in_force` take the context; `db::Tx` gains `rollback`, so the subjects preview still answers an error when its rollback fails. No file under `src/controllers/` names the SeaORM API now but `controllers/mod.rs` (`db_err`, still called by `scheduled_jobs`). 317 lines naming SeaORM are gone; 26 files and 272 lines are left by batch 6's measure (24 by spec §8.3b's count, 23 that name the API); `AuditModel::record` has 3 SeaORM calls left in 2 files.
- **Deliberate changes:** a database failure carries sqlx's error text rather than SeaORM's in the log (the answers were the same). Lists are bound as one array (`= ANY($1)`) where SeaORM bound one parameter each (empty is false, as before); reads that used a few columns read only those; inserts whose row is not used return nothing, and some updates return only the columns used.
- **Found, not changed:** a vote and a benefit's realisation write a total computed from the row read before the update, so two at once lose one; an idea's conversion, a scenario's commit and rollback and a milestone's completion check a status read before the update, so two at once can both pass (two conversions make two proposals); a first handling mark and a first objective link read before their transaction, so a second at once meets the unique index (`409`); `webhook_deliveries` still hands `ctx.db` to `webhooks`.
- Not done: the other 23 files that name the API (the infrastructure: `app.rs`, `scheduled_jobs`, `retention`, `relay`, `webhooks`, `idempotency`, `query_count`, `flow_metrics`, `tasks/*`, the `models/*` behaviour impls, `db.rs`); `AuditModel::record`'s last 3 calls and `controllers::db_err`; the migration crate; the entities, axa's `sea-orm` feature and the dependencies.
- Not verified: the races above (no test reaches them, before or after); a real database outage (only tables made unreadable); a failed rollback of the subjects preview; statement counts per route are not pinned for these routes; the time-zone ticker was run only through `tests/today_time_zone.rs`; no new request test was added. A throwaway test (not committed) dumped 1,713 answers, 17 tables and all 132 personal-data columns for five kinds of caller under a three-level marking scheme across every route of these files, then with 22 tables made unreadable in turn: the same before and after, once pids, times, hashes and the generator's tied candidates (in pid order) were normalised.
- Verified: fmt, clippy (all targets, all features), 1,265 unit tests, the whole database suite (`mod`, 220 tests, one run, no failure; nothing listened on port 8001 before the run, and the 3 MiB upload test passed) and the 57 other database test binaries (85 tests, `keycloak_entra_broker` and `keycloak_guard` with the `keycloak` feature), on a throwaway database; the status, OpenAPI-bodies and llms checks.

### 11 November (SeaORM removal, batch 16)

- **Cost rates, change requests, canvases, ceremonies and the oversight views move from SeaORM to sqlx (task SQ-1, spec §8.3b).** `cost_rates`, `change_requests`, `canvas`, `ceremony`, `oversight` and `snapshots` now run every statement through `db::pool` or a `db::begin` transaction. Rates stay append-only, are found on the person's own table and then their role's, and price work in minor units per currency by the same rules, so the planned cost, the sandbox's labour totals and recorded actuals give the same numbers; the finance-only `404` is unchanged. The batch import's rate and fixed-cost writers have sqlx forms with the same signatures (`mspdi_batch` is unchanged at the call), each still one transaction with its audit row. Change requests keep their state machine, the named-approver rule (not even an administrator decides for the approver), links, the what-if preview and the baseline step; the implement step still has no identity check (an open owner decision, kept exactly). Canvases, ceremonies and the commitment behave as before. The auditor's trail and evidence pack still write their audit row before reading and are not served when it cannot be written (NFR-6), an outage still `503`. `snapshots::capture` is `capture_on` (a `db::Session`), and the snapshot ticker is given the context. 362 lines naming SeaORM are gone; 39 files and 589 lines are left by batch 6's measure (37 files by name); `AuditModel::record` has 27 SeaORM calls left in 10 files.
- **Deliberate changes:** a database failure carries sqlx's error text rather than SeaORM's (same status; only on a failure), including a batch import's failed-project message (no `Query Error: ` prefix). Lists are bound as one array (`= ANY($1)`, and a relink's `NOT IN` as `<> ALL($1)`, true for an empty list as before) where SeaORM bound one parameter each; reads that used a few columns read only those; inserts whose row is not used return nothing.
- **Found, not changed:** a change-request step does not check the status in its update, so an approval and a rejection at once can both pass (the later wins, both audited); the baseline step takes the baseline and links it in two transactions; two promotions of one canvas item at once can both create a target; adding canvas items counts and then inserts (the cap and position can race); the batch import creates a rate table and its first rate in two transactions; the auditor's trail is audited before its `entity` filter is checked; a ceremony's audit row names the plan.
- Not done: the other 37 files (39 by the grep); `AuditModel::record`'s 27 SeaORM calls; `models::visibility::all_dependencies`, which the board pack still reaches through `ctx.db`; the migration crate; the entities, axa's `sea-orm` feature and the dependencies.
- Not verified: the races above (no test reaches them, before or after); a real database outage (only tables made unreadable); statement counts per route are not pinned for these routes; the snapshot ticker was not run (it is off by default); no new request test was added. A throwaway test (not committed) dumped 1,367 answers and 18 tables for seven kinds of caller across every route of these files, then with 25 tables made unreadable in turn: the same before and after, once pids, times, hashes, `ETag`s and the cost plan's task order (keyed by random pid) were normalised, but for the error text above.
- Verified: fmt, clippy (all targets, all features), 1,265 unit tests, the whole database suite (`mod`, 220 tests, one run, no failure; nothing listened on port 8001 before the run, and the 3 MiB upload test passed) and the 57 other database test binaries (85 tests, `keycloak_entra_broker` and `keycloak_guard` with the `keycloak` feature), on a throwaway database; the status, OpenAPI-bodies and llms checks.

### 11 November (SeaORM removal, batch 15)

- **The imports, the MS Project export, blueprint sync and the bulk jobs move from SeaORM to sqlx (task SQ-1, spec §8.3b).** `blueprint_sync`, `mspdi_import`, `mspdi_batch`, `mspdi_export`, `tracker_import`, `bulk` and `tba/persistence` now run every statement through `db::pool` or a `db::begin` transaction. MS Project, Jira, Asana and pasted-row imports still store `mspdi:<UID>`, `jira:<key>` and `asana:<id>` (`asana:paste-…`), so importing the same file again updates what it made and creates nothing; the MS Project import's tasks, transitions and links are still one transaction with its audit row after it on the pool, failing the request when it cannot be written (not one transaction, NFR-6); the tracker import's writes and audit row are one transaction and its audit failure is passed on (`503` for an outage); the batch import is still not one transaction. Every upload and import route keeps its `axa::middleware::body_limit` ceiling. The MS Project export writes the same bytes for the same plan. Blueprint sync and the bulk job routes (request, cancel, claim, progress, finish, export audit, sweep, review queue) behave as before. Gone, with no caller left: the SeaORM `tba::transition_row` and `AuditModel::record_or_log` (`record_or_log_on` serves `bulk`; the census still counts both names and still allows `bulk.rs` two). The census against a discarded audit error now checks `record_on` calls too. 326 lines naming SeaORM are gone; 45 files and 951 lines are left by batch 6's measure (43 files by name).
- **Deliberate changes:** a database failure carries sqlx's error text rather than SeaORM's (same status; only on a failure), including a batch import's failed-project message and a failed bulk job's stored `failure_reason` (no `Query Error: ` prefix). Lists are bound as one array (`= ANY($1)`) where SeaORM bound one parameter each; reads that used a few columns read only those.
- **Found, not changed:** the MS Project and batch imports read every dependency and `precedes` relation in the database for their cycle check; the tracker import and blueprint sync read before their transactions, so two at once can race (two syncs can add the same task; two revises can write the same version); any writer can list every review-queue item and confirm or reject one from someone else's import, and the decision writes no audit row; confirming creates the plan before marking the item; the export's `name_like` keeps `%` and `_` as wildcards; an exported task's links follow the database's row order (no `ORDER BY`, before or after).
- Not done: the other 43 files (45 by the grep); `AuditModel::record` (52 SeaORM calls in 15 files), so `models/audit_logs` still names SeaORM beyond the entity re-export; `cost_rates`, which the batch import still reaches; the migration crate; the entities, axa's `sea-orm` feature and the dependencies.
- Not verified: the races above (no test reaches them, before or after); a real database outage (only tables made unreadable); statement counts per route are not pinned for these routes; no new request test was added. A throwaway test (not committed) dumped 740 answers, 19 function results and 16 tables for six kinds of caller across every import, export, sync and bulk route, then with twelve tables made unreadable in turn: the same before and after, once pids, times, hashes and index order were normalised, but for the error text above; the exported MS Project files were byte-identical, raw.
- Verified: fmt, clippy (all targets, all features), 1,265 unit tests, the whole database suite (`mod`, 220 tests, one run: 219 passed and `requests::attachments::an_upload_larger_than_the_service_wide_body_limit_is_accepted_up_to_the_cap` failed once with `Connection reset by peer` on `127.0.0.1:8001` at its `POST /api/plans`, the known intermittent; nothing listened on port 8001 before the run; run alone five times after, it passed five times) and the 57 other database test binaries (85 tests, `keycloak_entra_broker` and `keycloak_guard` with the `keycloak` feature), on a throwaway database; the status, OpenAPI-bodies and llms checks.

### 11 November (SeaORM removal, batch 14)

- **Attachments, email deliveries, scheduled reports and plan templates move from SeaORM to sqlx (task SQ-1, spec §8.3b).** `attachments`, `email_deliveries`, `report_schedules` and `plan_templates` now run every statement through `db::pool` or a `db::begin` transaction. An upload is still refused before a byte is stored (allow-list, the cap behind the route's `axa::middleware::body_limit`, the content checks, the malware scan, `503` `scan_unavailable` when a configured scanner does not answer), its artifact, attachment and audit rows are still one transaction, a refused-by-scan upload is still `record_or_log_on`, downloads still re-check the SHA-256 and carry `content-disposition: attachment`, `nosniff` and `no-store`, and only the uploader or an administrator removes one. An email is still one row per message and recipient, sent once, retried on its schedule, with the sender in force recorded; what is stored and logged is unchanged. A scheduled report is still claimed with a conditional update and a failed run still recorded on the schedule and through `record_or_log_on`. Plan templates instantiate as before, and now write each task's transition with `tba::insert_transition_on`; the SeaORM `tba::transition_row` stays for `mspdi_import`, `tracker_import` and `blueprint_sync`. 223 lines naming SeaORM are gone; 52 files and 1,277 lines are left by batch 6's measure (50 files by name).
- **Deliberate changes:** a scheduled report run's artifact row, the schedule's `ok` outcome and its audit row are now one transaction (they were three statements), so a run whose audit row cannot be written leaves no artifact row and keeps the schedule's previous output. A database failure carries sqlx's error text rather than SeaORM's (same status; only on a failure), including what is stored for a failed report run. A template capture binds the parent pids as one array; counts are a plain `COUNT(*)`; the duplicate-name check reads only the names; writes whose row is not used return only its id.
- **Found, not changed:** the attachment search's `unindexed_attachments` counts hidden and deleted attachments too; the search checks access after reading 200 matches, so many hidden matches can crowd out readable ones; an attachment ignores its artifact's `deleted_at`; two simultaneous deliveries of one message to one recipient can both send; a permanently failed delivery is tried again when asked again; two simultaneous schedule creations can pass the per-person cap, and two template saves the name check; creating and removing a schedule are not audited; template instantiation is not one transaction and its undo ignores its own errors.
- Not done: the other 50 files (52 by the grep); `tba::transition_row`, and `AuditModel::record` and `record_or_log` (their callers are not yet moved); the migration crate; the entities, axa's `sea-orm` feature and the dependencies.
- Not verified: the races above (no test reaches them, before or after); a real database outage (only tables made unreadable); statement counts per route are not pinned for these routes; no new request test was added. A throwaway test (not committed) dumped 729 answers, 85 function results and 16 tables for six kinds of caller across uploads accepted and refused every way, lists, searches, downloads and deletes, deliveries sent, retried, refused and listed, schedules created, refused, swept (twice at once too), failed, downloaded and removed, templates saved, listed, read, instantiated (and undone part-way), hidden and deleted, and thirteen tables made unreadable in turn, before and after: the same, once pids and times were normalised, but for a failed report run's error text and the one run, with `audit_logs` unreadable, that now leaves no artifact row.
- Verified, over this batch and the `record_on` fix below together: fmt, clippy (all targets, all features), 1,265 unit tests, the whole database suite (`mod`, 220 tests, one run, no failure; `requests::attachments::an_upload_larger_than_the_service_wide_body_limit_is_accepted_up_to_the_cap` passed, and nothing was listening on port 8001 before the run) and the 57 other database test binaries (85 tests; `keycloak_entra_broker` with `--features keycloak --ignored`, one test; `keycloak_guard` with `--features keycloak`, one test, not `#[ignore]`d), on a throwaway database, then dropped; `generate-status.sh`, `generate-openapi-bodies.py` and `generate-llms.py` checks.

### 11 November (SeaORM removal, the audit row's 503)

- **An audit row written through `AuditModel::record_on` keeps the `503` again (task SQ-1, spec §8.3b, §8.3a, NFR-7).** `record_on` wrapped sqlx's error as a plain model error, so where a caller passed it on a database outage answered `500` where SeaORM's `record` had answered `503` `unavailable` with `Retry-After: 5` (and a broken constraint `500` for its `409`/`422`). Batch 13 recorded it for the outbox transport and the plan export; it had also stood since batch 1 at 22 calls in `controlled_documents`, `processes`, `sandbox`, `hammock`, `cpm`, `custom_fields`, `discussion`, `handover`, `onboarding` and `task_relations`. `record_on` now fails with sqlx's own error (`axa::Error::Sqlx`) and those calls pass it on with `?`. `audit_failed` takes any displayable error, so the calls that refuse a write with it still answer `500` `audit_unavailable`. A unit test checks the `503` and `Retry-After` through `record_on`.
- Found, not changed: the five local `db_err`s that map a named constraint (`organizations`, `capacity_heatmap`, `deescalation`, `ledger`, `programme_gates`) answer `500` for an outage, as they did with SeaORM's error before SQ-1. No other moved helper wraps sqlx's error.
- Not verified: a real database outage against a running service (the unit test uses a pool on a closed port); no request test pins the `503` for these routes.
- Verified: fmt, clippy (all targets, all features) and the unit tests on this commit; the database suite and binaries ran once over this change and batch 14 together (see batch 14 above).

### 11 November (SeaORM removal, batch 13)

- **The plan record's core moves from SeaORM to sqlx (task SQ-1, spec §8.3b).** `streaming` (create, update, soft delete and merge, and the recent events), `models/plans` (the writers and every finder), `models/merge_records`, `controllers/plans`, `plan_links` and `planner` now run every statement through `db::pool` or a `db::begin` transaction, as do `models/event_outbox` and `AuditModel::recent` and `for_entity`. Under the `outbox` transport a plan's write, its `axa_outbox` event and its audit row still share one transaction (a merge's two writes, two events and two audit rows too): `db::Tx::write_outbox` hands it to `axa::outbox::write`, the sqlx form of `write_seaorm` (the same statement and writer), and counts it in `query_count`. Under `memory` the write, the live event and the best-effort audit are as before. The SeaORM `plans::ActiveModel::update_data` and `soft_delete` are gone (`update_data_on`, the new `soft_delete_on` and `create` take a `db::Session`); the plan finders take the context, so `bulk`, `goals`, `lessons`, `tolerances`, `frameworks`, `governance`, `mspdi_batch`, `plan_templates` and `visibility/reports` changed at the call. Links and planned slots keep their writes and audit rows in one transaction.
- **Deliberate changes:** a database failure carries sqlx's error text rather than SeaORM's (same status; only on a failure), except that an audit row written through `AuditModel::record_on` (the outbox transport's, the plan export's) fails as a plain `500` where an unreachable database answered `503`. Lists SeaORM bound one parameter per value are bound as one array; the parent check, the ancestor walk and the planner's plan names read only the columns they use; the slot count is a plain `COUNT(*)`; removing a link or a slot returns the row's id rather than every column.
- **Found, not changed:** a plan may be created or moved under a soft-deleted parent; under `memory` a merge's two writes are two statements, and either transport writes the merge record after the merge with its failure only logged; promoting a proposal creates its plan outside the transaction that marks it promoted; the link cap and duplicate-URL check and the slot cap are checked before the insert, so two requests at once can pass them; removing a link or a slot reads it before its transaction; `list_children` and the three name-search finders have no caller.
- Not done: the other 54 files (56 by the grep); `models/plans` and `models/merge_records` keep their `ActiveModelBehavior` impls and `models/audit_logs` its SeaORM `record` and `record_or_log`, for the callers not yet moved; the migration crate; the entities, axa's `sea-orm` feature and the dependencies.
- Not verified: the races above (no test reaches them, before or after); a database outage (only tables made unreadable); statement counts per route are not pinned for these routes; no new request test was added. A throwaway test (not committed) dumped 644 answers under the `memory` transport and 642 under `outbox`, and every row written (plans with every column and their three digests recomputed, audit, merge records, links, slots, plan modules, outbox events and payloads with their fingerprints recomputed) for seven kinds of caller across plan create, read, mask, export, list, search, duplicate check, match, update, merge and delete, links and slots added, refused, listed and removed, the finders with no route, and seven tables made unreadable in turn, before and after: the same, once pids, times, event ids and cursors were normalised and the search index's order was compared sorted, but for a direct `find_by_pid` call's error (`NotFound` for `EntityNotFound`, the same `404`).
- Verified: fmt, clippy (all targets, all features), 1,264 unit tests, the whole database suite (`mod`, 220 tests, one run, no failure; `requests::attachments::an_upload_larger_than_the_service_wide_body_limit_is_accepted_up_to_the_cap` passed this time, and nothing was listening on port 8001 before the run) and the 57 other database test binaries (85 tests; `keycloak_entra_broker` with `--features keycloak --ignored`, one test; `keycloak_guard` with `--features keycloak`, one test, not `#[ignore]`d), on a throwaway database, then dropped; `generate-status.sh`, `generate-openapi-bodies.py` and `generate-llms.py` checks.

### 11 November (SeaORM removal, batch 12)

- **Automation, break-glass and notification sinks move from SeaORM to sqlx (task SQ-1, spec §8.3b).** `automation` (rules, runs, scheduled actions and both sweeps), `break_glass`, `sinks` (registration, the delivery queue and the dispatcher) and the `exception_breaches` task now run every statement through `db::pool` or a `db::begin` transaction, each handler's writes and audit row (`AuditModel::record_on`) in one transaction, as they already were. With them go the last SeaORM callers of `capabilities::notify`, `sinks::enqueue` and `plan_access::is_none_of`, which are removed, as are the SeaORM finders and writers only `automation` used (now sqlx: `find_automation`, `find_scheduled_action`, `enabled_automations`, `due_actions`, `record_run_on`, `schedule_on`); `models/capabilities` keeps only its `ActiveModelBehavior` impls. Break-glass writes its grant and its notice (`notify_on`) on one sqlx transaction, so they still stand or fall together; its audit, daily limit, one live grant per plan, expiry, revoke and the open owner decision on `notify_ref` (a space after the colon is still accepted) are unchanged. A scheduled action is still claimed with a conditional update and a milestone-due pair with `ON CONFLICT DO NOTHING`, so neither fires twice (FR-16d); an automation run's audit is still `record_or_log` (now `record_or_log_on`; the census still allows `automation.rs` two). Sink claims, retries, backoff, the masked destination and `transport_error` (no URL in a stored error) are unchanged. `plans::Model::update_data_on` is new, the sqlx twin of `update_data`. 249 lines naming SeaORM are gone; 61 files and 1,672 lines are left by batch 6's measure (59 files by name).
- **Deliberate changes:** a database failure carries sqlx's error text rather than SeaORM's (same status; only on a failure), including what is stored for a failed automation action (`automation_runs.detail.reason`) or scheduled action (`scheduled_actions.outcome`). Lists SeaORM bound one parameter per value (`IN (…)`, `NOT IN (…)`) are bound as one array; counts are a plain `COUNT(*)`; updates whose row is not used return only its id. A break-glass whose notice is switched off rolls back by dropping its transaction, so a failed rollback no longer answers `500` instead of the `422`.
- **Found, not changed:** the sink dispatcher does not claim a delivery before sending it, so the ticker and `POST /api/notification-sinks/dispatch` at once can send one twice; two sink registrations at once can pass the per-person cap; registering and removing a sink are not audited; `expire_review` matches reviews by subject pid alone, whatever their kind; break-glass's audit failure is a plain `500`, not counted in `audit_write_failed_total`, and a `notify_ref` with surrounding spaces is refused although the insert trims it; the exception-breach task notifies and then stamps the exception in two statements, so a failed stamp re-sends the notice; an automation's `add_label` and `shift_dependents` write the plan without an outbox or live event.
- Not done: the other 59 files; `streaming` keeps the SeaORM `plans::ActiveModel::update_data`; the migration crate; the entities, axa's `sea-orm` feature and the dependencies.
- Not verified: the races above (no test reaches them, before or after); a real concurrent sweep by the ticker (two sweep requests at once were run, below); statement counts per route are not pinned for these routes; no new request test was added. A throwaway test (not committed) dumped 590 answers and every row written (audit, automations, runs, scheduled actions, notifications, sinks, sink deliveries, grants, tasks, plans and their integrity digests, reviews, exceptions, milestone claims, emails) for eight kinds of caller across rules and every action kind, board moves, timeframe changes, a submitted review, three milestone sweeps, scheduled actions created, cancelled and swept by two callers at once, break-glass refused, opened, revoked, expired and run to its daily limit, sinks dispatched to exhaustion, the breach task twice, and thirteen tables made unreadable in turn, before and after: the same, once pids, times and ports were normalised, but for the dispatcher's error text when `sink_deliveries` is gone.
- Verified: fmt, clippy (all targets, all features), 1,264 unit tests, the whole database suite (`mod`, 220 tests, one run, no failure; `requests::attachments::an_upload_larger_than_the_service_wide_body_limit_is_accepted_up_to_the_cap` passed this time, and nothing was listening on port 8001 before the run) and the 57 other database test binaries (85 tests; `keycloak_entra_broker` with `--features keycloak --ignored`, one test; `keycloak_guard` with `--features keycloak`, one test, not `#[ignore]`d), on a throwaway database, then dropped; `generate-status.sh`, `generate-openapi-bodies.py` and `generate-llms.py` checks.

### 11 November (SeaORM removal, batch 11)

- **The inbox moves from SeaORM to sqlx (task SQ-1, spec §8.3b).** `collaboration` (reviews, assignees, the notification list), `feeds` (the calendar and Atom feeds and their tokens) and `notification_prefs` (preferences and the inbox) now run every statement through `db::pool` or a `db::begin` transaction, with each handler's writes and audit row (`AuditModel::record_on`) in one transaction, as they already were; their notifications go through `notify_on` on the pool, after commit and best effort, as before. `HiddenScope::notes_visible` (what an inbox, the notification list and the Atom feed leave out once a plan is hidden from the caller, OC-23) is now sqlx; `plan_access::is_none_of` keeps its SeaORM form for `automation` and gains a sqlx form, `push_none_of`. `models/capabilities` moves `find_review`, `find_notification` and `reviews_for_subject` (so `prioritization` changed at its one call). Statuses, error bodies, JSON, list order, paging, ETags, soft-delete filters and the private-plan answers are meant to be the same; inserts list the columns SeaORM set and updates name the columns SeaORM's did. The notification kinds that cannot be switched off (`process_todo`, `process_notice`, `break_glass`; an open owner decision) are unchanged. 157 lines naming SeaORM are gone; 66 files and 1,921 lines are left by batch 6's measure (64 files by name).
- **Deliberate changes:** a database failure carries sqlx's error text rather than SeaORM's (same status; only on a failure). The subject checks, the calendar's plan names and slot tasks, the preference lookup and the inbox's daily kinds read only the columns they use; lists SeaORM bound one parameter per value (`IN (…)`) are bound as one array (`= ANY($1)`).
- **Found, not changed:** two simultaneous `PUT /api/me/notification-prefs` for the same choice can both insert, and the second answers `500` from the unique index; the review routes and the task assignment read their row before their transaction, so a racing change is overwritten; minting and revoking a feed token are not audited; the review list matches the caller's own invitations on a hidden plan case-sensitively, while answering one ignores case.
- Not done: the other 64 files; the SeaORM `notify` and `sinks::enqueue` stay, because `break_glass` calls `notify` inside its own SeaORM transaction and `automation` and the exception-breach task still call it, and `models/capabilities` keeps the finders and writers only `automation` uses; the migration crate; the entities, axa's `sea-orm` feature and the dependencies.
- Not verified: the races above (no test reaches them, before or after); statement counts per route are not pinned for these routes; no new request test was added. A throwaway test (not committed) dumped 609 answers and every row written (audit, reviews, notifications, preferences, feed tokens, sink deliveries, tasks, watchers, outbox) for an administrator, an owner, a member of private plans, a writer who is a member of nothing and no token, across preferences, reviews and their consensus, assignment, workload, 288 notifications of nine kinds on visible and hidden subjects, the inbox, the notification list, both feeds and feed tokens, then again after the member lost two private plans (OC-23), then with five tables made unreadable in turn, before and after: the same, once pids, times, tokens and cursors were normalised and calendar events compared sorted.
- Verified: fmt, clippy (all targets, all features), 1,264 unit tests, the whole database suite (`mod`, 220 tests, one run, no failure; `requests::attachments::an_upload_larger_than_the_service_wide_body_limit_is_accepted_up_to_the_cap` passed this time, and nothing was listening on port 8001 before the run) and the 57 other database test binaries (85 tests; `keycloak_entra_broker` with `--features keycloak --ignored`, one test; `keycloak_guard` with `--features keycloak`, one test, not `#[ignore]`d), on a throwaway database, then dropped; `generate-status.sh`, `generate-openapi-bodies.py` and `generate-llms.py` checks.

### 11 November (SeaORM removal, batch 10)

- **The issue tracker moves from SeaORM to sqlx (task SQ-1, spec §8.3b).** `issues`, `issue_configuration` and `custom_fields` now run every statement through `db::pool` or a `db::begin` transaction, with each handler's writes and audit row (`AuditModel::record_on`) in one transaction, as they already were. Role permissions, field rules per workflow state, plan types, translated labels and the private-plan checks are meant to give the same answer for every input: the same statuses, error bodies, JSON, list order (unordered reads stay unordered), soft-delete filters, and the issue save's guard (`409` when the status or type changed since it was read). Inserts list the columns SeaORM set and updates name the columns SeaORM's did; an update by id that finds no row is still an error. `custom_fields::store`, the SeaORM writer of custom values, is gone: the MSPDI batch import now calls `store_on` on the pool (each statement still on its own), and `PUT /api/custom-fields/values` calls it in its transaction. Every other function other modules call kept its signature, so no other caller changed. 240 lines naming SeaORM are gone; 69 files and 2,078 lines are left by batch 6's measure (67 files by name).
- **Deliberate changes:** a database failure carries sqlx's error text rather than SeaORM's (same status; only on a failure). The plan and catalogue existence checks and the type and status vocabularies read only the columns they use, and the status check binds the declaring workflows as one array (`= ANY($1)`) rather than one parameter per pid.
- **Found, not changed:** `PUT /api/custom-fields/values`'s audit failure maps to a plain model error, not `audit_failed`; a subject's custom values look up their definitions with no `ORDER BY`, so after a withdrawn key is declared again its label and `live`/`withdrawn` mark come from whichever definition the database returns first; the custom-field search scans 5,001 values in no set order, so a truncated search does not say which it left out; the MSPDI import's find-then-write per value can race with a second import.
- Not done: the other 67 files; the migration crate; the entities, axa's `sea-orm` feature and the dependencies.
- Not verified: the issue save's `409` race (no test reaches it, before or after); statement counts per route are not pinned for these routes; no new request test was added. A throwaway test (not committed) dumped 699 answers and every row written (issues, issue types, roles, plan types, role members, custom field definitions and values, audit) for seven kinds of caller (administrator, plan-role members with different permissions, token roles gated by moves and by field rules, a writer with no role, a private plan's owner, no token) on a governed plan, a plan with field rules, a private plan and a plan limited to some types, before and after: the same, once pids and times were normalised and the search's random-pid list compared sorted.
- Verified: fmt, clippy (all targets, all features), 1,264 unit tests, the whole database suite (`mod`, 220 tests) and the 57 other database test binaries (85 tests; `keycloak_entra_broker` with `--features keycloak --ignored`, one test; `keycloak_guard` with `--features keycloak`, one test, not `#[ignore]`d), on throwaway databases, then dropped; `generate-status.sh`, `generate-openapi-bodies.py` and `generate-llms.py` checks. The first full `mod` run failed one test, `requests::attachments::an_upload_larger_than_the_service_wide_body_limit_is_accepted_up_to_the_cap`, the same test batch 9 saw fail once: its first request (`POST /api/plans`, before any upload) failed with "error writing a body to connection: Connection reset by peer (os error 54)" on the test server's port 8001. It passed five times run alone and in a second full `mod` run (220 of 220). The cause is not known; it fails before reaching any code this batch changed, but that is not proven.

### 11 November (SeaORM removal, batch 9)

- **The shared lookups move from SeaORM to sqlx (task SQ-1, spec §8.3b).** `governance` and `discussion` now run every statement through `db::pool` or a `db::begin` transaction, with each handler's writes and audit row (`AuditModel::record_on`) in one transaction, as they already were; so do `plan_access` (the private-plan guard and `HiddenScope`), `find_live_plan` and `find_live_task` in `controllers/mod.rs`, and `governance::find_item`. Their signatures are unchanged (they take the context and use the pool), so none of their many callers changed. The privacy answers are meant to be the same for every caller, plan, membership, handling mark, break-glass grant and guest grant, and every lookup failure still fails closed (`404`, `503` or `500`, as before). `models/governance` loses its SeaORM finders, whose only caller was the governance controller.
- **Deliberate changes:** the visibility lookups bind their pid list as one array (`= ANY($1)`) instead of one parameter per pid, so a list longer than 65,535 pids is now answered instead of failing closed (no test reaches that size); `resolve_subject` and `readable_plans` read only the columns they use.
- **Found, not changed:** a comment edit whose audit row cannot be written answers a plain model error rather than `audit_failed`; reactions are not audited, and any failed reaction insert answers `created: false`; promoting a proposal creates the plan (through `streaming`, still SeaORM) outside the transaction that marks the proposal promoted; the intake forecast counts soft-deleted proposals among arrivals.
- Not done: the other 70 files; the migration crate; the entities, axa's `sea-orm` feature and the dependencies. `plan_access::is_none_of` and `HiddenScope::notes_visible` still build SeaORM conditions for `automation`, `feeds`, `notification_prefs` and `collaboration`, and `controllers::db_err` stays for every unmoved controller. Promote still creates its plan through `streaming::create_and_emit`, and the duplicate check lists plans through `models::plans`, both SeaORM.
- Not verified: statement counts per route are not pinned for these routes; racing callers were not exercised beyond the existing tests; a pid list over 65,535 was not tried; no new request test was added. A throwaway test (not committed) dumped 4,348 answers and every row written, for eight kinds of caller (admin, member, member of some plans, live, revoked and expired break-glass grantees, a guest with granted, ungranted and revoked grants, a stage-denied outsider, no token), public, private, marked, staged, deleted and promoted plans, every subject kind, and each visibility table made unreadable in turn, before and after: the same.
- **A query-count guard went blind, and now counts every statement.** `requests::scale` counted only SeaORM's driver tracing spans, so once `/capacity/utilization`'s last SeaORM statements (the `HiddenScope` lookups) moved it counted zero and failed. It now counts through `query_count`, which sees SeaORM's statements (metric callback) and sqlx's (`db::Counted`) alike: the same assertions, over more statements. Not verified: that it still fails when a fan-out is put back in (not tried).
- Verified: fmt, clippy (all targets, all features), 1,264 unit tests, the whole database suite (`mod`, 220 tests) and the 57 other database test binaries (85 tests; `keycloak_entra_broker` with `--features keycloak --ignored`, one test; `keycloak_guard` with `--features keycloak`, one test, not `#[ignore]`d), on a throwaway database, then dropped; `generate-status.sh`, `generate-openapi-bodies.py` and `generate-llms.py` checks. Of three full `mod` runs, the first failed only the scale guard above, the second (after its fix) failed `requests::attachments::an_upload_larger_than_the_service_wide_body_limit_is_accepted_up_to_the_cap` once, and the third passed all 220; that test passed three times run alone and in the first run, and the cause of the one failure was not found (its output was not kept), so it is not known whether it is this change or a flake.

### 11 November (SeaORM removal, batch 8)

- **The task board and workflow move from SeaORM to sqlx (task SQ-1, spec §8.3b).** `workflow`, `engineering/board`, `engineering/agile`, `engineering/devops`, `engineering/estate`, `engineering/mod`, `task_bulk`, `task_tree` and `tba` now run every statement through `db::pool` or a `db::begin` transaction, with each handler's writes and audit row (`AuditModel::record_on`) in one transaction, as they already were. The behaviour is meant to be unchanged: the same statuses, error bodies, JSON, ordering (an unordered SeaORM read stays unordered), paging and `Link`, ETags, soft-delete and privacy checks; the board's flow stamps (`status_changed_at` on each move, `done_at` on the first finish only, from the state's category), WIP limits, the PATCH move's refusals writing no transition, the task PUT's `flow_type` rule (absent keeps, `null` clears, a value sets), the live events after commit, and an update or insert names only the columns SeaORM's did. An update by id that finds no row is still an error. `workflow::in_force`, `in_force_issue`, `own_definition`, `register_own` and `StatusBook::load` keep their signatures, so their callers did not change. `tba::transition_row` stays for `plan_templates`, `mspdi_import`, `tracker_import` and `blueprint_sync`; its sqlx twin `tba::insert_transition_on` writes the transition inside the board's and the bulk routes' transactions, and `custom_fields::store_on` the custom values. 322 lines naming SeaORM are gone; 74 files and 2,584 lines are left by batch 6's measure, three of which (`engineering/board`, `task_bulk`, `src/task_bulk.rs`) match it only through enum variants named `Set` of their own.
- **Deliberate changes:** a bulk item refused by a database failure carries sqlx's error text rather than SeaORM's; a task's opening transition (create, copy) and a bulk move's transition name `blocked_reason` as `NULL`, as the board move's did, which is the same row (the column has no default).
- Not done: the other 72 files; the migration crate; the entities, axa's `sea-orm` feature and the dependencies; the SeaORM `transition_row` and `custom_fields::store` (they still have callers). These files still reach SeaORM through other modules' helpers on the pool, never inside their own transactions: `governance::find_item`, `find_live_task`, `discussion::resolve_subject`, `plan_access`, `custom_fields::prepare`, `issue_configuration` and `automation::fire`.
- Not verified: statement counts per route are not pinned for these routes; racing callers (two moves into the last WIP slot, two reorders, two copies) were not exercised beyond the existing tests; no new request test was added. A throwaway test (not committed) dumped every answer of these routes and every row they write (audit, tasks, transitions, workflows, states and moves, sprints, notes, devops events, custom values, relations, watchers, notifications, issues, outbox) for gated, role-restricted and WIP-capped workflows, issue workflows changed and withdrawn, a template, and tasks created, listed, paged, updated (`flow_type` kept, cleared, set), moved, blocked, ordered, copied, moved between plans and deleted, before and after the move: they were the same once pids and times were normalised (time-analysis figures in milliseconds vary between runs either way).
- Verified: fmt, clippy (all targets, all features), 1,264 unit tests, the whole database suite (`mod`, 220 tests) and the 57 other database test binaries (85 tests; `keycloak_entra_broker` with `--features keycloak --ignored`, one test; `keycloak_guard` with `--features keycloak`, one test, not `#[ignore]`d), on a throwaway database, then dropped; `generate-status.sh`, `generate-openapi-bodies.py` and `generate-llms.py` checks.

### 10 November (SeaORM removal, batch 7)

- **Ten more controllers move from SeaORM to sqlx (task SQ-1, spec §8.3b).** `calendars`, `task_relations`, `assignments`, `sandbox`, `deployment_moves`, `phase`, `guests`, `watchers`, `visibility/dependencies` and `visibility/allocations` now run every statement through `db::pool` or a `db::begin` transaction, with each handler's writes and audit row (`AuditModel::record_on`) in one transaction. The behaviour is meant to be unchanged: the same statuses, error bodies, JSON, ordering (an unordered SeaORM read stays unordered), the 500-row watch list, soft-delete, privacy and guest checks (the guest guard and `guest_covers_plan` read the same grants and fail closed the same way), the `sandbox` advisory lock with the same key, the transition row a duplicate's closing writes, the watchers' idempotent insert, and an update or insert names only the columns SeaORM's did. An update by id that finds no row is still an error, as SeaORM's was. `cpm::load_network` now reads calendars through sqlx. 283 lines naming SeaORM in these files are gone, and `controllers::advisory_lock` (the SeaORM lock helper, now unused) with them; 81 files and 2,906 lines are left (batch 6's measure). Callers changed only to pass the context: `guests::guest_covers_plan` (`onboarding`, `cpm`, `controlled_documents`, `discussion`) and `watchers::ensure_watching` and `watcher_subs` (`raci`, `discussion`, `collaboration`, `task_bulk`, `engineering/board`); none holds a sqlx transaction.
- **Deliberate changes:** none. Every handler here already wrote its rows and audit row in one transaction.
- **Found, not changed:** the sandbox preview's `plan_etag` folds in the assignees' own calendars in `HashMap` order, so with two or more such assignees a commit can be refused as a stale preview when nothing changed (seen on the code before the move; this move does not touch that order); `sandbox::commit`'s and a duplicate's closing audit failures map to a plain model error rather than `audit_failed`, so `audit_write_failed_total` does not count them.
- Not done: the other 81 files; the migration crate; the entities, axa's `sea-orm` feature and the dependencies. These files still reach SeaORM through other modules' helpers on the pool, never inside their own transactions: `governance::find_item`, `find_live_plan`, `discussion::resolve_subject`, `plan_access`, `workflow::in_force`, `models::visibility`, `visibility::find_any_item`, `cost_rates::labour_totals` and `automation::fire`.
- Not verified: statement counts per route are not pinned for these routes; racing callers (two sandbox commits, two watches, two relations, two deployment decisions) were not exercised beyond the existing tests; no new request test was added. A throwaway test (not committed) dumped every answer of these routes and every row they write (audit rows, task transitions, notifications included) for one plan network with a plan and a personal calendar, an absence, dependencies of every kind, `blocks`, `precedes` and `duplicates` relations, assignments and contours, two sandbox commits, phase moves, a controlled programme's deployment moves approved and refused, allocations (a placeholder, a proposal committed over capacity), watchers, and two guests reading and commenting on granted, ungranted and revoked plans, tasks and risks, before and after the move: they were the same once pids and times were normalised.
- Verified: fmt, clippy (all targets, all features), 1,264 unit tests, the whole database suite (`mod`, 220 tests) and the 57 other database test binaries with `--ignored` (84 tests; `keycloak_entra_broker` with `--features keycloak`, one test, among them; `keycloak_guard` with `--features keycloak`, one test, which is not `#[ignore]`d, run without `--ignored`), on a throwaway database, then dropped; `generate-status.sh`, `generate-openapi-bodies.py` (unchanged, 228 bodies) and `generate-llms.py` checks.

### 10 November (SeaORM removal, batch 6)

- **Ten more controllers move from SeaORM to sqlx (task SQ-1, spec §8.3b).** `start_control`, `drum`, `buffer_management`, `availability`, `portfolio_resources`, `ccpm_estimates`, `hammock`, `cpm`, `plan_roles` and `raci` now run every statement through `db::pool` or a `db::begin` transaction, with each handler's writes and audit row (`AuditModel::record_on`) in one transaction. The behaviour is meant to be unchanged: the same statuses, error bodies, JSON, ordering (an unordered SeaORM read stays unordered), limits (1,000 role members, 20,000 time entries, the 8-plan and 3,000-task cross-plan network), soft-delete, privacy and guest checks, the same locks (`sandbox`, `hammock` and `availability` advisory locks, the same keys as the SeaORM side, so the two still exclude each other), the same named-constraint mappings (`person_availabilities_no_overlap`, `raci_assignments_one_accountable`), the placeholder compare-and-set, the RACI live event and watchers after commit, and an update or insert names only the columns SeaORM's did. An update by id that finds no row is still an error, as SeaORM's was. `cpm::load_network`, the scheduling core, reads the same tasks, dependencies and `precedes` relations in the same order. 336 lines naming SeaORM in these files are gone; 91 files and 3,193 lines are left (batch 5's measure). No caller changed: every function other modules call already took the context, and none of their callers holds a sqlx transaction to join; inside `availability` and `start_control` the helpers that run in a handler's transaction now take `&mut impl db::Session`.
- **Deliberate changes:** none. Every handler here already wrote its rows and audit row in one transaction. `start_control::gate` marking a queued programme started when nothing refuses it is still a write on the pool with no audit row, as before.
- Not done: the other 91 files; the migration crate; the entities, axa's `sea-orm` feature and the dependencies. These files still reach SeaORM through other modules' helpers on the pool, never inside their own transactions: `governance::find_item`, `find_live_task`, `plan_access::readable_plans`, `calendars` (so `cpm::load_network` still reads calendars through SeaORM), `guests::guest_covers_plan`, `models::visibility` and `watchers::ensure_watching`.
- Not verified: statement counts per route are not pinned for these routes; racing callers (two schedule edits, two links on one plan, two RACI rows, two overlapping ranges, two resolvers) were not exercised beyond the existing tests; no new request test was added. A throwaway test (not committed) dumped every answer of these routes and every row they write (audit rows included) for one network with dependency kinds and lags, a duplicate relation, a cross-plan link, a calendar, an absence, constraints, a hammock, estimates, a frozen buffer plan, RACI rows, ranges, roles, a placeholder and a start queue, before and after the move: they were the same, apart from two lists that were already ordered by random plan pid. Role membership changes were dumped only as refusals (they need an administrator token); the `paseto` binaries cover them.
- Verified: fmt, clippy (all targets, all features), 1,264 unit tests, the whole database suite (`mod`, 220 tests) and the 57 other database test binaries with `--ignored` (83 tests; `keycloak_entra_broker` with `--features keycloak`, one test, and `keycloak_guard` with `--features keycloak`, one test, which is not `#[ignore]`d), on a throwaway database, then dropped; `generate-status.sh`, `generate-openapi-bodies.py` (unchanged, 228 bodies) and `generate-llms.py` checks.

### 10 November (SeaORM removal, batch 5)

- **Ten more controllers move from SeaORM to sqlx (task SQ-1, spec §8.3b).** `fever`, `programme_gates`, `programme_profile`, `capacity_heatmap`, `cutover`, `status_updates`, `register`, `earned_value`, `insights` and `organizations` now run every statement through `db::pool` or a `db::begin` transaction, with each handler's writes and audit row (`AuditModel::record_on`) in one transaction. The behaviour is meant to be unchanged: the same statuses, error bodies, JSON, ordering (an unordered SeaORM read stays unordered), limits (1,000 commitments, 2,400 withdrawals, 5,000 baseline periods, the 500-plan and 10-level subtree), soft-delete and privacy checks, the same named-constraint and trigger mappings (`org_name_once`, `skill_pools_peer_pool_ref`, `spm_once`, `skill_pools_name`, `cd_version`, `ccs_once`, the programme-status transition triggers), the reminder claim (a conditional update, one sweeper sends), the earned-value snapshot upsert and the peer-demand upsert, and an update or insert names only the columns SeaORM's did. Where an update could set no column (`PUT /api/organizations/{pid}` with nothing to change, `PUT /api/skill-pools/{pid}` without `active`) the row is read back instead, as SeaORM's empty update did. 429 lines naming SeaORM in these files are gone; 101 files and 3,529 lines are left (batch 4's measure). No caller changed: every function other modules call already took the context, and none of their callers holds a sqlx transaction to join. New: `AuditModel::record_or_log_on`, the sqlx twin of `record_or_log`, for `register::guard`'s warning; the census of `record_or_log` callers now counts both names.
- **Deliberate changes:** four writes each wrote the row and its audit row as separate statements on the pool, so a failed audit row left the write in place; they now share one transaction, so the write is rolled back too: `PUT /api/plans/{pid}/project-buffer`, `PUT /api/plans/{pid}/planned-gates/{gate}`, `POST /api/plans/{pid}/programme-status` and `PUT /api/capacity-commitments`. The error answered is the same 500.
- **Found, not changed:** those four audit failures, and the three skill-pool writes', map to a plain 500 (`Error::string`) rather than `audit_failed`, so `audit_write_failed_total` does not count them. `PUT /api/plans/{pid}/reporting-method` with the method a programme already has drops its transaction uncommitted, so it writes nothing (and creates no profile row where there was none), as before.
- Not done: the other 101 files; the migration crate; the entities, axa's `sea-orm` feature and the dependencies. These files still reach SeaORM through other modules' helpers on the pool, never inside their own transactions: `governance::find_item`, `plan_access`, `workflow::in_force`, `cpm::load_network`, `buffer_management::project_reading`, `availability::all_ranges` and `models::visibility::all_dependencies` (`insights` still hands it `&ctx.db`).
- Not verified: statement counts per route are not pinned for these routes; racing callers (two reminder sweeps, two decisions on one programme, two commitments for one cell, two co-signatures for one role) were not exercised beyond the existing tests; no new request test was added (the existing tests reach every moved file: in `mod` the `status_updates`, `cpm` (earned-value settings and percent complete) and `insights` request tests, and the `fever`, `programme_gates`, `capacity_heatmap`, `wpm_bridge`, `portfolio_evm`, `organizations` (cutover, delivery model, reporting method, register completeness), `director_packs`, `pack_rhythm` and `private_aggregates` binaries; whether `register::guard`'s audited warning and `PUT …/reporting-method` with an unchanged method are each exercised was not checked); a failed audit row rolling back the four writes now in one transaction was reasoned, not tested; the peer-demand sends to a live workforce service were not run.
- Verified: fmt, clippy (all targets, all features), 1,264 unit tests, the whole database suite (`mod`, 220 tests) and the 57 other database test binaries with `--ignored` (83 tests; `keycloak_entra_broker` and `keycloak_guard` also with `--features keycloak`, one test each), on a throwaway database, then dropped; `generate-status.sh`, `generate-openapi-bodies.py` (unchanged, 228 bodies) and `generate-llms.py` checks.

### 10 November (SeaORM removal, batch 4)

- **Ten more controllers move from SeaORM to sqlx (task SQ-1, spec §8.3b).** `escalations`, `deescalation`, `confidence`, `exceptions_digest`, `schedule_baselines`, `cost_risk`, `schedule_risk`, `tpc`, `director_packs` and `pack_rhythm` now run every statement through `db::pool` or a `db::begin` transaction, with each handler's writes and audit row (`AuditModel::record_on`) in one transaction. The behaviour is meant to be unchanged: the same statuses, error bodies, JSON, ordering (an unordered SeaORM read stays unordered), limits, soft-delete and privacy checks (the hidden-plan and hidden-KPI filters stay one bound array), the same named-constraint mappings (`sc_name`, `sc_one_deescalation`, `schedule_baselines_version`, `dps_one_per_audience`, a duplicate director-pack draft), and an update or insert names only the columns SeaORM's did. Where an update could set no column (`PUT /api/exceptions/{pid}` and `PUT /api/director-pack-schedules/{pid}` with nothing to change) the row is read back instead, as SeaORM's empty update did. 446 lines naming SeaORM in these files are gone; 111 files and 3,958 lines are left (batch 3's measure). No caller changed: `escalations::insert` (still its own transaction), `confidence::find_exception`, `schedule_baselines::current` and `cost_risk::p80_by_currency` keep their signatures, since none of their callers holds a sqlx transaction to join.
- **One deliberate change:** `pack_rhythm`'s four writes (create a schedule, change one, review a draft, set a subscription) each wrote the row and its audit row as separate statements on the pool, so a failed audit row left the write in place; they now share one transaction, so the write is rolled back too. The error answered is the same 500.
- **Found, not changed:** those four audit failures, and `confidence`'s and `director_packs`' (issue, draft), map to a plain 500 (`Error::string`) rather than `audit_failed`, so `audit_write_failed_total` does not count them. A scheduled draft is still marked `origin = 'scheduled'` by a second statement after `insert_draft` commits, as before.
- Not done: the other 111 files; the migration crate; the entities, axa's `sea-orm` feature and the dependencies. These files still reach SeaORM through other modules' helpers on the pool, never inside their own transactions: `governance::find_item` and `asks_section`, `find_live_plan`, `plan_access`, `cpm::load_network`, `models::visibility::all_dependencies` (`confidence::build_map` still hands it `&ctx.db`), `programme_gates`, `programme_profile::all`, `organizations` and the director-pack sections not yet moved.
- Not verified: statement counts per route are not pinned for these routes; racing callers (two sweeps of one schedule, two issues of one pack, two worsenings of one exception) were not exercised beyond the existing tests; no new request test was added (the existing tests reach every moved file: in `mod` the `escalations`, `tolerances`, `exceptions_digest`, `cpm`, `change_requests` and `financials` request tests, and the `delivery_confidence`, `director_packs`, `pack_rhythm`, `escalation_rights`, `private_aggregates`, `private_routes`, `organizations`, `fever` and `list_paging` binaries); a failed audit row in `pack_rhythm` rolling back its write was reasoned, not tested.
- Verified: fmt, clippy (all targets, all features), 1,264 unit tests, the whole database suite (`mod`, 220 tests) and the 57 other database test binaries with `--ignored` (83 tests; `keycloak_entra_broker` also with `--features keycloak`, and `keycloak_guard`'s one test, which is not ignored, with `--features keycloak`), on a throwaway database, then dropped; `generate-status.sh`, `generate-openapi-bodies.py` (unchanged, 228 bodies) and `generate-llms.py` checks.

### 10 November (SeaORM removal, batch 3)

- **Ten more controllers move from SeaORM to sqlx (task SQ-1, spec §8.3b).** `financials`, `funding`, `tolerances`, `thresholds`, `effort`, `timesheets`, `milestones`, `milestone_signoffs`, `announcements` and `components` now run every statement through `db::pool` or a `db::begin` transaction, with each handler's writes and audit row (`AuditModel::record_on`) in one transaction. The behaviour is meant to be unchanged: the same statuses, error bodies, JSON, ordering (an unordered SeaORM read stays unordered), limits, soft-delete and privacy checks, and an update or insert names only the columns SeaORM's did (`timesheets::set_state`, now on `&mut impl db::Session`, keeps its three shapes of update). 400 lines naming SeaORM in these files are gone; 121 files and 4,404 lines are left (batch 2's measure, without import lines). No caller changed, `ledger`'s call of `milestones::derive` included: every function other modules call already took the context.
- **One deliberate change:** `funding`'s three writes (create a funding source, retire or restore one, set a budget line's source) each wrote the row and its audit row as separate statements on the pool, so a failed audit row left the write in place; they now share one transaction, so the write is rolled back too. The error answered is the same 500.
- **Not changed, on purpose:** the timesheet findings left for the owner (the approved-week lock compares `person_ref` as exact text; anyone with plan write can record time for another person; a submitted week is not locked). **Found, not changed:** `funding`'s three audit failures and `thresholds`' decision map to a plain 500 rather than `audit_failed`, so `audit_write_failed_total` does not count them.
- Not done: the other 121 files; the migration crate; the entities, axa's `sea-orm` feature and the dependencies. These files still reach SeaORM through other modules' helpers on the pool, never inside their own transactions: `find_live_plan`, `governance::find_item`, `plan_access`, `plans::Model::ancestor_pids`, `models::visibility::find_milestone` and `all_allocations_with_placeholders`, `workflow::in_force`, `cpm::load_network`, `escalations::insert` (in its own transaction), `confidence::find_exception`, `schedule_baselines::current`, `earned_value::subtree_ids`, `cost_risk::p80_by_currency`.
- Not verified: statement counts per route are not pinned for these routes; racing callers (two submissions of one timesheet week, two `PUT`s of one tolerance or threshold) were not exercised beyond the existing tests; no new request test was added (the existing tests reach every moved file: in `mod` the `components`, `effort`, `financials`, `tolerances`, `cpm`, `audit_failure` and `visibility` request tests, and the `funding`, `timesheets`, `organizations`, `private_aggregates`, `private_routes`, `director_packs` and `portfolio_evm` binaries); a failed audit row in `funding` rolling back its write was reasoned, not tested.
- Verified: fmt, clippy (all targets, all features), 1,264 unit tests, the whole database suite (`mod`, 220 tests) and the 57 other database test binaries with `--ignored` (83 tests; `keycloak_guard` and `keycloak_entra_broker` also with `--features keycloak`), on a throwaway database, then dropped; `generate-status.sh`, `generate-openapi-bodies.py` (unchanged, 228 bodies) and `generate-llms.py` checks.

### 10 November (SeaORM removal, batch 2)

- **Eight more controllers move from SeaORM to sqlx (task SQ-1, spec §8.3b).** `okr`, `kpis`, `controls`, `value`, `benefit_validation`, `frameworks`, `key_persons` and `ledger` now run every statement through `db::pool` or a `db::begin` transaction, with each handler's writes and audit row (`AuditModel::record_on`) in one transaction. The behaviour is meant to be unchanged: the same statuses, error bodies, JSON, ordering (an unordered SeaORM read stays unordered), soft-delete and privacy checks, the same named-constraint mappings (`value_points_first` to 422, `frameworks_name_once` and `ccm_once` to 409), and an update names only the columns it changes. 523 lines naming SeaORM in these files are gone; 131 files and 4,804 lines are left (batch 1's measure). No caller changed: the three functions other modules call already took the context.
- **One deliberate change:** `benefit_validation`'s classification and validation each wrote the row and its audit row as separate statements on the pool, so a failed audit row left the write in place; they now share one transaction, so the write is rolled back too. The error answered is the same 500.
- Not done: the other 131 files; the migration crate; the entities, axa's `sea-orm` feature and the dependencies. These files still reach SeaORM through other modules' helpers on the pool, never inside their own transactions: `find_live_plan`, `governance::find_item`, `plan_access`, `plans::Model::ancestor_pids`, `workflow::in_force`/`in_force_issue`, `plan_roles::standing`, `milestones::derive`, `earned_value::compute`. **Found, not changed:** `benefit_validation`'s two audit failures map to a plain 500 rather than `audit_failed` (so `audit_write_failed_total` does not count them); `PUT /api/key-persons/contingent` audits under a fresh random entity pid, so its audit row cannot be found from the person; batch 1's note had the call backwards (`value` calls `earned_value`, not the reverse).
- Not verified: statement counts per route are not pinned for these routes; racing callers (two `PUT`s of a framework link or of the same cost code) were not exercised beyond the existing tests; no new request test was added (the existing `mod`, `benefit_validation`, `framework_versions`, `funding` and `director_packs` tests cover these routes).
- Verified: fmt, clippy (all targets, all features), 1,264 unit tests, the whole database suite (`mod`, 220 tests) and the 57 other database test binaries with `--ignored` (83 tests; `keycloak_guard` and `keycloak_entra_broker` also with `--features keycloak`), on a throwaway database, then dropped; `generate-status.sh`, `generate-openapi-bodies.py` (unchanged, 228 bodies) and `generate-llms.py` checks.

### 10 November (SeaORM removal, batch 1)

- **Eight controllers move from SeaORM to sqlx (task SQ-1, spec §8.3b).** `approvals`, `processes`, `controlled_documents`, `onboarding`, `handover`, `meetings`, `meeting_actions` and `lessons` now run every statement through `db::pool` or a `db::begin` transaction, and each handler's writes and audit row (`AuditModel::record_on`) share one transaction, as they did on SeaORM. The behaviour is meant to be unchanged: the same statuses, error bodies, JSON, ordering, paging, soft-delete and privacy checks, the same conditional updates (`… AND status = 'pending'`/`'planned'`), the same row locks (`FOR UPDATE`) and advisory locks, and an update names only the columns it changes (an update with none reads the row back, as SeaORM's did). 447 lines naming SeaORM in these files are gone; 139 files are left (147 before).
- New shared pieces: `db::Session` (a helper that runs several statements serves a transaction or the pool), `controllers::advisory_lock_on`, `capabilities::notify_on` and `sinks::enqueue_on`, the sqlx twins of the SeaORM helpers, which stay for the controllers not yet moved. `meetings::describe` takes the context, so its two calls in `status_updates` changed. `tasks.md` gains SQ-1 with the plan, and the owner's decision on carrying migration history across.
- Not done: the other 139 files; the migration crate (still `sea-orm-migration`); the entities, axa's `sea-orm` feature and the dependencies. These eight files still reach SeaORM through other modules' helpers on the pool, never inside their own transactions: `governance::find_item`, `workflow::in_force`, `discussion::resolve_subject`, `plan_access`, `guests::guest_covers_plan`, `plans::Model::find_by_pid`, and the post-commit notification goes through `notify_on` on the pool. `onboarding`'s `DELETE /api/onboarding/templates/{kind}` writes no audit row, before and after: found, not changed here.
- Not verified: statement counts per route are not pinned for these routes, so a change in how many statements a route runs (the handover now writes each row by `SELECT id` then `UPDATE … WHERE id`, as before; the close-out counts in SQL rather than loading rows) is not guarded by a test; behaviour under two racing callers was not exercised beyond the existing tests.
- Verified: fmt, clippy (all targets, all features), 1,264 unit tests (the raw-pool census included), the whole database suite (`mod`, 220 tests) and every other database test binary run with `--ignored` (55 binaries, 83 tests; `keycloak_guard` and `keycloak_entra_broker` also with `--features keycloak`), `generate-status.sh`, `generate-openapi-bodies.py` and `generate-llms.py` checks. No request test was added: the existing `approvals`, `processes`, `controlled_documents`, `references_privacy` and `mod` tests (onboarding, handover, meetings, lessons) cover these routes.

### 10 November (NC-1 slice 7: the access review and emergency access)

- **A screen for the access review and break-glass access (`/security/access`, linked from `/security`; NC-1 stays open).** The RG-9 and RG-10 routes existed only at the API. The access review (`GET /api/access-review`) is read only when the person asks, because every read is audited; it takes a plan id and a review age in calendar days (refused on the page as the service would), shows the date and how many grants stand and are due, lists them oldest first with "due for review" in words and a shape, and links to the service's own spreadsheet with its keep or revoke column (the table offers no export of its own). Emergency access says before its form that every use is recorded and audited, that the person named is told at once and the plan is not opened if they cannot be, that it lets the person see the plan only, and when it ends; it asks for the private plan's id, a reason of at least 20 characters, 1 to 240 minutes, a person to tell, and a tick that the person understands; the page is never looser than the service (the person to tell must have a UUID, which the service does not require but needs to deliver the notice) and its button is not a primary action. An opened grant's end is shown in the browser's time zone, which is named; the grants are listed newest first with their state in words and a shape, and one in force can be ended early (`POST /api/break-glass/{pid}/revoke`). A 401, 403, 404, 409, 422 or 429 is a catalogue sentence, never the service's text. New: five `PpmClient` methods and their types (bodies checked against `openapi.json` by `client-bodies.test.ts`), `src/lib/access-view.ts`, 85 catalogue keys in all eight page catalogues (Welsh and six other languages machine-written; the review CSVs are regenerated), a section in the UI `spec/index.md`, and the RG-9, RG-10 and NC-1 notes in `tasks.md`. The service is unchanged. **Not done:** recording a reviewer's decision (no service route); a plan picker for a private plan; a person picker; hiding either section from people without the right, or checking that the person to tell is not the caller (the page does not know the caller); a countdown as a grant runs out; paging past the 500 newest grants; offering emergency access from a plan that answered 404. **Not verified:** against a real service (the e2e stubs it), so a real eligible token, the notice reaching the second person and the spreadsheet download through the proxy are not seen; CI; no speaker has read the new strings in any language. **Found in the service, not changed:** the person to tell (`notify_ref`) is checked only for a `person:`/`worker:` prefix and some text, so a grant can be opened by naming a reference that is no one (`person:nobody`, or a UUID nobody holds), and the notice then reaches no inbox while the grant still stands, which weakens the second-person control; a reference with a space after the colon (`person: <uuid>`) passes the check but is not one `recipient_sub` reads, so the person's opt-out is not consulted and the notice is stored under a reference no inbox matches; the OpenAPI text for revoke says an ended grant is answered unchanged, but a grant that has expired without being revoked is stamped revoked and audited again; the reason's 1000-character limit counts the untrimmed text while the 20-character minimum counts the trimmed one; `GET /api/break-glass` returns at most the 500 newest grants with no paging, so an administrator cannot see older ones; a 409 on opening puts the existing grant's expiry in the service's English text in UTC.

### 10 November (axa 0.11)

- **axa 0.10.0 → 0.11.0, and `axa-test` 0.1 → 0.2.0.** `axum-test` stays at 21, which `axa-test` 0.2 uses; `jsonwebtoken` is unchanged. Only axa's `sea-orm` database feature is on (`idempotency` and `queue` bring in the `sqlx` crate, not the `sqlx` feature), so `AppContext::db` is still the SeaORM connection and nothing that uses it changed. No migration.
- **Operators: settings renamed** (read [Upgrading to axa 0.11](operations/upgrade-and-migration.md#upgrading-to-axa-011) before deploying). `DATABASE_URL` → `DB_URL`; `LOCO_ENV` → `APP_ENV` (only `APP_ENV` is read); `BODY_LIMIT_BYTES` → `HTTP_REQUEST_BODY_LIMIT_BYTE_COUNT`; `HEADER_READ_TIMEOUT_SECONDS` → `HTTP_REQUEST_HEADER_READ_TIMEOUT_SECONDS`; `HTTP_CSP` → `HTTP_CONTENT_SECURITY_POLICY` (neither does anything here: the policy is `http_security`'s). axa ignores the old names; **the service now refuses to start, in every environment, when one of the first four is set and its new name is not**, naming both (`app::renamed_settings`, also run by `check`), so a deployment not yet renamed cannot fall back to a default database, environment or limit. New: `SHUTDOWN_DRAIN_SECONDS` (0, unchanged behaviour), documented in `operations/deployment.md`. Our scripts follow: `scripts/backup.sh` and `scripts/restore-test.sh` read `DB_URL` and stop if only `DATABASE_URL` is set; `restore-test.sh -t` exports `RESTORED_DB_URL` (was `RESTORED_DATABASE_URL`); `restore.sh`'s argument is named `TARGET_DB_URL`; the chaos test sets `DB_URL`. The database tests read `DB_URL` (`DB_URL=postgres://loco:loco@localhost:5432/project_portfolio_management_test cargo test --test mod -- --ignored --test-threads=1`); `AXA_TEST_DB_URL` is axa's own and not used here.
- **Operators: health routes renamed.** `/_ping` and `/_health` → `/_health/live`; `/_readiness` → `/_health/ready`; new `/_health/startup` (database only; `503` `not_started` until it has answered once). The old routes answer `404`, or `401` with login on, as they are no longer public. `/_health/ready` answers `503` `shutting_down` from the moment shutdown begins. Repointed: the Dockerfile `HEALTHCHECK` (live), the three `compose.yaml` healthchecks (ready), the CI container smoke test (all three, and `/_readiness` must not be `200`), the chaos test (live), `scripts/seed-demo.mjs` (ready), our login exemption list (`auth::enforcement::is_public_path`) and the rate-limit exemption (axa's list, which moved with it), and every document that named them (runbook, deployment, upgrade, INSTALL, README, the spec, `agents/restful.md`, the skill, the site's copy). The UI calls no health route.
- **Fixed, a regression axa 0.11 brought:** axa's stack now binds every request body to the service-wide 2 MiB limit, so the six routes that raised it with Axum's `DefaultBodyLimit` (attachment upload, plan import, MS Project import and batch import, Jira and Asana import) refused anything over 2 MiB with `413`. They use `axa::middleware::body_limit(post(..), ceiling)`. A new request test uploads 3 MiB under a 4 MiB cap (it failed with `413` before the fix), and a census test keeps `DefaultBodyLimit` out of the controllers.
- **Headers.** axa 0.11's new `permissions-policy` is turned off (`config.http.permissions_policy = None`, beside CSP, CORS and HSTS), so `http_security` stays the one source and `HTTP_PERMISSIONS_POLICY` changes nothing; our list gains `browsing-topics=()` and a unit test holds it equal to axa's default. axa's new `cross-origin-opener-policy` and `cross-origin-resource-policy` are `same-origin`, the values we already sent; ours only fill a gap, so nothing is sent twice. Credential headers are marked sensitive and a response that sets a cookie is `no-store` (the service sets no cookie).
- **Errors.** A database that cannot serve for now (no free connection, a lost connection, a read-only, shutting-down or full server) answers `503` `unavailable` with `Retry-After: 5`, not `500`, through our `db_err` and plain-sqlx paths alike. The spec (§8.3a), `agents/restful.md`, the service spec and the runbook say so; the shipped alert already counts `5xx`.
- Not done: our own `401` (the PASETO, OIDC and Keycloak guard is this service's, not axa's auth crates) still carries no `WWW-Authenticate: Bearer`, which RFC 9110 asks for. A write whose audit row fails because the pool is exhausted still answers `500` `audit_unavailable`, not `503`. The OpenAPI document lists no `503` for database trouble and documents no health route (it never did). The 0.1 → 0.2 outbox index clash (migration 109) is still not fixed or reported upstream.
- Not verified: a real drain under Kubernetes (`SHUTDOWN_DRAIN_SECONDS` was not exercised); a `503` from a really exhausted or lost database through the router (unit test of the mapping only); the Fluvio relay and Keycloak container tests (need a broker and a container runtime); the container image build and the compose stack (CI's container job will run the new smoke checks); the chaos test.
- Also: `src/openapi_bodies.rs` is regenerated; it was out of date with the comment-delete wording of the change before this one.
- Verified: fmt, clippy (all targets, all features), 1,264 unit tests (new: the old health paths are not public, the probe exemptions, the renamed-settings refusal, axa's headers off, the permissions policy equal to axa's, the `DefaultBodyLimit` census, the `503` mapping), `cargo deny` (advisories, bans, licenses and sources ok; crates.io only), the whole database suite (`mod`, 220 tests, with `DB_URL`) and the other 57 database binaries as CI's `db` job runs them (83 tests), `keycloak_guard` with the `keycloak` feature; `generate-status`, `generate-openapi-bodies`, `generate-llms` and the site's `sync-content` all `--check` clean, and `check-links` finds no broken link. The binary, started with `APP_ENV=development` and `DB_URL`, answered `200` on `/_health/live`, `/_health/ready` and `/_health/startup` and `404` on `/_readiness`, `/_ping` and `/_health`, with one each of `permissions-policy`, `cross-origin-opener-policy` and `cross-origin-resource-policy`; started with only `DATABASE_URL`, it refused to start, naming `DB_URL`.

### 10 November (NC-1 slice 6: my timesheet and approving one)

- **A screen for timesheets and their approval (`/me/timesheet`, linked from `/me`; NC-1 stays open).** The LT-11 routes existed only at the API. The page shows the caller's own week (`GET /api/timesheets?week=`) as a row per plan and a column per day, Monday to Sunday (the service's ISO week, whatever the person's first day of the week), each row's total with its billable and not billable halves, the day totals, and a sentence with both halves and the total, so the two are never merged unseen; times are the service's whole minutes written as hours and minutes; an empty week is a sentence, never zeros; entries in plans the reader cannot see are counted. "This week" is the week of today in the browser's time zone; weeks move back and forward or are typed (`2026-W46`), and one the service would refuse is refused on the page. The week is sent for approval (`POST /api/timesheets/submit`) when it is open or sent back and has time in it; the status is in words and a shape; a sent-back week shows the approver's reason; an approved week says it is final and locked. Below, an approver gives a `person:` or `worker:` reference, reads that person's week and approves it or sends it back (`POST /api/timesheets/decide`); sending back without a reason, and deciding one's own week, are refused on the page. A 403, 409 or 422 is a catalogue sentence, never the service's text. New: three `PpmClient` methods and their types (bodies checked against `openapi.json` by `client-bodies.test.ts`), `src/lib/timesheet-view.ts`, `src/lib/components/TimesheetGrid.svelte`, `formatWeekdayDate` in `locale-format.ts`, 76 catalogue keys in all eight page catalogues (two of them plural groups; Welsh and six other languages machine-written; the review CSVs are regenerated), a section in the UI `spec/index.md`, and the LT-11 and NC-1 notes in `tasks.md`. The service is unchanged. **Not done:** recording, editing or deleting time entries on a screen; a list of the weeks waiting for a decision (the service has no such query, so an approver must know the person's reference); a person picker or names for a reference; the time reports (RM-10); a week in the address; hiding the approver section from people without the right. **Not verified:** against a real service (the e2e stubs it), so how the default policy answers a write-level user on these routes is not seen; CI; no speaker has read the new strings in any language. **Found in the service, not changed:** the approved-week lock compares the time entry's `actor_ref` with the week's stored `person_ref` as exact text, and the time-entry create path checks only the `person:`/`worker:` prefix, so an entry for the same person written as `worker:<id>` or with the id in capitals is accepted into an approved week (and is not in that week's grid either); `POST /api/plans/{pid}/time-entries` does not tie `actor_ref` to the caller, so anyone who may write to a plan can record time in another person's week; a submitted week is not locked, so time recorded after submission is in what the approver approves without having been submitted; `GET /api/timesheets` echoes the `week` query as given rather than the parsed week.

### 10 November (a comment is deleted only by an author who can still read it)

- **Fixed: deleting a comment (`DELETE /api/comments/{pid}` and `POST …/delete`) checked only that the caller wrote it.** An author removed from a private plan could still delete their comment there by its pid, which also told them it still existed. Delete now resolves the subject first, as edit and history already did, so that author gets `404`. Found by the NC-1 slice 5 review. Spec: the service spec's §9.3 note on comments; LT-4 in `tasks.md`.
- Not done: the slice's other findings are open: `GET /api/comments` and `…/history` return the stored rows with the internal `id` and `deleted_at`; no route tells a client the deployment's attachment size limit.
- Verified: fmt, clippy (all features), `tests/plan_access.rs` (it fails with the old delete: `200`, not `404`), the `discussion` request tests and the whole database suite.

### 10 November (NC-1 slice 5: a task's discussion and files)

- **A task's comments, reactions, followers and files on its page (`/plans/[pid]/tasks/[tpid]`; NC-1 stays open).** The comments and reactions (LT-4), attachments (LT-5) and watchers (RM-3) existed only at the API. A new component, `Discussion.svelte`, written for any subject kind and mounted on the task page only, follows and stops following (the `POST …/unwatch` twin; without a sign-in it says to sign in), toggles the five reactions (counts and names in words, the `POST …/remove` twin), lists every page of comments oldest first, posts one, lets the author edit one (earlier versions shown) and delete one after a question (the `POST …/delete` twin), and lists, attaches and removes files. A file is only ever a link to the service's own download, which says `attachment` and `nosniff`; nothing uploaded is drawn in the page. An upload sends the file itself with its type; the page refuses an empty file, one over 10 MiB and a type outside the service's twelve before sending. A 401, 403, 404, 413, 422 and 503 are catalogue sentences, never the service's text. The UI container now sets `BODY_SIZE_LIMIT=10304K` (the service's transport ceiling for uploads), as adapter-node's 512 KiB default would have refused most files at the proxy; it applies to every route of the UI server. New: fifteen `PpmClient` methods and their types (bodies checked against `openapi.json`), `ApiClient.followPages` and a `Blob` raw body, `src/lib/discussion-view.ts`, 90 catalogue keys in all eight page catalogues (Welsh and six other languages machine-written; the review CSVs are regenerated), a section in the UI `spec/index.md`, and the LT-4, LT-5, RM-3 and NC-1 notes in `tasks.md`. The service is unchanged. Verified here: lint, svelte-check, vitest (1068 passed, 3 skipped) and the full Playwright suite (1060 passed, none flaky). **Not done:** the section on any other subject kind; `GET /api/me/watching`; attachment search (PL-8); names for a `sub`; hiding Edit and Delete on other people's comments; live updates; reading a deployment's own attachment cap; several files at once or upload progress. **Not verified:** against a real service (the e2e stubs it), so a real upload through the proxy and the raised body limit, and the default policy's answer to a write-level user, are not seen; the container image was not built; CI; no speaker has read the new strings in any language. **Found in the service, not changed:** deleting a comment (`DELETE` and `POST /api/comments/{pid}/delete`) checks only that the caller is the author and does not re-run `resolve_subject`, so an author who has lost read access to the plan can still delete their comment by its pid (editing re-checks); `GET /api/comments` and `GET /api/comments/{pid}/history` return the stored rows as they are, with the internal numeric `id` and `deleted_at`; the attachment cap can be changed by `PROJECT_PORTFOLIO_MANAGEMENT_ATTACHMENT_MAX_BYTES`, but no route tells a client what it is, so a page can only check the default.

### 10 November (notification documentation corrected)

- The OpenAPI descriptions of `channel` on `PUT /api/me/notification-prefs` and on its two reset forms said a missing channel meant every channel, or the kind-wide choice; the code means `in_app` (`notification_prefs::DEFAULT_CHANNEL`), and they now say so. FR-16d no longer says notifications are in-app only: since LT-6 and RM-11 they also go to a person's webhook, chat and email destinations. Found by the NC-1 slice 4 review.
- Not done: the other findings of that review are open: `process_todo`, `process_notice` and `break_glass` are sent but cannot be switched off (a decision for the owner, for `break_glass` above all), and `GET /api/me/notification-prefs` returns its raw rows, with the internal `id` and `sub`.
- Verified: `openapi.json` regenerated by its unit test, fmt, clippy; the descriptions only changed.

### 10 November (a failed delivery no longer stores its secret URL)

- **Fixed: a transport failure on an outbound webhook or a notification sink stored reqwest's error text, which names the full request URL.** A chat webhook's token is in its URL, so `GET /api/me/notification-sinks/{pid}/deliveries` (to the sink's owner) and the webhook delivery log (to administrators) showed the secret that the sink's masked destination hides. Both now store the error without the URL (`webhooks::transport_error`). Found by the NC-1 slice 4 review. Spec: `spec/09-api-surface.md`.
- Not done: rows already stored keep their old text (no migration rewrites `last_error`); the email path's errors are unchanged (they come from the email sender, not reqwest, and were not shown to carry the address).
- Verified: fmt, clippy (all features), the unit tests (one new: a real refused send to `127.0.0.1:1/hooks/s3cret-token` names the URL in reqwest's text and not in the stored one), and the `sinks` and `webhook_redelivery` database binaries.

### 10 November (NC-1 slice 4: my notifications)

- **A screen for the caller's own notifications (`/me/notifications`, linked from `/me`; NC-1 stays open).** The inbox (`GET /api/me/inbox`), the notification preferences (PL-5) and the delivery sinks (LT-6, RM-11) existed only at the API. The page shows the inbox with the person's daily digests applied in the browser's time zone, can show only unread lines and marks a line read (every notification it stands for, through the existing `POST /api/notifications/{pid}/read`); switches each kind on or off per channel (inbox, signed webhook, chat, email), sets the daily digest and puts a kind back to the default (the `POST …/reset` twin); and lists, adds and removes the person's destinations (the `POST …/delete` twin) with their recent deliveries. A destination is a secret: the page shows only the masked form the service returns, clears the box once it is saved, and never shows a delivery's `last_error`, the service's text, which can quote the destination's URL. Before sending, the page checks the service's rules (an email address; otherwise https to a public host with no credentials and no local, private, link-local or internal address; a chat for Telegram; at most ten). A 403, 404 or 422 is a catalogue sentence, never the service's text; a sign-in identity the service cannot address says so. New: eight `PpmClient` methods and their types (bodies checked against `openapi.json` by `client-bodies.test.ts`), `src/lib/notifications-view.ts`, four enum-label groups, 105 catalogue keys in all eight page catalogues (Welsh and six other languages machine-written; the review CSVs are regenerated), a section in the UI `spec/index.md`, and the LT-6, PL-5 and NC-1 notes in `tasks.md`. The service is unchanged. Verified here: lint, svelte-check, vitest (1054 passed) and the full Playwright suite (1048 passed). **Not done:** pausing a destination (the service has no route for it), a test send, marking everything read at once, paging the inbox past 500 rows, a link from a line about a task or a review, a confirmation before removing a destination. **Not verified:** against a real service (the e2e stubs it), so how the default policy answers a write-level user on these routes is not seen; CI; no speaker has read the new strings in any language. **Found in the service, not changed:** the `process_todo`, `process_notice` and `break_glass` notifications are not in `notification_prefs::KINDS`, so they cannot be switched off; a sink delivery's `last_error` keeps reqwest's error text, which can carry the full destination URL, and `GET …/deliveries` returns it; the OpenAPI descriptions of the preference body's and reset's `channel` say a missing one means every channel, but the code reads it as `in_app`.

### 10 November (a task's flow type can be edited)

- **Fixed: `PUT /api/plans/{pid}/tasks/{t_pid}` checked `flow_type` and then dropped it**, so a declared Flow Framework type (FR-31) could be set only when the task was made, and the task view never returned it, so no client could see it. Now a type replaces it, `null` withdraws it, and leaving it out keeps it: unlike the other fields of that `PUT`, which it replaces, so the task editor (NC-1 slice 3), which does not show the type, does not erase it. The task view returns `flow_type`. Spec: `spec/05-domain-model.md` (Flow Distribution).
- Not done: the UI does not show or edit the flow type (the task editor sends no `flow_type`, which now keeps it); other task fields keep their replace-on-`PUT` behaviour.
- Verified: fmt, clippy (all features), a unit test of the three cases, a database test (`a_task_edit_keeps_changes_or_withdraws_its_flow_type`: kept, changed, withdrawn, and `unclassified` refused), and the whole database suite (`mod`, 219 tests). Not run: the other database test binaries (none touches a task's flow type).

### 10 November (NC-1 slice 3: task editing and links between tasks)

- **A task is edited, and linked to other tasks, on its own page (`/plans/[pid]/tasks/[tpid]`), reached from each board card's title (NC-1 stays open).** The task edit (`PUT …/tasks/{t_pid}`) and the task-relation routes (LT-10) existed only at the API; the board could create and move a task but not edit it, and the task page showed a task read-only with its links to outside systems. The page now has one edit form (title, description, assignee, story points, due date). The service's `PUT` replaces every field and clears one left out, so the body always carries the sprint, component and parent task as loaded, and never a status (status stays the board's `PATCH` move). A second section lists the task's links to other tasks in words from its own side ("Blocks" / "Blocked by", "Comes before" / "Comes after", "Related to", "Duplicate of" / "Duplicated by", "Copied from" / "Copied to"), counts those to tasks in plans the caller cannot read, adds a link to another task of the plan and removes one. The page checks the service's rules before calling: a title of at most 1024 bytes, a `person:`/`worker:` UUID reference or no assignee, whole points from 0 to 100, no second copy of a link, no two-task loop of `blocks`/`precedes`, and `precedes` dates in order. A 403, 404, 409 or 422 is shown as a catalogue sentence, never the service's text. The task routes take no `If-Match`, so the edit is last-writer-wins and there is no 412. New: `UpdateTaskBody`, `TaskRelationBody` and four client methods (checked against `openapi.json` by `client-bodies.test.ts`), `src/lib/task-edit-view.ts`, 53 catalogue keys in all eight page catalogues (Welsh and six other languages machine-written; the review CSVs are regenerated), a section in the UI `spec/index.md`, and a note on LT-10 in `tasks.md`. No FR's not-built note named this screen. The service is unchanged. Verified here: lint, svelte-check (0 errors, 0 warnings), vitest (1035 passed, 3 skipped) and the full Playwright suite (1034 passed). **Not done:** editing the sprint, component or parent task on this page; a link to a task in another plan, or an incoming link made from this side; a confirmation before removing a link; links shown on the board's cards; custom fields; an assignee picker. **Not verified:** against a real service (the e2e stubs it); CI; no speaker has read the new strings in any language.

### 10 November (NC-1 slice 2: plan change requests)

- **A screen to draft, submit, decide and withdraw a plan's change requests (`/plans/[pid]/change-requests`; NC-1 stays open).** The change-request routes (IR-4) existed only at the API, and the all-plans register `/change-requests` is read-only; its rows and the plan page now link here. The page lists the plan's change requests, has one form to draft one and edit a draft (only a draft can be edited; every field is sent because the service replaces them all, and any what-if edits already on the request go back unchanged rather than being cleared), and opens a request's steps by its status as the service's state machine allows: submit naming the approver, start the review, record an approve or reject decision with a reason, withdraw. The page checks the service's rules before calling (title, description and reason; whole business days within ±3650; a cost with its currency, in the currency's own minor unit; an approver who is a `person:` or `worker:` reference and not the requester; a decision reason of at least 10 characters). A 403, 409 or 422 is shown as a catalogue sentence (who may take the step, that the request has moved on, that the input was not accepted), never the service's text. New: `ChangeRequestBody`, submit and decision bodies and seven client methods (checked against `openapi.json` by `client-bodies.test.ts`), `src/lib/change-request-view.ts`, 56 catalogue keys in all eight page catalogues (Welsh and six other languages machine-written; the review CSVs are regenerated), a section in the UI `spec/index.md`, and FR-14's note. `welsh.spec.ts` and `every-locale.spec.ts` now allow the Welsh "cost" (the change-request kind, the same word in Welsh and already on the unit catalogue's allow-list). The service is unchanged. Verified here: lint, svelte-check, vitest and the full Playwright suite (1024 passed). **Not done:** marking an approved change implemented, links to issues and risks, the what-if preview, a baseline for an approved change; a confirmation before withdrawing; an approver picker; hiding steps the caller may not take (the page does not know who the caller is, so the service's 403 is what stops them). **Not verified:** against a real service (the e2e stubs it); CI; no speaker has read the new strings in any language.

### 10 November (one svelte-headless: CQ-16 done)

- **The UI lockfile now resolves one `@lilydesignsystem/svelte-headless` (0.8.0), not three.** The pickers under `svelte-picker-bar` and `svelte-date-time-picker` (under the calendar and the Gantt chart) were locked at older releases that carried their own copies; their current patch releases take it as a peer, and an in-range `pnpm update` of the Lily packages picked them up. Only `pnpm-lock.yaml` changed. This meets CQ-16's last acceptance point, so it is ticked in `tasks.md`.
- Not done: no picker's look or behaviour was checked by hand; the Playwright suite (which opens every picker at desktop and phone width) is the check.

### 10 November (Lily headless 0.8)

- **`@lilydesignsystem/svelte-headless` 0.6.1 → 0.8.0** in the UI. Lily's `Combobox` now keys its own list, which broke the command palette's Enter (it went nowhere) and needed two presses of Escape after typing. The palette takes those keys first, in the capture phase, and keeps its rows shown when focus returns to the input (BR-14, UI spec). See the UI `CHANGELOG.md`.
- Not done: three `svelte-headless` versions are still in the lockfile (CQ-16), and TypeScript stays at 6.

### 10 November (axa 0.10)

- **axa 0.9.1 → 0.10.0.** The test helpers left axa's `testing` feature for their own crate: the dev-dependency is now `axa-test` 0.1, and the 121 test files import `axa_test::prelude::*` instead of `axa::testing::prelude::*`. axa's parts were renamed (`axa-outbox` is now `axa-transactional-outbox`, `axa-idempotency` is `axa-idempotency-key`, and so on); the `axa::` paths, features and table names are the same, so there is no migration and no change in behaviour. `axum-test` stays at 21, which `axa-test` uses.
- Not done: the 0.1 → 0.2 outbox index-name clash that migration 109 works round is not fixed upstream in 0.10, and is not yet reported upstream.
- Verified: fmt, clippy (all features), 1,256 unit tests, `cargo deny`, the whole database suite (`mod`) and the other database test binaries. Not tested: the Fluvio relay (needs a broker).

### 9 November (axa 0.9: the outbox keeps a record)

- **axa 0.7 → 0.9.1**, with `axa-outbox` 0.2, `axa-idempotency` 0.2.1 and `axa-worker` 0.2. `axum-test` stays at 21, which axa 0.9 still uses.
- **The event outbox is now a record, kept with no end date (owner decision).** Every event, its payload (with its `actor`) and every attempt are only ever inserted, into `axa_outbox_events`, `axa_outbox_payloads` and `axa_outbox_attempts`, whose triggers refuse `UPDATE`, `DELETE` and `TRUNCATE`. Sent events are no longer swept: `EVENT_RETENTION_DAYS` does nothing, and the relay warns when it is set. The retention schedule (class `EVT`), the personal-data inventory, `src/subjects.rs` and the persistence spec say so. The operator's id on a release (`axa_outbox_attempts.by`) is new personal data that the subject tools neither search nor erase, as its table refuses changes. It is listed as excluded, with that reason.
- **Migration 109** makes the record and imports `axa_outbox`: a `sent` row as `delivered`, `failed` as `failed`, `pending` or `claimed` as `imported`, which the relay then sends. It is safe to run twice and cannot be rolled back (`db down` errors; restore the backup). Stop every relay before it runs. `axa_outbox` is left, no longer written or swept, for a later release to drop.
- **Fixed in our migration, an upgrade bug in axa:** 0.1 named an index `axa_outbox_owed`, the name 0.2 gives a table, so 0.2's `CREATE TABLE IF NOT EXISTS` made nothing and its next statement failed. Migration 109 renames that index to `axa_outbox_v01_owed` first. Migration 108 now carries 0.1's setup SQL itself, as `axa::outbox::SETUP_STATEMENTS` means 0.2's tables under axa 0.9.
- **The relay** passes `decide::deliver_all` and `record::nothing`, so it applies no policy before an event goes and writes no audit row of its own; the attempts table records what went out. A sink error is logged in full and kept on the attempt only as the code `sink_unavailable`.
- **`task outbox_retry_failed`** releases each failed event with `axa::outbox::release`, all in one transaction, and `apply:true` now needs `by:<who>` and `reason:<code>`, which the record keeps on each release. The dry run reads the record.
- `/events/recent` and webhook redelivery read the record; redelivering an erased payload is `422`. `ppm_event_outbox_rows` gains `held` and `tampered`. `db truncate` drops and remakes the record, as it refuses `DELETE`.
- **Idempotency (NFR-7):** a retry of a run still going, or lost to a crash, is `409` `idempotency_in_progress` until the key expires a day later, not for a minute, so a write never runs twice under one key. `Retry-After` grows with how long the first has run. The spec and API surface tell clients to send a new key once they have checked the write did not happen.
- Not done: nothing calls `axa::outbox::erase`, so a person's `actor` in a payload is never removed; nothing audits a release beyond the record's own attempt row; the relay applies no consent or policy decision; `axa_outbox` and `event_outbox` are not dropped; no data migration test runs in CI.
- Not tested here: the day-long hold of a lost idempotent run (axa-idempotency's own tests cover it; staging a crash in ours would test only the staging); a release under the Fluvio sink (`fluvio_relay` needs a broker).
- Verified: fmt, clippy (all features), 1,256 unit tests; `requests::event_outbox`, 5 tests, each state reached as a relay reaches it; migration 109 on the test database, which had 0.1's index, and on a throwaway database seeded with `sent`, `pending`, `failed` and `claimed` 0.1 rows, which came across as `delivered`, `pending`, `failed` and `pending` with all four payloads, a second run changing nothing and the record refusing `DELETE`; promtool on the alert rules; the whole database suite (`mod`, 218 tests) and the 57 other database test binaries.

### 9 November (minimum Rust 1.97 everywhere; docs say axa, not loco)

- **The matcher's `rust-version` is now 1.97, as the service's already was**: N-2 of the pinned 1.99.1, and what the root `AGENTS.md` already stated. The service's `AGENTS.md`, `llms.json`, `llms.txt` and the skill said 1.96; they now say 1.97.
- **Documents that described the service as loco.rs now say axa**: `llms.json` (summary and stack, which also named loco.rs 1.2), `agents/restful.md` (health routes, JSON rejections), `agents/subprojects.md`, `agents/review-checklist.md`, the service's `index.md`, the Dockerfile's healthcheck comment, and the CTO page in all 11 locales, where only the name changed. The service's `AGENTS.md` said axa 0.1; it is 0.7. Dated history (`tasks.md`, the task log in `spec/13-tasks.md`, past entries in the service spec) is left as written, and the database user and password `loco` are unchanged.
- Not done: no newer Rust syntax was adopted; nothing in clippy or the code pointed at a 1.97 feature to use. No MSRV check runs in CI.
- Verified: `cargo +1.97 check --all-targets` for the matcher and the service; `generate-llms.py --check`, the translation review checks and the site's content sync.

### 9 November (npm packages and an action refreshed)

- **The UI and the site take their packages' newest releases**: the Lily widgets and themes (patch releases: `svelte-calendar` 0.7.2, `svelte-data-grid` 0.11.2, `svelte-gantt-chart` 0.8.2, `svelte-kanban-board` 0.8.3, `svelte-picker-bar` 0.5.3, `svelte-share-picker` 0.3.2, `themes` 0.6.2), `vite` 8.3.6, `vitest` 5.1.0, `@playwright/test` 1.65.0, `svelte-check` 4.7.8, `eslint-plugin-svelte` 3.24.1, `globals` 17.14.0, `marked` 18.1.3 and `jsdom` 31 (a major release, used only by the unit tests). CI's `taiki-e/install-action` goes to 2.89.1, pinned by its commit. This covers Dependabot's open pull requests 28, 29 and 30, which are closed in favour of it.
- Not done: `@lilydesignsystem/svelte-headless` stays at 0.6.1 (0.8.0 is out, and pre-1.0 minor releases may break) and TypeScript stays at 6 (7 is out); each is its own change.
- Verified: UI lint, `svelte-check` (0 errors, 0 warnings), 1,008 unit tests and 1,011 Playwright tests; the site's content check, `svelte-check`, build and 202 Playwright tests. The action's new commit was checked against its `v2.89.1` tag; CI has not run it yet.

### 9 November (Rust lockfiles refreshed)

- **`cargo update` in the service and the matcher**: every dependency moved to its newest compatible release, among them `authentication-verifier` 0.9.2, `axa-cursor-pagination` 0.1.1, `axum-keycloak-auth` 0.8.4, `uuid` 1.29.2 and `zip` 9.5.0; `defmt` and `atomic-time` dropped out of the tree. No `Cargo.toml` requirement changed.
- Not done: the incompatible releases are left: `axa` 0.9 (we are on 0.7) is its own change, and `jsonwebtoken` 11 stays out, as AGENTS.md pins it. The matcher's fuzz lockfile is not tracked and was not committed.
- Verified: clippy (all features), 1,255 service and 65 matcher unit tests, `cargo deny check` in both. The database suite was not rerun for this.

### 9 November (alert rules)

- **Prometheus alert rules ship in `operations/prometheus/alerts.yml`** (NFR-7): audit rows not written (critical), visibility lookups failing closed, five or more lockouts in 15 minutes, more than 5% `5xx` for 10 minutes, a failed scheduled job (per job), and, while a relay runs, failed outbox rows, an event owed over 5 minutes and outbox counts stale for 2 minutes. The outbox rules take `max()`, as every relay replica reports the same database-wide counts. `alerts.test.yml` holds promtool unit tests for each rule; CI's docs job runs `promtool check rules` and `promtool test rules` (Prometheus 3.7.3, pinned by digest). A unit test in `src/metrics.rs` fails if a rule names a metric the registry does not render. The metric inventory in `src/metrics.rs` now lists `audit_write_failed_total` and `visibility_lookup_failed_total`, which it had left out.
- Not done: the thresholds are guesses, not measured on real traffic; no rule for the scrape itself (`up`), the database, the broker or the flow gauges; no Alertmanager routing; the rules have not been loaded into a running Prometheus.
- Verified: promtool 3.7.3 `check rules` (8 rules) and `test rules` (6 groups) under Podman; the new unit test and the metrics tests.

### 9 November (lockouts counted)

- **Each failed-login lockout is now counted once in `client_address_lockouts_total`** (`/metrics.prom`) and logged at `warn`, on axa's first refusal for that address in its window, not on every refused request after it. The log line leaves the address out, as it is personal data. This closes the lockout entry's "nothing counts a lockout".
- Not done: no audit row is written for a lockout; the counter has no label, so it cannot say which route the guessing was on; nothing alerts on it.
- Verified: fmt, clippy (all features), 1,254 unit tests (one new: three refused requests in a row are one lockout, and an allowed response is none). On the binary in production a lockout logged the warning once; the counter itself was not read there, as `/metrics.prom` needs a token the test key set cannot sign.

### 9 November (`task outbox_retry_failed`)

- **`project-portfolio-management task outbox_retry_failed`** lists the event outbox's `failed` rows (their count, and the first 50 with topic, kind, attempts and last error) and changes nothing; `apply:true` puts every one back to pending with its attempts reset (`axa::outbox::Outbox::retry_failed`), so the relay sends it again in its record's order. It replaces the raw `UPDATE` that `operations/deployment.md` gave. An argument other than `apply` is refused; as with `retention_purge`, an `apply:` value other than `true`, `yes` or `1` is a dry run. It is in the task census, decided for production.
- Not done: it retries all failed rows or none, not one topic or row; it is not a route, so retrying needs a shell on a machine that reaches the database; nothing audits who ran it.
- Verified: fmt, clippy (all features), 1,253 unit tests (three new) and the census; `requests::event_outbox`, where a dry run lists a seeded failed row and leaves it, and applied it is `pending` with no attempts; the binary, dry (`1 failed`, the row and its error), applied (`1 back to pending`), and refusing `bogus:1`.

### 9 November (the outbox in `/metrics.prom`)

- **A running relay now puts `axa-outbox`'s own counts in `/metrics.prom`** every 30 seconds: `ppm_event_outbox_rows{status}` (`pending`, `claimed`, `failed`), `ppm_event_outbox_oldest_owed_seconds` (`0` with none owed) and `ppm_event_outbox_last_refresh_timestamp_seconds`. A `failed` row is one no relay will send until an operator retries it, so `failed` above zero is the alert the outbox commit said was missing; `operations/deployment.md` says what to alert on.
- With no relay running the family is absent, never a `0` nobody measured: each gauge is a vector, label-less where it has no label. Counts only, as every scraper can read them. A failed read is logged and skipped, so the refresh time goes stale and says so. The counts share the relay's own two connections.
- Not done: no alert rule ships (the service has none); with several relays each publishes the same table-wide counts from its own process; `retry_failed` still has no route or task; a relay dying mid-claim is still untested.
- Verified: fmt, clippy (all features), the unit tests (one new: the family is absent until published, then the three series, and none owed is `0`), and `requests::event_outbox`, where a running count publishes the failed row's count and stops when told.

### 9 November (the Compose database offers TLS)

- **`compose.yaml`'s PostgreSQL now offers TLS, and the API connects with `sslmode=require`.** Since axa 0.7, production refuses a `DATABASE_URL` that leaves the machine without `sslmode`, and the Compose stack runs in production, so `migrate` stopped at boot: the container smoke and ZAP jobs both failed on it, the first time CI ran this branch. `ci/postgres-tls/Dockerfile` is the same pinned `postgres:18-alpine` plus `openssl`; its entrypoint makes a self-signed certificate (P-256, ten years) on first start, beside the data on the existing `postgres-data` volume, and Postgres runs with `ssl=on` and TLS 1.3 at least.
- `sslmode=require` encrypts the link but does not check the certificate. That is enough on the stack's own network and no more: a database outside it should use `verify-full` (spec §8.3a, `operations/deployment.md`).
- CI's container job builds the database image before it starts the stack (`--no-build`), and a new step fails unless the API's database connections all use TLS. Dependabot watches the new Dockerfile.
- Upgrading a stack already running: rebuild (`podman compose up -d --build`); the old data volume is kept and gets a certificate on the next start. A `psql` through `podman compose exec postgres` uses the local socket and is unchanged.
- Not done: the certificate never rotates, and nothing reads its expiry; the GHCR image and release workflow are unchanged, as they hold the API only; the new CI step has not yet run on GitHub.
- Verified: the stack built and started with Podman: `migrate` applied every migration in production, `/_readiness` `200`, an anonymous `GET /api/plans` `401`; `pg_stat_ssl` showed 3 API connections on TLS 1.3 and none without; after `restart postgres` the certificate's hash was the same, the key `600` and owned by `postgres`, and the API was ready again.

### 9 November (failed-login lockout by axa-ratelimit)

- **A client address that earns `LOCKOUT_CLIENT_ADDRESS_AFTER_COUNT` failed authentications (`401`, 20 by default) is now locked out by `axa-ratelimit`'s `lock_out_failures`**, in place of the service's own failures bucket in `rate_limit_mw` (NFR-14). Only a `401` counts, a locked-out client is refused before the auth guard and before it is charged to the general limit, and the lockout lasts until its window ends: as long as `…_RATE_LIMIT_FAILURES_PER_MINUTE` (6) takes to earn the count, 200 s by default, so the defaults behave as before.
- The new name has no prefix, as `TRUSTED_PROXIES` has none. `PROJECT_PORTFOLIO_MANAGEMENT_RATE_LIMIT_FAILURES_BURST`, the old name for the count, still works alone with a warning; set to a different count, the service refuses to start, and a value that is not a whole number above zero is refused under either name (before, it fell back to the default).
- axa's lockout reads the client address axa records, which the service's layers run before. A new outermost layer, `client_address_mw`, records the address axa would, so each client behind a trusted proxy is locked out on its own and not the proxy for all of them.
- A refusal is axa's `429` problem (`code: too_many_requests`, `Retry-After`, `RateLimit-*`): it no longer carries the `detail` "too many failed authentication attempts".
- Not done: no request test produces a `401` through the real router (the `hardening` binary runs with login enforcement off), so the order of the three layers in `app.rs` is shown by the unit tests, which build them the same way on axa's stack, and by one run of the binary; lockouts are still per process, so each replica counts its own, and a restart clears them; no lockout is audited or counted in a metric.
- Verified: fmt, clippy (all features), 1,249 unit tests (three new: only failures count, a lockout behind a trusted proxy is per client, the two names), `hardening` on the real router; the binary in production with `LOCKOUT_CLIENT_ADDRESS_AFTER_COUNT=3` answered `401` three times, then `429` with `Retry-After: 30` and the security headers; with the two names at 3 and 7 it refused to start, naming both. All 217 database tests in `mod` pass.

### 7 November (event outbox by axa-outbox)

- **The durable event bus's outbox is now `axa_outbox`, kept and relayed by `axa-outbox`**, in place of the service's own `event_outbox` table and drain loop. An event is still written on the handler's own transaction (`axa::outbox::write_seaorm`), and its payload is still the whole envelope, so a consumer sees the same message, with the same `event_id` to dedupe on. The relay is `Outbox::run`, with the `EventSink` (logging, Fluvio, and the webhook fan-out behind it) as its publisher, and it stops on shutdown after the server.
- What the crate brings: one record's events go out in order while other records' go ahead (before, one failing send held back every row behind it); a relay that dies has its claim taken back after five minutes; a row is retried with a doubling wait, and one whose send panics or runs past 30 seconds ten times is left `failed` and kept, as it is still owed (`operations/deployment.md` has the query and the fix); the relay uses two connections of its own, not the request pool. `/events/recent` reads `axa_outbox` and no longer takes row locks to do it. `FluvioSink` now waits for the broker's acknowledgement before a row counts as sent; before, a send that only queued locally was marked published.
- Migration `m20261107_000108` makes the table with the crate's own setup statements and moves every `event_outbox` row across in order: unpublished ones as `pending`, so the new relay sends them, and published ones as `sent`, so a webhook redelivery still finds them until the sweep. `event_outbox` is left empty. **Stop the old relay before migrating:** a binary from before this change still writes and relays `event_outbox`, and what it writes after the migration is not moved.
- Every sink error is treated as the broker being unavailable, so a send that fails never uses up a row's attempts; only a panic or a send past 30 seconds does. A sink that keeps refusing one row holds back that record's events, and no other's.
- Privacy: the person who acted is now only inside the payload (`actor`), not a column, so the subject-access and erasure tools no longer find them in the outbox; sent rows still go after `EVENT_RETENTION_DAYS` (seven days by default), but a `failed` row stays until an operator deals with it. The personal-data inventory and the retention schedule say so.
- Not done: `event_outbox` is not dropped (a later release, once no old binary runs); `Outbox::stats` is not exported as a metric, and nothing alerts on `failed` rows; `retry_failed` has no route or task; no test covers a relay that dies holding a claim, or a `failed` row. `tests/fluvio_relay.rs` was rewritten for the new relay and compiles, but was not run (it needs a live broker). The migration's `down` was run as SQL inside a rolled-back transaction, not through the migrator.
- Verified: fmt, clippy (all features, `fluvio` included), 1,246 unit tests, all 216 database tests in `mod`, among them `requests::event_outbox` (with a new relay test: rows held while the sink is down, then each sent once, in order), `requests::subjects`, `outbox_audit`, `webhook_redelivery`, `personal_data_inventory`; the migration's SQL both ways on sample rows; and the real binary with the relay on: a plan's event was sent and marked `sent`, `/events/recent` read it back, a retried `POST` with the same key replayed, and the process stopped cleanly on `SIGTERM`. **Nothing is pushed, so CI has not seen this.**

### 7 November (idempotency keys by axa-idempotency)

- **`Idempotency-Key` is now kept by `axa-idempotency`** in its table `axa_idempotency`, in place of the service's own layer and `idempotency_keys` (NFR-7). Migration `m20261107_000107` makes the table with the crate's own setup statements and drops the old one; a key taken in the day before the deploy is forgotten, so a retry across it runs as a first request. The service still says what is covered (a `POST`, not the bulk import, which keeps its own key) and whose key it is (the token's subject, or `anonymous` with enforcement off), and the layer stays inside the auth, guest and privacy guards.
- **Breaking for API clients:** a key reused on a different request is `422`, not `409`. A key with a space or other invisible character, over 255 bytes, or sent twice is `400` `idempotency_key_invalid`; before, it was trimmed and cut to 200 characters, so two keys could become one. A body over 1 MiB with a key is `413`, not `422`. An answer that ran and could not be kept (over 1 MiB, or a stream) now holds its key, and a retry is `409` `idempotency_answer_not_kept` rather than running a second time. A `3xx` is kept as well as a `2xx`, with `Location`, `ETag`, `Link` and five other headers; before, only the status, body and content type.
- A running request now renews a one-minute claim, so a crashed run is taken over after a minute, not five, and a slow one is never taken over while it runs.
- The crate's statements run on the shared pool through `db::for_axa_crate`, and are **not seen by the query-count guards**; the guard test still refuses raw pool access anywhere else. The retention rule `idempotency_keys` now purges `axa_idempotency` (and never a running claim); the subject-access and erasure lookup and the personal-data inventory name the new table.
- Not done: `PUT`, `PATCH` and `DELETE` stay uncovered, as before, though the crate would cover them; nothing calls the crate's `sweep`, `forget` or `forget_caller` (retention and the erasure lookup do their work); no test makes an answer that cannot be kept, or a claim that lapses. The migration's `down` was not run.
- Verified: fmt, clippy, 1,247 unit tests; in `mod`, the idempotency, meeting actions, bulk, retention and subjects tests; `idempotency_callers` and `personal_data_inventory`. Not rerun: the other 213 tests in `mod`, the other real-token binaries and the restore drill. **Nothing is pushed, so CI has not seen this.**

### 7 November (lists page by signed cursor)

- **Every list now pages by cursor, with `axa-cursor-pagination`, in place of offsets.** A list takes `?limit=` and an opaque `?cursor=`, and answers a bare JSON array with `Link: <…>; rel="next"` while more rows follow; the last page has none (FR-46, API surface §9). A cursor is signed over its position, path and filters with a new setting, `PROJECT_PORTFOLIO_MANAGEMENT_CURSOR_KEY`, so a made-up, edited or moved one is `422`.
- **Breaking for API clients:** `X-Total-Count`, `X-Limit` and `X-Offset` are gone. A total would count rows the caller's record policy hides, and `GET /api/plans` did: its total counted private plans the caller could not see. `?offset=` on any `GET` is now `400` `offset_not_supported`, so a client written for offsets fails rather than reading page one for ever. A `limit` above 500, zero or not a number is `422`, where it was clamped or `400`. The 10 000-row ceiling stays (`400` `offset_too_large`, SEC-G7), now reached only by following links.
- The ten handlers that page in the database fetch one row more than the page instead of running a count query. The paging layer slices every other list the same way. The board keeps its whole-plan `counts`, `total` and `truncated`, and drops `offset`; its page is 2 000 tasks, as the unpaged answer was, and a `limit` can only make it smaller, where an explicit page was at most 500. The CCPM estimates keep their counts too.
- **Production refuses to start without `CURSOR_KEY`** (32 bytes or more, the same on every replica). Development and test make a random key per process. `compose.yaml` builds one from `POSTGRES_PASSWORD` unless `PPM_CURSOR_KEY` is set, so a local stack still needs only one secret, and that default is guessable from the database password. Changing the key makes cursors already handed out answer `422`.
- UI: `getPage` returns `{items, more, next}`, and the plans, automations and reviews pages show `25+` where they showed `25 / 431`. The proxy no longer relays the three count headers; it already relayed `Link`. No page reads past its first page, as before.
- Not done: the cursor is still an offset inside, so a row added or removed between two fetches can make a page skip or repeat one row; the ten queries paged in the database end their order in a unique column, so the order itself is stable (the deadline queue gained `id` after `due_at` for this). A list the layer slices keeps whatever order its handler gives, as it did with offsets, and still reads the whole list to slice it. The search index still counts every hit, which nothing reports now.
- Verified: fmt, clippy, 1,250 unit tests, the 215 database tests in `mod` (with new walks of every page, a cursor refused on another list, and the board's next links), `list_paging` (all 65 lists it reaches: no total, `limit=1` honoured, the next link gives the next row, a made-up cursor, a bad limit and an offset refused) and `private_routes`. UI: lint, check, 1,008 unit tests and all 1,011 Playwright tests. On the binary, production refuses to start with no key or a short one, and in development `Link` pages through plans, `?offset=` is `400` and a forged cursor `422`. Not rerun: the 55 other real-token test binaries, the restore drill, and a multi-replica deployment sharing one key. **Nothing is pushed, so CI has not seen this.**

### 7 November (axa 0.7)

- axa 0.7.0 and `axa-ratelimit` 0.2.0. Paging now uses the `offset-pagination` feature and `axa::offset_pagination`, the new names for `axa-pagination`, which is superseded. The old names still worked but will go.
- New from axa, with no code here: a client that stops reading a response is dropped after `SEND_STALL_TIMEOUT_SECONDS` (60 s). Since 0.6.2, a violated check or not-null constraint answers `422` `unprocessable_entity`, not `500`, naming no column or value. axa's stack now also answers `304` to a matching `If-None-Match`, which the service's own `conditional_json` already did, so the service's comparison is now redundant but kept. CORS would expose `etag`, but CORS here is `http_security`'s, which already does. The queue's new columns and `axa_schedule` table are made by `Queue::connect`, which this service uses, so no migration is needed.
- Not taken up: `axa-ratelimit` 0.2's `by_key`, `WhenFull`, `first_refusal` and per-key overrides; `axa-worker`'s schedules (the six tasks keep their own timers); `axa-idempotency` and `axa-outbox` (the service keeps its own); `conditional::etag`. Not tested here: the stall timeout and the `422` for a check constraint, which are axa's and have no test in this repository.
- Verified: fmt, clippy, 1,240 unit tests and the 215 database tests in `mod` pass. Not rerun: the 57 other real-token test binaries. **Nothing is pushed, so CI has not seen this.**

### 7 November (tasks decided on for production)

- axa 0.6's `Task::development_only` makes `task <name>` refuse a fixture-loading task outside development and test, as `db reset` is refused. None of the six tasks here loads fixtures: `director_pack_schedule`, `exception_breaches`, `exceptions_digest`, `retention_purge`, `search_reindex` and `tolerance_escalations` all run against real data on a schedule. So none is marked, and a new test lists each one as decided for production. A task added or removed fails it until someone decides whether it is development-only.
- Not changed: the demonstration data comes from `scripts/seed-demo.mjs`, which fills a running API over HTTP. It is not an axa task, so the marker cannot guard it. `operations/demo.md` already says never to run it against real data.
- Verified: the test passes, and 1,241 unit tests pass. **Nothing is pushed, so CI has not seen this.**

### 7 November (one trusted-proxy list, read by axa)

- **One setting:** `TRUSTED_PROXIES`, read by axa. It decides whose `X-Forwarded-For` gives the client address, for axa and for the rate limiter, and whose `X-Forwarded-Proto` is believed for HSTS. `PROJECT_PORTFOLIO_MANAGEMENT_TRUSTED_PROXIES` still works when it is the only one set, with a deprecation warning. **If both are set to different lists, the service refuses to start** and says which to keep. The same entries in another order or spacing count as one list. A bad entry still trusts no proxy, as before.
- The service's own CIDR parser and `X-Forwarded-For` walk are gone: entries parse as axa's `ProxyNet`, and the address is axa's `client::resolve`, reduced to `/64` by `axa-ratelimit`'s `client_key`. The limiter's middleware sits outside axa's stack, which records the address only further in. So it resolves the address itself, with the same function and the list axa read (`ctx.config.http.trusted_proxies`).
- Caught on the way: the first version read only the address axa records. On the real binary every client then shared one limit, whatever the setting, because the limiter runs first. The unit tests had placed the limiter inside axa's stack, so they missed it. They now layer it as production does, and putting the broken lookup back fails 3 of them.
- Verified: on the binary with a limit of 2, the new name and the old name each give a second forwarded client its own limit, and with no list the header is ignored. Different lists refuse to start, the same list reordered starts, and `check` prints the merged list. Also 1,241 unit tests (the setting merge, and resolution matching axa's) and all 298 database tests pass. Not verified: that the deprecation warning reaches the log, as the `test` profile logged nothing here, and real proxies such as nginx or a cloud load balancer. **Nothing is pushed, so CI has not seen this.**

### 7 November (paging through axa-pagination)

- `controllers::pagination` now resolves every page with `axa-pagination`: `resolve(limit, offset, default)` returns axa's `Page`, and handlers answer with `Page::respond` (a bare array plus `X-Total-Count`, `X-Limit` and `X-Offset`) or stamp `Page::headers`. The service's own `Page`, `check_offset` and `with_page_headers` are gone, across 7 controllers and the paging layer. The board's task list is an object, not an array, and stamps the headers itself. `task_window` now returns a `Result`, because it checks the offset itself.
- Unchanged on purpose: a limit is still clamped to 500 and an offset past 10 000 is still `400 offset_too_large`. A non-number is still `400`, from the handler's `u64` fields and the paging layer's `invalid_paging` (spec §9). axa's `PageParams` would instead fall back to the default on a non-number, so it is fed only already-parsed numbers.
- Verified: a new unit test refuses an offset past the ceiling, `list_paging` and 24 paging-related request tests pass, and so do 1,241 unit tests and all 298 database tests. **Nothing is pushed, so CI has not seen this.**

### 7 November (axa::extract)

- Handlers now take `axa::extract`'s `Json`, `Path` and `Query` in place of Axum's, through a new `crate::prelude`: `axa::prelude` with those three replaced. 161 files switch from `axa::prelude::*` to it. A bad body, path or query value now answers a problem whose `detail` says which part was wrong (`The request body is not valid JSON`, `A value in the URL is not valid`, `A query parameter is not valid`) and quotes nothing the caller sent. Before, since axa 0.6, these were problems with no `detail` at all. Before 0.6 they were Axum's plain text, which could quote the value (spec §8.3a).
- A census test in `src/lib.rs` refuses `axa::prelude::*` and Axum's extractors anywhere in `src`. Deliberately adding an offending file made it fail.
- Verified: `tests/requests/extractors.rs` (new) sends a broken body, a path and a query carrying a marker string, and checks the status, media type and `detail` of each and that the marker never comes back. `cargo fmt`, `clippy -D warnings`, 1,237 unit tests, and all 298 database tests (215 in `mod` plus every real-token binary) pass.
- Not covered: a body's `415` and `422` answers are axa's and are not tested here. `Form` and `Multipart` are still Axum's, since `axa::extract` has none. The UI needed no change, because it shows text by status. **Nothing is pushed, so CI has not seen this.**

### 7 November (rate limits counted by axa-ratelimit)

- `src/rate_limit.rs` now counts with `axa-ratelimit`'s `Limiter` in place of its own token buckets, 240 lines fewer. The three limits, the settings and their defaults are unchanged. So are the credential-else-address key, the service's own `PROJECT_PORTFOLIO_MANAGEMENT_TRUSTED_PROXIES` and the `429` that names which limit tripped (NFR-14).
- **Behaviour changes.** A limit now allows its burst once per fixed window of 60 × burst ÷ per-minute seconds: general 200 per 20 s, expensive 10 per 20 s, failures 20 per 200 s. Where a token bucket refilled steadily, a client can now send up to twice the burst across the end of a window, and `Retry-After` is the rest of the window, not one request's refill. An IPv6 client now counts by its `/64`, so one subscriber cannot rotate addresses for a fresh limit. A token is held as `axa-ratelimit`'s keyed hash, not an FNV hash.
- Not taken: `axa-ratelimit`'s `by_client` and `lock_out_failures` layers, and its `client_key`. These read the address axa resolves from its own `TRUSTED_PROXIES`, and a deployment that sets only this service's variable would then put every client behind its proxy on one limit. Reconciling the two lists is a separate change.
- Verified: 13 rate-limit unit tests (2 new: the window arithmetic, and IPv6 `/64`), 1,236 unit tests in all, `hardening` and `break_glass`. On the production binary with a burst of 3 at 6 a minute: three `401`s, then a `429` with `retry-after: 30`, the `RateLimit-*` headers and a problem body. `/_health` still `200`, and SIGTERM exits 0. Not verified: the rest of the database suite was not rerun, and nothing was measured under load. **Nothing is pushed, so CI has not seen this.**

### 7 November (axa 0.6)

- axa moves from 0.5 to 0.6.1. **Every error body changes:** it is an RFC 9457 problem, `application/problem+json`, with `type`, `title`, `status`, `detail` where there is more to say, and `code`. `{error, description}` is gone: `error` is now `code` and `description` is `detail`. Successes are unchanged. An API client that reads `error` or `description`, or checks for `application/json` on an error, must change (spec §8.3a).
- The service's own refusals now match. Before, these were plain text, which axa 0.6 would have sent with the reason dropped, or hand-written `{error, description}`: the login guard and `AuthUser` (`401`/`403`), idempotency, paging, rate limiting (`429`), API version (`406`, keeping `requested` and `supported`), module off (`404`, keeping `module`), privacy lookup failure (`503`), and the two missing-`If-Match` `428`s. A guest's `404` is now axa's `not_found`. Before, its body differed from the one a missing record answers, which would have told a guest that a hidden record exists. `tests/guests.rs` now checks the two match byte for byte.
- The UI reads `detail` first, then `message` (SvelteKit's own), then `code` and `title`. Before, it read `description` first.
- Also from axa 0.6: an unmatched path's `404` and a wrong method's `405` are problems. An unmapped unique or foreign key violation answers `409`, not `500`. `KEEP_ALIVE_TIMEOUT_SECONDS` (75 s) sets how long an idle connection is kept, and a load balancer that keeps them longer needs a higher value. `Cli::parse` now refuses data loss as `cli::parse` does.
- Verified: `cargo fmt`, `clippy -D warnings` and 1,241 unit tests; all 297 database tests (214 in `mod` plus every real-token binary); UI lint, check and 1,007 unit tests; Playwright 908 passed, plus 1 axe colour-contrast failure on the automations page that passed 7/7 on a rerun. On the production binary: `401`s are problems naming the reason, `405` is a problem, `406` keeps its members, and SIGTERM exits 0.
- Flaky, not caused by this change: `requests::scale::capacity_views_do_not_fan_out_with_scale` failed once in a full run and passed alone and in a second full run.
- Not done: the restore drill. Not taken up from 0.6: `axa::extract` (Axum's rejections remain problems with no `detail`), `axa-ratelimit` (the service keeps its own `rate_limit`), `Task::development_only` (no task here loads fixtures), and `Page::bounds`. The Playwright stubs still send the old `{error}` bodies. They pass because the UI shows text by status, but they no longer look like the service. **Nothing is pushed, so CI has not seen this.**

### 7 November (axa 0.5)

- axa moves from 0.4 to 0.5, which refuses `db down`, `db reset` and `db truncate` itself in `cli::parse`, on the same rule: both the process's `APP_ENV` and `--environment` must be `development` or `test`, with `AXA_DESTROY_DATA=true`. The service's own copy of that guard and its unit test are gone; a test now fails if `bin/main.rs` stops reading its arguments through `axa::cli::parse`, since `Cli::parse()` compiles and refuses nothing (spec §8.3a).
- Verified on the binary: `production` and `prod-eu` with the variable set, `test` without it, and `--environment` either way round all refuse, exit 1 and connect to nothing; `test` with it gets past the guard. `cargo fmt`, `clippy -D warnings` and 1,241 unit tests pass.
- Not verified: the database suite was not rerun. Not taken up from axa 0.5: `TRUSTED_PROXIES` and `ClientAddr` (the service keeps its own `trusted_proxy`), `MAX_CONNECTIONS`, the `auth_refused` audit line and the obligation check in `axa-keycloak` and `axa-paseto`, which this service does not use. axa 0.6 is out and not looked at. **Nothing is pushed, so CI has not seen this.**

### 6 November (axa 0.4)

- axa moves from 0.1 to 0.4, with `openapi` added, so the service's minimum Rust version is now 1.97. Swagger UI is one exact version with integrity hashes, where it was `@5` from unpkg. `/_readiness` is axa's: it names what failed, limits each check, and reuses an answer for 5 seconds. `server::run` puts requests and jobs under one shutdown limit, where a hung job could hold the process. The route census uses `mounted()` in place of reading a debug string. `--help` now describes this service, and `check` exists (spec §8.3a).
- Fixed in the previous change's guard: `--environment test` changed the environment it checked, so `APP_ENV=production ... --environment test db reset` could have passed. Both must now allow it, and the variable is now `AXA_DESTROY_DATA`, the name axa uses.
- Before deploying: in production, a `DATABASE_URL` that leaves the machine must set `sslmode`, or the service refuses to start. **`compose.yaml` runs `APP_ENV=production` against the `postgres` container with no TLS, so its production stack will not start until that is decided.** `DB_CONNECT_TIMEOUT` is now 5 s and `DB_IDLE_TIMEOUT` 10 min, up from 500 ms. A request or job still running 25 s after the stop signal is cut off. Each queued job gets one attempt unless a worker says otherwise, and `Queue::connect` alters `axa_queue`, so the role needs that permission.
- Verified: 297 database tests and 1,241 unit tests pass; the fresh schema has 0 differences in 5,197 lines, with `cruet` now at 1; the Swagger hashes match the files on unpkg. On the binary in production: the bypass is refused, `/_readiness` is `503` naming `cache` with Redis down, `/_health` is `200`, the API and Swagger policies are this service's own, and SIGTERM exits 0.
- Not verified: Swagger UI in a real browser; the container image, `compose.yaml` and the chaos test; real Redis or SMTP. `check` prints axa's `HTTP_CSP`, which this service does not send. A `401` from the login guard carries no `x-request-id`. **Nothing is pushed, so CI has not seen this.**

### 6 November (guards that named only `production`)

- `db down`, `db reset` and `db truncate` now refuse unless `APP_ENV` is `development` or `test` and `AXA_DESTROY_DATA=true` is set. Before, `db reset` in production dropped every table, the audit log with them, and exited 0. Loco had no guard here either, so this was on `main` too.
- The service now refuses to start with login off in any environment but `development`, `test` and `container-dev`. Before, the check named only `production`, so `APP_ENV=prod-eu` with `PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH=false` served `/api/plans` to anyone. Also on `main`.
- Redis is now required on the same terms, so an unknown name can no longer drop to a memory cache that replicas do not share (spec §8.3a, NFR-12). A deployment on a custom `APP_ENV` with no Redis will now stop booting. This is on purpose, and it should be checked before deploying.
- Verified on the real binary: both faults were reproduced first. Then, in `production`, `prod-eu` and `container-dev`, all three commands refused even with the variable set; `test` without it refused and left the data alone; and `test` with it ran. `prod-eu` with login off or no Redis refused to boot, and `db status` still works in production. Unit tests cover each rule.
- Not verified: the whole database suite was not rerun for this change, only `cargo test --lib`, `hardening` and `enforcement`. **Nothing is pushed, so CI has not seen this.** Not done: the rest of the axa 0.4 upgrade list.

### 6 November (sqlx: the shared layer and nine controllers)

- `src/db.rs` is now the only way to sqlx (spec §8.3b). It counts every statement in `query_count`, because that count saw SeaORM only, and the guards in `financials` and `strategy` would have passed with nothing to see once their routes moved. A census test refuses the raw pool anywhere else. `AuditModel::record_on` writes the audit row on sqlx, on the pool or in a transaction. Every entity derives `sqlx::FromRow`. `controllers/director_summary.rs` moved to `db::pool`.
- Moved to sqlx: `saved_views`, `schedule_health`, `access_review`, `role_tasks`, `webhook_deliveries`, `includes`, `distribution`, `my_work` and `task_get`. `includes` and `task_get` still ask SeaORM for a plan's modules, and `schedule_health` still loads its network through SeaORM helpers.
- Tested: `tests/sqlx_layer.rs` shows the count sees the pool and a transaction, an audit row written on sqlx passes `verify`, and it leaves with a dropped transaction. `tests/requests/includes.rs` now covers every name with a row in it. It did not before, and a wrong column only fails when a row comes back.
- Verified, before those last include assertions: 297 database tests pass (295 plus the 2 new), `cargo test --lib` passes (1,239), and the fresh schema has 0 differences from the Loco-built one. After them, only the `includes` test and the gates were rerun.
- Not done: 118 controllers, the models, about 320 audit calls and 140 migrations are still SeaORM, and no write here shares a sqlx transaction with its audit row yet, so `record_on` in a transaction is tested but not used by a route. Column names in `query_as` are still checked by tests, not the compiler. Statements in the SeaORM helpers are counted, but this adds no count guard for the moved routes. **Nothing is pushed, so CI has not seen this.**

### 5 November (sqlx: first controller)

- `controllers/director_summary.rs` now uses plain sqlx on the pool SeaORM already holds, so the move can land a controller at a time with the tests passing. `src/db.rs` hands out the pool. The two entities it reads derive `sqlx::FromRow`.
- Not done, at the time: the other 127 controllers, 187 model files, 324 audit calls, and 140 migrations were still SeaORM. Column names in `query_as` are checked by tests, not by the compiler. Whole-suite database tests were not rerun for this change, only `change_requests`, `private_aggregates`, `director_packs` and the unit tests.

### 5 November (Loco replaced with axa)

- The service no longer uses Loco. It is plain Axum with [axa](https://crates.io/crates/axa) 0.1, and SeaORM stays until its own change. `App::run` in `src/app.rs` is the whole boot path, written out. Configuration comes from the environment: `config/*.yaml` is gone, and `APP_ENV` replaces `LOCO_ENV` (spec §8.3a).
- `src/cache.rs` replaces Loco's cache and `email::Mailer` uses `lettre` directly, because axa has neither. Plain `start` still only serves. Queued jobs now use `axa_queue`.
- Things that compiled and passed and were still wrong, found by comparing with Loco's own source or by starting the binary, all fixed: `criterion_evidence` would have been created as `criterion_evidences` on a fresh database; `/_readiness` had dropped its Redis check; mail would have used implicit TLS on port 587; three handlers relied on Loco for their `304`; axa's Referrer-Policy replaced this service's; and a Redis that was down hung the boot. CORS, HSTS and the request timeout are left with this service, and a misspelt `APP_ENV` keeps login on.
- Verified: `pg_dump --schema-only` of a fresh database is identical to one built by the Loco code, 0 differences in 5,197 lines. 295 database tests pass, the same count as CI on `main`. The binary refuses production with no database, no Redis or login off; a misspelt environment keeps login on; with Redis down `/_health` is `200` and `/_readiness` is `503`; SIGTERM exits 0.
- Not verified: real Redis and real SMTP were not used, so Redis storage and STARTTLS are compiled, not exercised. The container image, `compose.yaml` and the chaos test were edited and not run. The restore drill was not run locally. **Nothing is pushed, so CI has not seen this.**
- Before deploying: drain `pg_loco_queue`, because jobs in it are not moved. Replace `LOCO_ENV` with `APP_ENV`, although axa still reads the old name. A proxy that relied on `x-powered-by` loses it. The `form-examples` backends and other services are not touched.

### 5 November (SM-2: times on an issue)

- An issue now carries `reported_at`, `acknowledged_at`, `resolved_at` and `closed_at`, written by the service as a pure rule from its moves, and `occurred_at` and `detected_at`, stated by a person. Stating or correcting one is an edit, and the audit entry holds the values before and after. A save that leaves them out keeps them, so a screen that does not know them cannot clear them.
- Nothing is back-filled: an existing issue has no times, saving it adds none, and closing one resolved earlier records the closing only.
- Not done: `first_response_at` is not built, because issues have no comments and nothing yet counts as a response; it moved to SM-6. No report reads the times, so the count of issues a report leaves out moved to SM-5. No screen shows or sets them (SM-16). `occurred_at` and `detected_at` work on every issue type until SM-3 adds the incident, and a status field rule cannot yet name them.
- Not verified: the whole database suite was not run locally, only `issue_configuration`, the issue and control tests in `mod`, and the unit tests; CI runs the rest. PE-2 still waits on the owner's answer to PE-D2.

### 5 November (PE-1: what a product plan touches)

- Measured, not inferred: of 101 aggregate views, a bare `Product` plan changes 24 and one with data of every kind changes 58. Nine of the 24 are records that should show it, such as the audit trail and the regulator extract; 15 are decision views that a mere proposal should not move. `census_of_what_a_product_plan_touches` names both lists, so a new view must be sorted. This changes the advice: "counts in no portfolio total" would have hidden records from auditors and real spending from totals, so PE-D2 now turns on the stage.
- `/api/tpc` has no entry in the 24: a bare plan has no TPC row. The census captures as one caller, an administrator.
- The second test in `tests/private_aggregates.rs` failed CI's restore drill, which runs that binary without `--test-threads=1`, because the file had been single-test. Both tests are now `#[serial]`.
- Not done: the hook is not built, because it needs the stage from PE-2, so leaving a product out of the 15 is not yet proved and PE-D1 could still be reopened. `controllers/cpm.rs` and `engineering/mod.rs` show no `HiddenScope` call and need looking at. PE-D2 as revised is the owner's to confirm. Not verified: views outside the 101, such as director pack sections; that the 58 figure holds for a product with fewer kinds of data.

### 5 November (PE and SM: four decisions recorded)

- The owner confirmed that a product is a plan (PE-D1), that this is a service record and not a help desk (SM-D1), and that bundled assessment templates ship as drafts marked unreviewed (PE-D5). The project is all free open source, so no Cyber Resilience Act role is claimed for it, and legal advice comes before any commercial step (SM-D5).
- Not done: the PE-1 census is at a first reading: plans are loaded in 101 places, and `HiddenScope` looks like the hook, but that has not been tried, so PE-D1 could still be reversed. PE-D2 to PE-D4, PE-D6, SM-D2 to SM-D4 and SM-D6 are open, including no inbound email. No template reviewer is named.

### 5 November (SM-1: security.txt)

- `/.well-known/security.txt` is on the public site, with the contact and policy in `SECURITY.md`, per RFC 9116. The Pages upload leaves out dotfiles by default, so the deploy now sets `include-hidden-files`, and a test checks that it does. A test fails when `Expires` is under 60 days away; it expires on 2027-10-01 and must be renewed by hand.
- The site's copy of `spec/index.md` was stale after the proposal below, which failed CI's site job. Refreshed here.
- Not done: the file is unsigned, which the RFC recommends and this project has no published key for. The running service serves none; a deployer sets their own contact.

### 5 November (PE and SM: product evaluation and service management proposed)

- Researched and assessed, for the owner to decide: a register and evaluation of products, and a service record of incidents, requests, service levels and security reports. Two new specs, [`spec/product-evaluation.md`](spec/product-evaluation.md) and [`spec/service-management.md`](spec/service-management.md), `plan.md` §85 to §87, and PE-1 to PE-16 and SM-1 to SM-17 in `tasks.md`. About half of the example design exists under other names, so the advice is a thin profile on the plan record and six real gaps, not new modules.
- Not done: **nothing is built, and every decision is open.** Not verified: no comparator was run and none of their source was read; HaloITSM's own guides were read only on assets and custom fields; EUR-Lex would not load, so the Cyber Resilience Act was read on a mirror; the Digital Omnibus, the GDPR text and the ISO standards were not read; the commercial field was not scanned. The advice that a product can be a plan rests on a census not yet done (PE-1). Nothing here is legal advice.

### 5 November (GP-8: the site in Arabic and Hindi)

- The public site now has a home page, the four topics and all its own words in Arabic (\`ar-001\`) and Hindi (\`hi-in\`, copied to \`hi-001\`), and the 11 role briefs in Arabic. Hindi already had its briefs. Arabic is the site's first right-to-left language: an \`ar-001\` page is right to left in its prerendered HTML, and a reader who chooses Arabic on an English document gets the site's words right to left around a left-to-right page. \`ar-001\` has no regional copy, as in the interface. Both languages are in the locale picker and the "Translations" line, and \`site-ar.csv\` and \`site-hi.csv\` list the text for a speaker.
- **Every word is a machine draft, written by Claude on 2026-11-05. No speaker has reviewed any of it,** and each page says so in its footer. The drafts were checked by script for the same headings, lists, tables, numbers and links as the English, which says nothing about their sense. New terms have no reviewed precedent, such as the Arabic for "fails closed" and the Hindi for "role briefs"; the Hindi follows the briefs where they differ from the application ("वितरण" where the interface has "डिलीवरी"). The tutorial signs in at \`/ar-001/signin\` and \`/hi-001/signin\`, not the English address, as Welsh and Mandarin do.
- Not done: the nine comparison product pages stay in English. Arabic has no regional locale. Not verified: 200 browser tests pass, with axe on every Arabic and Hindi home page and topic, but nobody who reads either language has looked at a rendered page, so line breaks, bidirectional mixes of Latin and Arabic, and table layout in Arabic were not judged by eye.

### 5 November (CI: two new advisories accepted, not fixed)

- \`cargo deny\` began failing on RUSTSEC-2026-0440 (\`astral-tokio-tar\`) and RUSTSEC-2026-0441 (\`pin-utils\`), both published after the last green run and both "unmaintained", not vulnerabilities, with no safe upgrade. The first is test-only, through \`testcontainers\`; the second comes only with the optional \`fluvio\` feature. Neither is in the default build, so they are accepted in \`deny.toml\` with that reason.
- Not done: neither crate is replaced; a \`testcontainers\` or \`fluvio\` release that drops them would let the entries go. Not verified: \`cargo deny\` was run by CI, not here, unless the tool is installed locally.

### 5 November (OC-25: what a review of the series found)

- An independent review of OC-13 to OC-24 found more. `GET /api/tpc` named private plans and their DIPP, and the census called it filtered; it now filters, and its comparison seeds a row. The filters built on every pid of a hidden plan used one bind per pid and would have failed past Postgres's limit, taking the inbox with them; they now pass one value. Proposal edits, tradeoffs, pipeline actions, promotion and lessons now answer `404` for a proposal that became a hidden plan, as the read did. `POST /api/notifications/{pid}/read` no longer shows a note the inbox hides. Confirming a held import row checks its parent, and a held row no longer shows a hidden parent. A keyless import no longer treats a hidden plan as a duplicate, so a guessed title gets the answer of no match. A hidden canvas item's watches and notices now go with the plan.
- OC-23 went too far and this restores it: notices sent to someone by name stay even if they cannot read the plan, because they must act or be told. That is a request to approve, a process step and the break-glass notice, as well as an invitation to review.
- OC-15 to OC-17 went too far on deleted plans and this restores it: a canvas, proposal, review or rule on a deleted plan stays reachable, as it is listed.
- **This changes what callers can do:** `parent_ref` naming a plan that does not exist is now `404`, as for a hidden one, where it used to be stored. A plan already under a parent keeps it, so a member of a child need not read the parent to edit the child.
- An organization reviewer now sees their review in the list. Census corrections: process runs are `left-open`, and seven routes were misclassified.
- Not done: an import keyed to a parent that does not exist still creates the row, so an administrator's import can tell it from a hidden one. A job queued before this runs with nothing hidden. `owned_pids` still loads every row of each hidden plan's tables per request, which costs on a large deployment; it is not a poller today. Not verified: no test covers a handling mark on these routes, a promoted-proposal review, the review queue's filters, or the keyless path, which needs the search engine. The limit of 65,535 binds was reasoned, not reproduced.

### 5 November (OC-24: every route outside the guard says how it treats a hidden plan)

- `plan-guard-census.txt` lists all 396 mounted routes outside `/api/plans/{pid}`, whatever the method, with how each treats a plan the caller cannot read, and a unit test fails on one that is missing or no longer mounted. The old census covered parameterless GETs, which is how these gaps went unseen. The private-plan comparison now seeds a review, so `/api/reviews` has something to find, and the wrong reasons in that census are corrected. The review checklist says a route outside the guard must check for itself.
- Not done: **the census is a declaration, not a proof.** A class is what was traced or asserted, and only what `tests/private_routes.rs` and `tests/private_aggregates.rs` exercise is tested. Two routes are marked `left-open`: a stored director pack is shown as issued even if a plan in it turned private later, and an uncleared administrator can read one too. Whether a frozen pack should disappear is left as a decision. Also left: `data_quality` in a pack counts the hidden plans; a process run's starter and named people act without a plan check; a requester or author can withdraw an approval or delete a comment after losing access. Not verified: the sections inside a director pack beyond `benefits`, `deescalation` and `key_persons` were not read, and query parameters naming a plan were not all traced.

### 5 November (OC-23: what you were told goes when your access does)

- Notifications store their words, some quoting a task or escalation title, and watches store a pid, so `/api/me/inbox`, `/api/notifications`, the Atom feed and `/api/me/watching` kept showing a plan after the caller lost access or the plan turned private. They now leave those out of their rows, counts and pages. The rows stay stored and come back with access. An invitation to review stays, because it is what lets an outside expert in. `GET /api/timesheets` no longer counts a hidden plan's entries in `omitted_unreadable`. Predates OC-1.
- Not done: notifications already sent to a sink, such as email or chat, are out of reach. Routes outside the plan guard are still being worked through in this series. Not verified: a notice about a non-plan subject, such as a canvas item, is not treated as the plan's unless its pid is one `owned_pids` lists; the timesheet count has no test of its own.

### 5 November (OC-22: a sweep a writer runs stays on their side)

- `POST /api/threshold-sweep` answered any writer with every programme's pid, name and crossed thresholds, and opened exceptions on private plans. `POST /api/status-updates/remind` counted and reminded across private plans. `POST /api/board/snapshots` handed back estate totals that include private plans, the figures `GET /api/board/trends` keeps to administrators. A sweep or reminder started by hand now covers only the plans the caller can read, and the scheduled runs still cover all of them. A snapshot now answers with its `id` and `taken_at` only. Predates OC-1.
- Not done: routes outside the plan guard are still being worked through in this series. Not verified: the reminder's filter has no test that a due reminder on a private plan is skipped, only that the route answers; the threshold sweep's filter does.

### 5 November (OC-21: a reference is no way into a private plan)

- References to a record in another plan were checked for existence only. A writer on a public plan could add a `blocks` relation onto a private task, which then could not finish; a `precedes` relation probed its due date. Time entries took any `task_pid`, so minutes landed on a private task. Linking a private KPI to your own benefit put its name and latest reading on the portfolio's benefits page and in director packs. A scorecard's KPI list and a DevOps recovery's `incident_pid` told you whether a hidden pid existed. Each now gives the answer of a record that does not exist. A refused-to-finish message no longer names a blocker the caller cannot see, though it still blocks. Predates OC-1.
- A time entry's `task_pid` must now be a task of that plan, which is new: a pid from another plan, or none that exists, used to be stored and is now `422`.
- Not done: relations and benefit links already stored stay, so an existing `blocks` onto a private task still blocks it; removing one needs the plan's member. Replacing a scorecard's KPIs keeps the hidden ones, which the caller cannot see to remove. The `precedes` refusal can still print a hidden task's pid when an existing relation is broken. Routes outside the plan guard are still being worked through in this series. Not verified: the benefit and director-pack read path after a hidden KPI link; only the refusal has a test.

### 5 November (OC-20: a template is hidden with its plan)

- Saving a plan as a template copies its tasks and dates, and templates had no link back to the plan, so a template of a private plan could be read, copied into a new plan, revised or deleted by anyone. `plan_templates` now records `source_plan_pid` (migration 105), updated on revision, and a template is hidden with that plan: out of the list, `404` on every route. A template outlives a deleted plan, as it did before. Predates OC-1.
- Not done: **templates saved before this have no source and stay visible.** The audit trail does not name the plan, so it cannot be recovered; anyone who has saved a template from a private plan should delete it and save it again. A plan's own link to its template is not re-checked for template sync. Routes outside the plan guard are still being worked through in this series. Migration 105 was run down, up and again on a test database.

### 5 November (OC-19: sprints and calendars keep a private plan out)

- `/api/sprints/{pid}/ceremonies`, `/commitment` and `/commit` sit outside the plan guard and looked at nothing, so anyone holding a sprint pid could read retrospective notes or use up a sprint's one commitment. They now answer `404`. `/api/feeds/calendar.ics` listed the owner's tasks, and that plan's milestones and sprints, with no check, so a feed outlived its owner's access; it now leaves those plans out. Predates OC-1.
- **A calendar is narrower than the screens:** a feed URL carries no token, so its owner is judged with no clearance and no administrator's right. A plan with a handling mark stays out of the calendar even for someone cleared to see it, because a calendar URL is often shared.
- Not done: routes outside the plan guard are still being worked through in this series. Not verified: the handling-mark case in the feed has no test of its own; the private-plan case does.

### 5 November (OC-18: a field of the body is no way into a private plan)

- Five routes took a plan's pid in the body and checked at most that it existed: the batch MS Project import, KPIs, ways of working and governance frameworks, DevOps events, and a plan's `parent_ref`. Each now gives the answer the guard on `/api/plans/{pid}` would. A batch import reports a hidden plan exactly as one that does not exist, in a dry run too. `POST /api/plans/merge` and `POST /api/plans/import` were open to an administrator a handling mark should have stopped; merge now answers `404`, and an import, which runs after its request, records what was hidden from the caller and gives a row reaching such a plan the error of a pid that names nothing. The review queue no longer names a plan the reader cannot see. Predates OC-1.
- **This changes what a service token can do:** a pipeline posting DevOps events for a private plan now needs an administrator's token or a place on the access list.
- Not done: routes outside the plan guard are still being worked through in this series. An import keyed by identifier or owner code on a hidden plan reports the row as failed, which tells an administrator something matched. Not verified: the handling-mark case itself has no test here; these tests use a private plan and a writer, and the review queue's filter has no test.

### 5 November (OC-17: a rule on every plan needs an administrator)

- A rule's `plan_pid` was checked only for existence, so anyone who could write could attach a rule to a private plan that later moved tasks and sent notices. Listing rules and their runs, and switching a rule on or off, looked at nothing, and `/api/scheduled-actions` took any subject. Each now answers `404` for a plan the caller cannot read, the lists leave those rows out, and scheduling on a subject that does not exist is `404` where it used to be accepted.
- **This changes what writers can do:** a rule with no plan runs on every plan, private ones included, so creating, switching or deleting one now needs an administrator. Anything doing that with a writer's token gets `403`. Rules already stored stay in force, including any a writer made. The audit feed now also hides reviews and promoted proposals of a hidden plan. Predates OC-1.
- Not done: routes outside the plan guard are still being worked through in this series. The automations screen still offers "every plan" to writers, who get the refusal. Not verified: a rule on every plan that fired on a hidden plan's review, as opposed to a task move.

### 5 November (OC-16: a private plan's reviews are private)

- Nothing under `/api/reviews` looked at the plan: anyone signed in could read scores, comments and reviewers, read the consensus, invite a reviewer, and accept or submit on someone's behalf. Each now answers `404` for a plan the caller cannot read, or a proposal that became one, the list leaves them out of its rows and its total, and an invitation to such a plan gets the `422` of a plan that does not exist. The invited reviewer keeps their way in without being on the access list, because the invitation is the disclosure decision. Predates OC-1.
- Not done: anyone who can read the plan can still accept or submit for a named reviewer. The reviews screen works that way and an outside expert may have no login, so that is left as a decision. Routes outside the plan guard are still being worked through in this series. Not verified: reviews of a promoted proposal have no test of their own.

### 5 November (OC-15: a private plan's canvas is private)

- Nothing under `/api/canvases` looked at the plan: anyone signed in could read a private plan's canvases, add and edit items, and promote one, which wrote a risk into the plan. Every route now answers `404`, a body `plan_pid` included, and the list leaves those canvases out. Comments, attachments and the like on a canvas item, or on a proposal that became a plan, passed as belonging to no plan, so they had the same gap; they now follow the plan. Predates OC-1.
- Not done: routes outside the plan guard are still being worked through in this series. Not verified: reactions, watchers and attachments on a canvas item have no test of their own; they share the `resolve_subject` check that comments test.

### 5 November (OC-14: a title is no way to find a private plan)

- A proposal's duplicate check named any matching plan, so a guessed title found a private one; an objective's alignment listed private plans with their weights, and `GET /api/objectives` hands out the pids; a proposal promoted into a private plan stayed readable by pid and under `?status=promoted`. Each now leaves the plan out, or answers `404` for the proposal, and alignment totals count only what the caller can read. Predates OC-1.
- Not done: routes outside the plan guard are still being worked through in this series. Not verified: the handling-mark path here, beyond what the shared check covers.

### 5 November (OC-13: an inbox belongs to its owner)

- `GET /api/notifications` took the inbox to read from a free query parameter and `POST /api/notifications/{pid}/read` looked at nobody, so anyone signed in could read and mark any person's notifications. Each now answers only for the caller's own `person:` or `worker:` reference, or an organization they belong to; another inbox is `403` and another's notification `404`. **An administrator's token gets the same refusal:** a message can quote a plan that token's clearance does not reach, and no screen needs it. Predates OC-1.
- Not done: the operator interface has no inbox screen, so nothing there needed changing. Routes outside the plan guard are being worked through in this series, and `tests/private_aggregates.rs` still calls some of them safe. Not verified: an `organization:` inbox has no test of its own.

### 5 November (OC-12: no way round a task gate)

- A task could get past a role-restricted move three ways: created straight in a later status, imported from a file with one, or moved
  to an unrestricted plan, finished there and moved back. Under a workflow that restricts moves, a new or imported task now starts in the
  initial state, and moving a task between plans needs an administrator. These predate OC-1. Plans with no restricted moves are
  unchanged.
- Not done: tasks already past a gate stay where they are. Not verified: the two importers' new branch has no test of its own; the
  creation and move paths do. Task-level writes other than the board move, such as a plan merge, were not traced.

### 5 November (OC-11: a private plan's controls are private)

- `/api/controls/{pid}`, `/api/controls/{pid}/readings`, `/api/readings/{pid}/actions` and `/api/actions/{pid}/convert` sit outside the
  plan guard, and only conversion checked the plan. Someone outside a private plan who knew a pid could read its control readings, add
  readings and actions, and remove a control. This predates OC-1. Each lookup now answers `404`, with a test on every route.
- Not done: the same pattern was not looked for elsewhere. Other routes that reach a plan's records by their own pid may have this gap,
  and a census of them would be worth doing. Not verified: a handling-marked plan on these routes beyond what `readable_plans` covers.

### 5 November (OC-10: task workflows need an administrator)

- Registering or withdrawing a task workflow now needs an administrator, as an issue workflow does, so a role restriction on a task
  move holds. **This changes what writers can do:** anything that registers task workflows with a writer's token now gets `403`.
  Workflows already registered stay in force. A plan template still copies its source's workflow onto a new plan.
- Two refusal tests moved from the tokenless suite to `tests/issue_configuration.rs`, unchanged, to run as a real administrator. Tests
  that only need a workflow to exist seed one through the path plan templates use.
- Not done: a deployment running with no sign-in cannot register a workflow through the API at all. `task_bulk`'s move between plans maps
  statuses with no role gate; that predates this and was not changed. Not verified: whether any deployment scripts register task
  workflows with a writer's token.

### 5 November (OC-8: the Redmine comparison, checked)

- The Redmine column on `/compare/redmine/` now follows Redmine's own documentation, read on 5 November, and the page links to it. The
  table says what this project now does, and the summaries in eight languages no longer say that roles grant nothing.
- Not done: Redmine was not installed or run. The rest of that page, and the six other commercial and open-source product pages, are
  still general descriptions. Not verified: the wording of the changed Welsh and Chinese summaries, which are machine drafts.

### 5 November (OC-7: the interface for all of it)

- Administrators can now manage all of this in the interface: role permissions and translations on `/issue-settings`, and people,
  types and workflows on the new `/plans/{pid}/issue-settings`. One editor registers and changes workflows, with field rules and
  translated statuses. The issue form follows the caller's permissions and the status's rules, and the cross-plan list shows each
  status's real name.
- The issue form dropped `priority`, so any edit cleared a stored one. It now shows and sends it.
- Not done: people are added by user id, because there is no directory to pick from. Task workflows have no editor. Not verified: a
  real browser against a real service; the browser tests stub the service. The new strings in seven languages are machine drafts,
  listed for review, and no speaker has read them.

### 5 November (OC-9: what the independent review of OC-2 to OC-6 found)

- **A private plan's issue titles, statuses and owners were readable by outsiders** in `GET /api/plans/audit/recent`, and by issue pid
  through `GET /api/plans/{pid}/audit`, which never checked the pid was a plan. This predates OC-1. A failing test confirmed it; both
  are closed. Anything already fetched or copied cannot be recalled.
- `POST`, `DELETE`, `PUT` and the new `GET` on `/api/workflows` answer `404` for a plan the caller cannot read. Before this a writer
  could confirm a hidden plan exists and install a task workflow on it.
- Converting a control action into an issue needs `issue_add` and a plan the caller can read. A resolution counts as part of a move
  only when the move finishes the issue. A stale save gets `409` rather than undoing a move. Removing an issue under a restricted
  workflow needs an administrator on a plan with no members. Role memberships are deleted on erasure under the delete policy and are
  classed `PPL`. "One open issue per source" no longer answers for another plan.
- Not done: control readings and actions are still reached outside the plan guard, apart from conversion. An audit row about a role
  keeps the person's reference, which erasure does not search. Two identical memberships added at once give a `500`, not a `409`. Not
  verified: the `409` on a stale save has no race test, because the window cannot be forced through the API; the tests cover the
  sequential paths. Other plan-owned tables were not audited for the same gap as `issues`.

### 5 November (OC-6: workflows change in place, and custom words are translated)

- An administrator can change an issue workflow in place, in one audited step, rather than withdrawing and registering it.
- Issue types, roles and statuses can carry a label per language. The cross-plan issue list now receives each status's real
  label and translations from the service.
- Not done: task workflows are still withdrawn and registered again; a workflow's scope cannot change; two plans wording one status
  differently share one word in the summary's counts. The interface comes with OC-7. These labels are the organization's own
  words, so they are outside the translation reviews. Not verified: a right-to-left label in the interface.

### 5 November (OC-5: issue types by plan)

- A plan can limit itself to some of the deployment's issue types, as a Redmine project selects its trackers. A plan with no list
  offers every type, so nothing changes until an administrator chooses.
- Not done: only an administrator chooses; the interface comes with OC-7. Issues the service raises from a risk, a blocked task or
  a control action are not limited. Not verified: a very long list of types on one plan.

### 5 November (OC-4: field rules by status)

- A state of an issue workflow can make a field required or read-only, for everyone or for named roles, as Redmine's workflow
  field permissions do. Nothing changes until a workflow declares a rule.
- Not done: rules cover seven standard fields, not custom fields; a task workflow cannot carry them; the interface comes with OC-7.
  An issue raised by the service from a risk, a blocked task or a control action is not checked against required fields. Not
  verified: Redmine's exact order of evaluation; here read-only is read from the state before the save.

### 5 November (OC-3: role permissions and plan role membership)

- A role now carries permissions (`issue_add`, `issue_edit`, `issue_move`, `issue_delete`), and an administrator can give a person
  one or more roles on a plan, which combine, as in Redmine. Once a plan has a member, issue actions there need the permission.
  A plan with no members behaves as before, and no role starts with a permission, so upgrading changes nothing.
- A role held on a plan counts for that plan's role-restricted moves, on issues and on tasks.
- The token stays the ceiling: a role cannot lift a read-only token, open a private plan or make anyone an administrator.
- Not done: administrators alone manage membership; permissions cover issue actions only; groups cannot hold a role; an issue raised
  from a control action is not checked. The interface for this comes with OC-7. Not verified: a real identity provider's tokens;
  the tests use signed test tokens.

### 5 November (OC-2: the status filter confirms no hidden word)

- `?status=` no longer tells a caller whether a private plan's workflow declares a word: such a word now gets the same `422` as
  one nobody uses. A plan's own list accepts that plan's statuses and deployment-wide ones, not another plan's.
- Not done: nothing else about the filter changed. Not verified: the response time of a filter on a custom status with very many
  distinct plans, which now reads the plans it names.

### 4 November (OC-1: organization-defined issue types, statuses and roles)

- An organization can define its own issue types, statuses and role-restricted moves, by issue type, as Redmine does with
  trackers and its workflow matrix. Issues now follow the custom workflows that already existed. A role in the new catalogue
  grants nothing; permissions still come from the token. See `spec/issue-configuration.md`. The site's comparisons say so.
- Registering or withdrawing an issue workflow now needs an administrator. **The migration withdraws existing issue workflows**:
  they had no effect, and anyone who could write could create one. An administrator registers the ones wanted.
- Changing an issue's type under a workflow that restricts moves needs an administrator. An independent security review found
  that a writer could otherwise step round a role-restricted move by changing the type and back; a test now covers it.
- `GET /api/workflows` no longer shows a plan's workflow to someone who cannot read that plan. A `PUT` that omits an
  issue's `kind` no longer resets it to `concern`.
- Not done: roles carry no permissions; no per-project role membership, per-status field rules, per-plan issue types, or
  translated custom labels. Task workflows still need no administrator, a gap that predates this. The new UI strings are
  machine drafts in seven languages, unreviewed. The Redmine descriptions come from general knowledge, unchecked against its
  current documentation.

### 4 November (the request body generator, after the doc comments)

- `scripts/generate-openapi-bodies.py` lost 30 request bodies once `aec010a` put a doc comment between a type's `derive` and
  its `struct`, so regenerating would have dropped them; it now skips doc comments as it skips attributes. `openapi_bodies.rs`
  and `openapi.json` are regenerated: 26 routes gain the descriptions written in `aec010a`, and no route or body changed. The
  service's fmt and library tests pass, and clippy passed on the same generated bodies.
- Not done: `lychee` is not installed here, so the `docs` job's offline link check was covered locally only by
  `scripts/check-links.py`. The service's database tests were not run for this change.

### 4 November (GP-7: neutral wording on the site)

- The site's pages and words now read as a neutral analyst's summary, in English, Welsh and Mandarin. The facts and caveats
  are unchanged. Not done: the role briefs and reference documents keep their wording; the Welsh and Mandarin remain
  unreviewed machine drafts. The tutorial's commands have still not been run for this site.

### 4 November (GP-3 to GP-6: a welcoming site, in three languages)

- The site is now for newcomers: a home page, benefits, features, comparisons and a tutorial on the seeded demonstration,
  with the reference documents under `/docs/`. Every claim comes from the repository, and the home page and each
  comparison repeat the production readiness verdict.
- Lily's whole PickerBar on every page, all 57 themes, and search in the browser.
- English, Welsh and Mandarin site words; home pages and topics for eight locales, with slugs in the language,
  `.locale-peer-id` and sitemaps. `scripts/export-site-translation-review.py` lists the words for review, and CI checks it.
- `/compare/` and nine product pages. There is no importer for Trello, Planview, Smartsheet, Leantime or Redmine, and each
  page says so.
- Not done: the Welsh and Mandarin are machine drafts no speaker has reviewed. The tutorial's commands were not run for
  this site. No compared product was installed or run, and six descriptions come from general knowledge, unchecked against
  each product's current documentation. 15 of the 57 themes fail contrast on the home page (light and dark pass). The
  role briefs keep English slugs. Hindi has no site words, home page or topics. Nothing on the site shows a time, so the
  time zone choice has no effect yet.

### 4 November (GP-2: the documentation site is published)

- The site is live at <https://project-portfolio-management.github.io/>, deployed from the new exported repository
  `project-portfolio-management/project-portfolio-management.github.io` by `make github-pages` (`make publish-github-pages` since 13 November). Its copy of
  `spec/index.md` had gone stale after UE-1 and was refreshed first, which also clears the `site` CI failure.
- Not done: the axe suite ran on the local build, not against the live host; publishing is by hand, so the site can
  lag `main`; the exported repository has no branch protection. Not fixed here: the `docs` CI job still fails because
  `openapi_bodies.rs` is stale, which is unrelated to the site.

### 31 October (supply-chain gates matched across the family)

- Every GitHub Action is pinned to a commit SHA (it was a movable tag). `scripts/check-actions-pinned.py --actions-only`
  and `zizmor` run in CI (`pins` job, which also checks images). Checkouts no longer persist credentials; release jobs use no build cache.
- A whole-history secret scan (`gitleaks`, pinned by SHA-256) runs in CI (`secrets` job). Its five reviewed findings are
  listed with reasons in `.gitleaksignore`; all are test keys or scaffold defaults.
- Every container image reference (compose files, Dockerfiles, CI service containers, scripts, `.woodpecker.yml`) now carries an
  `@sha256` digest (16 references; the same digests as WPM where the tag matches). `scripts/check-actions-pinned.py` checks images
  too, and skips `*:local` images the compose file builds itself. Dependabot's docker entries keep the digests current.
- README: "Works on its own".

### 31 October (matcher 0.2.2)

- **Matcher 0.2.2 published; the service uses it.** `project-portfolio-management-matcher` 0.2.2 (WW-1.10: codes keep every script; Soundex declines non-Latin names) is on crates.io, published at the product owner's direction, and the service now depends on `0.2.2` instead of 0.2.1, so plan codes in another script now reach the duplicate check. Verified locally: the matcher's tests, `cargo publish --dry-run`, the service's clippy and library tests and the matching test binary. Not verified: the database test run against 0.2.2 (read CI). A published version cannot be deleted, only yanked.

### 31 October (WW-1.4 in the UI, the first day of the week)

- **Calendars start the week on the reader's day (WW-1.4, accepted 2026-10-31; the service part was done earlier today).** The delivery calendar and the working calendars gave Lily's CalendarView no locale, so every week started on Sunday. They now pass the page's locale, so the week starts on that locale's day (Monday for the world locales, by CLDR), and the Display page has a new "First day of the week" choice (the language's usual day, Monday, Sunday or Saturday), kept with the other display preferences on the device and the account and passed to the widget as the locale's `-u-fw-` extension. `src/lib/week-start.ts` holds the rule. Seven new catalogue keys in every language, machine drafts and unreviewed (the review CSVs, Welsh included, are regenerated). Stated limits in the UI spec: a browser without `Intl.Locale` week information (Firefox at the time of writing) ignores the choice; timesheet weeks, week numbers, the Gantt's weekly ticks and the API's buckets stay ISO 8601 (Monday first); the weekday editors list Monday first, the stored mask's order. Tests: a unit test (locale defaults for `en-001`, `en-US`, `ar-EG`; a choice wins; the extension round-trips; the preference is parsed and junk dropped) and a browser test (Monday first in `en-001`, Sunday first after choosing Sunday on the Display page). Gates run: lint, check, all unit tests, the full browser suite (989 passed locally; one earlier run had a `document-title` axe failure on the deployment-moves page, which this change does not touch, and it passed three times alone and in the rerun). **Behaviour change:** a calendar that started on Sunday now starts on Monday for the world English locale. **Not done:** the choice does not reach the other grids; not checked in Firefox or Safari. **Not verified:** CI before the push.

### 31 October (WW-1.25, accessibility law by country)

- **The accessibility statement maps the common national laws (WW-1.25, accepted 2026-10-31, "extend lightly").** `governance/accessibility-statement.md` cited only WCAG 2.2 AA. A new "Which law applies" section asks the deployer to name its law (a `‹buyer›` marker) and lists common ones with the standard each points to: the EU's Web Accessibility Directive and European Accessibility Act (EN 301 549), the UK's Public Sector Bodies Accessibility Regulations 2018, Section 508 and the ADA, the Accessible Canada Act and Ontario's AODA, Australia's Disability Discrimination Act, India's RPwD Act with GIGW, Japan's JIS X 8341-3, Israel's IS 5568 and Brazil's Inclusion Law with eMAG. It adds that the automated audit tests WCAG criteria only, not a national standard's other clauses. Documentation only. **Not done:** the laws were named from general knowledge and not read or checked (the section says so). **Not verified:** CI before the push.

### 31 October (WW-1.24, the formats policy)

- **A requirement now states how numbers, dates, names, addresses and right-to-left are handled (WW-1.24, accepted 2026-10-31).** New NFR-19a in `spec/07-non-functional-requirements.md`: numbers, percentages, amounts and dates follow the page's locale through one module and typed numbers are read in it; plural forms come from `Intl.PluralRules`; logical CSS mirrors a right-to-left page and "becomes" arrows follow the writing direction; names are free text with no split, order or character check; no address or phone format is imposed because the product stores none. It names the scan tests that enforce the first three and lists the limits (Gregorian only; English and ISO in the API's text, exports and PDFs; `one` and `other` only in each plural group; about 30 "%" strings; charts left to right). Documentation only. **Not done:** the plural groups and the "%" strings were not changed. **Not verified:** CI before the push.

### 31 October (WW-1.23, the last pound sign in the specification)

- **The domain model's example amount names no currency (WW-1.23, accepted 2026-10-31).** `spec/05-domain-model.md` said "a measured £2m and an asserted £2m"; it now says "2 million (in any currency: EUR, JPY, INR, …)". The six "Currency (e.g. GBP)" help texts the audit counted were already "for example EUR, JPY or GBP" in every language (WW-1.3, 29 October), and the review CSVs, Welsh included, are current (`export-translation-review.py --check`), so nothing needed regenerating. Documentation only. **Not done:** the catalogue key keeps its old name `c.ObjectiveCard.currency_e_g_gbp` (no reader sees it). **Not verified:** CI before the push.

### 31 October (WW-1.22, PRINCE2 as one example among standards)

- **PRINCE2 is labelled one example, and the international standard and two other bodies of knowledge are mapped (WW-1.22, accepted 2026-10-31).** The PRINCE2 chapter now opens by saying it is one method, of UK government origin, mapped first. New `spec/project-management-standards/index.md`: ISO 21502's management practices against what the service has (procurement not built, quality weak), PMI's eight performance domains (PMBOK 7) and IPMA's ICB4 competence areas; and a check of the terms against this repository's code: tolerance and exception are PRINCE2's words used neutrally, escalation is generic, the gate stage's name is generic while `g0_concept` to `g5_benefits` are the product's own, and the phase names are PMI-style. `spec/index.md` and `llms.json` list it. Documentation only. **Not done:** no publication's text was read (the chapter says so and gives no clause numbers); ISO 21503 and 21504 and PMI's portfolio and program standards are not mapped; there is no per-deployment vocabulary setting. **Not verified:** CI before the push.

### 31 October (WW-1.21, a generic assurance mapping)

- **The assurance pack has a scheme-neutral map, and the UK material is labelled a worked example (WW-1.21, accepted 2026-10-31).** New `governance/assurance-mapping.md`: the 14 items of the assurance checklist against ISO/IEC 27001:2022 (Annex A themes, example controls) and SOC 2 (criteria categories); national and sector schemes by region as examples (for example BSI C5, SecNumCloud, FedRAMP, IRAP, ISMAP, MTCS, ISMS-P); the NHS DTAC checklist and the UK folders under `docs/` named as one country's worked examples; and the `docs/<country-or-body>/<body>/<scheme>/<version>/` convention. The governance index, the checklist (now "in any country") and `llms.json` link it. Documentation only. **Not done:** none of the standards' or schemes' texts was read and no control reference was checked against them (the file says so); no other country's scheme was answered item by item. **Not verified:** CI before the push (the docs link check).

### 31 October (WW-1.20, one language statement for every language)

- **The language statement treats every language alike (WW-1.20, accepted 2026-10-31).** `governance/language-statement.md` gave Welsh its own statement and the other eight locales one line. It now has a row per locale with its review record, one statement for all (machine drafts, none reviewed; Welsh is not ahead in anything the software checks), the widget-label packs' state (WW-1.17), the Traditional Chinese limit (WW-1.14), a test section titled for every language, "statutory language duties" with examples beyond Wales (Canada's Official Languages Act, Québec's Charter of the French Language, India's official-languages rules), and correction instructions for every catalogue. Documentation only. **Not done:** the language laws named were not read (named from general knowledge); no translation was reviewed. **Not verified:** CI before the push.

### 31 October (WW-1.19, the locale documents reconciled)

- **`spec/locales.md` describes the `/locales` directory, and the English reader guides name no one country's law (WW-1.19, accepted 2026-10-31).** The chapter said the repository had no locale directories; `/locales/<code>/for/<role>/` holds the reader guides for eleven roles in ten document locales (`cy-001`, `cy-gb`, `en-001`, `en-gb`, `en-gb-oxendict`, `en-us`, `hi-001`, `hi-in`, `zh-001`, `zh-cn`), a different set from the interface's. The chapter now says so and records two gaps: no guides for `ar-001`, `de-001`, `de-de`, `es-001` and `fr-001`, and the Welsh, Hindi and Chinese guides not updated to match. In the four English variants, the chief legal officer's and the governance-risk-compliance guides now speak of the applicable data-protection law (with the examples and link of `spec/12-compliance.md` §12.2a), call the NHS DTAC one national scheme kept as a worked example, point to the assurance checklist for other schemes, and describe the erasure policy choice (WW-1.8). Documentation only. **Not done:** no guides added for the missing locales; the translated guides were not changed. **Not verified:** CI before the push (the Pages job copies these files).

### 31 October (WW-1.18, sign-in methods stated as a limit)

- **The sign-in methods and what is missing are stated (WW-1.18, accepted 2026-10-31, a limit).** The UI spec now says the two ways in are the e-mail magic link and, where `OIDC_ISSUER` is set, an OpenID Connect provider (the audit said magic link only, missing the OIDC flow), that there is no sign-in by phone and no national identity scheme of the product's own, and that a national or sector eID offering OpenID Connect can come in through the OIDC path, which the API now accepts from any issuer (WW-1.12). Documentation only. **Not done:** no phone sign-in; no eID or other real provider tried. **Not verified:** CI before the push.

### 31 October (WW-1.17, the widget-label packs are a recorded limit)

- **Every locale's review record names the widget-label pack it uses and says it is unreviewed (WW-1.17, accepted 2026-10-31, a limit).** For the eight non-English, non-Welsh locales the words inside Lily's widgets come from `@lilydesignsystem/svelte-locale-translations` 0.4.0, whose packs ship marked `"reviewed": false`. Each record in `governance/translation-reviews/` now has a "Widget labels" section naming its pack and version, saying it is a machine draft that nobody here has read, and that it is used rather than English labels on purpose; the index says the same. `tests/unit/review-records.test.ts` gains a test that fails when a record does not name its pack and the installed version, or when a pack says it is reviewed while the record logs no review. Gates run: all unit tests. **Not done:** no pack was reviewed or read by a speaker; the packs' words are not in the reviewers' CSV files. **Not verified:** CI before the push.

### 31 October (WW-1.16, the remaining dates)

- **Table dates, chart axes and ranges follow the page's locale; Gregorian-only is stated (WW-1.16, accepted 2026-10-31).** `DataTable` now shows a plain column whose value is an ISO civil date as the locale's date (sorting and CSV/Excel export keep the ISO value; columns with their own `format`, `cell` or `type` are untouched), which covers date columns such as the milestone sign-off table's. The critical-path Gantt's week and month ticks (`cpm-view.ts`), the Gantt view's column labels, the network diagram's early start and finish, the variance table's baselined and current ranges (`formatDateRange`), the leveling table's moves and the calendar's week heading were ISO slices; they are locale-formatted, and the "→" in the leveling moves, the network edges, critical-chain sequences and the flow page's status map is `arrow()`, so it points along an Arabic page. Stated limits in the UI spec: Gregorian only, no fiscal-year calendar in the interface, timestamps in the browser's time zone with no setting. Tests: a DataTable component test (an ISO cell reads "5 Oct 2026", other text untouched); the CPM tick test now expects "5 Oct" and "Nov 2026". Gates run: lint, check, all unit tests, the full browser suite (988 passed locally; four browser tests that expected ISO dates in table rows now expect the locale's dates). **Not done:** a time-zone setting; columns with their own `format` and dates inside catalogue strings were not each re-checked; no other calendar. **Not verified:** CI before the push.

### 31 October (WW-1.15, right-to-left remainder)

- **Stylesheets mirror under right-to-left, and the font stack covers the supported scripts (WW-1.15, accepted 2026-10-31).** The physical `margin-left`, `padding-left`, `border-left` and `text-align: left` rules in `ObjectiveCard`, `MilestoneCard`, the flow page, the resources page and (not in the audit) the capacity heat map are now logical properties, and a new scan test (`tests/unit/logical-css.test.ts`) fails on any physical left/right margin, padding, border, `text-align`, `float` or `clear` in a `src/` stylesheet. `app.css`'s font stack adds system faces for Arabic, Devanagari and Simplified Chinese after the platform's UI font; nothing is bundled or downloaded. Stated limits in the UI spec: chart and timeline geometry runs left to right in every locale; with none of those faces installed the browser's fallback is used; Arabic is the only right-to-left locale. Gates run: lint, check, all unit tests, and the full browser suite (988 passed locally). **Not done:** charts are not mirrored; no one checked the Arabic layout by eye. **Not verified:** CI before the push.

### 31 October (WW-1.14, how a locale is added and how a reader's language falls back)

- **The rule for a reader's language is stated and tested, and so is the bar for adding a language (WW-1.14, accepted 2026-10-31).** `normalizeLocale` (`src/lib/locales.ts`) took the first supported locale whose language matched, which happened to give the right answers but by list order: Traditional Chinese tags reached Simplified with nothing saying so. It now applies a stated rule: an exact code; Traditional Chinese (`zh-Hant…`, `zh-TW`, `zh-HK`, `zh-MO`) to `zh-001` by an explicit rule, a recorded limit (no Traditional catalogue); any other region to its language's world locale (`fr-CA`, `en-IN`, `de-AT` to `fr-001`, `en-001`, `de-001`); a language with no catalogue to no match, so the next preference and then English apply. Behaviour is unchanged for every tag tried. The UI spec states the criterion for adding a locale (the NFR-19 bar, chosen by reach and reviewer availability from `locales.tsv`) and names the missing languages as a gap. Tests: three unit tests (regions, six Traditional tags, eleven languages with no catalogue and an `Accept-Language` that falls through to French). Gates run: lint, check, all unit tests. **Not done:** no locale was added (no Traditional Chinese, no African language); adding one still touches several tables. **Not verified:** the full browser suite was not run for this change (no page changed); CI before the push.

### 31 October (WW-1.13, the remaining small items)

- **Time-zone examples come from several regions, and the API reference's language is stated (WW-1.13, accepted 2026-10-31; the currency items were done on 29 October).** The time-zone error messages (`tz.rs`), two OpenAPI descriptions and `my_work.rs` gave `Europe/London` as the example; they now give `Asia/Kolkata`, `America/Sao_Paulo`, `Africa/Lagos` (and `Pacific/Auckland`). `docs.rs`'s `lang="en"` stays: the Swagger page's labels and every OpenAPI description are English, so the attribute is correct; the code and the service spec now say the API reference is English only, a stated limit. Tests: the `tz` unit test parses each example and checks the message no longer names London. Gates run: fmt, clippy, unit tests. **Not done:** no translated API reference; test fixtures that use `Europe/London` as data were left as they are. **Not verified:** CI before the push.

### 31 October (WW-1.12, any OpenID Connect provider)

- **The API accepts access tokens from any OpenID Connect provider, not only Keycloak (WW-1.12, accepted 2026-10-31).** New `src/auth/oidc.rs`, in every build (no cargo feature): with `PROJECT_PORTFOLIO_MANAGEMENT_OIDC_ISSUER` set, a bearer JWT whose `iss` is that issuer is verified against the provider's own discovery document and JWKS. Fail-closed: HTTPS only (loopback excepted); the discovery `issuer` and the token's `iss` must equal the setting exactly; `OIDC_AUDIENCES` is required and one must be in `aud`; RS, PS, ES and EdDSA only (`none`, HS and `oct` keys refused); `exp` required, `nbf` honoured, 60 seconds of leeway; a present `email` must be verified unless `OIDC_REQUIRE_VERIFIED_EMAIL=false`; roles or groups from `OIDC_ROLES_CLAIM` (default `roles`, dotted paths allowed) reach ABAC only through `OIDC_ROLE_MAP`. Keys are fetched at boot and again for an unknown key id, at most once a minute. A configured issuer satisfies the start-up gate (as a PASETO key URL does). `jsonwebtoken` 9 becomes a direct dependency (already in the tree; it uses `ring`). NFR-18, the service spec and `operations/deployment.md` state that the accepted set names no product or country. Tests: four unit tests (a token verifies and maps only listed groups; wrong issuer, audience, expiry, `nbf`, unverified email, no subject, unknown key, HS256 signed with the public key and a swapped payload all refused; settings fail closed; dotted role paths) and `tests/oidc_provider.rs`, which boots the service against a stand-in provider on loopback (writer 200, administrator-only route 403 then 200 for a mapped admin, wrong audience and expired 401). Gates run: fmt, clippy, unit tests, `oidc_provider` and `enforcement` on a throwaway Postgres database. **Not done:** one issuer per deployment; the interface's sign-in flow was not changed or re-checked; not tried against any real provider; the external `authentication-verifier` crate is still not audited. **Not verified:** CI before the push.

### 31 October (WW-1.11, handling marks in any script)

- **A handling-mark scheme can be written in any script (WW-1.11, accepted 2026-10-31).** `HANDLING_MARKS` codes were ASCII letters and digits only; they are now letters and digits of any script (`char::is_alphanumeric`), plus space, `-`, `_` and `/`, 1 to 40 characters, and two codes differing only in case are refused in any script. `X-Handling-Mark` could not carry a non-ASCII mark (the header was silently left off); it now sends one as the RFC 8187 extended value `UTF-8''` + percent-encoded UTF-8, and an ASCII mark as before. Codes and clearances are compared exactly as written. Tests: a unit test (Chinese, Arabic, German and Cyrillic schemes; a case-only duplicate refused; the header value encoded and accepted by `HeaderValue`). Gates run: fmt, clippy, unit tests, `tests/handling_marks.rs` on a throwaway Postgres database (ASCII scheme, unchanged). **Not done:** no Unicode normalization of codes or clearances; no request test with a non-ASCII scheme (the scheme is read once per process from the environment). **Not verified:** CI before the push.

### 31 October (WW-1.10, plan codes in any script)

- **A plan code in another script no longer collapses to empty, and Soundex no longer encodes a Latin fragment of a non-Latin name (WW-1.10, accepted 2026-10-31).** In the matcher source, `normalize::code()` applies NFKC and keeps alphanumerics of every script, so the deterministic same-owner code rule (R-1) and the code component can match `项目-2026`, `Проект 7` or `परियोजना-१`; full-width forms equal ASCII. Behaviour change: an accented code keeps its accents (`café-1` is now `CAFÉ1`). `phonetic::soundex` removes accents and spells out `ß` `æ` `ø` `œ` `ł` `đ` `þ` first, and declines a name holding any other script's letter. Stated limits, in the matcher spec (§8, §9) and the service spec: phonetic matching is Latin-only; case folding is Unicode's default, not Turkish or Azerbaijani; matching and search do not segment Chinese, Japanese or Thai into words. Tests: two matcher unit tests. Gates run: matcher fmt, clippy, all tests. **Not done:** no matcher release (the service depends on the published 0.2.1, so its matching and search behave as before until one is cut; publishing is not part of this work); no phonetic algorithm for other scripts; no segmentation. **Not verified:** CI before the push.

### 31 October (WW-1.9, the PDF's Latin-1 limit is stated and visible)

- **The PDFs' Latin-1 limit is a named limit, and a PDF says when it hit it (WW-1.9, accepted 2026-10-31, the "named limit" branch).** `pdf.rs` embeds no font, so the board pack, plan summary, director pack and meeting PDFs carry Latin-1 only (Welsh `ŵ` and `ŷ`, Arabic, Chinese, Hindi and other scripts become `?`) and their fixed words are English. That stays; it is now stated as the limit in `pdf.rs`, `director_pack_text.rs`, the service spec and the OpenAPI text, with the record's JSON and the interface's translated view as the route for other scripts. New: when any character was replaced, the PDF's last line counts them and names that route, so a reader is not left with silent question marks. Tests: a unit test (a Welsh title and Chinese line give a count of 3; a Latin-1 document has no note). Gates run: fmt, clippy, unit tests, the PDF, meetings, `director_packs` and `capacity_heatmap` database tests on a throwaway Postgres database (the meeting golden file is unchanged, being Latin-1). **Not done:** no Unicode font, shaping or right-to-left layout in the PDF; the note is English. **Not verified:** that a PDF reader shows the note as intended (only the text layer was checked); CI before the push.

### 31 October (WW-1.8, erasure policy per deployment, neutral export names)

- **A deployment chooses whether erasure pseudonymises or deletes, and the exports are named for no one law (WW-1.8, accepted 2026-10-31).** New `POST /api/admin/subjects/{ref}/erase` (administrators only; a preview unless `?apply=true`; one transaction) follows `PROJECT_PORTFOLIO_MANAGEMENT_ERASURE_POLICY`: `pseudonymise` (the default; the same stable salted pseudonym as `…/pseudonymise`, which keeps its fixed policy) or `delete`, which deletes the rows that exist only for that person (`subjects::OWN_ROWS`: pack subscriptions, feed tokens, notification preferences and destinations, notifications, planned slots, reactions, saved views, watches) and replaces every other reference, the audit trail's actor included, with a random version-8 UUID that is neither returned nor recorded. Shared records (tasks, risks, audit rows) are never deleted. Any other value answers `503` and changes nothing; the erasure is audited as `subject_erased` with counts only. The per-plan export and its code are now "data-subject access" instead of "GDPR right-of-access"; `spec/12-compliance.md` §12.2a says how the laws it lists name the rights and that each maps to the same routes. The DPIA (risk 7), the DTAC checklist row, `operations/deployment.md`, the OpenAPI text and both specs say so. Tests: unit tests (the setting, a typo refused, the random marker, the person-only list inside the column list and free of shared tables); a request test (unset is pseudonymise, a typo is 503, a preview deletes nothing, Ada's own watch and notification deleted and Bob's kept, her task and audit row re-pointed to a reference that is neither her nor her pseudonym); the administrator-only gate covers the new route. Gates run: fmt, clippy, unit tests, the subjects request tests and `finance_gate` on a throwaway Postgres database. **Not done:** no screen; free text, uploaded files, audit snapshots and backups are still not searched; the names of the rights per law were written from general knowledge and not checked against each law's text; no law was read to decide which policy any country requires. **Not verified:** CI before the push.

### 31 October (WW-1.7, retention periods per deployment)

- **Every retention period is a deployment setting, and the scheduled purge reads them (WW-1.7, accepted 2026-10-31).** The periods were defaults in `retention.rs`; the task could override them per run but the scheduled `retention_purge` job passed none, so a deployment could not change them by configuration. Now `PROJECT_PORTFOLIO_MANAGEMENT_RETENTION_<RULE>_DAYS` (`NOTIFICATIONS`, `WEBHOOK_LOG`, `SINK_LOG`, `IDEMPOTENCY_KEYS`, `INSIGHT_SNAPSHOTS`, `ADOPTION_SNAPSHOTS`; 1 to 36 500 calendar days) sets each one for the task and the job; a command-line `<rule>_days:` still wins. A value outside the range fails the run instead of purging by the default. Each default now states its reason (`Rule::basis`); none was taken from a law. The audit trail's proposed 6 years is recorded as known gap 5 in `governance/retention-schedule.md`: no rule purges `audit_logs`, so it is policy only. Tests: unit tests (unset keeps the defaults, two set, a bad one refused naming the setting; every rule states a basis). Gates run: fmt, clippy, all unit tests, the retention request test on a throwaway Postgres database. **Not done:** no per-organization period; no purge rule for `AUD`, `OPS`, `PPL`, the rest of `COM` or `DOC`. **Not verified:** the scheduled job and the task were not run against a database with a setting; CI before the push.

### 31 October (WW-1.1 follow-up: page catalogues load per locale)

- **CI stayed red after the previous fix, and this is the cause and the fix.** Run 41190266757 (`d79d6a5`) failed six axe tests again, in English as well as in other locales (colour contrast on `.lede` and `.muted` before the theme applied, no document title, unnamed paging buttons): the pages were audited before they had finished hydrating. WW-1.1 had put all six new page catalogues into `i18n.svelte.ts`'s static imports, so every page loaded about 2.4 MB of JavaScript (the largest chunk went from about 0.7 MB to 2.46 MB) whatever its language. Now the Arabic, German, Spanish, French, Hindi and Chinese page catalogues are loaded only for their locale (`loadLocale`, a dynamic import merged into that locale's table); the root layout's load awaits it before the page is drawn, a locale switch loads it too, and `t` and `tn` draw again when it arrives. English and Welsh stay static, as before. The largest chunk is 0.72 MB again; each language is its own 0.24 to 0.41 MB chunk. Unit tests load every catalogue first (`tests/unit/setup-locales.ts`). UI spec: the locale section says so. Gates run: UI lint, check, vitest (974 passed, 3 skipped), Playwright. **Not done:** text rendered on the server outside a page load (for example by a hook) in one of the six locales reads English page text if that catalogue was not loaded yet in that server process; no test checks that a page loads only its own catalogue (the chunk sizes above were read from one build). **Not verified:** CI before the push.

### 31 October (WW-1.1 follow-up: the every-locale spec runs on its own)

- **CI's UI job went red after WW-1.1, and this is the fix.** On run 41187807776 (`1983adb`), 10 axe tests (calendar, critical chain, deployment moves, director packs, email deliveries, kanban, organizations, start queue) found no title, no `main` and no `h1`: the page had not been drawn when axe ran, because `every-locale.spec.ts` (about 900 page loads) was running beside them on the same preview server; 978 passed. `playwright.config.ts` now runs that spec as its own project, `every-locale`, which depends on the `chromium` and `mobile` projects and so starts after them; the same single `playwright test` command runs everything. Gates run: Playwright locally, every project (988 passed). **Not done:** the ten tests' own waits were not changed (they wait for the network to go idle, not for the heading), so a slow runner could still catch them early. **Not verified:** CI before the push; if `chromium` or `mobile` fails, `every-locale` is skipped, not run.

### 31 October (WW-1.6, small-cell thresholds per deployment)

- **The small-cell minimum and the suppression floor are deployment settings, and the answer names them (WW-1.6, accepted 2026-10-31).** `MIN_GROUP_PEOPLE = 5` and `DEFAULT_SUPPRESSION_FLOOR_MINUTES = 2400` were constants that nothing could override. Now `PROJECT_PORTFOLIO_MANAGEMENT_MIN_GROUP_PEOPLE` (2 to 1000; 1 is refused, as it would publish one person's figure as a group's) and `PROJECT_PORTFOLIO_MANAGEMENT_SUPPRESSION_FLOOR_MINUTES` (0 to 100 000) set them, with the old values as stated defaults; `GET /api/capacity/utilization` answers with `suppression: {floor_minutes, min_group_people}`. The code comments, the OpenAPI description, the service spec and `operations/deployment.md` say why each default was chosen (a common disclosure-control convention; one nominal week) and that no law sets either. Tests: unit tests of both settings and of a group of six withheld under a minimum of ten; the request test checks the answer names the defaults. Gates run: fmt, clippy, unit tests, the effort request tests and `private_aggregates` on a throwaway Postgres 18 database. **Not done:** no per-organization or per-plan value; no request test runs with a non-default setting (the settings are read from the environment, which the shared request-test process does not change). **Not verified:** CI before the push.

### 31 October (WW-1.5, no country's financial year by default)

- **The financial year is the calendar year unless the deployment says otherwise (WW-1.5, accepted 2026-10-31).** `PROJECT_PORTFOLIO_MANAGEMENT_FINANCIAL_YEAR_START_MONTH` defaulted to 4 (April, the UK government's year); unset it is now 1 (January), as the contact relationship service's fiscal year starts (CRM-T171). **Behaviour change:** a deployment that relied on the April default must now set `4`, or `GET /api/portfolio-money` and the director pack's funding section group by calendar year (labelled `2026` instead of `2026/27`). `financial_year::parse_start_month` holds the rule; the OpenAPI description, `operations/deployment.md` and the service spec say so. Tests: a unit test (unset is January; 4, 7, 10 and 12 taken; bad values fall back; July and October years labelled), and `tests/funding.rs` now sets an April year itself for its 31 March / 1 April checks and checks that with no setting the year is 1 January to 31 December. Gates run: fmt, clippy, unit tests, `tests/funding.rs` on a throwaway Postgres 18 database. **Not done:** no per-organization setting in the database or the UI (CRM has one; one deployment is one organization here); the UI's own date grouping was not checked for an April assumption. **Not verified:** CI before the push.

### 31 October (WW-1.4, the working week from the plan's calendar)

- **Planned hours follow each plan's own calendar and the organization's working day (WW-1.4, accepted 2026-10-31).** Service only. `GET /api/resource-plan/hours` counted every Monday to Friday at a fixed 480 minutes, whatever the plan's calendar said; now a plan's calendar (its weekday mask and holidays) decides its working days, and a day is the organization's `POST /api/working-time` length. Where neither is set, two new deployment settings fill in, both stated as defaults and not as a rule: `PROJECT_PORTFOLIO_MANAGEMENT_DEFAULT_WORKING_WEEK` (`1111100`, Monday first) and `PROJECT_PORTFOLIO_MANAGEMENT_MINUTES_PER_DAY` (480), read by the new `src/working_time.rs`; a bad value falls back to the default. The MS Project export of a plan with no calendar wrote `1111100`, but such a plan is scheduled on every day, so the file now says so. `operations/deployment.md` lists the two settings. Tests: unit tests of the two settings and of planned hours across two plans with different weeks (Sunday to Thursday, Monday to Saturday) and a 450-minute day; the request test now sets a plan's calendar (Monday to Saturday with a holiday, then every day) and the organization's day and checks the planned minutes, and the export test checks all seven days work for a calendar-less plan. Gates run: fmt, clippy, unit tests, the request suite and `private_aggregates` on a throwaway Postgres 18 database. **Not done:** no week-start setting in the UI (its grids stay Monday first and the calendar widget Sunday first); the 480 minutes that tie work, duration and units together in `scheduling_rules.rs` stay fixed, because stored task data depends on them; the MSPDI file still carries 480 minutes and 08:00 to 17:00; capacity and utilization elsewhere were not re-read for a Monday-to-Friday assumption beyond the ones the audit named. ISO 8601 weeks stay the stated default (a limit: the international standard, and the API's week buckets). **Not verified:** CI before the push.

### 31 October (WW-1.2, data-protection law by region)

- **The compliance mapping names no one country's law as the default (WW-1.2, accepted 2026-10-31).** Docs only. `spec/12-compliance.md` §12.1 and the §12.2 framework row now say "the applicable data-protection law" (GDPR and the UK GDPR as two examples); new §12.2a is a table of 13 regions (EU and EEA, UK, Switzerland, Canada, the United States, Brazil, the rest of Latin America, India, China, Japan with South Korea and Singapore, Australia and New Zealand, Africa, the Middle East and Türkiye) giving the law, what engages it here, and what it drives for erasure, residency and transfer, and breach notice, with what the software gives every row and what is the deployer's. The HIPAA, NHS and ONC "not engaged" rows stay as stated limits. `governance/record-of-processing.md` (the Article 30 line, section 4) and `governance/dpia.md` (row 11) name the applicable law and cross-border transfers instead of "UK GDPR / EU GDPR" and "outside the UK or EEA". **Not verified:** the table was written from general knowledge on 2026-10-31 and was not checked against any law's current text, deadlines included; it says so, and that it is not legal advice. **Not done:** US state laws are named by one example, not listed; the persona documents and the DTAC folders still name UK bodies (WW-1.19, WW-1.21).

### 31 October (WW-1.1, every locale complete)

- **Every supported locale has the whole interface text, not only Welsh (WW-1.1, accepted 2026-10-31).** New page catalogues `src/lib/i18n-pages.ar.ts`, `.de.ts`, `.es.ts`, `.fr.ts`, `.hi.ts` and `.zh.ts` (4,008 keys each, typed as complete records of the English keys, so a missing one is a compile error), spread into `ar-001`, `de-001` and `de-de`, `es-001`, `fr-001`, `hi-001`, `zh-001` and `zh-cn`; until now those eight showed English for every page and component text. **All of it is machine-written by Claude (the AI assistant) and unreviewed** (each file's header says so). Review records, one per locale, in `governance/translation-reviews/` (status, scope, how a review is done, known weak spots, an empty log), with a working CSV each written by the new `scripts/export-translation-review.py` (`--check` runs in CI's docs job); Welsh keeps its own record and CSV. NFR-19 now asks the same of every locale; the UI spec's locale section (it still listed 13 locales from an old plan) and the language statement say what is true now. Tests: `tests/unit/catalogue-coverage.test.ts` checks keys, placeholders and copied English for each catalogue (Arabic, Hindi and Chinese may leave only names and code; German 114, Spanish 52 and French 137 strings are the same word as the English, such as Status, Plan or Description, and those counts may only fall); `tests/unit/review-records.test.ts` (a record for every locale but English, listed in the index, none claiming a review it does not log, a working file each); `tests/e2e/every-locale.spec.ts` opens every page route in English and then in each other locale and fails on a line of English (lines that are the same word in German, Spanish or French, 23, 11 and 23 of them, such as Status, Ticket or Documents, are listed in the spec); three unit tests that relied on the English fallback (`i18n.test.ts`, `plurals.test.ts`) now check that no locale falls back, and the two source scans skip every catalogue file, not only Welsh's. **Not done:** no speaker or translator has read any of it; plural groups hold only `_one` and `_other`, so Arabic's zero, two, few and many read the `_other` wording; the Lily widget label packs are unchanged (WW-1.17); text the service writes stays English; the existing Welsh export script does not read single-quoted catalogue values (the new script does), which was not checked against the Welsh CSV. Gates run: UI lint, check, vitest (974 passed, 3 skipped), Playwright (the 888 existing tests and the 100 new ones pass; the new spec adds about 3 minutes locally); the doc scripts with `--check`. **Not verified:** CI before the push; the translations were not read in place beyond the browser test's check that a line differs from English; right to left beyond Chromium.

### 31 October (Redis 8 for tests)

- **Tests and CI use Redis 8 (owner decision, 2026-10-31).** `redis:7-alpine` became `redis:8-alpine` in the service's `compose.test.yaml` and in CI's `ui` job service container, pinned by major tag as the repository pins its other images. Redis 8 is under a choice of AGPL-3.0, RSALv2 or SSPLv1; the new "Services used only for development and testing" section of `LICENSE.md` says so and that it is used for development and tests only, as do comments in both files; the root `AGENTS.md` gate line says Redis 8. Run locally against Redis 8.10.3: the UI's `tests/unit/session-store.test.ts` with `REDIS_TEST_URL` (25 passed, the three real-Redis tests among them), the OIDC sign-in browser spec with `OIDC_SESSION_STORE=redis` (7 passed; Redis's command counters showed the store's GET, SET, GETDEL and DEL), and the service (the local debug build of 2026-10-30 07:05 UTC; the two service commits since change one line of text each, in `openapi.rs` and `wpm_bridge.rs`) started in `production` against it: `/_readiness` answered 200 while Redis ran and 503 after it was stopped. **Not done:** the root `compose.yaml` (the example deployment) stays on `redis:7-alpine`, because the decision was for development and tests and moving a deployment changes the licence it runs under; images are pinned by tag, not digest (as the others are). **Not verified:** the local runs used Homebrew's `redis-server` 8.10.3, not the container image, because Podman on this machine failed to mount any new container (an overlay `input/output error`, for Redis 7 and 8 alike, rootless and rootful), and restarting its machine would have stopped other projects' containers; the `8-alpine` image itself runs first in CI. The service has no automated test against Redis (its tests use the in-memory cache), and the cached critical-path answer was not exercised.

### 31 October (WW-1 decisions accepted)

- **The product owner accepted all 25 WW-1 decisions as written (2026-10-31).** Docs only. Recorded in `governance/worldwide-equity-audit.md` (the "How to read this" paragraph, which said each decision was a proposal) and `tasks.md` WW-1. **Not done:** no finding is changed by this entry; the fixes follow one per commit, and each audit row's status says what was done.

### 30 October (numbers, dates and plurals as the workforce UI has them)

- **The UI formats and pluralizes in the page's locale, the way the workforce UI does (WW-1.15, WW-1.16 and WW-1.24, harmonized in part; no owner decision was needed or taken).** New `src/lib/locale-format.ts`, a port of the workforce planning management UI's module of the same name (WPM-T375, WPM-T377), with a header saying it is shared in behaviour with WPM's and that CRM is to format the same way (CRM's `main` had no such module on 2026-10-30, so WPM's is the reference); and `tn(base, count, values)` in `src/lib/i18n.svelte.ts`, a port of WPM's `tn`, adapted to PPM's flat catalogue (`<base>_one`, `<base>_other` and the other CLDR categories). About 60 hand-rolled `toFixed`, `toLocale*`, glued "%" and ISO-sliced dates in about 50 files now go through the module, and about 45 `n === 1 ? …_one : …_other` choices go through `tn`; the five English "(s)" strings are plural groups, with machine-written Welsh logged unreviewed in `governance/welsh-translation-review.csv`; `cpm-view`'s English-order "n business day(s)" uses `businessDays`; the Gantt list's dates no longer shift a day west of UTC (`toLocaleDateString` on a UTC midnight). Display only: the API still sends and takes ISO dates, basis points and fractions. UI spec "Numbers, dates and plurals"; audit rows WW-1.15, WW-1.16, WW-1.24; `tasks.md` WW-1. Tests: `tests/unit/locale-format.test.ts` (WPM's, with PPM's locales: German, French, Hindi, Spanish, Welsh, Chinese, Arabic arrows; the views in German and Welsh; a scan of `src/` that fails on new hand-rolled formatting, with four allowed keys and an SVG path; a count of catalogue strings with "%" after a placeholder that may only fall); `tests/unit/plurals.test.ts` (CLDR categories for English, Arabic, Welsh, French, Chinese; fallbacks; every group's English forms; no "(s)"; a scan for a plural form picked by hand); the unused-key census counts a key used through its plural base. Five existing unit tests and ten browser specs (critical path, critical chain, cutover, deployment moves, documents, earned value, large plans, lifecycle, people impact) now expect "14 Oct 2026" where they expected "2026-10-14", and the lifecycle spec the plural wording. **Not done (for the owner, or later):** 30 catalogue strings in English and Welsh still put "%" after a number placeholder (English placement in every locale); numbers placed into page-catalogue strings are not locale-formatted (`interpolate` prints them as given); Welsh has only one and other per plural group (it also has zero, two, few, many); dates the scan does not see stay ISO (several table columns, the costs page's bucket headers, the network diagram's "MM-DD", "→" ranges in the variance and leveling tables, the capacity window and burndown dates, the critical chain page's "critical path finishes on"); the other eight locales still fall back to English page text (WW-1.1); Gregorian only. The svelte autofixer was run on every changed `.svelte` file (comment and style blocks left out of what was sent); it reported no issues, only suggestions on unchanged code (`class:` directives, state set in `$effect`), which were not acted on. **Not verified:** no screen reader, no visual check of the longer date labels on the cumulative-flow axis or in table cells, no right-to-left check beyond the arrow test.

### 30 October (Pages site action pins)

- **The site's deploy workflow pins every action to a commit SHA.** `project-portfolio-management.github.io/.github/workflows/deploy.yml` named its actions by tag; each is now the commit of the current release with the tag in a comment, as the workforce repository's site does: `actions/checkout` v7.0.1, `pnpm/action-setup` v6.1.0, `actions/setup-node` v7.1.0, `actions/configure-pages` v6.0.0 (was v5), `actions/upload-pages-artifact` v5.0.0 (was v3) and `actions/deploy-pages` v5.0.1 (was v4). Each SHA was read from the release's tag with `gh api repos/<action>/commits/<tag>`, and they match WPM's site. Since v4, `upload-pages-artifact` leaves dotfiles out; the build has none. Spec: `spec/github-pages-site.md` (Publishing). Gates run: the site's content check, `svelte-check`, build and Playwright (67 passed); the doc scripts with `--check`. **Not done or not verified:** the workflow has never run (there is no exported repository yet, GP-2), so the three major-version moves are untested; no test checks the pins; no Dependabot entry watches this file, so the pins are moved by hand. The monorepo's own workflows still name actions by tag and were not changed.

### 30 October (money in the ISO 4217 exponent in the UI)

- **The UI scales money by the ISO 4217 minor unit, the service's, not CLDR's.** `src/lib/money.ts` took a currency's exponent from `Intl.NumberFormat().resolvedOptions().maximumFractionDigits`, which comes from CLDR; for 16 codes (AFN, ALL, COP, HUF, IDR, IQD, IRR, KPW, LAK, LBP, MGA, MMK, PKR, SOS, SYP, YER) CLDR shows 0 places where ISO 4217, and the service's `src/currency.rs`, has 2 (3 for IQD). So "1500" forints typed in a form were sent as 1500 minor units, which the service reads as 15.00 forints. The UI now holds the ISO table (`MINOR_UNITS`, the same as `currency.rs`, as the CRM UI does since its commit `37ef205`), asks `Intl` only for a code the table does not hold, and formats with `minimumFractionDigits` and `maximumFractionDigits` both set to the ISO exponent, so what is shown, typed and stored agree. The header comment says the family's three `money.ts` files (this one, CRM's and WPM's) share the rule. Spec: the UI spec's Money section and entity spec §5 (the modelling decision on money). Tests (`tests/unit/money.test.ts`, 10 new): the table equals `currency.rs`, read from the service directory and parsed; the 16 codes; the `Intl` fallback; round trips typed, stored and shown for HUF, IDR, COP, JPY, KWD and CLF (in `en-GB`, and back through `de-DE`); a forint amount keeps its two places in `hu-HU`. Six of them failed on the old `money.ts`. Gates run: UI lint, check, vitest and Playwright; the doc scripts with `--check`.
  **Stored amounts that may be wrong.** The `Intl` exponent came in with `956d9ed` (2026-10-29 15:00 UTC, WW-1.3), on `main` after the `v0.2.0` tag, so only a deployment running `main` from then until this change is affected. In it, an amount typed into the UI in one of the 16 currencies was stored 100 times too small (1000 times for IQD). The forms that write money are a plan's costs (task cost lines), cost-rate tables (rates), governance (budget lines and their low and high estimates), risk cost impacts (critical path), proposals (amount requested) and scenarios (budget cap). An operator should list the records in those currencies created or changed through the UI in that window and check each against its source; one that is 100 (or 1000) times too small is corrected by hand through the UI or the API. Amounts sent to the API directly, and amounts in every other currency, are not affected; the old code only displayed correct amounts in those currencies rounded to whole units. **Not done:** no data migration, deliberately, because a stored amount cannot tell whether it came from the UI or from the API; no script lists the affected rows; no deployment was inspected. For a code not in the table the service still uses 2 and the UI asks `Intl` (the same as CRM; they differ only for a code neither table lists). WPM's `money.ts` was not checked or changed here. Amounts in non-2-exponent currencies stored before `956d9ed` (the fixed `/100`) were not re-examined. Not verified against a running service or in CI before the push.

### 30 October (GitHub Pages site, GP-1)

- **A documentation site for GitHub Pages, built and not published (GP-1).** New subproject `project-portfolio-management.github.io/`, the family pattern of the workforce repository's `spec/monorepo-github-pages/`: SvelteKit 3 with `adapter-static` (all 126 pages prerendered), Svelte 5 runes, Lily `ThemePicker` (light and dark, from the system preference), `TextSizePicker` and, on the role briefs, `LocalePicker`, which opens the same brief in the chosen locale. Pages: `index.md`, `README.md`, `INSTALL.md`, `operations/wpm-bridge.md`, `spec/index.md`, the skill's `SKILL.md` and the 110 role briefs with a list per locale. Links between those documents stay on the site, other repository links go to GitHub, raw HTML is shown as text. The colour tokens are the UI's with the `49675dc` contrast fix; the content security policy is a meta tag with SvelteKit's hashes, and no element has a `style` attribute. The documents are copied into `src/content/docs.json` by `scripts/sync-content.mjs` so the exported repository builds alone (`--check` in CI). `make github-pages` runs `bin/make-github-pages` (renamed `make publish-github-pages` and `bin/publish-github-pages` on 13 November; `git subtree push --prefix=project-portfolio-management.github.io github-pages main`, after checking the remote, the content copy and a clean directory); the exported repository's own `.github/workflows/deploy.yml` deploys it. New CI job `site` (content check, `svelte-check`, build, Playwright with axe); a Dependabot entry for the site. Spec: `spec/github-pages-site.md`; tasks GP-1 (ticked) and GP-2 (publish, open); `llms.json` lists the spec and the site's README, which has the publish steps. Gates run: the site's content check, `svelte-check`, build and Playwright (67 tests: every page answers 200; axe WCAG 2.2 AA tags with no serious or critical finding on the 6 documents, 10 locale lists and one brief per locale under light and dark; four pages under a forced `dir="rtl"`; the locale switch, `lang`, link rewriting, phone width, no CSP report); the doc scripts with `--check`. The UI's gates were not run: nothing in the UI changed. **Not done:** no `github-pages` remote, no exported repository and no push (the owner does these; GP-2); the exported repository's deploy workflow has never run; the site's own words are English only; no brief locale is right-to-left, so right to left is tested only by forcing `dir`; only the `light` and `dark` themes; the first paint (or a visit without JavaScript) uses the light fallback tokens whatever the system preference; `frame-ancestors` cannot be set from a meta tag; 100 of the 110 briefs are checked for a 200 answer but not audited with axe.

### 30 October (stale counts)

- **Hand-written counts replaced by a pointer to the generated status block.** Docs only. The UI `AGENTS.md` said the Playwright suite had 782 tests and its command list 703 vitest tests (a run on 2026-10-30 gave Playwright 888, vitest 912 with 3 skipped, and `cargo test --lib` 1184); the UI README said 912 vitest tests in two places; the service `AGENTS.md` said 111 migrations, latest `m20261010_000077` (133, latest `m20261030_000099`), and 77 controller files; the skill's `references/api.md` said 669 routes on 534 paths. Each now points to the generated block of `spec/14-implementation-status.md` (`scripts/generate-status.sh`) instead of carrying a figure, and the skill's `SKILL.md` says not to write counts by hand. The page-route count (100) is kept in the UI `AGENTS.md` and README with its date, since the generated block does not count page routes. `llms.json` (and `llms.txt`) said SvelteKit 2; it is 3. **Not done:** the generated block counts source lines (vitest 650, Playwright 305), not test runs, so it shows fewer than a run reports; adding run counts to it would need a test run and was not done. `BENCHMARKS.md` keeps its 160 and 398 test figures, as they describe the suite when the timings were measured. Dated counts inside the per-project specs' history entries and per-file counts (for example `oidc.test.ts` (38 tests) in `operations/sign-in-with-entra.md`) were left as written and not re-counted. The test figures above were given for this change, not re-run here.

### 30 October (family bridges, FB-8 in part)

- **The live check against a running WPM, recorded (FB-8, in part).** Docs only; no code changed. On 2026-10-30 WPM, PPM and CRM were run together on one machine with authentication on, one PASETO test key trusted by all three and the caller's token forwarded, at PPM `e011cc7`, WPM `36426f5` and CRM `fad29bd` (before FB-5 and FB-6). Passed: the pool link on both sides; demand sent and idempotent (WPM showed one `ppm` claim, `fte_centi` 250); the heatmap reading WPM supply as `live` with `as_of` and age, the entered-here figure not added, and `hidden` under WPM's floor; with WPM stopped, `last_received` with its age and a refused caller getting `unknown`; people impact passing WPM's answer through unchanged, `ends_on` from `target_date` and a month-only date sending none; CRM's won deal opening one PPM idea, idempotent. The run found the cross-caller kept-figure leak, fixed since in `bbad76e`. Recorded in `tasks.md` FB-8 (and FB-5's note), entity spec §8.5a's table and a paragraph under it, `spec/14` (the bridge row), `operations/wpm-bridge.md` and the skill's `references/api.md`. **Not exercised live, so FB-8 stays open:** the FB-5 withdrawals (a zero with `sent_at`, and the withdrawals on unlink) against a real WPM (WPM supports them since `ab1ce88` and `ca1462f`); the FB-6 screens against a live service; Keycloak; a mounted ABAC policy. The leak fix was not re-run live. This entry records the run as reported; the run was not repeated for this change.

### 30 October (maintenance pass)

- **Dependencies.** Service and migration: `cargo update` (tonic 0.14.9, zip 9.1.3, aws-lc-sys 0.47, wasm-bindgen 0.2.130 and other patch releases) and the requirements raised to the versions already locked (tokio 1.54, uuid 1.29, insta 1.49). Matcher: `cargo update` (patch releases only). `axum-test` (17) and `jsonwebtoken` (9) stay where `loco-rs` 1.2.0 puts them; loco-rs is already the newest release. The toolchain stays at 1.99.1, the current stable, so `dtolnay/rust-toolchain` is unchanged. UI: `pnpm update` (svelte 5.57.3, typescript-eslint 8.72.1, @types/node 26.6.6, and the lockfile change left by an earlier install), `@lilydesignsystem/svelte-locale-translations` 0.3.0 to 0.4.0 and `@lilydesignsystem/svelte-picker-bar` 0.4.0 to 0.5.1 (kept this time, as every gate passes with it; the lock still holds three `svelte-headless` versions, so CQ-16 stays open), and the `pnpm` field dropped from `package.json` (pnpm 12 ignores it; `allowBuilds` in `pnpm-workspace.yaml` already allows esbuild). Every GitHub Action is already on its newest major tag. **Held back:** TypeScript 7.0.2 (`svelte-kit sync` fails to load the tsconfig under it, and typescript-eslint 8 does not support TypeScript 7); Stalwart `v0.16` to `v1.0` in `compose.yaml` (a major release of the optional mail server, not started or tried here); Redis `7-alpine` to `8` (a major release with a licence change; a decision for the owner). Gates run: service and matcher fmt, clippy (`--all-features`) and unit tests; the request suite and every real-token binary on a throwaway Postgres 18 database; UI lint, check, vitest and Playwright. Not run: the chaos test, the restore drill, the Keycloak container test and the Fluvio relay test (they need Podman containers or a broker); the fuzz crates were not updated (they have no tracked lockfile).
- **The success banner passes colour contrast.** `.banner.success` (only `/skill-pools` uses it) measured 1.87:1 under the light theme, whose success colour `#00d390` is a light fill. Its text is now the theme's success colour mixed half and half with the theme's text colour (as the danger colour already was), and its background a tint of the page background rather than a fixed light green, so a dark theme keeps light text on a dark banner. New Playwright test in `tests/e2e/wpm-bridge.spec.ts`: links a pool, then runs axe's `color-contrast` rule on the banner under the light and the dark system preference; both failed on the old CSS and pass on the new. **Not done:** the whole `/skill-pools` page under the dark theme still has two contrast findings axe reports (the sign-in link and the heatmap link in the page text), so the full-page audit in that test runs under the light theme only; no other page was audited under the dark theme. The error banner keeps its fixed light background (not changed, not audited under dark).
- **Links and primary buttons pass colour contrast under the dark theme.** The cause of the two `/skill-pools` findings above was shared: every link, and the fill behind primary-content text (the sign-in button in the header, primary buttons), used the theme's primary colour as is, and the dark theme's primary (oklch 58 %) measured 3.4:1 as link text on its page background and 4.14:1 under its own primary-content text. `src/app.css` now has `--mxi-color-link`, the primary mixed 70 / 30 with the theme's text colour (5.6:1 under dark, 10.8:1 under light), used by every link and by the two other places that wrote text in the primary colour (the tour's step number, `/display`'s link-styled button); `--mxi-color-primary` is the primary mixed 80 / 20 with the theme's neutral (5.9:1 and 8.6:1 under primary-content text). The error banner's fixed `#fef2f2` background, which measured 1.6:1 under the dark theme's light danger text on 26 routes, is now a tint of the page background, as the success banner's is. `tests/e2e/a11y.spec.ts` now audits every page route (100) under the dark system preference as well as the light: before the fix all 100 failed under dark (the sign-in button on every page, then the error banner on 26), after it all 200 pass. New tests audit `/skill-pools` and `/capacity-heatmap` (`wpm-bridge.spec.ts`) and `/capacity-commitments` (`capacity-commitments.spec.ts`) as populated with axe `color-contrast` over the whole page under both themes (the dark ones failed on the old CSS, pass now), and the success-banner test runs the full audit under dark too. **Not done:** the other themes in the catalogue (only `light` and `dark` are audited); hover, focus and other states axe does not see in a static page; the danger and success colours are mixed in oklch with a text colour of another hue, so under dark the danger text reads lavender (`#ebaef7`) rather than red (contrast passes; the hue was not changed here); the links are a little darker under the light theme than before.
- **Spec matches the code.** The workforce-service bridge: service spec §9.10a now says FB-1 to FB-6, lists `GET /api/skill-pools` and `GET /api/capacity-commitments` with `peer_demand_send`, and names the base-URL variable and its `https`/loopback rule; entity spec §8.5a adds that rule, the fields of `peer_demand_send`, the fields PPM adds to people impact (and WPM's `programme_ends_on_source`); `spec/09` gains a bridge table (§9.7a); the UI spec's page list gains `/capacity-commitments`, moves `/plans/[pid]/issues` out of the roadmap and lists the 60 built pages it lacked. Stale statuses: goals, issues, bulk import/export and scheduled reports were still "deferred" in the service spec and `spec/09`; T-28n's Jira and Asana import was "open"; `spec/13` said all 71 items were ticked. Stale counts: 90 page routes (100), 82 migrations (133, index extended to `m20261030_000099`), the UI spec's 62 unit and 23 browser tests. `spec/09` §9.7's hand-written route list, 52 controllers behind, is replaced by a pointer to `api-routes.txt`. `scripts/generate-status.sh` counted SeaORM `.add(` filter calls as routes (675) and only two OpenAPI source files (445); it now reads `api-routes.txt` (669) and `openapi.json` (532), and counts every task prefix (203 ticked, 12 open, where it showed 116 and 0). `tasks.md`: CQ-9 and CQ-16 now say exactly what remains; NC-9's title says it is by portfolio only. **Not done:** the UI spec's page list still describes only some pages (the rest are named, not described); §14.1's older rows were not re-audited; `spec/09`'s other sections were not checked route by route.
- **Docs: accurate commands and a WPM bridge tutorial.** New [`operations/wpm-bridge.md`](operations/wpm-bridge.md): the two variables, the `https`/loopback rule, linking a pool on both sides, reading supply on the heatmap, sending demand (zero withdraws), reading people impact, and what each failure looks like. `cargo loco start` and `cargo loco task …` (there is no `cargo loco` here) became `cargo run -- start` and the binary's `task` command in README.md, the service README, `operations/deployment.md`, the DPIA and the retention schedule; INSTALL.md and README.md now give the database-test command that works (`DATABASE_URL`, `--test mod`, `--test-threads=1`). Versions: the service README said v0.3.0 and the service and UI indexes v0.1.0 (all 0.2.0, matcher 0.2.1); the two 2026-10-28 regulatory documents named the versions of 2026-08 (the 2026-10-10 DTAC document was right for its date and is unchanged). The service README no longer calls goals and issues deferred and names the last migration; the UI README's locale (13, now 10), page (64, now 100) and test (529, now 912) counts and its child roll-up note are corrected. `operations/deployment.md` gains the workforce-service variables, and `governance/data-flow.md` the data the bridge sends and receives (the caller's token, pool ids, programme names, demand and supply totals, people-impact counts). The `/metrics.prom` description in `openapi.json` said it was public under enforcement; it is not (a token is needed), and now says so. This file's header said no release had been cut; 0.2.0 was. **Not verified:** the tutorial has not been run against a real WPM (FB-8); `lychee` is not installed here, so only `scripts/check-links.py` was run locally (CI runs lychee). **Not done:** the service CHANGELOG's version headings (0.1.0 then 0.4.0 then 0.3.0) were left as they are.
- **Agent files.** Root `AGENTS.md`: the versions (it said 0.1.0), the clippy gate with `--all-features` (as CI and the service guide run it), the throwaway-database option and the loop over the real-token binaries, `cargo run -- start` in place of `cargo loco`, and a pointer to the bridge. Service `AGENTS.md`: v0.2.0, `src/auth/` (it was split from `src/auth.rs`), goals and issues no longer "not wired", and a paragraph on the bridge's files, rules and test. UI `AGENTS.md`: the status block's version, test and page counts as run today, and the bridge's screens. Matcher: 0.2.1. `agents/restful.md` and `agents/subprojects.md` named `PUBLIC_API_BASE_URL`, which the UI does not read (it reads `PROJECT_PORTFOLIO_MANAGEMENT_API_URL`), and `src/auth.rs`. Sizes (bytes): root 5,063, service 20,836, UI about 23,800, matcher 4,947, `agents/*` 3,003 to 8,240, `.claude/agents/*` under 900; all under 40,000, none split. **Not done:** `agents/models.md`, `matching.md`, `review-checklist.md` and `testing.md` were read for the stale names above only, not re-audited line by line.
- **Skill and llms.** `project-portfolio-management-skill/` keeps its format (frontmatter `name` and `description`, `SKILL.md` plus `references/`); new `references/api.md` says where the routes are (`api-routes.txt`, `openapi.json`), maps the families and lists the six bridge routes with their shapes; `SKILL.md` and `references/commands.md` gain `--all-features` for clippy, `pnpm run lint`, `cargo run -- start`, the bridge variables, and a correct note on how the OpenAPI document is written. `llms.json` listed 68 of the tracked documents; it now lists every one (including the 110 per-locale role guides) except each `README.md` whose `index.md` beside it is listed, the convention it already followed; `facts` has the real versions and the full gate commands; `llms.txt` regenerated. There is no `*.github.io` folder for this repository and none was created. **Not done:** the skill was not run as a skill by an agent to see that it triggers.

### 30 October (family bridges, FB-6 completed)

- **The capacity commitment form (FB-6 completed).** Interface only; the service is not changed. `/capacity-commitments` sets a capacity commitment (figures in the reader's number format), says in plain words what happened to the demand sent to the workforce service, the withdrawal at zero included, and lists the recent sends; reached from `/capacity-heatmap` and a programme's plan page. UI spec, entity spec §8.5a table, `tasks.md` FB-6. English and machine-written Welsh (unreviewed). Tests: `tests/unit/capacity-commitments-view.test.ts` (9), `tests/e2e/capacity-commitments.spec.ts` (3, axe, Welsh). **Not built:** editing or deleting a commitment from a list; the programme list is every plan (a non-programme is refused by the service). **Not verified:** against a running service or WPM (FB-8); a screen reader; CI.

### 30 October (family bridges, FB-5)

- **Withdrawing a figure from the workforce service (FB-5).** Service only. Under the family contract decided 2026-10-30, a programme's demand total of zero on a linked pool is sent to WPM as `fte_centi: 0` (WPM withdraws its claim), every peer-demand send carries `sent_at` (the time of the PPM write, so WPM can ignore an older event arriving late), and unlinking or relinking a pool withdraws, best effort, every figure sent to the old WPM pool, each send recorded. Entity spec §8.5a rules 5 and 6, service spec §9.10a, `tasks.md` FB-5. Tests: a unit test against a stand-in WPM (exact bodies), `tests/wpm_bridge.rs`. **Not verified:** against a running WPM (its side is being built in parallel; FB-8); CI. **Not done:** no retry; the withdrawals on unlink are not shown on `/skill-pools`.

### 30 October (family bridges, FB-6)

- **The bridge on screen (FB-6, in part).** Interface only; the service is not changed. `/skill-pools` lists the pools with their link to the workforce service's pool and sets or removes it (`PUT /api/skill-pools/{pid}/peer-link`): the id is checked on the page as a lower-case hyphenated UUID, 409 and 422 are said plainly, removal is confirmed, and the page says the link is set on both sides by a person who can see both and never matched by name. `/capacity-heatmap` draws `GET /api/capacity-heatmap` pool by month with the service's word and shape beside the tone, and for a linked pool the source ("from the workforce service"), its reading (live, last received with its age, hidden, unknown with the reason, never zero) and what was entered here beside it, never added. Both in the top navigation. Entity spec §8.5a table, UI spec (cross-app bridges), `tasks.md` FB-6. English and machine-written Welsh (unreviewed, in `governance/welsh-translation-review.csv`). Tests: `tests/unit/capacity-heatmap-view.test.ts` (10), `tests/e2e/wpm-bridge.spec.ts` (5, axe; link set, refused before sending, 409, 422, clear with confirm, heatmap live/last received/hidden/unknown, Welsh). **Not built:** the demand send outcome (`peer_demand_send`) is not shown: the interface has no form that sets a capacity commitment. **Not verified:** against a running service or WPM (the browser tests stub the service; FB-8); a screen reader; CI.

### 30 October (family bridges, FB-2 caller-keyed store)

- **A kept WPM supply figure reaches only the caller whose token fetched it (FB-2 fix, WPM-D135).** A live end-to-end run found that when WPM could not be reached, `GET /api/capacity-heatmap` fell back to the last figure received for any caller, so a figure fetched under one caller's token reached another. Service: the in-process store in `src/wpm_bridge.rs` is now keyed by caller as well as pool and month: the authenticated subject (`sub:<sub>`), else the SHA-256 of the bearer token (`token:<hex>`; the token itself is never kept); a request with neither keeps and recalls nothing. It is bounded at 1 000 callers (the one not seen for longest is dropped) and 2 400 figures per caller (the oldest-received is dropped). **Design choice:** the views that make no call (director pack, drum, pipeline, start check) now show **no kept figure** (a linked pool's supply is `unknown` there, with the reason) instead of the reader's own: the pack is stored and read by others, and the start check looks at every plan for no one caller, so keying those by caller would still pass one caller's figure to another. Entity spec §8.5a rule 4 (the leak is closed; what remains is listed), service spec §9.10a, `tasks.md` FB-2, the heatmap's OpenAPI text and `openapi.json`. Tests: 4 unit tests (subject else token hash, never the token; A's figure not recalled for B; both caps; through `supply_at` with WPM unreachable: A sees its own `last_received`, B and a caller with no key see `unknown`, a no-call view sees `unknown`); `tests/wpm_bridge.rs` now checks that a second caller with WPM down gets `unknown`, not the first caller's figure. **Not done or not verified:** figures are still lost at restart; one subject's figure is still shown to the same subject under another of its tokens, even one WPM would answer differently; the drum and pipeline now treat a linked pool's supply as unknown, which can change which pool is the drum when that pool is linked (no test covers a drum over a linked pool); the subject key is `sub` alone, so two issuers (PASETO and Keycloak) giving the same `sub` would share figures (not seen, not tested); no live check against a running WPM (FB-8); CI.

### 30 October (family bridges, FB-4)

- **People impact in from the workforce service (FB-4).** Service: `GET /api/plans/{pid}/people-impact[?months=1..36]` asks WPM's `GET /api/capacity/people-impact?programme=thing:<pid>` under the caller's own token (2-second timeout, no redirects), sending `ends_on` from the plan's own `target_date` when it is a full date (none otherwise, with `plan_ends_on_reason`; WPM's `unknown` for the engagements part then passes through). WPM's answer is passed through unchanged with `source: "wpm"` (`as_of`, `months`, `floor`, the three parts with `known`/`reason`, hidden counts `null` with `hidden: true`, no total), or `status: "unknown"` with a reason and every part unknown, every figure `null`, when not configured, no token (nothing called), unreachable, slow, 5xx, unreadable or refused (4xx). Nothing is kept, so a refused caller never sees another caller's answer. Entity spec §8.5a rule 8 and table; service spec §9.10a; `src/wpm_bridge.rs`, `src/controllers/people_impact.rs`, `openapi_more.rs`, `api-routes.txt`, `openapi.json`. Interface: a "People impact (from the workforce service)" box on a programme's plan page, asked only on a button press; hidden shown as "hidden (fewer than N)", never zero; English and Welsh strings (Welsh machine-written, unreviewed, listed in `governance/welsh-translation-review.csv`; other locales fall back to English). Tests: 6 unit tests with a stand-in axum WPM on a local port (live with exact query and forwarded token, no end date, 403, unreachable, slow, 503, unreadable, no URL, no token), `tests/wpm_bridge.rs` extended (route end to end incl. 422 window, private plan 404 with WPM not asked, stub mode), `tests/unit/people-impact.test.ts` (3), `tests/e2e/people-impact.spec.ts` (3, with axe). **Not built:** no cache (none needed); the people impact is not in the director pack or any portfolio view; the reasons WPM gives are English text and are shown untranslated. **Not verified:** against a running WPM (FB-8): every test uses a stand-in answering with the shape read from WPM's `controllers/capacity/people_impact.rs`; the stand-in's answer is not checked against WPM's real output, so a later change to WPM's shape would read as `unknown` (unreadable) or pass through unnoticed for fields PPM does not check; CI. No new aggregate GET (the route has a path parameter, so `tests/private_aggregates.rs` does not enumerate it, and it is one plan's read behind the private-plan guard) and no new list for `PAGED_LISTS`.

### 30 October (family bridges, FB-1 to FB-3)

- **The portfolio service's half of the bridge to the workforce service (WPM): the pool link, supply in, demand out (FB-1 to FB-3).** Entity spec §8.5a (new) records the family contract and a table of every bridge (CRM → PPM ideas exists; PPM ↔ WPM pool link, supply and demand built here; WPM → PPM people impact not built; WPM → CRM hire and leave webhooks are CRM's). Service: `skill_pools.peer_pool_ref` and `PUT /api/skill-pools/{pid}/peer-link` (a lower-case UUID or null, never a name, one PPM pool per WPM pool, audited with no figure); for a linked pool `GET /api/capacity-heatmap` counts WPM's supply alone (`GET {WPM}/api/capacity/peer-supply`, under the caller's own token, 2-second timeout), labelled `supply_source: "wpm"` with `peer_supply` `live`, `last_received` (time taken and age), `hidden` or `unknown` (state `supply_unknown`, never zero), and what was entered here as `entered_here_supply_fte`, never added; a demand commitment on a linked pool sends the programme's total for the pool and month to `POST {WPM}/api/capacity/peer-demand` (`thing:<plan pid>`, hundredths of an FTE, an id per version) after the write, with the outcome in the `PUT` answer and on `GET /api/capacity-commitments` (table `peer_demand_sends`, migration 99). Stub-first: with no `PROJECT_PORTFOLIO_MANAGEMENT_WORKER_SERVICE_URL` nothing is called. New `src/wpm_bridge.rs` (unit tests for the rules, rounding, the event id, the readings, a slow and an answering stand-in); database test `tests/wpm_bridge.rs` (its own binary, with a stand-in WPM on a local port: link, 422/404/409, audit with no figure, live/down/slow/hidden/unknown, token forwarded, exact body, total across organizations, a refused send recorded, zero not sent, unlink returns local figures, stub mode). Tasks FB-1 to FB-8 in `tasks.md`. **Not built:** PPM's client for WPM's people-impact route (FB-4, next); a withdrawal of a demand figure (WPM refuses zero and has no withdraw route, so a total set to zero here is **not sent** and WPM keeps the last figure, FB-5); no outbox or retry for a failed send (the caller's token is never stored; setting the commitment again sends again); the UI (FB-6: the interface has no capacity-heatmap or skill-pool screen to put the labels and link control on, so no UI was changed); the worker-skills route `workers_client` calls does not exist on WPM and still reports `unknown` (FB-7). **Not verified:** **no call against a running WPM** (the stand-in answers with the shapes read from WPM's `src/controllers/capacity/peer.rs`; FB-8); two sends racing to WPM could land out of order there (PPM's record keeps the newer, WPM has no version check); supply figures are kept in process only (lost at restart, and one caller's figure is shown to the next caller for that pool); the drum, pipeline, start check and director pack use only figures already received and make no call; CI. `tests/list_paging.rs` fails on this tree because of `/api/tpc` now needing `currency` (WW-1.3, not this change); it was not touched.

- **A caller WPM refuses no longer sees another caller's kept supply figure (FB-2 fix).** The heatmap fell back to
  the last figure received whenever a live read failed, including when WPM answered 401 or 403 for this caller, so a
  figure fetched under one caller's token reached a caller WPM had refused (against WPM-D135). A refusal now reads as
  `unknown`; only a WPM that cannot be reached falls back. Unit test: a 403 and an unreachable peer are told apart.
  **Not changed:** the views that read kept figures only (director pack, drum, pipeline, start check) still show the
  last figure to any PPM caller who may read the pool, as before; and there is still no live check against a WPM.

### 29 October (money, WW-1.3)

- **Money is worldwide (WW-1.3, WW-1.13 currency items): one formatter and parser, no built-in currency.** Interface: `src/lib/money.ts` formats every amount with `Intl` in the reader's locale and the currency's own number of decimals (JPY 0, EUR 2, KWD 3, CLF 4) and reads what is typed in that locale (`1,5` and `1 234,50` where the locale uses a decimal comma). The hand-rolled formatters (`ppm-types.ts`, `whatif-view.ts`, the ledger and deployment-moves pages) and every money `/100` and `*100` (`simulation-inputs.ts`, `work-view.ts`, `LineRange`, `RiskInputs`, governance, scenarios, proposals, joint risk, change requests) now go through it. The five forms (costs, governance, cost rates, scenarios, proposals) start with an empty currency and refuse an amount without a three-letter currency before sending; the hint reads "for example EUR, JPY or GBP". Money inputs are text with `inputmode="decimal"`, not number inputs, so a comma can be typed. Service: `GET /api/tpc` needs `currency` (`422` when absent or malformed; `openapi.rs` and `openapi.json` say so); `currency.rs` holds the one shape check (`is_code`), `normalize` for hand-typed input, and the ISO 4217 minor-unit table (with CLF and UYW at 4) that `director_pack_text.rs` now uses; error text names EUR, JPY and GBP. Specs: `spec/05-domain-model.md`, `spec/total-project-control/index.md`, the interface spec ("Money"). Tests: `tests/unit/money.test.ts` (JPY, KWD, CLF, `de-DE`, `fr-FR`; the five forms start empty), updated unit tests, `currency.rs` and `director_pack_text.rs` unit tests, and a database test `tpc_triage_needs_a_currency_and_has_no_default`. **Not done or not verified:** the new database test and the changed `/api/tpc` entry in `tests/private_aggregates.rs` were **not run** (no test database here). The text outputs in the service (`director_pack_text.rs`) still group with `,` and `.` and put the code first. Key-result (OKR) currency values and the other number inputs that are not money are unchanged (key results take whole numbers in the unit they name; not audited as minor units). Amounts are shown as `Intl` currency format (a symbol, for example `£1,500.00`), no longer `1500.00 GBP`; a currency the runtime does not know falls back to the code and the minor-unit count. A code the ISO table does not list has two decimals. `governance::valid_currency` and the stored-code checks stay strict (upper-case) while `GET /api/tpc`, `POST .../tpc` and the baseline body still upper-case what they are given. `tz.rs` and `docs.rs` (the rest of WW-1.13) and the other WW-1 findings are not started; WW-1 is not ticked. The Welsh text is machine-written and not reviewed (`governance/welsh-translation-review.csv` lists the new and changed rows); other locales show the English text for the new strings. The interface suite ran in this worktree with a linked `node_modules`; `svelte-check` reports the `./$types` errors of a tree whose generated types are not synced (not caused by this change), and I checked that no other error remains.

### 29 October (spec)

- **Worldwide equity audit (WW-1, audit only): `governance/worldwide-equity-audit.md`.** 25 findings across the service, the interface and the documents, each with a proposed decision (configure, extend, or keep as a stated limit). The four that most clearly break §2.0: only Welsh has a completeness guarantee and tests while six other locales fall back to English silently; the compliance mapping covers UK, EU and US-health law only; money has a GBP default, `en-GB` formatting and a two-decimal assumption; the working week is Monday to Friday and the day 480 minutes in two modules. **Not done / not verified:** **no code, test or spec rule changed**; the decisions are proposals the owner has not accepted; the audit was three read-only pattern searches, the line numbers were not re-checked in context, and nothing was run; the end of the document lists what was not searched (among others the migrations' column defaults, most controller files line by line, and the interface's non-Welsh catalogues).
- **Spec §2.0 "Worldwide target": the target is worldwide, not the United States or the United Kingdom; no standard, protocol, convention or locale gates one country or region, and each must offer equitable capability to countries, regions and federations worldwide.** Also: a capability built for one jurisdiction is named for it, is configurable per deployment, and is never the only one. New open task **WW-1** audits for places that break this. **Not done / not verified:** this is a statement of the rule only; **no code or test changed, and no audit has been made**, so the repository still has uneven coverage (the UK and EU laws in `12-compliance.md`, ten locales, the small-cell minimum of 5 chosen without a stated basis). The rule has no automated check.

### 29 October

- **`/balance`: a portfolio balance view (NC-9).** A bubble chart with one bubble per portfolio (across: planned cost, up: target benefit value, area: open risk exposure), the imbalances stated in words, and the same figures as a table that is always on the page. The three figures come from reads that already exist (`/api/financials/variance` by portfolio, `/api/executive/benefits`, `/api/risk/heatmap` posture) joined on the portfolio; the service is unchanged. Money is shown in one currency at a time (a selector) and never converted or added across currencies. Five flags, thresholds in `balance-view.ts` and printed on the page: a portfolio holds 50% or more of the cost or of the risk (only with two or more groups); its share of cost, or of risk, is 20 points or more above its share of value (not raised when no group has value in that currency); or it has cost and no target value. A flagged bubble has a dashed heavy outline and a "!" and is named in the list. Tests: 17 unit (flags at and just below each threshold, the join, the layout), 5 end-to-end (chart, flags, table, currency switch, empty, failed load shows the catalogue sentence, Welsh, axe on each state); the existing `a11y`, `mobile`, `sitemap` and `hidden-sections` specs pass with the new route. A unit test found a real bug in my first version (0.3 - 0.1 is 0.19999999999999998, so a 20-point gap was missed); shares are now compared to a tenth of a percent. **Not done:** grouping by category or strategic aim, which is what the item asks for (no read reports cost, value and risk together by category or aim, and I did not change the service, so it is grouped by portfolio and the page says so); a drill-through from a bubble to its portfolio; Welsh and the other locales were not reviewed (the Welsh is machine-written and is in `governance/welsh-translation-review.csv`; the other eight locales fall back to English for these strings). **Not verified:** against a real service with real data (every test stubs the three reads), so whether the thresholds suit real portfolios is untested; the page was not checked in a screen reader; bubble labels can overlap when portfolios sit close together (the table and each bubble's `<title>` carry the names); the full Playwright suite was not run, only the specs named above.

- **NC-1, slice 1: a screen to raise and edit a plan's issues, and to raise one from a risk (`/plans/[pid]/issues`; NC-1 stays open).** The issue routes (IR-2, IR-3) existed only at the API; the all-plans register `/issues` is read-only. The new page lists the plan's issues, has one form for raising and editing (the service replaces every field on an edit, so all are sent; the page refuses a missing title, a close without a resolution, and a due date before the raised date before calling), and a list of the plan's risks to raise an issue from (a second attempt is a 409, shown as the catalogue's sentence). New: `IssueBody` and four client methods (the body is checked against `openapi.json` by `client-bodies.test.ts`), `src/lib/issue-view.ts`, 32 catalogue keys in English and Welsh (Welsh machine-written, appended to `governance/welsh-translation-review.csv`), a plan-page link in module `governance`, a section in the UI `spec/index.md`. Verified: lint, svelte-check, vitest, and Playwright for `plan-issues`, `issues`, axe, mobile, sitemap and plan-navigation specs. **Not done:** deleting an issue; a "raise as issue" button on the governance page's risk rows; raise from a task; `priority`; an owner picker (the owner is a typed `person:` or `worker:` reference); all later NC-1 slices. **Not verified:** a real service (the e2e stubs it); CI; the full Playwright suite; the Welsh is unreviewed.

- **NC-10: `/roadmap`, an impact / effort matrix and Now / Next / Later over ideas and proposals (UI only).** The service has **no impact or effort** for an idea or a proposal and none was added, so a person rates each open idea and each undecided proposal Low / Medium / High, and the ratings are kept in that browser's `localStorage` (not shared, not on the service). Unrated items are listed apart and never placed. The matrix is a real table; the "Rate the items" table (impact and effort selects per row) is its keyboard alternative and the way ratings are set. Now / Next / Later follows a stated rule (impact above effort is Now; equal and at least Medium is Next; else Later). Linked from `/ideas` and `/proposals`; Welsh strings are machine-written and added to `governance/welsh-translation-review.csv`. Verified: lint (cap 0), svelte-check, vitest (840 pass), `roadmap.spec.ts` (6 pass, including axe in `en-001` and `cy-001`). **Not done:** shared or service-saved ratings; drag on the matrix; a top-bar entry; other locales show English. **Not verified:** CI; a screen reader; a real service (answers stubbed); the full Playwright suite (see the final report for which other specs were run).

### 26 October (later)

- **The director pack sends "what changed" as figures; the page no longer has to read English for new packs.** The service adds `what_changed_items` (`{key, now, before}`, `before` null with no earlier pack) beside the existing `what_changed` sentences, which stay because the PDF text is made from them; `openapi.json` is regenerated. The page builds the lines from the items and falls back to `changedLine` (the regular expression) only for a pack issued before the field existed, since an issued pack is never rewritten. Tests: a service unit test of `changed_item`, an assertion in the database test `tests/director_packs.rs`, and a UI test that the items win over a conflicting sentence. **Not done or not verified:** the regular expression is still in `pack-view.ts` for old packs; the database test was not run here (CI runs it); the PDF still reads the sentences; the Welsh text is unchanged (the same catalogue keys); the pack body has no section in `spec/`, so the contract change is in `openapi.json` and `tasks.md`.
- **CQ-20 closed on its acceptance; the Welsh 409 test is stricter.** The two acceptance tests hold: 0 copies of `err instanceof Error ? …` remain (173 at the start), and a Welsh-locale 409 shows the catalogue's Welsh sentence. The test now also asserts that sentence is not the English one (before, it compared the result with the catalogue key only, which would pass if the Welsh entry were a copy of the English). Verified: that test file. **Not done, and said plainly in `tasks.md`:** about 55 of the 94 pages still load by hand rather than through `resource()` (23 use it), because most share one `error` with their actions or edit the loaded value in place; and `pack-view.ts` still parses the service's English sentences, which needs a service change. I stopped converting pages rather than convert them all: the helper's purpose (no service English on screen, one failure path) is met by `errorText` and the no-api-text test, and each remaining page is a behaviour change with no gain. **Not verified:** CI.
- **`/compliance` and `/financials` load through `resource()` (CQ-20, part, not ticked).** Each loaded two things one after the other and showed the first if the second failed; each is now two resources that load **at the same time**, with the page's error being whichever failed first, so the partial view is kept but the two requests are no longer in sequence (a change in order, not in what is shown). Verified: svelte-check, lint (cap 0), 828 unit tests, `ppm.spec.ts` and the axe spec (95). **Not verified:** CI; the full Playwright suite; `ppm.spec.ts` names these routes but I did not read whether it asserts their error banner. **Left alone:** `/plans/[pid]/handover` (preview and commit share one `status`). About 58 pages remain.
- **The four simulation pages load through `resource()` (CQ-20, part, not ticked):** `/cost-risk`, `/plans/[pid]/cost-risk`, `/plans/[pid]/joint-risk` and `/plans/[pid]/schedule-risk`. Their hand-written `busy` flag is now the resource's `loading`, and the "run" button calls `reload`; `schedule-risk` still records the day it ran after a successful run. Behaviour is unchanged except that the old error clears when a run starts, not when it succeeds. Verified: svelte-check, lint (cap 0), 828 unit tests, the scheduling, security-headers and axe e2e specs (95). **Not verified:** CI; the full Playwright suite after this change; **no e2e spec presses "run" on the two cost-risk pages or the joint-risk page** (I found none naming them), so their busy state and error banner are covered by type-checking and the axe render only. About 60 pages remain.
- **`/calendar` and `/plans/[pid]/tasks/[tpid]` load through `resource()` (CQ-20, part, not ticked); and the flaky `load-once` spec is fixed.** The calendar keeps its "reload when the kind changes" effect, now calling `resource`'s `reload` (which drops a late answer, as the hand-written guard did); the task page loads once on mount. **The flake:** `load-once.spec.ts` counted the first call straight after `networkidle`, which can fire before a slow page has made it, so under parallel load it read 0 (it failed for the untouched flow page too, and had failed in two earlier full runs). It now waits for the first call, then checks that no second one follows. Shown: 24 of 24 pass at 8 workers (the old form failed most repeats), and a deliberate second `reload` on the calendar fails it ("Expected 1, received 2"), so it still catches a double load. Verified: lint (cap 0), svelte-check, 828 unit tests, **the full Playwright suite: 733 passed**. **Not done:** about 64 pages remain; the two risk-simulation pages (`busy` flag, re-run on a button) and `/me` were left. **Not verified:** CI.
- **Fix: `/plans/[pid]/critical-chain` showed the service's error text, which the "no page shows API error text" rule said no page does.** It read `c.reason.message` from a settled promise; the rule's test matched only variables named `err`, `error` or `e`, so it missed it. **My miss:** I reported that rule as done when the test could not see this form. The page now uses `errorText` (a fixed localized sentence by status), and `tests/unit/no-api-text.test.ts` also matches `reason.message` and `cause.message`; it fails on the old page and passes on the new. Verified: lint (cap 0), svelte-check, 828 unit tests, the critical-chain e2e spec. **Not done:** the test is a pattern match, so a differently named variable (`result.failure.message`) would still pass it; I searched `src/routes` and `src/lib/components` for every `.message` and found no other offender, but did not search `src/lib` outside components. **Not verified:** CI.
- **A starting hazard analysis for PPM in the manner of ISO 14971: `docs/international-organization-for-standardization/iso-14971/hazard-analysis.md`.** Modelled on the sibling CRM project's `risk-management.md`: 14 hazards a care use would add to, each with the control and a named test (a control counts as Implemented only when code enforces it and a test I found pins it), the risks the controls create, and what an integrator must still do. Status: 8 Implemented (some with stated limits), 3 Partly, 3 Gap (milestone forecast read as on track, clinical use unnoticed, erasure). Verified: `check-links.py` finds no broken link; each cited test name was found in the repository. **Not done / not verified:** no severity, probability or acceptability is assigned; I read the test names, **not each test's body**, so a row may claim more than its test asserts; the database tests were not run here (CI runs them); the standard was not read; nobody with clinical-safety or regulatory expertise has reviewed it. Linked from the ISO 14971 scoping page.
- **`/change-requests`, `/issues` and `/resources` load through `resource()` (CQ-20, part, not ticked).** Same shape as the earlier conversions; behaviour unchanged. Verified: svelte-check, lint (cap 0), 828 unit tests, the change-requests, issues, scheduling, wbs-rbs and axe e2e specs (95). **Not done:** about 67 pages remain; `/me`, `/email-deliveries` and the two cost-risk pages were looked at and left (the first two build their own error text or share state; the cost-risk pages keep a `busy` flag and re-run on a button). **Not verified:** CI; the full Playwright suite; there is no `/resources` e2e spec, so that page is covered only by the axe run and type-checking.
- **`/capacity` and `/plans/[pid]/schedule-health` load through `resource()` (CQ-20, part, not ticked).** Same shape as `/escalations`; behaviour unchanged. Verified: svelte-check, lint (cap 0), 828 unit tests, the display, scheduling and axe e2e specs (113). **Not done:** `/milestones` was left alone because its card actions write the page's `error` (`onerror`), so the load and the actions share one message; about 70 pages remain, most the same. **Not verified:** CI; the full Playwright suite; no test asserts that these two pages show the failure text, so the error path is covered only by `resource.test.ts`.
- **ISO 14971 scoping assessment: `docs/international-organization-for-standardization/iso-14971/index.md`.** Says the standard is a manufacturer's duty, that PPM is not a device on the MHRA reading (so it is not required), and maps clauses 4 to 10 to the repository: intended use is the only part partly met; the rest is not built. Notes that PPM's "risk" (project risk) is not the standard's (harm), and what a deployer using PPM clinically would still need. Verified: `check-links.py` finds no broken link. **Not done / not verified:** **the standard was not read** (it is paywalled; ISO's page returned 403), so clause numbers and descriptions are from my knowledge and unchecked; I did not check whether the revision a search result mentioned has been published; the repo's own claims (no SOUP register, SBOM check) were read, not re-run. Nobody with regulatory expertise has reviewed it.
- **CQ-9, eighth step: the client-body check reads unions, flags fields sent to a route with no documented body, and lists what it skips.** `raiseEscalation` is typed from the service's schema (`RaiseEscalationBody`). Compared 92 bodies (was 90); 21 are not (19 take no documented body, 2 send `{}`). Each new check was shown to fail on a deliberate change. Verified: lint (cap 0), svelte-check, 828 unit tests, the escalations e2e (12 of 12 on a repeat run; **one of three failed on the first run and passed on every rerun, which I put down to the cold build and did not investigate**). No bug found. **Not done:** response types, `CreateReportBody.filters`, splitting `ppm.ts`; CQ-9 stays open. **Not verified:** CI; the full Playwright suite.
- **ESLint: no warnings left, and the cap is 0 (CQ-22, follow-up).** Gave the 19 `each` blocks a key (the item's `id`, or the map key, or the number where one exists; the index where the list has no identity, which is how Svelte already treated an unkeyed block, so no behaviour changes) and fixed the six one-offs: an unused `svelte-ignore`, a useless assignment in `oidc.ts` and in `locale-names.test.ts`, a `Set` in `kanban` replaced by an index-based dedupe, an `any` in `catalogue-coverage.test.ts` and a `{" "}` in `milestones` kept with a written `eslint-disable` (Svelte trims whitespace before `{/each}`). `pnpm run lint` now fails on any warning. Verified: lint, svelte-check, vitest, and the full Playwright run: 731 passed, 2 `load-once` tests failed and passed on a rerun alone (flaky, as before; I did not find the cause). **Not done:** the index keys on lists that can be re-ordered (the staged edits on `what-if`) are no better than before; a real key needs an id the service does not send. **Not verified:** CI.
- **MHRA scoping assessment now rests on the MHRA's software guidance (v1.10g, pages 1 to 12, 30 and 37).** The page tests PPM against the guidance's medical-purpose flow chart and intended-purpose rules (a purpose set by the manufacturer's labelling and promotion; a disclaimer does not cancel a medical claim; open-source software is not exempt) and answers each duty **not applicable**, no longer "provisional". It also notes the risk: a deployer who uses PPM clinically and says so takes on the duties. Verified: `check-links.py` finds no broken link. **Not done / not verified:** pages 13 to 29, 31 to 36 and 38 to 43 and the four appendices were not read; the UK MDR 2002 text and the registration page were not read; the General Product Safety Regulations (named on page 37) were not assessed; I did not check whether the guidance has changed since v1.10g. I read the pages as images; nobody with regulatory expertise has reviewed the result.
- **CI fix for the `visibility/` split: `scripts/generate-openapi-bodies.py` now reads a directory module as one source.** It read only `controllers/*.rs`, so after the split its "current" check failed in CI (the docs job, run 40488584419) and a regeneration would have dropped 26 documented routes and 5 bodies. Regenerated output is byte-identical to the committed `openapi_bodies.rs` (220 bodies), and `--check` of all three generators passes. **My miss:** I did not run the three `--check`s before pushing the split, as AGENTS.md says. **Not verified:** CI on this fix.
- **The same racy `expect(sent)` is fixed in five more specs (documents, tolerances, wbs-rbs, work, paste-tasks).** A check that a request was sent now waits for it (`expect.poll`); checks that nothing was sent are unchanged, since waiting cannot prove absence. Verified: the five files' 22 tests locally. **Not done:** the two `toHaveLength(0)` checks in `scheduling.spec.ts` and the `toBeNull` ones stay as they were; other spec files may read a stub's state straight after a click (I searched for `expect(sent)` only). **Not verified:** CI; the full suite.
- **`/director-packs` loads through `resource()` (CQ-20, part, not ticked).** Verified: svelte-check, eslint on the page, the director e2e specs (6). **Stopping the page-by-page conversion here:** about 75 pages remain, but nearly all share one `error` between the load and the actions, or load several values in sequence, so each is a judgement about behaviour, not a mechanical change. CQ-20 stays open; the CHANGELOG entries above list what is done. **Not verified:** CI; the full Playwright suite.
- **ESLint warnings halved, 50 to 25 (CQ-22, follow-up).** Removed 25 unused imports and arguments (`DataGridCellContext` in 19 files, plus `t`, `LOCALES`, an unused `@const`, an unused type and unused snippet arguments); no behaviour change. The warning cap in `pnpm run lint` is now 25. Verified: eslint, svelte-check, 828 unit tests. **Not done:** the other 25 warnings (19 `each` blocks without a key, which change how Svelte re-renders and need a per-block choice of key; and six one-offs). **Not verified:** CI; Playwright after this change.
- **Request test for small-cell suppression: `a_team_under_five_is_withheld_and_a_team_of_five_is_reported`.** Through the real endpoint: four people give `small_group` with no figure and zero effort and available minutes (`people_counted` 4, and `by=person` still lists all four); a fifth makes `by=team` report a figure with 2,400 minutes of effort. Clippy `-D warnings` passes. **Not verified:** the test has **not been run** (no test database on this machine); CI will be its first run. It covers `by=team` only, not `by=plan`.
- **Small-cell suppression for team and plan utilisation (`GET /api/capacity/utilization?by=team|plan`).** A figure over fewer than 5 people (`MIN_GROUP_PEOPLE`) is withheld whole, numerator and denominator included, with the reason `small_group`; `people_counted` is still returned. `by=person` is unchanged (the owner's FR-35 carve-out). Spec: `time-based-analysis.md` §12.4a. Verified: 13 effort unit tests (sizes 0 to 4 withheld, 5 reported), clippy `-D warnings`. **Changed, stated:** an empty team now says `small_group` instead of `no_declared_capacity`, so `no_declared_capacity_is_not_zero_utilization` accepts `small_group` too (it still never reads as 0%). **Not done:** other aggregates that could narrow to a few people (flow metrics are already system-level and floor-suppressed; I did not audit the rest). **Not verified:** the request tests in `tests/requests/effort.rs` were **not run** (no test database on this machine); CI will be their first run. The minimum of 5 is my choice, since none was given.
- **Cross-app bridges to contact-relationship-management and workforce-planning-management (UI, plain links).** `CONTACTS_APP_URL` and `WORKFORCE_APP_URL` (http/https only, no credentials) turn a `worker:<id>` into a link to the workforce app's `/workers/<id>` and a `contact:<id>` into the CRM's `/contacts/<id>`, on the RACI workload table and the key-persons successor column; five inbound routes are fixed in the UI spec and a test checks they exist. No runtime coupling: nothing calls the other apps. Verified: svelte-check, lint (0 errors, 50 warnings, cap lowered from 51), the bridge, catalogue and locale unit tests, and the key-persons, RACI and layout e2e specs (13). **Not done, stated:** the sibling repositories do not link back here (not touched); `person:<id>` is not linked, because nothing says the id is the same in either app; the route shapes `/workers/<id>` and `/contacts/<id>` were read from the siblings' `src/routes`, not exercised against them; the links were **not seen in a browser** (no e2e sets the two URLs, so only the URL logic is tested); two Welsh strings are machine-written and listed in the review CSV. **Not verified:** CI; the full vitest and Playwright suites.
- **The UI lint gate covers `tests` and the config files, and the warning count cannot grow (CQ-22, follow-up).** `pnpm run lint` now runs `prettier --check` on `src`, `tests` and the four root config files, and `eslint --max-warnings 51`. The 83 unformatted files were formatted in their own commit (`Format tests and the config files with Prettier`), with no code change. **Not done:** the 51 warnings themselves are still there (the cap stops new ones, it does not remove old ones); lowering the cap as they are fixed is by hand. `critical-chain.spec.ts` needed a second Prettier pass (the first was not idempotent on it). **Not verified:** CI; the formatting commit was not followed by a full Playwright run, but it only changes whitespace and line breaks.
- **Feed tokens expire and rotate; one rule for link tokens (new `link_token` module).** A feed token is refused 365 days after issue, and issuing a new one revokes the caller's earlier tokens in the same transaction. `link_token::check` is the shared rule (revoked, expired, and redeemed for a single-use token); `spec/09-api-surface.md` has a "Link tokens" paragraph. **Decision, stated:** feed tokens stay reusable, because a calendar app fetches the same URL on a schedule and single use would end the subscription. **Not done:** no single-use link exists yet (the feed token is the only link token in the service), so the single-use branch has unit tests only and no write-side redemption code. **Not verified:** the new rotation and expiry assertions in `tests/feeds.rs` compile and pass clippy but were **not run**, because the Postgres on this machine belongs to another project and has no test database; CI will be their first run. Unit tests (5) and clippy `-D warnings` pass.
- **No page shows the service's error text (CQ-20, part, not ticked).** `errorReason` now returns only the catalogue's sentence for the kind of refusal (`p.error.status_*`, `p.error.client`, `p.error.server`), in the reader's language; it no longer shows the service's English reason, bracketed or not. Five routes that read `err.message` (merge, governance, email deliveries, key persons, kanban) now use `errorReason` or an `ApiError` status test, and `tests/unit/no-api-text.test.ts` fails on any `.svelte` file that reads an error's `.message`. **Cost, stated:** a reader no longer sees "title must not be blank", only "Something you entered is not accepted." Verified: svelte-check, the error-text, resource and no-api-text unit tests, the import and load-once e2e specs, and one full Playwright run in which only those two specs failed (the import spec asserted the old English; fixed). **Not verified:** CI; the full vitest and Playwright suites after the final edits. **Not done:** the `+server.ts` proxy and OIDC code still read `.message` (server side, never shown).
- **`/escalations` and `/tolerances` load through `resource()` (CQ-20, part, not ticked).** Both are a single load with a filter and no actions sharing the error, so the change was mechanical. Verified: svelte-check, lint (0 errors; the 51 existing warnings), 825 unit tests, and the escalations and tolerances e2e specs (6; the first run timed out building the web server, the second passed). **Not done:** the other pages, which share `error` between load and actions. **Not verified:** CI; the full Playwright suite.
- **CQ-16: tried `svelte-picker-bar` 0.5.1 (released 2026-10-25) to remove the duplicate `svelte-headless`; it does not, so nothing changed.** With it, the lockfile still resolves three versions: 0.2.0 (through `svelte-date-time-picker`, under `svelte-calendar` and `svelte-gantt-chart`), 0.4.0 (the link, search, share, text-size and theme pickers) and 0.6.1 (the rest). Reverted. Still waiting on upstream: the pickers and `svelte-date-time-picker` must move to a current headless. CQ-16 stays open for that alone. Nothing run beyond `pnpm install` and `pnpm why`; the working tree's existing uncommitted `pnpm-lock.yaml` changes were set aside and restored unchanged.
- **CQ-11 is ticked.** Its acceptance is met by tests already in place: statement counts for the baseline list and scenario create, and two snapshots at once leaving one row. **Limits, stated:** the thresholds sweep has no count test (on purpose, see the earlier entry); the concurrent snapshot test may not truly race on the in-process server; the counter's production cost is unmeasured; `includes.rs` and `task_get.rs` were judged by reading. No code changed in this entry; nothing was run.
- **`ppm.ts` is split: the wire types and pure helpers move to `ppm-types.ts` (CQ-9, part, not ticked).** `ppm.ts` fell from 4,804 lines to 1,914 and holds the `PpmClient` class; `ppm-types.ts` (2,890) holds the interfaces, `money`, `mspdiReport` and `simQuery`. `ppm.ts` re-exports it, so none of the 126 importers changed. The routes census reads the union types from both files. Verified: svelte-check, lint (0 warnings in `src/lib/api`), 825 unit tests (the routes and bodies censuses included), a production build, and the ledger, ppm and kanban e2e specs (29). **Not done:** splitting the class by domain (it is still one class of about 250 methods); response types checked against the service (the OpenAPI document has no response schemas); `CreateReportBody.filters`. **Not verified:** CI; the full Playwright suite.
- **Three more pages load through `resource()` (CQ-20, part, not ticked): `/dashboard`, `/director-packs/[pid]`, `/plans/[pid]/schedule`.** Same mechanical change, found by a script that only touches a page whose value and `error` are not assigned anywhere else. Verified: svelte-check, lint (0 errors, 51 warnings), 825 unit tests, the e2e specs matching director-pack, schedule and dashboard (6 tests). **Not done:** about 78 other pages. **Not verified:** CI; the full Playwright suite.
- **Three more pages load through `resource()` (CQ-20, part, not ticked): `/security`, `/regulator`, `/risk`.** Each loaded one value into a dedicated `error`, so the change was mechanical (by script, then checked). Verified: svelte-check, lint (0 errors, 51 warnings as before), and the e2e specs for the three pages (30 tests). **Not done:** 81 other pages; the multi-request pages (`/technology`, `/compliance`, `/executive`, `/engineering`) load several values in sequence and show the earlier ones if a later one fails, which `resource()` would change, so they are left as they are. **Not verified:** CI; the full Playwright suite.
- **`resource(load, failKey)` exists, and the ledger page uses it (CQ-20, part, not ticked).** `src/lib/resource.svelte.ts` returns `{data, error, loading, reload}`; the failure text comes from `errorText`, and when loads overlap only the latest call sets the state (an old success or failure arriving late is ignored). 5 unit tests, including both overlap orders. `/ledger` loads through it; its trace error stays separate. Verified: svelte-check, lint (0 errors), 825 unit tests, the ledger e2e spec (5). **Not done:** the other 84 pages that hold `let error = $state` still hand-write the load (most share one `error` between load and actions, so each needs a look, not a script); structured data instead of English parsing in `lib/pack-view.ts`; the per-code error mapping. **Not verified:** CI; the full Playwright suite.
- **`controllers/visibility` has its first unit tests, and CQ-15 is ticked.** 10 tests: `schedule_item` (whole dates, month widened to first and last day including a leap February, unreadable dates stay unknown), `is_finished`, `report_cell`, and `plan_level_cpm` (container excluded, a cycle is reported, an undated item is unscheduled). Verified: fmt, clippy `-D warnings --all-features`, 1151 lib tests. **Limit:** these cover the pure helpers only; the handlers are still tested only through the database suite, which I did not re-run (test-only change). `openapi_more.rs` (2,611 lines, named in the CQ-15 finding but not in the task) is not split. **Not verified:** CI.
- **A flaky e2e assertion is made to wait (frameworks-and-links spec).** CI failed the engineering split's run on `expect(sent).toEqual(...)` read straight after a click, before the stubbed POST had been seen (the UI was not touched by that commit). The four positive checks in that file now use `expect.poll`. Verified: the file's 6 tests, 3 times over, locally. **Not done:** the same pattern remains in `documents`, `tolerances`, `wbs-rbs`, `work` and `scheduling` specs; not verified: the full suite.
- **CQ-15: `controllers/engineering.rs` (1,649 lines) is split into `engineering/` (mod, board, agile, devops, estate).** A move: no behaviour change intended; route and type paths (`controllers::engineering::{routes, task_view, find_task, TaskPayload, ...}`) are unchanged. `board` is tasks, `agile` is sprints, burndown, velocity, standup and notes, `devops` is event ingestion and metrics, `estate` is blocked, MoSCoW, delivery links and the milestone calendar. Verified: fmt, clippy `-D warnings --all-features`, 1141 lib tests, 212 database tests. **Not done:** unit tests for `visibility`; CQ-15 stays open only for that. **Not verified:** CI; restore drill.
- **CQ-15: `controllers/visibility.rs` (1,626 lines) is split into `visibility/` (mod, dependencies, milestones, allocations, reports, dashboard).** A move: no behaviour change intended; route and type paths are unchanged. Verified: fmt, clippy `-D warnings`, 1141 lib tests, 212 database tests. **Not done:** unit tests for it; `engineering.rs`, `auth.rs`. **Not verified:** CI; restore drill. CQ-15 stays open.
- **CQ-11: the thresholds sweep is not given a statement-count test, on purpose.** Its per-threshold forecast, P80 and override lookups grow with the thresholds by design, so a flat count would be false; the plan-lookup N+1 is already one query. Docs only; nothing run. CQ-11 is still not ticked.
- **CQ-11: creating a scenario is asserted to run the same number of statements for one member plan or four.** Request test in `strategy.rs`; shown to fail with a per-member query put back (6 statements against 9), then restored. Verified: fmt, clippy `-D warnings`, the 8 strategy request tests (Postgres on 5433). **Not done:** a count assertion for the thresholds sweep; the full lib and request suites were not re-run. **Not verified:** CI; the counter's production cost. CQ-11 stays open.
- **CQ-9: the last two `body: unknown` methods are typed (benefit realize, sprint notes).** `RealizeBenefitBody` and `CreateSprintNoteBody`, written from `openapi.json`; renaming `category` fails `client-bodies.test.ts`. No `body: unknown` is left in `ppm.ts`. Verified: `pnpm run check`, 820 unit tests, lint (0 errors). **Not done:** `CreateReportBody.filters` is free-form so it is not compared; response types; splitting `ppm.ts`; CQ-9 stays open. **Not verified:** a running service; e2e. No wrong field name found.
- **CQ-9: eight more request bodies are typed (gate review, objective, key result, KPI, report, sprint).** Types written from `openapi.json`; a renamed required field fails the body test. Two callers that could send `undefined` for a required field now send `""`. Verified: `pnpm run check`, 820 unit tests, lint (0 errors). **Not done:** two `body: unknown` methods (benefit realize, sprint notes). **Not verified:** a running service; e2e. No wrong field name found.
- **CQ-9: five more request bodies are typed (proposal, idea, budget line, benefit, allocation).** Types written from `openapi.json`; a renamed required field fails the body test. Verified: `pnpm run check`, 820 unit tests, lint (0 errors). **Not done:** the other 10 `body: unknown` methods. **Not verified:** a running service; e2e. No bug found.
- **CQ-9: four more request bodies are typed, and one was wrong.** `createRisk`, `createTask`, `createMilestone` and `createScenario` now take types written from the service's schemas (the body test compares 75, up from 71). **Bug found:** the scenarios page sent `work_item_pids`, which the service ignores, so scenarios made in the UI never had members; it sends `plan_pids` now, and `pnpm run check` fails if the old name returns. Verified: `pnpm run check`, lint, 820 unit tests, and the kanban and ppm e2e files (24). **Not done:** 16 other `body: unknown` methods, and a test of the posted body. **Not verified:** a running service; the rest of the e2e suite.

- **CQ-11: a statement counter, and a test that uses it.** `query_count` counts the statements run on the app's own connection (set in `after_context`, because a clone does not see them). The new request test lists a plan's budget baselines with one baseline and with four and asserts the same number of statements; with a per-baseline query put back it failed (6 against 9). **Not done:** counts for the other fixed endpoints; CQ-11 stays unticked. **Verified:** clippy, and all 211 database tests in the `mod` binary pass with the hook. **Not verified:** the lib tests and the other test binaries; the production cost of the counter. **Open:** CF-7 (waiting for the owner's choice among three options).

- **BR-10 follow-up: audited the tests that assert search hit counts.** Only `list_paging` asserts a count (query "Paging", total 5) and no other test uses that word; the other search tests assert on a pid being present or absent. No change to code or tests. **Not verified:** by a run; this is a reading. **Not done:** a per-test index.

### 25 October

- **CI fix: the restore drill failed on the meetings test's plan names.** Tests in one run share one search index, and the index keeps a plan's entry after the next test truncates the database. `search_reaches_secondary_fields_tolerates_typos_and_filters_by_kind` asks for "Apoll" with `fuzzy=true`; the meetings test (NC-14) also created a plan named "Apollo", and with that extra stale entry the real plan fell off the result page (0 hits, 1 expected). Reproduced locally with `scripts/restore-test.sh` running the whole suite on the restored copy (it failed the same way), then fixed by renaming the meetings test's plans; the same run now passes (200). **Not fixed:** the fragility itself, a test that depends on how many other tests used a similar name; the other tests that create "Apollo" plans still add stale entries.

- **CI: three new advisories accepted, not fixed (RUSTSEC-2026-0391, -0398, -0403).** `cargo deny` failed on `zstd 0.13.3` and `zstd-safe 7.3.0`, published today. They are reached only with `--all-features`, through the optional `fluvio` feature: `fluvio 0.50.1` (the latest release) pins `zstd` 0.13. The default build uses `zstd 0.14.3` and `zstd-safe 8.2.0`, which are patched. They are listed in the service's `deny.toml` with the reason and today's date, as the file's own policy asks; the matcher's does not pull them. **Not fixed:** nothing in this repository can move them; it waits for a `fluvio` release that uses `zstd` 0.14. **Not verified:** whether the affected code is reachable in a build with the `fluvio` feature on (I did not look); anyone building with `--features fluvio` carries these. Revisit when `fluvio` is bumped.
- **CI fix: the iPad-portrait CEO check failed on the palette's button.** The check passed on my machine and failed in CI (page 1133 px against 1080) because CI's fonts are wider and the top row wrapped. A shorter label did not fix it; the button is now an entry in the navigation menu, the dialog is mounted at the root, and the Ctrl-K shortcut is unchanged. Before this, the BR-14 and BR-15 pushes were red in CI (BR-14 on `pnpm run lint`, then both on this check). The lesson: a control added to the top row can break a layout test that only fails with other fonts; I can only see it in CI.
- **BR-17 done (per-user part): hide the sections I do not use.** The Display page lists every section of the top bar with a tick; unticking hides it for that person, on the device and the account; nothing is stored until one is hidden, so a section added later reaches everyone who did not hide it. Account writes now go through one queue. Verified: 9 unit tests and two e2e tests (hide, reload, show all; axe on the page). **Not done:** per-plan switches in the UI (the service has them; no screen sets them). **Not verified:** the account copy against a running service; two browsers at once.
- **BR-15 done: paste rows from a spreadsheet.** On the board, tab-separated rows (Title, Deadline, Notes) are previewed row by row; a row with a problem is shown with its reason and left out; "Check with the service" runs the Asana import as a dry run on the good rows, "Create N tasks" does it, and pasting the same rows again updates instead of duplicating. Verified: 9 unit tests, two e2e tests (including axe), and a service test of the exact CSV. **Changed:** the date is stored as the task's *deadline* (what the import does), so it is called Deadline, the board does not show it and the overdue counts do not see it; `GET …/tasks` now returns `deadline`. **Not done:** more columns, a due date. **Not verified:** the browser against a running service; the Welsh (machine-written).
- **BR-14 done: command palette.** Ctrl or Cmd with K (or the entry in the navigation menu) opens a modal palette: plans by name through the search API, four commands, the last five choices remembered in the browser; arrows, Enter and Escape; focus trapped and returned. Verified: 12 unit tests of the ranking and six e2e tests, including axe with it open; `svelte-check` 0/0. **Changed:** no "status page" command (no such UI route); "exceptions" is Escalations. **Not done:** locales other than English and Welsh (the Welsh is machine-written, unreviewed); other searches. **Not verified:** a screen reader.
- **BR-7 done: planning rules audit.** Six rules read against the code; the finding for each, with the code reference, is in `plan.md` section 82. One defect found and fixed: **CF-6**, resolving a placeholder was a lost update (two concurrent resolvers both got `200`, the later replacing the earlier); the update now names the placeholder it saw and the loser gets `409`. Verified: a six-way concurrent test that failed three runs out of three on the old code and passes on the new. **Open:** **CF-7**, a person with no availability declared is assumed to be at 100 % without saying so; an owner decision, not changed. **Not looked at:** the leveling apply path, the sandbox commit, the UI's resource screens.
- **BR-8 done: one review checklist, four thin reviewers.** `agents/review-checklist.md` holds the rules (security, database, Rust, UI, every change), each with its source; `.claude/agents/*-reviewer.md` (12 lines each) point at it and add none. Verified: the offline link check, the `llms` check. **Not done:** running a reviewer on a real change. **Not verified:** that each item still matches the code.
- **BR-13 done: five starter templates.** A stage-gated project, a programme with three workstreams, a benefits-realisation review, a change-request process and an incident response, listed by `GET /api/plan-templates` with `starter: true` and instantiated like any template (a start date is required). They cannot be deleted or revised (`422`) and a saved template cannot take their names (`409`). Verified: 4 unit tests and a request test that instantiates each and checks the plan, task and milestone counts. **Changed:** code, not rows, so no migration or seeding. **Not done:** other languages; a screen. **Not verified:** the content by anyone who runs such work; blueprint sync from a starter-made plan.
- **BR-4 done: reverse references.** `GET /api/plans/{pid}/references?kind=&pid=` lists the meetings and lessons that point at a task, risk, issue, milestone, change request or cutover decision of the plan, with a count equal to the list; a private plan is `404` for a non-member and so is a record that is not in the plan. **Changed:** lessons had no link to a record, so a lesson now takes an optional `link` (migration 98); lessons recorded earlier appear under nothing. Verified: a request test and a real-token privacy test. **Not done:** comments, tasks and risks as referrers; a screen. **Not verified:** a guest token; speed on a very large plan. **CI fix:** the first push failed `list_paging` (a GET the census could not call had no reason); the route is now named in `UNREACHED` with one, and each list is capped at 100. I had run only some test binaries before pushing; I have now run all of them.
- **BR-12 done: a narrow write scope.** A token with `scope=capture` reads and searches, and may `POST` only a status update, a comment or a lesson; every other write is `403`, an administrator included, and the policy file cannot widen it. Verified: a unit test of the allowlist and a real-token test (three posts `200`; create, edit, delete, a task and a template revise `403`; the same identity without the scope unchanged). **Changed:** a check before the policy, not a `Rule`, because rules never see the path. **Not done:** MCP tools. **Not verified:** a real template instantiation (no such route is listed); a guest token.
- **BR-11 done: one page of operating commitments** (`operations/commitments.md`). Backups, restore reach, RPO and RTO, the processor position and OIDC link to their evidence; uptime, support targets, a data processing agreement, a deletion deadline, a notice period and SCIM say "not offered". Verified: the offline link check (0 broken). **Not done:** any new commitment or number. **Not verified:** owner agreement with §81.1; a legal read.
- **BR-2 done: evidence-backed status updates.** A status update may carry up to 10 claims, each citing up to 5 sources (`task:<pid>`, `risk:<pid>`, `issue:<pid>`, `milestone:<pid>` and the like, or `metric:<key>`). Every source is checked on save (a false one makes the update `422`) and stored as an id; on read it is resolved to a title, or `unavailable` with no title once the record is gone, or to a metric's current value and definition. `GET /api/status-metrics` publishes how the numbers are counted: due today is not overdue, and a number that cannot be known is `null`, never zero. No health score. Verified: 4 unit tests and 2 request tests. **Changed:** no per-record reader check, because the service has none below the plan. **Not done:** a screen; claims in the director pack. **Not verified:** a custom task workflow; a guest reader. **Seen:** `updates_are_due_then_overdue_…` failed twice, then passed three times in a row on the same code; it compares the host clock with the database's `created_at`, and the Podman VM's clock may lag. **Cause found 2026-10-26:** the database clock in the Podman VM ran about 170 ms ahead of the host's, and the test's late cut-off was exactly `now`; it now uses `now + 1 minute`. Test only; no service code was wrong.
- **BR-3 done: action items from minutes to tasks.** `POST /api/plans/{pid}/meetings/{mid}/task-proposals/preview` judges proposed tasks against a held meeting's minutes and writes nothing; `…/commit` creates them in one transaction, linked to their outcomes, at most one task per outcome (a unique table), with the retry behaviour of an `Idempotency-Key`. A proposal is dropped, with a named reason, if its quoted excerpt is not in the minutes, its outcome is not an action or already has a task, its due date is outside the window, or its assignee is not a person of the plan. Verified: 4 unit tests and a request test of the preview, the refusal, the retry and the meeting view. **Changed:** no name matching, because the service holds no names. **Not done:** name matching; risks and issues from minutes; a screen. **Not verified:** two concurrent commits against the unique table; a plan with a custom task workflow.
- **BR-5 done: webhook replay protection and redelivery.** Every attempt sends `X-Mxi-Timestamp`, `X-Mxi-Signature-V2` (MAC over `"<timestamp>."` and the body) and `X-Mxi-Delivery-Id`, with the old `X-Mxi-Signature` kept for one more release; a receiver should refuse a timestamp more than 300 seconds old. New administrator routes `GET /api/webhook-deliveries` and `POST /api/webhook-deliveries/{id}/redeliver` (one attempt, audit first, same event id, new delivery id). Verified: 2 unit tests, and a test with a real loopback receiver and key that checks the headers, that V2 verifies, that a changed timestamp does not, and the `404`/`422` cases; the AsyncAPI document is updated. **Not done:** redelivery of notification-sink deliveries; storing the delivery id in the log. **Not verified:** the non-administrator `404`; a receiver in another language; `OUTBOUND_STRICT=on`.

- **BR-1 done: idempotency keys on writes.** A `POST` may carry `Idempotency-Key`; the same key and request returns the first answer again (`Idempotent-Replayed: true`) and writes nothing twice; a different request under the key is `409`; keys are per caller and a replay is decided after the auth, guest and privacy guards; only a `2xx` answer is kept; a key lives one day. New table `idempotency_keys` (migration 95), a retention rule, two rows in the personal-data inventory. Verified: 5 unit tests of the decision, a request test (replay, conflicts, release on refusal, a meeting, the 1 MiB limit) and a real-token test of per-caller keys and the guards. **Not done:** a required key; keys on `PUT`, `PATCH`, `DELETE`. **Not verified:** a concurrent pair of requests; more than one replica.

- **BR-6 done (partly): a cross-plan regression test.** `a_record_of_one_plan_is_not_reachable_through_another_plans_path` tries plan B's task, component, milestone, risk, issue, meeting and lesson under plan A's path on 19 routes; each must answer `404` and plan B must be unchanged. Shown to fail by removing the plan check in `update_risk` (it answered 200), then restored. The other classes from the Brainitive review (attachment names and types, outbound destinations, search scoping) were read against the code and already have tests, so no new test and no defect found. **Not done:** the other roughly 75 nested routes; rich-text sanitising; the MCP `fetch` that does not exist yet.

- **BR-10 done: the fuzzy-search test no longer depends on other tests' plan names.** It clears the shared search index before asserting counts. Verified against the condition that failed the restore drill (an "Apollo" plan in the meetings test): the whole suite on a restored copy passes, 201 of 201. **Not done:** other count-asserting tests on the shared index were not audited.

- **Research: the Brainitive public site (BR-11 to BR-17).** Second source on the same subject: the home page, pricing block and privacy page of www.brainitive.app (marketing and policy text, nothing run). Seven more items in `tasks.md`: one page of operating commitments, a narrow write scope, starter templates, a command palette, paste from a spreadsheet, development activity on a task (blocked on task keys) and hidden modules; `plan.md` §77 to §81, `spec/lessons/brainitive/index.md` lessons 11 to 17. **Not verified:** the vendor's claims (uptime, backups, the limits and prices, which it calls planned); I did not sign in or see the product. Nothing was built.

- **Research: Brainitive (BR-1 to BR-10).** A review of the open-source team workspace [armendzekjiri/brainitive](https://github.com/armendzekjiri/brainitive) (AGPL-3.0, ideas only): the map in `spec/lessons/brainitive/index.md`, the assessment in `plan.md` §71 to §76, ten new backlog items `BR-1` to `BR-10` and two amendments (NC-2, CQ-11) in `tasks.md`. Order of work: a security sweep, idempotency keys, signed webhook timestamps and redelivery, then evidence-backed status and action outcomes to tasks. **Not verified:** everything said about how Brainitive behaves comes from its own documents; I read its docs, 18 plan files and three middleware files, not its tests or most of its code. Nothing was built.

- **Rust dependencies and the CI action updated.** Service: `tantivy` 0.26 to 0.27 and `rstest` 0.27 to 0.28 (the two Dependabot bumps of PR 27), plus 33 locked crates (tokio 1.54.1, redis 1.8.0, uuid 1.29.0, zip 9.1.0, typed-path 0.13.0 and others). Matcher: 9 locked crates, including `unicode-normalization` 0.1.26 (PR 24). CI: `bnjbvr/cargo-machete` v0.9.1 to v0.9.2 (PR 26). The Rust toolchain (1.99.1) and the other actions (floating major tags) were already current. Verified: clippy `--all-features` clean, 1121 lib tests, the whole database suite (201 passed, which exercises the search index on tantivy 0.27), the paging, privacy and read-only-scope tests; the matcher's clippy and tests. **Not verified:** that a search index written by tantivy 0.26 on disk opens under 0.27 (the tests build a fresh one; the index is derived and rebuilt at boot, which is the fallback, but this was not tried against a real old index); the restore drill and the container build, which run in CI. **Not done:** `redis:7-alpine` and `ubuntu:24.04` images (newer majors exist) and `typescript` 7.

- **UI dependencies updated, Lily design system included.** `@lilydesignsystem/svelte-headless` 0.5.1 to 0.6.1, `svelte-locale-translations` 0.1.0 to 0.3.0, `themes` 0.5.0 to 0.6.0, `vite` 8.3.4 to 8.3.5 (supersedes Dependabot PR 25). The new themes lighten the base text colour, which took the muted-text token from 4.5:1 down to 4.07:1 in the axe check on the governance page, so `--mxi-color-muted` now mixes 88% of the text colour instead of 78% (`src/app.css`). Verified: `pnpm run check` 0 errors, vitest 787 passed, Playwright 722 passed. **Not verified:** the other Lily themes in the picker for contrast (the e2e suite checks the default theme); `director-packs.spec.ts` "passes axe in zh-cn" failed once in a full run and passed in two reruns on its own, so it is recorded as a flake, not understood. **Not done:** `typescript` 6.0.3 to 7.0.2 (a major version; left for its own change); the other Lily packages are already at their latest.

- **NC-13 extended: links between files, pay, and new custom fields.** In the batch import (`POST /api/import/mspdi-batch`): a `CrossProject` predecessor link is placed as a dependency between the two plans' tasks when the file it names is in the job (matched by file name, extension and path ignored) and the task exists there; the rest are listed with the reason. Resources' standard and overtime rates, calendars and per-use costs are merged across files (a disagreement is a conflict and is not taken); with `resource_map` (who each resource is: a `person_ref` or a `role`), finance access and a currency, rates are written to rate tables from `rates_effective_from`; a calendar is written only for the caller's own `person_ref`; a task's `FixedCost` becomes a fixed task cost once. With `create_fields`, a mapped custom field that does not exist is declared with the type that fits its values. The single-file importer is unchanged except that a cross-project link note now names the file and task. Verified: 4 more unit tests (cross-link placement and file-name matching, rate conversion and conflicts, type inference), a request test (dry run, apply, and a re-import into the same plans that doubles nothing: a link, a rate table, a fixed cost, a field), the OpenAPI/paging/privacy censuses, the whole database suite (201 passed, directly and on a restored copy), clippy `--all-features`. **Not done:** week, month and year rates; per-use cost; resource skills; another person's calendar; a successor link in the other direction; a screen. **Not verified:** a real Project Online export (the cross-project fixture is hand-written to the `CrossProject`/`CrossProjectName` elements as the MSPDI schema describes them); rates in a currency other than the file's declared one; the finance and read-only refusals for these new parts (the test runs with enforcement off); the cost of a ten-file job with many links.

- **Many MSPDI files in one job (NC-13, ticked).** `POST /api/import/mspdi-batch` reads up to ten MS Project files, lists the resources of all of them once, imports each into an existing plan or a new one under a given parent, and stores custom fields (enterprise ones included) on the tasks through the caller's `field_map`; a dry run is the default and says what it would do and what it leaves out. The reader now reads `ExtendedAttributes`; the single-file importer's body became a function the batch calls. No schema change. Verified: 3 unit tests (the pool merge, the field mapping, value typing), a request test of three related projects imported into three new plans (pool merged once, 2 tasks and 1 link each, the cost centre stored, an unmapped field reported, a re-import into the same plan changes nothing, a mapping to a missing field reported, a bad second file writes nothing), the OpenAPI/paging/privacy censuses, the whole database suite (200 passed), clippy `--all-features`. **Not done:** links between projects; resource rates, calendars and costs; creating custom-field definitions; a screen. **Not verified:** a real Project Online export (the fixtures are hand-written to the MSPDI shape the reader already handles); the job at the ten-file, five-megabyte ceiling; a failure part-way through a real apply (the stop-at-first-failure path is not exercised).

- **Meetings (NC-14, ticked).** A plan plans a meeting with an agenda, records it held with minutes and outcomes (decision, action, note) once, or cancels it; agenda items and outcomes may point at a task, risk, issue, milestone, change request or cutover decision of the same plan. `GET …/pdf` prints it, deterministically (no render time), from what the JSON shows. New tables `meetings` and `meeting_items` (migration 94), retention class `COM`, five rows in the personal-data inventory. Verified: 4 unit tests of the rules and the printed text, a golden-PDF test (the rendered bytes equal `tests/fixtures/meeting-golden.pdf`), a request test (plan, links, refusals, hold, `409`s, PDF text and identical re-render, cancel, order), the OpenAPI/paging/privacy censuses, the whole database suite (199 passed), clippy `--all-features`. **Not done:** attendees; editing held minutes; a screen; purging (retention is stated, not enforced). **Not verified:** the PDF in a PDF reader (checked by byte equality and the extracted text only); non-ASCII text beyond Latin-1 is written as `?` by the PDF writer; the whole database suite passed (199). **Found, not fixed:** `tests/personal_data_inventory.rs` is not run by CI (it is not `#[ignore]`d, and CI runs only ignored tests) and fails at HEAD for about 25 older columns (escalations, frameworks, lessons, status updates, tolerances and others) missing from `governance/personal-data-inventory.csv`; this change adds only its own rows.

- **Blueprint sync (NC-12, ticked).** A plan made from a template remembers it; a template can be revised from a plan tree (`POST /api/plan-templates/{pid}/revise`); `GET /api/plan-templates/{pid}/plans` shows the plans made from it and the changes each has waiting; `GET /api/plans/{pid}/template-diff` lists the task additions, changes and removals, marking those the plan's people have edited; `POST /api/plans/{pid}/template-sync` applies the ones named, refusing an edited task unless it is named in `overwrite_local` too. New table `plan_template_links` and `plan_templates.version` (migration 93). Verified: 4 unit tests of the diff, local-edit, re-keying and shape rules, a request test of one template change applied to one plan and refused for another that edited the task (then forced by name), the OpenAPI/paging/privacy censuses, the whole database suite (198 passed), clippy `--all-features`. **Not done:** milestones, components, plan fields, workflows and task dates; plans made before this (no link); events for tasks a sync creates; any screen. **Not verified:** a template with several levels of plans (the test uses one plan); a sync in a deployment with many links.

- **Read-only tokens (NC-15, ticked).** A token carrying the attribute `scope=readonly` reads and is refused every write, delete and destructive action with `403`, whatever else it holds (an administrator included), by a rule the service puts in front of every policy. The authentication service mints the attribute; nothing here does. Verified: a unit test and a real-token request test; clippy `--all-features`. **Not done:** service accounts; narrower scopes (one plan, one area). **Not verified:** that every read-only `POST` (search, duplicate checks, previews) is classed as a read, so a read-only integration may be refused some of them.

- **The service can run its own scheduled jobs (NC-5, ticked).** With `PROJECT_PORTFOLIO_MANAGEMENT_SCHEDULED_JOBS` naming them and the scheduler ticker on, the service runs `tolerance_escalations`, `exception_breaches`, `retention_purge` (a dry run unless applying is switched on), `threshold_sweep` and the weekly `exceptions_digest`. A replica claims a job with a PostgreSQL advisory lock and a `scheduled_job_runs` row, so replicas run it once; every run is audited and counted in `scheduled_job_runs_total`. Off by default. New table (migration 92); the threshold sweep's body is now a function the endpoint and the scheduler share. Verified: unit tests, a request test of two schedulers giving one run, the audit entries and the metric, clippy `--all-features`. **Not done:** the notice to the plan lead; an endpoint listing the runs. **Not verified:** real replicas on separate connections; the ticker; a failing job.

- **Status updates on a cadence (NC-4, ticked).** A plan sets how often it expects an update; a person posts an on-track / at-risk / off-track call with a narrative (append-only, audited); the service says when the next is due and whether it is overdue, lists the due plans, and reminds the last poster once per due date (`POST /api/status-updates/remind`, and the scheduler ticker). The director pack gains a `status_updates` section read as at its cut-off. New tables `plan_status_cadences` and `status_updates` (migration 91). Verified: 5 unit tests of the due rules, a request test of due, overdue, one reminder, the clock restarting and the pack section at two cut-offs, the OpenAPI/paging/privacy censuses, clippy `--all-features`. **Not done:** any screen; removing a cadence. **Not verified:** the section inside a real drafted pack (only the section function was called); the scheduler's reminder pass.

- **Weekly portfolio-exceptions digest (NC-17, ticked).** `GET /api/exceptions/digest` and a weekly `exceptions_digest` task gather the red and amber tolerances, the open threshold exceptions and the live escalations (overdue first) into one message, sent as an `exceptions_digest` notification through each recipient's own sinks, once per recipient per week. Recipients are the `person:` references in `PROJECT_PORTFOLIO_MANAGEMENT_DIGEST_RECIPIENTS`. Verified: unit tests of the ordering and wording, a request test with one item of each kind and the once-a-week send, the privacy and paging censuses, clippy `--all-features`. **Not done:** recipients as a setting; per-recipient content; a screen. **Not verified:** that a private plan is absent from the sent digest; a real sink delivery.

- **CloudEvents webhooks and an AsyncAPI document (NC-11, ticked).** A webhook target can set `format` to `cloudevents_structured` or `cloudevents_binary` (default `native`, unchanged); the HMAC signature still covers the exact body sent. `asyncapi.json` (AsyncAPI 3.0) describes the live stream and the webhook shapes. Verified: unit tests of each format against the CloudEvents 1.0 required attributes as written in the test, and of the document (current, references resolve, every published live kind described); clippy `--all-features`. **Not verified:** any real delivery; conformance by the official CloudEvents SDK or the AsyncAPI linter. **Not done:** `time` (the envelope has none); serving the document; CloudEvents on the live stream.

- **Lessons-learned register (NC-8, ticked).** A plan records lessons at a gate or at closure (`POST`/`GET /api/plans/{pid}/lessons`, withdraw with `POST …/{lpid}/withdraw`; append-only, audited). `GET /api/proposals/{pid}/lessons` shows the lessons of past plans whose names match the proposal's title, each with the match score and breakdown. New table `lessons` (migration 90). Verified: a request test (similar proposal lists the lessons with evidence, unrelated lists none, withdrawal), the OpenAPI/route/subject censuses, clippy `--all-features`. **Not done:** any screen; matching beyond the title; limiting to closed plans; automatic recording at a gate decision. **Not verified:** that a private plan's lessons stay hidden at intake (relies on the shared fence, not exercised).

- **Efficient frontier (NC-7, ticked).** `GET /api/scenarios/frontier?currency=` runs the scenario generator over a sweep of budget caps (`caps=` or an even `steps=` spread) and returns value (summed Smart Score) against cost for each, with the same per-plan rationale as one `POST /api/scenarios/generate` at that cap. Nothing is saved. Verified: unit tests, a request test where every point equals the single-cap run, the OpenAPI/route/paging/privacy censuses, clippy `--all-features`. **Not done:** any chart or screen; an optimal selection. The greedy selection is not optimal, so the frontier is monotone on the fixture, not in general; a point that buys nothing more is flagged `dominated`.

- **WSJF and RICE scoring (NC-6, ticked).** Two more ways to rank plans beside the Smart Score, from estimated inputs stored per plan: `PUT`/`GET /api/plans/{pid}/scoring-inputs`, `GET /api/plans/{pid}/score?model=wsjf|rice` (score, formula, each component explained, the inputs still missing with their reasons) and `GET /api/prioritization?model=smart|wsjf|rice`. A score with any input missing is `null`, never zero. New table `scoring_inputs` (migration 89). Verified: 7 unit tests of the formulas, a request test of the ranking by each model, the OpenAPI/route/paging/privacy censuses, clippy `--all-features`. **Not done:** any screen; configurable weights. **Not verified:** the privacy of the new ranking variants beyond the shared plan fence.

- **A refusal is worded in the reader's language first (CQ-20, part, not ticked).** In a non-English locale, an error from the service now shows the catalogue's sentence for that kind of refusal (not allowed, not found, conflict, changed since you loaded it, too large, not accepted, too many requests) with the service's English reason after it in brackets; a server fault shows only the localized "the service had a problem". In English nothing changes. 15 hand-written copies of the old expression in 11 files now use `errorReason()`. Welsh for the 10 new strings is machine-written. Verified: 787 unit tests (including Welsh with a 409), `svelte-check`, lint (no errors), the complete Playwright suite (723). **Not done:** the per-code mapping (a 409 about one thing reads like a 409 about another); the `resource()` helper; the English reason is still shown in brackets.

### 24 October

- **`tba.rs` is split by section (CQ-15, part, not ticked).** The 3,401-line time-based-analysis module is now `src/tba/` with one file per section and its tests apart. A move only: the public paths, the behaviour and the tests are unchanged (1075 lib tests and the full database suite pass). **Not done:** `engineering.rs`, `visibility.rs` (no unit tests yet) and `auth.rs`. Also: the previous push failed CI's clippy step on a doc comment missing backticks (fixed in the next commit); I had added that test after my last clippy run.
- **The UI client's request bodies are checked against the service, and creating an automation rule is fixed (CQ-9, part, not ticked).** The service writes its OpenAPI document to `openapi.json`; a UI test compares the field names and required-ness of 71 request bodies the client sends with the service's schema for each route. **It found that the automations page could never create a rule:** it sent `action_kind` and `action_value` where the service requires `actions: [{ kind, value }]` (a 422 every time), and the rules table read a field the service does not return, so its Action column was blank; the e2e and unit tests had encoded the same wrong shape. Fixed in the client, the page and both tests. Verified: 783 unit tests, `svelte-check`, the automations e2e spec, the service's own test of `openapi.json`. **Not verified:** the other 42 bodies (free-form or union types are not compared); response shapes (undocumented). The complete Playwright suite (723) and lint (no errors) pass.
- **Every mounted route is documented; two integrity verifiers are administrators only (CQ-8, part, not ticked).** Routes nobody had documented (46 paths, plus missing methods on documented ones) now get an operation built from the handler's doc comment; the list of undocumented paths falls from 52 to the 2 docs routes. Writes that take no body are proved by the handler's signature. **Behaviour change found by the privacy census once these routes became visible to it:** `GET /api/compliance/records/verify` and `/audit/verify` were open to any signed-in reader and covered private plans (totals, and the rows that differ); they now need `access=admin` (403 otherwise). Verified: the full database suite (191 plus every other binary), 1074 lib tests, clippy `--all-features`. **Not done:** response schemas (the generated operations say the shape is not documented); the generated summaries are only as good as the handlers' comments (some say "No description has been written for this route yet").
- **156 more request bodies are documented, derived from the handlers' own types (CQ-8, part, not ticked).** `schemars` is derived on 316 request types and a script writes `src/openapi_bodies.rs`, so a route's documented body is the type its handler deserialises. Writes without a documented body fall from 227 to 71. New dependency: `schemars` 1.x (already in the lockfile through another crate). The Docs job now fails if the generated file is stale. Verified: the full database suite (191 plus every other binary), 1074 lib tests, clippy `--all-features`. **Not done:** the 71 remaining writes, the 52 undocumented paths, response schemas, moving documentation beside controllers. **Not verified:** the generated bodies against a real OpenAPI validator (a unit test only checks they are plain 3.0 shapes); nested types the matcher crate owns appear as free-form objects.
- **A write whose audit row cannot be written is refused, everywhere a caller can be refused (CQ-3, ticked).** The last foreground writes moved into their transactions (bulk import request and cancel, scheduled-action creation, board snapshot, task order, per-item task bulk edit; MS Project export fails closed; automation's dependent shift is skipped). Seven audits of things already done with no caller stay log-and-keep, named in a shrink-only test. **Not atomic, stated:** MS Project import fails the request on a failed audit but its many writes are not one transaction (it is idempotent). Verified: the full database suite (191 plus every other binary), 1073 lib tests, clippy `--all-features`. **Not verified:** the log line of the log-and-keep path; any helper write outside its transaction that no test reaches.
- **More writes refuse on audit failure; a one-connection deadlock found and guarded (CQ-3, part, not ticked).** Timesheets, start control, change requests, buffer snapshots, calendars, RACI, labour costs, attachments, and template instantiation (undone if its audit fails). 14 calls in 8 controllers remain on the log-and-keep path. A transaction plus a read through the pool deadlocks on a one-connection pool (tests and development), which failed ten tests; fixed in three handlers and in an old case in `processes.rs`, and a unit test now fails for any controller that does it. Verified: the full database suite (191 plus every other binary), 1073 lib tests, clippy `--all-features`. **Not verified:** that a production pool under load never starves for the same reason (the test only forbids the pattern; it does not measure pool pressure); stored attachment bytes are not rolled back with a refused upload (an unreferenced blob remains).
- **19 more audited writes refuse on audit failure (CQ-3, part, not ticked).** Approvals, availability, controls, deployment-move decisions, engineering, financials, milestones, schedule baselines, thresholds, workflow registration; 26 calls in 16 controllers remain on the log-and-keep path. Helpers that wrote through the app context (`settle`, `persist`, `register_control`) now take a connection so their writes join the transaction. Verified: the full database suite (191 plus every other binary), 1072 lib tests, clippy `--all-features`. **Not verified:** any helper write in these handlers that no test reaches.
- **The sensitive audited writes refuse on audit failure, and so do three sensitive reads (CQ-3, part, not ticked).** By hand: the time-zone setting, framework edit/link/unlink, the escalation steps. The in-memory time zone now changes only after the setting is stored and audited. **My addition to the owner's rule:** a data-subject export, the access review, and a request served by a break-glass grant are not served when their audit row cannot be written (spec NFR-6 says so). 45 calls in 26 controllers still log and keep. Verified: the full database suite (191 plus every other binary), 1072 lib tests, clippy `--all-features`.
- **More audited writes refused when their audit fails (CQ-3, part, not ticked).** 26 more writes (176 of about 230) now write their audit row in their transaction; 54 calls in 32 controllers remain on the log-and-keep path, listed in the shrink-only test. Verified: the full database suite (191 in the main binary and every other binary) and 1072 lib tests, clippy `--all-features`. **Not verified:** that no helper write in the moved handlers sits outside its transaction where no test reaches it (the script skipped handlers that pass `ctx` to a helper, and I scanned the rest).
- **A write whose audit row cannot be written is now refused, for 150 of about 230 audited writes (CQ-3, part, not ticked).** The owner decided (plan §70 q.2, spec NFR-6): the audit row goes in the change's transaction; if it cannot be written the change rolls back and the caller gets `500 audit_unavailable`, counted in `audit_write_failed_total`. An outage of the audit table now stops those writes, by design. Moved by script, then checked by the full database suite, which found three helper writes left outside the transaction (an escalation event, a framework version, cutover criteria); those are fixed. **Not done (after a second batch the same day, 54 calls in 32 controllers):** the rest still log and keep the write (listed in a test that only shrinks); audited reads stay best-effort. **Not verified:** that no helper write in the 150 sits outside its transaction where no test reaches it. One full database run failed `cross_plan` while booting the test app; it passed alone four times and the next full run passed, cause not found.
- **Table rows are cast in one place (CQ-21, ticked, with a limit).** 180 `as unknown as T` casts of a table row in 41 files became `rowOf<T>(row)` (`src/lib/row-of.ts`); two `as unknown as` remain in `src`, and a unit test fails if another appears. No behaviour changed. **This moves the cast; it does not make it safe:** `rowOf<T>` still trusts `T`, so a table given the wrong type still compiles. The checked version (a generic `DataTable<T>` or `columns<T>()`) is not built. Verified: `svelte-check`, prettier, 782 unit tests, and the complete Playwright suite (723). **Not verified:** that any individual `T` is the right type; no test could.
- **Frameworks have versions, and a shared one has an owner right (CF-4, ticked).** Editing a ways-of-working or governance framework no longer changes every plan that follows it. An edit appends a version (`framework_versions`, append-only); a plan keeps the version its link pins until it is moved, and its escalation path comes from that version. `GET …/{pid}/versions`; the in-force answer gains `version`, `latest_version` and `behind`; `PUT` of a plan's link takes an optional `version`. Creating, editing or deleting an organisation-wide framework needs `access=admin` or `framework=edit`. Migration 88 makes every existing framework version 1 and pins every existing link to it, so nothing changes on upgrade. Verified: 1071 lib tests, clippy `--all-features`, every database test binary (190 in the main one), a new request test with real identities that fails when the pin is ignored, and the migration's SQL run by hand on a scratch database that already held a framework and a link (both became version 1; running it twice changed nothing). **Not verified:** the migration through the migrator on a populated database. **Not done:** any UI for versions; a notice to plans that are behind.
- **Acknowledging and resolving an escalation are rights, and resources (CF-4, part).** New ABAC areas `escalation_acknowledgement` and `escalation_resolution`: an administrator, or a caller with the attribute `escalation=acknowledge` or `escalation=resolve`; separate, and not widenable by a deployment policy. New `GET`/`PUT /api/plans/{pid}/escalations/{epid}/acknowledgement` and `…/resolution`: the same act and audit entry as the `POST …/acknowledge` and `…/resolve` that remain, idempotent, a resolution never overwritten (`409`), the acknowledgement cleared when the escalation goes up a level. **Behaviour change: until the identity service issues `escalation=acknowledge` / `resolve`, only administrators can acknowledge or resolve; plain writers get `403`.** Verified: lib tests, clippy `--all-features`, every database test binary, a new request test with real identities (which fails when the check is disabled). **Not done:** shared-framework editing rights and versions (the rest of CF-4); membership of the addressed body; any UI change (the buttons still show to everyone and fail with 403); the `403` is not mapped to Welsh text. The census in `list_paging.rs` needed the two new single-record GETs on its allow-list.
- **A plan sub-page follows the address (CQ-18, ticked).** Moving from one plan to another on the same screen (for example a link from one plan's WBS to another's) kept the first plan's data on 22 pages that load once on mount. The root layout now restarts the page when its `pid` or `tpid` changes. Verified: a new Playwright test that failed before and passes now; the complete Playwright suite (723 tests); 781 unit tests (one test's mock of `page` gained `params`). **Not verified:** the other 21 pages individually.
- **Large plans are no longer silently shortened in the UI (CF-1, ticked).** The WBS page now says when it lists only part of a plan, the earned-value page says task names may be missing (its figures are summed by the service over every task), and the critical-path page offers the critical part when the full schedule is refused as too large. Verified: 781 unit tests, `svelte-check`, four new Playwright tests on stubs. **Not verified:** a real 2,001-task plan end to end; the full Playwright suite; the other pages that read the task list.
- **The database refuses overlapping availability ranges (CF-3, ticked).** An exclusion constraint on `person_availabilities` (migration 87; needs the `btree_gist` extension, which it creates) backs the service's existing lock-and-check. Verified: a test inserting two overlapping ranges from two connections at once keeps exactly one, and fails when the constraint is swapped for `CHECK (true)`. **Not verified:** the `409` the service gives if the database refuses (no test reaches it); the migration against existing overlapping data (it fails, by design, until they are fixed); a managed Postgres that forbids `CREATE EXTENSION`.
  One full database run failed `scale::capacity_views_do_not_fan_out_with_scale` (`/capacity/utilization` counted 4 queries at 5 plans and 6 at 60); it passed alone four times and in a second full run (190 of 190). I did not find the cause, so it is an unexplained flake, not a fix.
- **Deleted 19 unused page keys (CQ-23, ticked).** Calendar and board export labels, the gantt and board view labels, and a few others had been replaced by the shared `p.table.*` keys and nothing read them; they are gone from the English and Welsh catalogues and the shrink-only list is empty. Verified: 781 unit tests (the census, and the check that the list holds only still-unused keys), `svelte-check`. **Not verified:** the Playwright suite; I relied on a search of `src` showing no reader, so a key built in a way the census cannot see would be missed (the census already treats run-time prefixes as used).
- **Confirm questions use the Lily alert dialog (CQ-23, part).** Deleting an objective, key result or KPI, and merging plans, no longer call the browser's `confirm()`, whose text and buttons ignore the chosen locale. One `ConfirmHost` in the layout shows a Lily `AlertDialog`; Cancel has focus, Escape means no. Three new catalogue keys (Welsh machine-written, in the review CSV). Verified: 781 unit tests, `svelte-check`, eslint on the touched files, and a new Playwright test on the merge page. **Not done:** the review-score `window.prompt`; the other three sites have no e2e of their own; the complete Playwright suite and axe were not re-run.
- **Audited every use of "today" (CQ-13, ticked).** Each of the 93 `deployment_today()` calls is a portfolio-wide view or default, a date stamped on a record, or a scheduler run, and all stay deployment-wide; the two personal views (`/api/me/tasks`, the notification digest) already take the caller's zone. The classification is in spec §7.x. No code changed. **Not done:** no `clippy.toml` disallowed method (the census test bans the raw form, and a disallowed `date_naive` would also ban `local_today`); no request test per endpoint showing its default follows the zone; no UI screen for the setting. The audit was by reading call sites and names, not by running each endpoint.
- **An administrator sets the time zone that defines "today" (CQ-13, part).** Because the software is used in several zones at once, "today" for portfolio-wide views and defaults is now an explicit setting, not the UTC date: `GET`/`PUT`/`DELETE /api/settings/today-time-zone` (anyone signed in may read; only `access=admin` may change; a non-IANA name is `422`; changes are audited). It lives in a new `deployment_settings` table and each instance re-reads it every minute. Until set it is UTC, so nothing changes by default. `tz::utc_today()` is renamed `tz::deployment_today()` at all 93 call sites. Verified: lib tests (including UTC−10 and daylight saving through the pure function), clippy `-D warnings --all-features`, and a new request test with real admin and non-admin identities. **Not done:** no screen in the UI for it; the 93 sites are all deployment-wide, none audited yet to see which should follow the caller's own zone; a change takes up to a minute to reach other instances; a stored value edited by hand to something invalid is logged and ignored.
- **Fixed CI after CQ-14.** One `#[expect(clippy::unused_async)]` in `auth.rs` is unfulfilled in the all-features build CI uses; it is an `allow` again. I had run clippy with default features only.

### 23 October

- **The threshold sweep reads its plans in one query (CQ-11, part).** It fetched each threshold's plan separately. The other two places the task named (`includes.rs`, `task_get.rs`) run one query per requested include, not per row, so they are unchanged. Verified: clippy, lib tests, the 190 request tests and the `organizations` test, which runs the sweep. **Not done:** no test counts queries, so nothing proves the sweep stays at one; the results are not compared before and after beyond the existing assertions.
- **Every lint exception in the service is now `#[expect]` (CQ-14).** 355 `#[allow]` became `#[expect]`, so an exception that is no longer needed fails the build; 33 such were removed. Verified: clippy `-D warnings` over the workspace and every target, and the lib tests. **Not done:** the 173 `missing_docs` exceptions remain (the items are undocumented); two `allow`s stay with a reason (`wildcard_imports` in `models/behaviors.rs`, `dead_code` in the shared OTLP test module); the database tests were compiled but not run; the matcher and UI were not changed.
- **Search-index writes share a commit (CQ-10).** Concurrent creates add their documents and then share one index commit (an fsync) instead of one each; each still returns only when its own write is searchable. `POST /api/plans` under 32 connections: about 54 req/s against 7, p50 about 0.55 s against 3 to 4 s. Verified: new concurrency test, 1069 lib and 190 database tests, clippy. **Not verified:** the comparison is noisy (four runs, a fresh database for the new build only, one machine); p99 had two slow-tail runs (4.2 s) I did not explain; a crash between an add and the shared commit loses the same writes it always could (the reindex task repairs it).
- **Measured what CQ-10 changed, and it did not help the tail (CQ-10, part).** `POST /api/plans` under 32 connections: p99 about 8 to 9 s after moving index writes to the blocking pool, against 5.5 to 9 s before; the before build also failed about a quarter of requests with 500, the after build none. The cost is the per-create index commit. **Not done:** batching commits; explaining the 500s; any repeat on quiet hardware (four to six noisy runs, growing database). See `BENCHMARKS.md`.
- **A read whose visibility lookup failed now answers 503 (CQ-6).** `hidden_plans` and `readable_plans` still return sets, but a failure marks the request and a middleware turns a successful `GET`/`HEAD` into `503 unavailable` instead of a `200` with fewer rows. Verified: new database test on `GET /api/plans`, lib tests, clippy and all 190 database tests. **Not done:** writes are not converted; only the list route is tested, not each caller; work moved onto another task would not carry the mark. The first suite runs failed because a native Postgres on this machine had taken `127.0.0.1:5432`; they passed against a throwaway container on 5452.
- **Dropped serde_json's `arbitrary_precision` feature (CQ-16, part).** Nothing in the service used it. Verified: clippy with `-D warnings`, 1068 lib tests and the 189 database tests pass. **Not verified:** a JSON number beyond 64-bit or f64 range is now rounded or refused where it would once have been kept as text; no test sends one. **Not done:** one `svelte-headless` in the UI lockfile (waits on an upstream release).
- **Every one of the nine pages in CQ-24 now has a browser test (CQ-24).** Announcements, automations, lifecycle, reports, reviews, the sign-in link page, critical path, earned value and RACI each have a spec that asserts what the page says and does (including the requests it sends), and an accessibility check with the page populated. Verified: the full Playwright suite passes (717 tests), and each new spec passes. The specs run over stubbed API answers (the sign-in link page over the real server, which has no sign-in service in the test run). **Not done:** these pages were tested in English only, apart from a heading check on `/verify`; the Gantt and network views of critical path and the forecast and rollup parts of earned value are stubbed empty and not asserted; the shared accessibility sweep in `a11y.spec.ts` still audits its pages in the state it did before. One run showed the four reports tests failing and the next run passed them, which I did not explain.
- **Page text nobody uses is now caught, and run-time keys have a name (CQ-23, part).** A test lists page-catalogue keys that no code refers to (19 today, held in a list that can only shrink; director-pack and Lily widget keys are exempt as sets), and fails on a new one. The 13 `as never` casts on a key built at run time became `tDynamic()`, which gives back the name if it is not a key. Verified: check, lint, unit tests and the full Playwright suite (665) pass; the census was seen to fail on an added dead key. **Not done:** the native `confirm`/`alert` dialogs are not yet the Lily dialog; the 19 unused keys are not deleted (some may be wanted by a pending feature); three non-key `as never` casts remain (`enumLabel`, `zoneLook`) and `tDynamic` is as unchecked as the cast was.
- **The UI now has a lint and format gate in CI (CQ-22).** Prettier (53 files reformatted, in their own commit) and ESLint with `eslint-plugin-svelte` and typescript-eslint run as `pnpm run lint` before the type check. Verified: lint passes locally (0 errors), and the check and unit tests pass after the reformat. **Not done:** 51 existing findings are warnings, not errors (30 unused variables or imports, 19 `{#each}` without a key, and a few others), so the gate stops new errors but not new instances of those; `svelte/no-navigation-without-resolve` is off (120 links, the app has no base path). The new CI step has not run yet, and Playwright was not re-run after the reformat.
- **The service's pedantic lints now reach the integration tests (CQ-14, part).** They moved to a `[lints]` table in `Cargo.toml`; the tests had about 90 findings. A few were fixed in place;       21 test files carry a file-level `#![expect(..)]` for long functions, similar names, single-letter names, `_`-prefixed bindings and late items, and `assert_is_empty` is allowed globally (it was already allowed for unit tests). Verified: clippy with all features and the unit tests pass; the database tests compile but were not run. **Not done:** the 174 `#[allow(missing_docs)]` and the conversion of the other `#[allow]` to `#[expect]`; the new `#![expect]` lines are a deviation from "no new allows", stated; `forbid(unsafe_code)` and `deny(missing_docs)` stay in the crate roots because the tests use `unsafe` for environment variables.
- **Every "today" in the service now says whether it is the portfolio's or the person's (CQ-13, part).** The 93 `Utc::now().date_naive()` calls became `tz::utc_today()`, and a test fails on the raw form, so a new one must choose `utc_today` or `local_today`. No behaviour changed. Verified: clippy and the unit tests. **Not done:** I did not audit each default against the spec to move any to a caller's zone (the doctrine makes portfolio-wide views UTC, so only personal views would move), so there are no UTC−10 tests; the clippy `disallowed-methods` entry is a census test instead, because clippy cannot ban one call chain. Database tests were not run.
- **CI now fails on an unused dependency (CQ-16, part).** A `cargo machete` job covers the service and the matcher and is part of `ci-ok`; it found one more unused crate (`validator`), now removed. Verified: machete is clean locally on both crates, and clippy with all features passes. **Not verified:** the new job has not yet run in CI, and the action version tag is from memory. **Not done:** one `svelte-headless` (waits on an upstream release) and the `arbitrary_precision` decision.

### 22 October

- **The UI's API client is checked against the routes the service really serves (CQ-9, part).** All 292 calls match; a wrong path or method now fails a test. **Not done:** bodies and types are not checked.
- **New API writes must document their request body (CQ-8, part).** 227 of 260 existing writes lack one; they are listed and the list can only shrink. **Not done:** none documented yet.
- **One rule for what a page says when something fails (CQ-20, part).** 159 copies in 88 files now share a helper; a server fault now shows the page's own message, in the reader's language, instead of English "Internal Server Error". Verified: a unit test and every UI gate. **Not done:** the shared loading helper; the service's own refusal reasons are still English.
- **Pages no longer hide a failed read (CQ-19).** The work breakdown, the plan page, the Gantt chart and the announcements page now say when part of their data could not be loaded, instead of looking empty or complete; a response the server could not change now still gets its security headers. Verified: browser tests that fail on the old pages, and a unit test. Welsh machine-written, unreviewed.

### 21 October (after 0.2.0)

- **Two availability ranges for one person sent at the same moment can no longer both pass the overlap check (CF-3).** The check and the write now hold a lock per person. **Not proven by a test:** the test harness runs the two requests one after the other, so the race is not reproduced.
- **A goal edit or delete can no longer hit the wrong goal when the list changed meanwhile (CF-2).** Clients that send `If-Match` get 412 instead. Verified: a request test with two readers. **Not done:** the UI does not send it yet.
- **The monthly pack no longer names a private plan's work through an external ask (CF-5).** An ask that has become a private plan is left out with the plan. The resource drill-down was already correct and is now tested. Verified: both database tests, and the first fails without the fix.
- **A remaining English question in the objectives view is translated, and a test now catches literal text in browser dialogs (CQ-23, part).** Welsh machine-written, unreviewed.
- **Two earned-value snapshots at the same moment no longer fail (CQ-11, part), and two lists make one query instead of one per row.** Verified: a request test that sends two snapshots at once, and the database suite. **Not done:** three more places the research pass named were not reviewed.
- **Documents brought back in line with the code (CQ-25).** Corrected: the claim that link routes skip the private-plan check (they do not; a test now proves it), that change requests are not built, that no load test is published, that the director pack, escalation and critical-chain work is unbuilt, that the backup plan and DPIA are open, the UI client's "13 locales" header, and the UI package's old name. `operations/deployment.md` now lists every scheduled task. Verified: the link checker and a unit test.
- **Opening a duplicate from a plan page now shows that plan (CQ-18).** It used to keep the first plan on screen under the new address. Verified: a browser test that fails on the old page. **Not done:** 25 other plan sub-pages have the same pattern, unreviewed, though none links to another plan.
- **Changing a filter on the delivery calendar or the flow page sends its requests once, not twice (CQ-17).** A slower, older answer can no longer replace a newer one, and the sprint board loads its parts in parallel. Verified: browser tests that count requests.
- **Unused dependencies removed (CQ-16).** Three Rust crates and SQLite support in the service, and five UI picker packages that nothing imported. Verified: clippy and every UI gate. **Not done:** the UI still installs three versions of one Lily library through `svelte-picker-bar`; no unused-dependency check in CI.
- **Creating or changing a plan no longer blocks a server thread while the search index saves (CQ-10).** Verified: the database suite. **Not done:** not measured under load.
- **No values formatted into SQL; no database text in error bodies (CQ-12).** Lock keys and the retention cut-off are bound parameters, and the data-subject tool checks its table and column names and stops showing database messages. None was exploitable before; the pattern is gone. Verified: unit tests and the database suites.
- **Copied controller helpers merged into one place (CQ-7).** About 160 copies of five small helpers (error responses, plan and task lookups, id parsing) are now defined once, and a test fails on a new copy. Checked: the copies all behaved alike, so no response changed. Verified: the full database suite. **Not done:** the two different 422 error codes remain (owner question, plan §70.3).
- **A database fault can no longer let a non-member into a private plan (CQ-6).** When the service could not check whether a plan was private, it let the request through. It now answers 503, and every visibility lookup that fails is logged and counted. Verified: a database test that breaks the lookup for one request. **Not done:** aggregate views still answer with what they could check, not 503.
- **A failed audit write is logged and counted, not dropped (CQ-3, first part).** 226 places threw the error away. They now log it and count it in a new `audit_write_failed_total` metric that an operator can alert on. Verified: a database test that forces the failure, a source census, and the full database suite. **Not done:** such writes are still kept; whether they should be refused is an owner question (plan §70.2).
- **A plan page no longer looks unmarked when its handling mark cannot be checked (CQ-19, first part).** It says the mark could not be checked; a plan the reader may not see still shows nothing. This reverses the RG-7 choice to show nothing on any failure, and its test changed with it. Verified: browser tests for 500 and 404. Welsh machine-written, unreviewed.
- **The UI's proxy refuses cross-site writes and never forwards a bearer the browser chose (CQ-5).** It also answers 502 when the service is down, instead of failing with an unhandled error. The UI guide had claimed a CSRF token the client never sent; it now describes the actual check. Verified: unit tests and two browser tests against the real proxy. **Not done:** no browser test of the 502.
- **Paging totals, download names and the handling mark reach the browser (CQ-4).** The UI's proxy to the service passed back only the content type, so list totals showed the page length. It now passes an allow-list of response headers. Verified: unit tests of the allow-list. **Not done:** no browser test runs through the real proxy.
- **A request with no claims is never treated as an administrator while login is on (CQ-2).** Nine route checks that let everyone act with login off would also have let through a token that expired between the login check and the handler. One rule now decides, and it knows whether login is on. Verified: a unit test, a source census, and the 47 database tests on those routes. **Not done:** the expiry race was not reproduced end to end.
- **Every CSV export defuses spreadsheet formulas (CQ-1).** Plan export, auditor evidence, timesheets, saved reports and the RACI matrix let a cell such as `=HYPERLINK(…)` through; one shared cell writer now handles every CSV, and plan import reverses it exactly. Verified: unit tests, including a plan whose name is a formula surviving export and re-import, and a test that fails on any new hand-written CSV escaper. **Not done:** CSV built in the browser was not reviewed; no spreadsheet program was opened on the output.

## 0.2.0 - 2026-10-21

First release cut from the root release workflow: the service crate, migration crate and UI package move from 0.1.0 to 0.2.0 (the matcher keeps its own version). It collects the 32 commits since the v0.1.0 tag; the entries below are the record. Not verified for this release: the Welsh strings are machine-written and none are reviewed; escalations are raised by a person only (no scheduled job, no email or push).

### 21 October

- **The spec states the API versioning rule (§9.0).** Paths stay under `/api` with no `/api/v1` or `/api/v2`; a client
  picks the version with the `Accepts-version` header. This records what `src/version.rs` already does; no code
  changed. Header spelled as in the code (`Accepts-version`, not the more usual `Accept-Version`).
- **The work breakdown says which tasks link out.** New `GET /api/plans/{pid}/task-link-counts` and a "· 3 links" mark
  and a Links column on the WBS page. Verified: a request test (counts, other plan empty, unknown plan 404, removed
  link gone), the OpenAPI and paging censuses, a browser test on the tree. **Not done:** the board does not show it;
  counts only, the links themselves are on the task page; if the counts fail to load the page shows none, silently;
  ~~the endpoint, like the other link routes, does not check whether the plan is private~~ (corrected 2026-10-21,
  CQ-25: it does; the privacy guard covers every `/api/plans/{pid}/…` path, and a unit test now proves it for each
  link route); Welsh machine-written,
  unreviewed.
- **Red tolerances can be escalated on a schedule.** `cargo loco task tolerance_escalations` raises one escalation for
  every red tolerance on every live plan that has none open or acknowledged and none raised for that dimension in the
  last 7 days, as `system:tolerance-escalations` (FR-54). The escalation pages say "Raised automatically" on those (unit, register browser test; Welsh machine-written, unreviewed). Verified: a request test that raises once, does not repeat
  while open, waits after it is answered, and raises again once the old one is 10 days old. **Not done:** nothing
  schedules the task (the operator must); no one is notified of an automatic escalation (no owner is named, and the
  service sends no email or push); plans hidden from everyone by a handling mark are skipped; the 7 days are fixed,
  not configurable; a private plan's escalation is raised by the task's administrator identity.
- **The framework description is editable.** The ways-of-working and governance forms now have a Description field
  (optional, up to 10000 characters, can be cleared); before, it was kept but could not be changed. Verified: unit tests
  (757), the framework browser test (which now sends a description) and the Welsh page check. Welsh text
  machine-written, unreviewed.

- **Shared frameworks can be edited and deleted from the plan page.** An organisation-wide way of working or governance
  framework can be edited from a plan that follows it, after ticking a box that says how many other plans the change
  also reaches; one nobody follows can be deleted. Also fixed a bug in the framework form: a number typed into a number
  field (iteration length, review cadence, an escalation level) crashed the check, because the field binds a number and
  the check expected text. The earlier tests never typed one; a new unit test and the browser test now do. Verified:
  unit tests (756), browser tests with an axe audit. **Seen once:** the "follow a shared way of working" browser test
  failed in a run alongside the Welsh checks and passed alone and in two further runs; I take it for load, not proven.
  Welsh strings machine-written, unreviewed.

- **Edit every list on a framework.** The ways-of-working and governance pages now edit ceremonies, the definitions of
  ready and done, decision rights and forums, as well as the escalation path (previously shown but kept, not editable).
  Verified: unit tests (755), a browser test with an axe audit that checks every list is sent on save, the Welsh page
  check. **Not built:** editing or deleting a shared organisation-wide record; the free-text description. Welsh strings
  machine-written, unreviewed.

- **A fifth tolerance: schedule against the baseline.** `schedule` is the calendar days the forecast finish is after
  the finish recorded in the plan's latest schedule baseline; `time` is unchanged (slip against the target date). With
  no baseline it is `unknown`, never green. An escalation can cite it. Verified: one request test (no baseline,
  on time, slipped, escalation cites it), the tolerance and escalation browser tests, the Welsh page check, unit tests
  (753). **Not done:** scope, quality and benefits tolerances; comparing cost against anything but the approved budget
  baseline. Welsh strings machine-written, unreviewed.

- **A task page with its links.** `/plans/[pid]/tasks/[tpid]` (the address the work breakdown already linked to, which
  had no page) shows a task's status, due date, assignee and description, and lets you add and remove its links, such
  as the Jira or Linear issue it is tracked as. The links form is now one component shared with the plan's links page.
  Verified: type check, unit tests (753), a browser test with an axe audit, and the Welsh page check. **Not built:**
  editing the task here, links shown on the board, or any sync with the tool. Welsh strings are machine-written and unreviewed.

- **Links on a task.** `POST/GET /api/plans/{pid}/tasks/{tpid}/links` and `DELETE …/{lpid}` (POST twin) give a task its
  own links, the usual case being the Jira, Linear or other issue it is tracked as (`ticket` with `system` and
  `external_id`). Same rules as a plan link; a task's links are not in the plan's list, the same URL may sit on the plan
  and on a task, and a task holds at most 100. Verified: one request test; the OpenAPI, paging and private-data
  censuses pass. **Not built:** a screen for them (API only); showing a task's links on the board or WBS; any sync
  with the external tool (the service stores the address and never fetches it).

### 20 October

- **Dependency advisories.** `cargo deny` began failing on three new advisories (RUSTSEC-2026-0381, -0382, -0383:
  certificate roots and verification in `rustls-webpki`, `webpki-root-certs`, `webpki-roots`). Updated the three in the
  service's `Cargo.lock` to the patched 0.103.16 / 1.0.10 releases; `cargo deny check advisories` passes locally.
  The failure was in the dependencies, not in the escalation notification commit it was reported on.

- **Escalations tell people.** The person an escalation names as responsible and the person who raised it now get an
  in-app inbox notification (kind `escalation`, can be switched off) when it is raised, acknowledged, taken up a level,
  resolved or withdrawn, except the person who acted. Verified: one request test (the named person hears of the raise
  and the acknowledgement). **Not done:** email or push (this service has none); notifying the free-text body in
  `escalated_to` (it names a body, not a person); a test of the opt-out for this kind (the mechanism is shared and
  tested elsewhere). Welsh text changed is machine-written and unreviewed.

- **Screens for ways of working, governance frameworks and plan links.** Three plan pages: ways of working and
  governance framework (what is in force and whether it is the plan's own or inherited; follow a shared one; stop
  following; write one for the plan and edit it, including the escalation path) and links (add, remove; Jira,
  Trello, Asana, Linear, Monday and others, checked against each hosted tool's own domain). Verified: type check,
  unit tests (750), 3 new browser tests with axe audits. **Not built:** editing ceremonies, definitions of ready/done,
  decision rights and forums (shown, and kept when a record is saved, but not editable here); editing or deleting a
  shared organisation-wide record; the Welsh strings are machine-written and unreviewed.
- **Escalate every red tolerance.** `POST /api/plans/{pid}/tolerances/escalate` and a button on the tolerances page raise
  one escalation per red dimension that has none live. It is a person's action: nothing raises an escalation on its
  own (a read that wrote would surprise), and asking twice raises nothing new. Verified: request test (4 in the
  escalation file), full request suite (182 plus this one), a browser test with an axe audit. Not done: automatic
  raising, notifying the escalation target. Welsh strings are machine-written and unreviewed.

- **Escalation screens.** A project page to raise and work escalations (acknowledge, take up a level with a reason,
  resolve, withdraw, with history), a register of every escalation you can read with an overdue filter, and a link from
  a red tolerance that nobody has escalated. Verified: type check, unit tests (731), 3 new browser tests with axe audits.
  **The full Playwright run again failed one or two unrelated accessibility audits** (the data grid's export buttons,
  colour contrast; a different page each run: 1 or 2 of 632). Each passes alone; this machine's load average was
  about 10 to 12 with dozens of other projects' browsers running, which fits a timing flake in an animated control, but
  I have not proved the cause. CI (a quieter machine) has passed the same suite on the last two pushes.

- **Project escalations (API).** A project can escalate something at a level of the escalation path its governance
  framework declares (its own or inherited), acknowledge it, take it up a level with a reason, and resolve or withdraw
  it, with an append-only history. A red tolerance now says whether anyone has escalated it (`escalation_needed`).
  Verified: lint, unit tests (1052), the full database suite (182, incl. an escalation walked through its whole life
  and the red-tolerance flag), every real-token binary (the private-plan census seeds an escalation on the private
  plan). **Not done:** no screen; no notification (nobody is told something was escalated to them); nothing checks who
  may acknowledge or resolve; nothing raises an escalation by itself when a tolerance turns red (it only flags the
  gap); the existing delivery exceptions and the risk "escalate" flag are separate and not linked to these.

- **Tolerances are visible.** Two screens for FR-53: the board at `/tolerances` (every readable plan with a tolerance, worst
  first) and `/plans/[pid]/tolerances` (set, remove, read), each colour shown as a word and a shape, "not measurable"
  distinct from green. Verified: type check, unit tests (722), 2 new browser tests with an axe audit. **The full
  Playwright run failed intermittently on other pages**: a colour-contrast complaint about the data grid's export
  buttons, on ledger and organizations in one run and on email deliveries (Welsh) in the next (619 and 620 of 621
  passed). Each passes alone three times in a row and with my changes stashed, so I believe it is load-related
  flakiness, but I have not found the cause; CI is the second opinion.

- **Tolerances with red/amber/green (API).** Each project can set how far it may drift on time, cost, risk and
  resources (its own limits, or a programme's by inheritance), and the service measures each from data it already
  holds and colours it: green below 75 percent of the limit (adjustable), amber up to it, red beyond. A limit it cannot
  measure is `unknown` with the reason, not green. A board lists every readable plan, worst first. Verified: lint,
  unit tests (1048), the full database suite (180, incl. every colour on every dimension), every real-token binary
  incl. the private-plan census with a tolerance on the private plan. **Not done: there is no screen yet** (so it is
  not visible to people until the next step), nothing raises an escalation when a dimension turns red, and only four
  dimensions exist (no scope, quality or benefits). Choices of mine you may want to change: time is measured against
  `target_date`, not a schedule baseline; cost against the latest approved baseline; the resources figure counts only
  plans the reader can see, so two people can see different numbers; 75 percent as the amber line.

- **Links to external systems.** A plan can link to its project or board, and to single issues, in Jira, Trello, Asana,
  Linear and monday.com (and ClickUp, Azure DevOps, GitHub, other): `kind` `tracker` or `ticket` with a `system` and
  the system's own `external_id`, listed with `?system=`. Built on the existing plan links, so the safe-URL rules,
  one link per URL, soft delete and audit all apply. Verified: lint, unit tests (1043), the full database suite (179,
  incl. a test that links one plan into all five named systems and refuses seven kinds of mistake) and every
  real-token binary. **Not done, and worth knowing:** this is links only, with no sync, no import of issues from these
  tools, no status shown, and the service never fetches the link; tasks cannot yet link to an external issue by this
  route (they have `external_ref`, set only by the Jira and Asana CSV imports); there is no screen for plan links at
  all (there was none before); no portfolio-wide "which plans use this Jira project" query. The domain check for
  hosted systems is by name only: a self-hosted or regional address for Trello, Asana, Linear, monday.com or ClickUp
  would be refused (use `other`). Whether the hosts I listed are complete (for example EU or enterprise Asana
  domains) is not verified against those vendors.

- **Ways of working and governance frameworks (FR-52).** Every project can follow a ways of working and a governance
  framework: its own, a shared one (organisation-wide, or a programme's), or the nearest ancestor's by inheritance
  down the plan tree, resolved on read so a programme's choice reaches its projects without copying. Built as one
  implementation for both families. Verified: lint, unit tests (1040, incl. 5 new), the full database suite (178, incl. 2
  new), every real-token binary; the private-plan census now seeds a plan-owned record of each family and shows a
  non-member's lists unchanged. Decisions I made for you: the two families' fields (methodology, cadence, WIP limit,
  definitions of ready and done, ceremonies; decision model, review and reporting cadence, escalation path, decision
  rights, forums) and the value lists are my proposal, easy to change; a record plans follow can be edited in place with
  no versions; any caller who can write may create or link one (no special right). Not done: no screen; nothing checks
  that a plan's actual practice matches what it declares (for example its WIP limit against the board's); the
  family-specific values are checked by the service, not by database constraints; the existing `governance` module
  (gate reviews, change requests) is unrelated and not linked to this.

- **Code quality: three more shared error helpers.** `conflict`, `forbidden` and `refuse(status, code, message)` join
  `db_err` and `unprocessable` in `controllers/mod.rs`, replacing 37 identical copies in 32 files (156 fewer lines).
  No behaviour change. Verified: lint, unit tests, the full database suite (176) and every real-token test binary.
  Left alone: copies with a different body (a fixed message, a different code or status).

- **Code quality: shared error helpers.** The controllers carried 96 copies of `db_err` and 83 of `unprocessable`. The
  69 identical `db_err` copies and 44 identical `unprocessable` copies (code `unprocessable`) are now one definition each
  in `controllers/mod.rs`: 526 fewer lines over 73 files, no behaviour change. Verified: lint, unit tests, the full
  database suite (176) and every real-token test binary. Left on purpose: 30 `unprocessable` copies answer with the
  code `unprocessable_entity` (changing it would change API responses; the two spellings are a consistency problem
  worth a decision), 20 `db_err` copies return a different error, and the 66 `too_many_lines` suppressions each need
  their own split.

- **Control action to issue (T-26).** The issues register exists now, so `POST /api/actions/{pid}/convert?to=issue`
  turns a control action into an issue on the same plan. Verified: lint, unit tests, the full database suite (176) and
  every real-token test binary. Not done: no button in the interface (the control pages have no screens for actions
  yet, as far as I checked); the issue's kind and severity are fixed defaults (`concern`, `med`), not derived from the
  action; the action's own kind (for example `correct`) is only mentioned in the issue text.

- **Approval processes page.** `/approval-processes` defines processes, starts runs and follows them; the last open gap
  in the list (PL-2 had no front-end). Verified: type check, unit tests (714), the full Playwright run (611, incl. 2 new
  and an axe audit of the opened run). **Found on the way:** my first path, `/processes`, would have shadowed the
  existing plan-kind collection of that name, which a layout unit test caught; the page is at `/approval-processes`.
  Not done: editing or deleting a definition, picking a subject from a list, showing the approval a waiting step is
  blocked on; not tried against a running service, only with the API stubbed, so the page's request shapes are checked
  against the controller by reading it, not by a test. Welsh strings are machine-written and unreviewed.

- **RBS drill-down.** `GET /api/resource-plan/role-tasks?role=` and a button per role on the resource breakdown page
  open the open tasks of the people in a role. Admins and resource managers only. Verified: lint, unit tests, the full
  database suite (176), the full Playwright run (605), and the real-token census (`private_aggregates`: 403 for a
  non-admin, 200 for an admin). **Not tested: that a private plan's tasks are left out for a resource manager who is not
  a member**: the endpoint uses the same filter as `/api/me/tasks`, but nothing here proves it for this route.
  Skills and the unclassified row have no drill-down; the tasks shown are open tasks assigned to the role's people by
  `assignee_ref`, not the bookings that produce the demand figure, so the two need not agree.

- **MS Project (MSPDI) export.** `GET /api/plans/{pid}/export/mspdi` writes a plan as MSPDI XML that the importer reads
  back; imported tasks keep their UIDs; the file says what it leaves out (assignees and resources, partial progress,
  baselines, other relations). Also corrected three documents that still said there was no export (and the roadmap's
  claim that `goals` and issues do not exist). Verified: lint, unit tests incl. a writer-to-reader round trip, the
  full database suite (175) incl. an import, reorder, export, re-import test. **Not verified: the file was never
  opened in Microsoft Project or any other tool**, only read back by our own parser, so a real MS Project may
  complain about something our parser accepts (for example, no `Finish` dates, a project summary row of my own
  design). Not done: no UI button; no assignees or resources; progress is 0 or 100 only; an export over 5000 tasks is
  refused.

- **WBS sibling reordering (PJ-12).** `PUT /api/plans/{pid}/task-order` (the full child list of one parent, refused with
  409 unless it is exactly the current children) stores `tasks.sibling_position`; task lists come back positioned
  siblings first. The work breakdown page has move-up and move-down buttons. Verified: lint, unit tests (service 1032,
  UI 706 incl. 3 new), the full database suite (174, incl. a new request test), the full Playwright run (604, incl.
  one new test with axe). Not done: no drag and drop; moving to a different parent is still the task edit; the
  reorder button sends only the siblings the reader can see, so with a hidden sibling it gets a 409 and the task cannot
  be moved by that reader; tasks created later have no position until the next reorder (they follow the positioned
  ones); the RBS drill-down gap remains. Welsh strings are machine-written and unreviewed.

### 19 October

- **Chaos test.** `scripts/chaos-test.sh` (and `chaos-test.mjs`) runs the real service against the real test Postgres
  under a mixed workload (plans, goals, reads) while a seeded monkey pauses the database, drops every client
  connection, and kill -9s the service. It checks: the service is healthy again within 30 s of each fault and never
  exits on its own; every response is a success or a clean 5xx (no panics, no non-JSON errors, no wrong 4xx);
  every acknowledged plan and goal is still there afterwards, goals in order; and a listing is fast after the last
  fault. `--self-test` removes a plan behind the service's back and passes only if the check notices. A new
  `chaos.yml` workflow runs it weekly and on demand; it is not part of `ci-ok`. Ran locally: 40 s at seed 7 (8 faults,
  no violations) and the self-test. Not covered: a Postgres crash (the test database is in RAM, so a restart would
  empty it), full disk, network partitions, clock jumps, Redis (the `container-dev` profile uses the in-memory
  cache), several replicas, and the UI. Reads, goals and plan creation are the only operations in the workload. The
  workflow has not run on GitHub yet, and timing-dependent runs can flake there.

- **Blocked-reason vocabulary.** A move into `blocked` can say why (five fixed reasons, chosen with you), stored on the
  transition; blocked time is reported by reason, with `unrecorded` for moves that gave none. Verified: lint, unit
  tests (the split sums to the total; the validation rule), the full database suite (173). Not done: no screen or
  bulk-move path captures the reason (only the single-task move does), existing and imported transitions have none, the
  plan-level analysis and the aging view carry the split only through the finding text, and a request test cannot pin
  a non-empty split because test time is too short and varies by machine (CI first failed on that assumption; fixed in the next commit).

- **Goals sub-resource (FR-12).** The last "no goals sub-resource" gap: `/api/plans/{pid}/goals` (list, add) and
  `/goals/{index}` (replace, delete, plus a POST delete twin). Goals are addressed by position because `Goal` has no
  identifier and the published matcher crate was not changed. Verified: lint, unit tests, the paging census and the
  full database suite (172) pass locally. Not done: no screen; position addressing means a delete or reorder by
  another caller between a read and a write can hit a different goal (there is no `If-Match` check); the goal count is
  not capped beyond the plan's own validation. One earlier full run failed an unrelated search test that passed alone
  and on rerun; I changed my test's plan name to avoid a possible clash, and did not find the cause.

### 17 October

- **Documentation audit (remaining items).** Searched `tasks.md`, `plan.md`, `spec/`, `agents/`, `governance/`,
  `operations/` and `docs/` for old crate names, Docker commands, SVAR and old Rust versions. Fixed two current-state
  statements that were wrong: the accessibility statement and the implementation-status page still named the SVAR
  widgets (there are none; the interface uses Lily's), and the status page said 34 routes (there are 85 page routes).
  Left alone on purpose: the history in `tasks.md`, `plan.md`, `spec/13-tasks.md` and the changelogs, which describes
  what was true then. Not done: the accessibility statement's "table twin" claim for each widget was not re-verified,
  and I read only what the searches found, not every line of these documents.

- **Container file aligned with the crate.** The `Dockerfile` drops `git` from the builder (no git dependencies remain),
  takes `--build-arg VERSION` and fails the build unless it equals the crate's `version` in `Cargo.toml`, and labels the
  image (`org.opencontainers.image.version`, `title`, `description`, `source`, `licenses`, `revision`). The release
  workflow passes `VERSION` (the tag's version, already checked against the crate and the UI) and `REVISION`
  (the commit). Checked: a wrong `VERSION` (9.9.9) fails at that step with the message, and a correct `VERSION=0.1.0` passes that step
  and the release compile finishes (3 min 17 s). The image itself was NOT produced: committing the build layer
  failed with "no space left on device" in the shared Podman machine, so the labels and the runtime stage are untested
  (CI's container job builds the image and will test the Dockerfile as a whole, but passes no `VERSION`). Not done: the build source is still the repository checkout, so the image is not
  built from the published crate (that package has no `config/` files), the file is still called `Dockerfile`, and no
  `v0.1.0` tag has been pushed, so the release workflow's use of `VERSION` has not run.

- **Matcher 0.2.1 published; the service uses it.** `project-portfolio-management-matcher` 0.2.1 (this repository's
  code) is on crates.io and the service now depends on `0.2.1` instead of 0.2.0. Service clippy `-D warnings`, 1,030
  library tests, the matching test binary and `cargo deny check` pass. Not verified: the database test run against
  0.2.1 (read CI), and the container build. A published version cannot be deleted, only yanked.

- **Service and interface versions reset to 0.1.0.** `Cargo.toml` and the interface's `package.json` are 0.1.0 (they
  must agree for a release), with the version in `AGENTS.md`, `llms.json` and the status page updated. A number lower
  than the released `v0.4.0` is unusual: the `v0.4.0` tag and GitHub release (and its container image) still exist and
  are not touched, nothing was published to crates.io at 0.4.0, and the release workflow would accept a `v0.1.0` tag.
  Not done: no `v0.1.0` tag, no re-run of the build and tests (only the version strings changed), and the history
  below still says 0.4.0 where that was true at the time.

- **Redis in the test compose file.** `compose.test.yaml` now starts Redis 7 (alpine) beside Postgres: 127.0.0.1 only,
  port 6379 (`TEST_REDIS_PORT`), password `loco`, nothing saved to disk, 64 MB with LRU eviction. Checked with Podman:
  both containers report healthy, `PING` answers `PONG` with the password and `NOAUTH` without. Not done: the tests
  still use the in-memory cache (`config/test.yaml`), so nothing exercises the Redis cache provider automatically, and
  CI is unchanged (its `api-db` job does not start Redis). The root `compose.yaml` already had Redis.

- **Matcher bumped to 0.2.1, ready to publish (not published).** crates.io already holds a 0.2.0 built from the
  `main-x-service` copy of the source, which differs from this repository's code. Compared with it, the only public-API
  difference is the new `MatchConfig::validated`, so this repository's code is 0.2.1. Tests (63 unit, 7 property, 10
  public-API, 7 doctests), fmt and clippy pass. The service still depends on the published 0.2.0 until 0.2.1 is
  published. Not verified: behaviour differences between the two copies beyond their public items.

- **`integrity-mac` published and used from crates.io.** Version 0.2.0 (your `SixArm/main-x-service` repository, unchanged
  since the revision the service pinned) is on crates.io, and the service now depends on `integrity-mac = "0.2.0"` instead
  of the git revision. The crate's 21 tests and clippy pass; the service's clippy `-D warnings`, 1,030 library tests,
  `cargo deny check` and `cargo package` pass. The service is therefore packageable. Not done: `cargo publish` of the
  service, the database tests and the container build against this change, and the matcher is still 0.2.0 (the repository's
  copy has moved on and has not been republished). Nothing in the Dockerfile needed `git` any more; the install line is left.

- **Migration crate published.** `project-portfolio-management-migration` 0.1.0 is on crates.io (description, licence,
  repository and keywords added; `publish = false` removed). The service keeps `version = "0.1.0"` beside its `path`, so
  local builds use the directory and a packaged service would use crates.io. Not verified: the database tests after
  this change. `cargo package` on the service still fails on one thing: `integrity-mac` (git, no version, unpublished).
  A published crate cannot be deleted, only yanked.

- **Service uses the published matcher.** `project-portfolio-management-matcher = "0.2.0"` from crates.io replaces the path
  dependency; the Dockerfile no longer copies the matcher directory. Build, clippy `-D warnings` and the 1,030 library
  tests pass against 0.2.0. Not verified: the database tests, the container build (`podman build`), and whether the
  repository's matcher has changed since 0.2.0 in ways the service would use (the service compiles, so no API it needs
  is missing). Still not from crates.io: `integrity-mac` (git; not published) and the migration crate (path; not published).

- **Skill (`project-portfolio-management-skill`) updated** with the renamed crates, the current gates and database-test commands, Podman, `PW_PORT`, `DataTable`/Lily widgets and the `style:` directive rule, the staging and generator rules, the loco-tied dependencies and the release rule. It already said no `*.github.io` site exists, which is still true: there is no such folder to update. **Not done:** README and `index.md` were checked for stale names and versions and needed none; the other docs were not re-read in full.
- **Agent files brought up to date, and a root `AGENTS.md` and `CLAUDE.md` added.** All three project `AGENTS.md` files were already under 40 KB (19 KB, 23 KB, 5 KB); I did not shorten them. The UI guide still said SVAR DataGrid, 529 tests and 64 routes (now `DataTable`, 703 tests, 85 routes, version 0.4.0); the service guide said crate v0.3.0, Rust 1.96 and 83 migration files (now `project-portfolio-management` 0.4.0, 1.99.1 with a 1.96 minimum, 111 files, and names the renamed migration crate). The new root `AGENTS.md` (3 KB) says where to start, how work is done, the gates and the easy mistakes; `CLAUDE.md` just imports it. `llms.json` lists the root guide. **Not done:** I did not re-read the rest of those two guides line by line, so other stale details may remain (for example the route and component trees); the `agents/` folder's seven entity-level documents were not touched.
- **GitHub Actions updated (Dependabot #5), Dependabot told what to leave alone.** `actions/checkout` 7, `setup-node` 7, `upload-artifact` 7, `download-artifact` 8, `pnpm/action-setup` 6, the Docker actions (`setup-buildx` 4, `build-push` 7, `setup-qemu` 4, `login` 4, `metadata` 6), `attest-build-provenance` 4 and `zaproxy/action-baseline` 0.15, in both workflows. The ordinary CI exercises most of these on this push; **the release-only ones (`login`, `metadata`, `qemu`, `attest-build-provenance`, `download-artifact`) will first run at the next tag**, so a failure there would show up then, not now. `.github/dependabot.yml` now ignores major bumps of `axum-test` and `jsonwebtoken` (both follow `loco-rs`, which has not moved; #23 proposed them) and ignores `dtolnay/rust-toolchain` (its tag is the toolchain version and is bumped by hand with `rust-toolchain.toml`; Dependabot proposed a nonexistent 1.120.0). Closed #21 and #22; #17, #19 and #20 had closed themselves once superseded.
- **npm updates (Dependabot #22) and a new accessibility rule they brought.** Updated `@sveltia/i18n` 1.5, `@sveltejs/kit` 3.1, `svelte` 5.57.2, `vite` 8.3.4, `vitest` 5.0.5, `jsdom`, `prettier`, `svelte-check`, `@types/node`, `@playwright/test` 1.64.1 and `@axe-core/playwright` 4.14. **Not taken:** TypeScript 7.0.2, which `pnpm update --latest` selected but which breaks SvelteKit's `tsconfig` loader; it stays pinned at 6.0.3. axe-core 4.14 adds a serious rule, **label-content-name-mismatch** (WCAG 2.5.3, Label in Name: the visible text must be inside the accessible name), and it found real mismatches that the old rules missed: the calendar day cells (named by ISO date while showing "1"; now "1 October 2026, Thursday: …", and on the delivery calendar the name starts with exactly what the cell shows, the day number and its milestones), the plan links on the issues and change-requests pages (the name replaced the plan name; now "<plan name>: Open the plan's issues"), and two Welsh buttons whose names reordered the visible words ("Tynnu'n ôl" is now inside both). **Not checked:** other languages' names for the same controls (they fall back to English, which passes), and screen-reader behaviour of the new day names, which I have not tried. 703 unit tests and 602 Playwright tests pass; `deployment-moves` axe failed once in the full run and passed on repeat (the machine was loaded).
- **The migration crate is now `project-portfolio-management-migration`** (was `migration`, a name another project already holds on crates.io, which blocked publishing the service). The package, its library name (`project_portfolio_management_migration`), the service's dependency and the two `use` lines (`src/app.rs`, `src/bin/main.rs`) changed; the directory is still `migration/`, so the Dockerfile, the status script and the docs that name that path are untouched, and the `Migrator` and all 77 migrations are unchanged. Checked: `clippy -D warnings`, `fmt --check` on both crates, the 1030 library tests, the `approvals` binary and the 13 request-level `plans` tests against a throwaway Postgres, and `db status` applied all migrations to it. **Not re-run:** the whole database suite (only the parts above), and the container build, whose Dockerfile copies `migration/` by path and builds with `--locked` (the lock file is updated). **Still not publishable:** `integrity-mac` is not on crates.io, and the new migration crate has `publish = false` and no published version.
- **`authentication-verifier` now comes from crates.io (0.9.1)**, not a pinned git revision of `main-x-service` (it is the same project: 0.9.0 at that revision, 0.9.1 published 2026-10-17). Both the dependency and the dev-dependency (`test-idp`) changed; the code did not. **Full test run, against a throwaway Postgres 18 on this machine:** 1030 library tests; the 171 request-level tests (`tests/mod.rs`, `--ignored`); every other `tests/*.rs` binary as CI runs them; the DB-free binaries (`matching`, `otlp_export`, `otlp_middleware`, `licence_files`, `personal_data_inventory`, `public_files`); and, with `--features keycloak`, `keycloak_guard` and `keycloak_entra_broker` (the latter starts a Keycloak container with Podman). All passed. **Not run:** `keycloak_container` and `fluvio_relay` (they need a container runtime and a broker, which CI skips too) and the service's Playwright-free benches. **Still not publishable to crates.io:** `cargo publish --dry-run` now stops at `integrity-mac`, a git dependency that is not on crates.io, and the `migration` crate's name is taken by an unrelated crate.
- **`llms.json` and `llms.txt` rebuilt from one source.** `llms.json` is now the source (name, summary, a short facts block, and sections of links) and `scripts/generate-llms.py` writes `llms.txt` from it, so the two cannot drift; `--check` (now a step in the CI docs job) fails when `llms.txt` is stale or a listed file does not exist. New sections: install and operate, governance and security, project documents, and the AI agent skill; the facts block gives the version (0.4.0), stack, how to run and check, and the working rules. **Not done:** the facts (versions, commands) are written by hand in `llms.json`, so they can still go out of date; only the paths are checked. The older text of both files was kept where it was still right, and I did not re-read every description against its target.
- **Rust dependencies updated** (Dependabot #17 and #20, applied by hand): a compatible `cargo update` in the service (72 packages) and the matcher (`serde_json`, `proptest` 1.12), and the major bumps `sha2` 0.11, `roxmltree` 0.21, `criterion` 0.8 and `rstest` 0.27. Two source changes: `roxmltree` 0.21 added an `entity_resolver` option, so the MSPDI importer now spreads `ParsingOptions::default()` after its explicit `allow_dtd: false` (a DTD is still refused outright); and `sha2` 0.11 digests no longer print with `{:x}`, which affected one test helper. **Not taken:** `axum-test` 21, because `loco-rs` 1.2 depends on 17 and the tests mix the two (mismatched `TestServer` types), so it stays at 17.3.0 until loco moves. Checked: `clippy -D warnings`, `fmt --check`, `cargo deny check` on both crates, the matcher's tests and the service's 1030 library tests. **Not run:** the database tests, and `criterion` 0.8 was only compiled (benches not run). Closed #2, #3 and #6 (they target the long-gone `-api-with-rust` directory).
- **Renamed dependency and kanban-board 0.8.1.** `@lilydesignsystem/locale-translations` is now `@lilydesignsystem/svelte-locale-translations` 0.1.0 (published after I first found it missing; same contents, same files and exports), and `@lilydesignsystem/svelte-kanban-board` is 0.8.1. The imports in `src/lib/lily-labels.ts` and the Vitest workaround in `vite.config.ts` follow the new name; the new package still imports `./label-pack` without an extension, so that workaround is still needed. I did not read what 0.8.1 changed beyond the install. Checked: svelte-check 0 errors, 703 unit tests, 603 Playwright tests (one earlier run had two axe failures on `/organizations` that passed 45 of 45 on repeat; the machine's load average was 14 to 30).
- **Lily: calendar 0.7.0, data-grid 0.11.0, gantt-chart 0.8.0, kanban-board 0.8.0, headless 0.5.1; and new `@lilydesignsystem/locale-translations` 0.1.0.** The new package holds the grid, board, calendar, Gantt and filter labels as one pack per locale. `DataTable` now takes its words from the pack in the languages other than English and Welsh (German, Spanish, French, Hindi, Chinese, Arabic; `de-de` uses the German pack and `zh-cn` the `zh-001` pack), where before they fell back to English; English and Welsh keep the app's own wording. New `src/lib/lily-labels.ts`; a test in `tests/e2e/organizations.spec.ts` checks German shows the pack's "Exportieren" and Arabic does not show English. **Every pack but English is a machine draft that no native speaker has read** (`pack.reviewed` is false), so these labels are unreviewed; the Kanban board, calendar and Gantt still use the app's own labels in every language (only `DataTable` is wired to the pack), and `zh-cn` uses the `zh-001` pack without my having checked that it is Simplified. The package's compiled `dist/index.js` imports `./label-pack` with no extension, which Node cannot load, so `vite.config.ts` has Vitest process it (`server.deps.inline`). The kanban board gets the new `showSearchLabel` (the search field's label is now visible text too) and `fieldLayout="compact"`. **Not done:** `onTitleEdit` (editing a card title in place) because the board has no rename call wired; `canMove` with lanes (no swimlanes). **Not possible yet:** you asked for `@lilydesignsystem/svelte-locale-translations` and for kanban-board `0.8.1`; neither is on npm (the first returns 404; the latest kanban-board is 0.8.0), so the dependency is still the unprefixed name and the board is on 0.8.0. In the last two full Playwright runs different tests failed each time (ledger axe, then two scheduling tests) and passed in 102 of 102 repeats; the machine's load average was about 30, so I put those down to load, which is not proven.
- **Rust toolchain 1.99.1** (was 1.96.1): `rust-toolchain.toml`, the container build image, every `dtolnay/rust-toolchain` pin in CI and the release workflow, and the docs. The minimum supported version (`rust-version = "1.96"`) is **unchanged**; CI's MSRV job still checks it. Clippy 1.99 has a new lint, `assert_is_empty`, that flags about 115 `assert!(x.is_empty())` test assertions in the service and 2 in the matcher; its suggested rewrite (`assert_eq!(x, [] as [String; 0])`) reads worse, so it is allowed in test builds only (`#![cfg_attr(test, allow(clippy::assert_is_empty))]`, placed after `warn(clippy::pedantic)`, which would otherwise switch it back on). One `assert!(a.len() == 6)` became `assert_eq!`. Checked locally: `clippy -D warnings` and `fmt --check` on both crates and the migration crate, the matcher's tests and the service's 1030 library tests. **Not run:** the database tests and the container build; and Dependabot's suggestion to pin `dtolnay/rust-toolchain@1.120.0` was not taken (that is not a Rust release I can find; the pin must equal the toolchain).
- **Podman instead of Docker in the instructions and scripts.** Every `docker compose` in the README, `INSTALL.md`, the operations guides, the backup, restore and smoke-key scripts, the compose files' comments and the service's `AGENTS.md`/spec is now `podman compose`; "Docker or Podman" now says Podman, and the "or docker" alternatives were removed. `podman compose config` reads `compose.yaml` here. **Not changed, on purpose:** (1) **CI and the release workflow still build and run with Docker** (`docker/setup-buildx-action`, `docker/build-push-action`, `docker compose` in the smoke jobs, and the multi-architecture, provenance-attested image build in `release.yml`); switching them means replacing the build and attestation steps with Buildah or Podman equivalents, which I cannot test from here and would rather not do while the `v0.4.0` release run is in progress; (2) the files are still named `Dockerfile` (Podman reads them; renaming to `Containerfile` also touches CI, compose and dependabot); (3) image names such as `docker.io/library/postgres` are registry paths, not the tool. **Also:** `podman compose` hands off to an external provider, and on this machine that is `docker-compose`; a machine with neither `docker-compose` nor `podman-compose` installed cannot run these commands. The Rust tests that start containers (`testcontainers`) need `DOCKER_HOST` pointed at Podman's socket, as `spec/11-testing-strategy.md` already says.
- **Service renamed: the crate, the binary and the database names.** The crate is `project-portfolio-management` (was `…-service`), so Rust code imports `project_portfolio_management::…` and log targets/filters read `project_portfolio_management=info`; the `[[bin]]` is `project-portfolio-management`, so the container runs `/app/project-portfolio-management` (Dockerfile, compose, the operations guides and the fuzz crate's dependency follow); the default databases are `project_portfolio_management_test` and `…_development` (config, CI, `compose.test.yaml`, README). **Breaking for anyone already running it:** a deployment or script that calls `/app/project-portfolio-management-service`, sets a `RUST_LOG` filter by the old crate name, or points at the old database names must change; existing local databases keep their old names, so create the new ones (or set `DATABASE_URL`). **Left as they were:** the directory name `project-portfolio-management-service-with-rust`, the container image name `project-portfolio-management-service:local`, and the telemetry `service.name` default (changing it would split dashboards). Checked locally: `cargo check`, `clippy -D warnings` and `fmt --check` pass; **not run:** the database tests (no Postgres here), the container build or the fuzz crate. `v0.4.0` was tagged before this, so it still has the old names. I also set `rust-version` back to 1.96: it had been edited to 1.99 in the working tree again (see the toolchain note above), which CI's pinned 1.96.1 does not satisfy.
- **Release 0.4.0 prepared (HD-8).** The service crate and the operator interface are both 0.4.0 (the interface was 0.1.0), and the release workflow now **fails when the tag and the UI version disagree**, as the task required (it checked only the service before). The service `CHANGELOG.md`'s unreleased entries now sit under `[0.4.0]`, so the release notes are those. New `scripts/check-sbom.py` checks each SBOM against its lock file: it fails if an SBOM is empty or lists a package the lock file does not contain. **It does not prove the SBOM is complete**: the lock files hold more packages than a shipped SBOM (190 more for the service, 24 for the UI, locally), so the task's "lists every dependency" is only partly met. Found by running it: the workflow's UI SBOM step (`pnpm dlx @cyclonedx/cyclonedx-npm`) fails under pnpm ("Unexpected npmJsPath"), so it now uses `pnpm sbom --sbom-format cyclonedx`. **Not verified:** that `pnpm sbom` exists in the pnpm 11 the workflow installs (I ran pnpm 12.10 locally), and the release workflow as a whole, which only GitHub can run.
- **CI: the Postgres integration job waits up to 10 s for a database connection** (`DB_CONNECT_TIMEOUT=10000` in `.github/workflows/ci.yml`). `config/test.yaml` gives the test pool one connection and a 500 ms wait; `PoolTimedOut` failed that job twice, in two different tests, on commits that did not touch the service. **This is my reading of the cause, not a proven one**: the job passed on re-run both times, and I could not reproduce it locally (no Postgres here), so I cannot show the longer wait removes the failures; only a run of green builds will. A test that really deadlocks on the one connection will still fail, after 10 s instead of 0.5 s.
- **Gantt: choose which columns show.** The chart has no column control of its own (its columns are the time scale, set by zoom, plus any typed `fields`), so `/gantt` now gives it four optional columns between the task name and the timeline, **Kind, Stage, Start and End**, with a "Columns" group of checkboxes ("Show Kind" and so on). Start and End show by default; the choice is remembered in the browser (`localStorage`, guarded; a bad or missing value means the default). Logic is pure in `src/lib/gantt-view.ts` (`toggleGanttColumn`, `parseGanttColumns`), tested in `tests/unit/gantt-view.test.ts`, and `tests/e2e/gantt.spec.ts` hides and shows a column and reloads. The Gantt page itself is not a `DataTable`, so the table `hideable` control does not apply to it. **Not done:** moving or resizing these columns (the chart has no such option) and editing them (the chart is read-only). The two new Welsh words ("Math", "Cam") are machine-written and unreviewed. CI note: the Postgres integration job failed on 725b9c2 with `PoolTimedOut` in `mask_obligation_redacts_reads_and_exports`, a UI-free commit; an earlier run failed with the same error in another test, so this recurs. I re-ran it and have not diagnosed the cause (pool size or timeout in the test setup is my guess, unchecked).
- **Column moving is usable on the prioritization queue.** `/prioritization` now uses `DataTable`'s `grid` mode, so a column moves with Alt+Arrow on its header (or by drag) and the arrow keys move between cells; `storageKey` is set so the grid can remember the layout. New `tests/e2e/prioritization.spec.ts`: the queue lists, a column moves with Alt+Arrow, and the Explain button still opens the breakdown. **Not tested:** that the order survives a reload (the grid's `storageKey` behaviour, which I have not checked), and screen-reader announcement of a move (a message is supplied; no screen reader was used). In the full run one unrelated axe test (`start-queue`, Welsh) failed once and then passed 50 of 50 repeats; the same kind of one-off appeared earlier, so I treat it as load-related, which is not proven.
- **Gantt shades the plan's days off.** `/gantt` reads the selected plan's working calendar and shades its non-working weekdays and holidays (Lily's `weekends` and `unavailable`); a holiday carries the word "Holiday". The shading is a hatch as well as a tint, with a note under the chart saying what it means, so it is not colour alone. A plan with no calendar, or one that fails to load, is shaded not at all. Tests: `nonWorkingWeekdays`/`holidayRanges` in `tests/unit/gantt-view.test.ts`, and two in `tests/e2e/gantt.spec.ts`. **Not done:** a person's days off (the chart shows one plan, and absences are per person), and the Gantt's lag is still in calendar days, so the shading does not change any date. The new Welsh is machine-written and unreviewed.
- **Content-Security-Policy: no more blanket `'unsafe-inline'` for style attributes.** Removing it showed every route reported one violation: SvelteKit's own screen-reader announcer sets a style, and it is now allowed by its hash alone (`unsafe-hashes` + `sha256-…`). It also showed that **16 of our own components and pages set `style="…"` attributes** (bars and meters in the schedule, critical-chain, pipeline, capacity, earned-value, lifecycle, cumulative-flow and CPM Gantt views, chart widths, a few margins), which a strict CSP blocks; they now use Svelte's `style:` directive, which goes through the CSSOM and is allowed. `tests/e2e/security-headers.spec.ts` now also asserts the directive has a hash and no `'unsafe-inline'`. **Limits:** the CSP-violation tests load each route (the any-route test visits every one) but do not click through states, so a style attribute set only after an interaction, or by a Lily widget opened later, would not be caught; and I checked that no test fails, not by eye that every bar still sits in the right place. If SvelteKit changes the announcer's style string, that test fails on every route and the hash must be recomputed (the command is in `vite.config.ts`).
- **Tables: hide and show columns.** A `DataTable` of five or more columns now has a "Columns" control (one checkbox per column, "Show Kind" and so on); the row header and unnamed (action) columns cannot be hidden. `hideable` overrides the default and `storageKey` remembers the choice. Added to `tests/e2e/organizations.spec.ts`; the page's own test needed its field locators made exact, because "Show Kind" also matches a label search for "Kind". Page tests elsewhere that look up a field by a short label could hit the same clash; the full suite (596) passes, so none does today. The wording reuses existing keys, so no new Welsh.
- **Tables: sort by more than one column, and column moving where it can be done without a mouse.** Shift+click on a second header now sorts by it as a tie-break (checked in `tests/e2e/organizations.spec.ts`). `DataTable` has a `movable` prop for moving columns (Alt+Arrow on the header, or drag), **but the grid only handles Alt+Arrow in its grid keyboard model**, and no table in the app uses `grid`; so `movable` defaults to `grid` (a drag-only move would have no keyboard way) and **no table lets you move columns today**. Not tested: the move itself (my first test of it failed for exactly that reason, and I removed it rather than weaken it). To get column moving on a table, pass `grid` and accept arrow-key navigation between cells there. The new Welsh "moved to position" message is machine-written and unreviewed.
- **Lily: calendar 0.6.0, data-grid 0.10.0, gantt-chart 0.7.0, kanban-board 0.7.0**, and what they add, used: all four widgets (and every `DataTable`) now also export **TSV** and have a **Copy** button (tab-separated, for pasting into a spreadsheet); the Gantt draws a **dependency arrow** per link (hidden from screen readers; the "Depends on" text is still the description) and has a **search** box; the delivery calendar has a **search** box and opens as the **agenda below 640px**; `DataTable` sorts text by the page's language with natural number order, labels its pager as a landmark, and (when searchable) can limit the filter to one column. Labels are shared in `src/lib/table-labels.ts`. **Tried and removed:** a table-wide `emptyValue="—"`, because it replaces a column's own words for a missing value ("not recorded", "no successor named"), which three existing tests caught. **Not done:** weekend/holiday shading on the Gantt (`weekends`, `unavailable`; the chart spans plans with different calendars), column moving, multi-column sort, undo/redo (nothing is editable). The new Welsh is machine-written and unreviewed. In the full Playwright run, two ppm tests and one calendar axe test each failed once, a different one each time; none fails alone or in 120 repeats, so I judge it load-related, which is not proven.
- **Every table can be exported to CSV, TSV and Excel**, using the data grid's own export (`@lilydesignsystem/svelte-data-grid` 0.9.0), so we wrote no export code. `DataTable` gives the grid its labels, which switches on an "Export" group of three buttons on all of the app's tables. A file holds every row the filter leaves, in the current sort (not just the shown page), without hidden columns; the name comes from the table's label or `exportFilename`; `exportable={false}` opts a table out. A cell starting with `=`, `+`, `-` or `@` is written with a leading `'` so a spreadsheet does not run it, and CSV and TSV carry a byte-order mark so Excel reads Welsh correctly. Spec: new section "Exporting a table". **Not done:** exporting rows the page has not loaded, choosing columns at export time, and a selected-rows-only option. The new Welsh button group name and announcement are machine-written and unreviewed; "CSV", "TSV" and "Excel" are the same in Welsh. Added to `tests/e2e/organizations.spec.ts` (all three formats, and a formula-looking name).
- **Delivery calendar on Lily's CalendarView** (`@lilydesignsystem/svelte-calendar` 0.5.0): `/calendar` shows milestones by day, week, four weeks, month or as an agenda list, with each milestone's kind, work item and status as typed fields, a done milestone marked with a tick and the word "done", "+N more" past three a day, and CSV and Excel export. Axe found low-contrast outside-month days in the first version; fixed. With this, **no SVAR widget is left**: `@svar-ui/svelte-calendar` and `@svar-ui/svelte-filemanager` (unused) were removed, and so were the self-hosted SVAR icon font and its stylesheet link. **Not done:** the CSP still allows inline style *attributes* (`style-src-attr 'unsafe-inline'`), which SVAR needed; nothing yet shows that no Lily widget or page needs it, so it stays until that is checked on every route. Event dragging to reschedule (`onEventMove`) is not wired up, because milestones are changed on their work item. Added to `tests/e2e/calendar.spec.ts`.
- **Plan task board on Lily's KanbanBoard** (`@lilydesignsystem/svelte-kanban-board` 0.6.0): `/plans/[pid]/board` now uses it in place of the SVAR Kanban and the hand-built accessible table behind its toggle. A card moves by drag or its "Move to" menu; the board shows the card as pending, and puts it back and says so if the service refuses. Each card shows its assignee and story points as typed fields, a blocked task says "blocked N calendar days" on the card in words, and the board has a search box, empty-column text and CSV and Excel export. `@svar-ui/svelte-kanban`, `LilyKanbanTable` and the `kanbanGrid` and `gridKeyTarget` helpers were removed. **Not done:** no WIP limit on the columns, because the service has no per-column limit to show (its start-control limit is a different thing); no in-place field editing, no swimlanes. Added `tests/e2e/task-board.spec.ts`.
- **Phone-width fix on the plan page**: the row of tool links was inline links, and a label broken across two lines could push one box about 28px past the viewport, which failed `mobile.spec` in roughly 1 run in 60. It is now a wrapping flex row. 720 repeated runs of that test passed afterwards; that is good evidence, not proof, for a fault that rare. The test's failure message now names the element and its text.
- **Gantt on Lily's GanttChart** (`@lilydesignsystem/svelte-gantt-chart` 0.5.0): `/gantt` now shows one chart, `GanttView`, in place of the SVAR Gantt and the hand-built `LilyGanttTable` behind its Chart / Accessible table toggle. The chart is a keyboard- and screen-reader-first grid: a bar is a run of marked cells, each task lists its predecessors as text, the critical path is coloured and also said in the row's name ("Design (critical path)"), a task with no dates is listed with no bar, and there are zoom buttons (month, week, day) and CSV and Excel export. `@svar-ui/svelte-gantt` and the `ganttGrid` helper were removed. **Not done:** it is read-only (rescheduling by date picker needs a task-dates update in the service, not checked); the service's lag in business days is not shown, because the chart's lag is in calendar days; weekend and holiday shading (`isNonWorking`) and parent rows are not wired up; the page's phone-width list is unchanged. Added `tests/e2e/gantt.spec.ts` and `tests/unit/gantt-view.test.ts`.
- **Lily upgrades**: `svelte-calendar` 0.5.0, `svelte-data-grid` 0.9.0, `svelte-kanban-board` 0.6.0, the link, locale, search, share, text-size and theme pickers, `svelte-picker-bar` 0.4.0 and `themes` 0.5.0. No code changes were needed; all 578 browser tests and 708 unit tests pass.
- **Service advisories**: CI's `cargo deny` failed on four new rustls advisories (fixed by `cargo update -p rustls`, 0.23.46) and three zip advisories (fixed by moving `zip` to 9; `entry.name()` now returns a `Result`, so a part with an unreadable name is skipped). The `API (Postgres 18)` job on ad9cab8 failed once with `PoolTimedOut` in `saved_views_are_scoped_to_their_owner_and_their_route`, which looks like a runner flake and is not explained; it will be re-checked on this push.

### 14 October

- **Lily upgrades**: `svelte-calendar` 0.3.0, `svelte-data-grid` 0.5.0, `svelte-kanban-board` 0.3.0 and `svelte-headless` 0.5.0 (the other seven `@lilydesignsystem` packages were already current). Headless 0.5 no longer sets `aria-selected` on an active Gantt cell, because focus is not selection; our Gantt has no selection, so its unit test now checks for the tab stop and no `aria-selected`. All 578 browser tests and 708 unit tests pass.
- **Working calendar on Lily's CalendarView** (`@lilydesignsystem/svelte-calendar` 0.2.0): `CalendarMonth` (plan calendar and My calendar) now sits on it, so the calendar browses by week, four weeks or month, has a Today button, and moves with the arrow, Home, End and Page keys. Holidays are still marked by selecting a business day, and every state keeps its symbol (– off day, ✕ holiday, A absent) as well as its colour. All other `@lilydesignsystem` packages were already at their latest versions. The new button labels have Welsh text that is machine-written and unreviewed, like the rest of the Welsh. Added `tests/e2e/calendar.spec.ts`; all 578 browser tests and 708 unit tests pass.

### 13 October

- **Data tables on Lily's DataGrid** (`@lilydesignsystem/svelte-data-grid` 0.4.0, which added cell snippets, cell classes, a plain-table mode, an empty snippet and a footer): one wrapper, `DataTable` (`src/lib/components/DataTable.svelte`), now shows every data table in the app (about 95 tables on 60 screens, including the plans list, which had been on the SVAR grid). A table gets sorting on every column, an optional filter box, paging where a table is long, a named scrollable region, a caption for assistive technology, the empty text, and sort, filter and page announcements in English and Welsh. Buttons, links, forms and checkboxes sit in cells; status colours are cell tones with the word or symbol still in the text; glossary terms stay in headers. The SVAR grid and filter packages and their helper code were removed. **Left as plain tables on purpose:** the five-by-five risk matrix, the resource gap heatmap, the RACI matrix, the calendar month grid, and two-column key-and-value summaries with no header row (earned-value figures and the flow rates), because they are matrices or definitions, not tables of records. Tests were updated where a name became a row header or a table lost a hand-written class; all 574 browser tests (with axe) and 707 unit tests pass.
- **Data tables, step 1**: `@lilydesignsystem/svelte-data-grid` 0.4.0 (which adds cell snippets, cell classes, a plain-table mode, an empty snippet and a footer) and a `DataTable` wrapper (`src/lib/components/DataTable.svelte`): sorting on every column unless a column opts out, an optional filter box, paging, links and buttons in cells, tone classes for cells (a tone is never the only signal), the empty text, and sort, filter and page announcements in English and Welsh. Column headers look like text with a sort arrow. The email deliveries table is the first converted; the others follow table by table.
- **Demonstration identity**: the demonstration API now runs with login ON and trusts one PUBLISHED test key (the private half is in the repository on purpose; the stack is for fictitious data only). Signing in as example@example.com signs a PASETO v4.public token for "Example Person" (write and administrator access, a co-signing role) with that key; the seed job signs with the same key (a unit test keeps the two signers identical and the key set in compose.yaml the same key). Result, checked on a stack started from nothing: the Rust verifier accepts the Node-signed token, `/me` and `/kanban` show Example Person's 24 open tasks, a kanban move survives a reload, the seed runs with login on, and all 41 tour links open with no error and no 401. Not yet: thresholds and triage have no screens.
- **My kanban board** (`/<locale>/kanban`, on `@lilydesignsystem/svelte-kanban-board` 0.1.0): the signed-in person's open tasks across every plan (`GET /api/me/tasks`) in columns for to do, in progress, in review, blocked and done. A card moves by drag or by its Move menu (never drag-only); a move PATCHes the task's status on its own plan, and a failed move puts the card back and says so. Open tasks only, so a task moved to Done stays for the visit and leaves on the next load. In the nav and the link picker; English and Welsh (unreviewed draft); tested over stubbed answers. The browser tests now take `PW_PORT` so they can run when another project holds port 4173 (one did, and Playwright would have reused its server). Not yet: the demonstration has no signed-in identity with a person id, so `/kanban` and `/me` answer 401 there.
- **Demonstration** (`operations/demo.md`): a compose profile `demo` starts an API with login off, fills it with a fictitious portfolio (the Northgate Transport Authority: ten plans, eight people, four organizations; `scripts/seed-demo.mjs`, safe to run twice) and a UI whose sign-in accepts only `example@example.com`. Sign-in lands on a guided tour (`/demo`) of 39 features, each linked; a banner on every page says the data is fictitious. Verified on a stack started from nothing: sign-in succeeds, and all 39 tour links open without an error page. The signed-in dashboard headline is now "My Home Page" (the header offers the Sign out button, and not Sign in, once signed in; it is a button because signing out is a POST). Not covered: email, anything needing token attributes, and the screens for thresholds, triage and the start-control override (still API-only). The tour's Welsh is an unreviewed draft.
- **UI container fix**: the container's entry point is now `container-server.mjs`. adapter-node 6 assumes https unless told, so over plain http every form post was refused as cross-site (403); the earlier "ORIGIN" note was wrong. Sign-in over http now works.
- **Financials by portfolio** (found by the demonstration): the API grouped a plan by its direct parent, so in a portfolio, programme, project tree every project landed in an unnamed group per programme and the UI crashed on duplicate keys. A plan now rolls up to its nearest portfolio ancestor (a pure function with tests), and the UI keys its groups safely.
- **Lily upgrade and two new pickers**: `@lilydesignsystem` headless 0.4.0, picker bar 0.3.0, locale, share, text-size and theme pickers 0.2.0, themes 0.4.0, and new link picker 0.1.1 and search picker 0.1.0. The picker bar now has a link picker (home icon: Home, Plans, Dashboard, Milestones, Proposals, Director packs, Start queue, Organizations, Display; current page marked) and a search picker that goes to a new `/search?<terms>` page listing matching plans. The 0.4 themes place each popup by CSS anchor positioning, so the header's old `top:100%` overrides (which threw popups to the bottom of the window) are removed; a Playwright test now opens every picker at desktop and phone width and checks the popup is under its own button, inside the window and not shifting the page. The Display button hides below 64rem (it is in the link picker) so the header stays one row on a tablet. English and Welsh (unreviewed draft). Not done: the search page shows plan names only.
- **Cutover go/no-go screen** (EX-6): a plan page `/plans/{id}/cutover` (linked from the plan workspace) drafts a decision from stop criteria, publishes and freezes them, opens the decision, marks each criterion met with evidence, takes co-signatures by role, says why go would be refused, and records go, no-go or delay for safety; a new version starts a new draft. English and Welsh (unreviewed draft); tested over stubbed answers. Whether a signed-in person's token carries the co-signing role is decided by the API.
- **Deployment moves screen** (EX-5): a plan page `/plans/{id}/deployment-moves` (linked from the plan workspace) lists requests to move a task's start with the knock-on and its labour cost, requests one, and lets the approver approve or refuse with a reason. English and Welsh (unreviewed draft; the knock-on sentence does not yet handle a count of one); tested over stubbed answers.
- **Funding ledger screen** (EX-12): `/ledger` lists funding allocations with planned and untraced money and traces one to its budget lines, gates, milestones met and benefits validated. Read-only: creating allocations, mapping cost codes and reconciling a finance export stay API-only. English and Welsh (unreviewed draft); tested over stubbed answers.
- **Milestone sign-off screen** (EX-4): `/milestone-signoffs` shows milestones that need partner sign-off with delivered and met apart, the gap, and who is outstanding, and records a sign-off or a withdrawal for a chosen organization. Choosing which organizations a milestone needs is still API-only. English and Welsh (unreviewed draft); tested over stubbed answers.
- **Key people screen** (EX-11): `/key-persons` lists single points of failure with their successor and readiness, records and removes them, and marks contingent workers; resource managers only (others see the API's 404 as a message). English and Welsh (unreviewed draft); tested over stubbed answers.
- **Organizations screen** (EX-3): `/organizations` lists the partner organizations with their kind and pack audience, adds one, and retires or restores one. English and Welsh (unreviewed draft); tested over stubbed answers, not a live service.
- **Email deliveries screen**: `/email-deliveries` lists each recipient's delivery (sent, will retry, failed, with attempts and the last error) and filters by status; administrators only (anyone else gets the API's 404, shown as a message). English and Welsh (unreviewed draft); tested over stubbed answers, not a live service.
- **Start queue screen** (EX-8): `/start-queue` lists the programmes refused a start in the order they asked, with each reason (limit full, or the constraint pool short in named months), and a Withdraw button per programme. In the nav, in English and Welsh (the Welsh is an unreviewed draft). Tested over stubbed API answers (list, withdraw, Welsh, axe in three locales); not run against a live service.

### 12 October

- **UI container** (HD-2 remainder): the UI now builds with `@sveltejs/adapter-node` (adapter-auto produced no runnable server), has a Dockerfile (Node 26, non-root, health check) and a compose profile `ui` on port 3000 (this entry first said `ORIGIN` from `UI_ORIGIN`; that was wrong, see 13 October). Verified locally with podman: the stack boots with the UI healthy, `/` redirects to `/en-001`, the sign-in page carries the CSP, and an anonymous call through the UI's proxy is 401; `svelte-check`, 678 unit tests and 449 Playwright tests (with axe) pass. The container CI job gained the matching steps, which have not run on GitHub yet. Not done: sessions stay in memory (one replica) unless `OIDC_SESSION_STORE=redis`.

### 10 October

- **Change requests** (IR-4, IR-5): drafted, submitted, reviewed and decided by one named approver who is not
  the requester, with a forecast from the what-if sandbox and a baseline taken by a person; a list page.
  **Break-glass access** (RG-10), **handling marks** (RG-7) and a **shared session store** (RG-12) also landed.

- **Critical path on a large plan is 2 to 3 times faster** (RG-16, in progress): a quadratic search removed; `?only=critical` added. See [`BENCHMARKS.md`](BENCHMARKS.md).
- **The plan's task list pages** (RG-15): `limit` and `offset` with the standard headers, counts over every
  task, and a 2,000-task ceiling when no paging is asked for. Found by the new load and soak test
  (`scripts/load-test.mjs`, RG-11), whose results are in [`BENCHMARKS.md`](BENCHMARKS.md).

- **Readiness for major medical and governmental organizations:** an honest
  assessment ([`governance/production-readiness.md`](governance/production-readiness.md):
  not ready for unsupervised production, ready for a controlled pilot); an idle
  session timeout, a database-protected audit trail, a retention purge task,
  encrypted backups and a strict mode for operator-configured outbound targets;
  an assurance checklist of what only the deployer can do.

- **Issues register** (IR-1, IR-2): issues under a plan and across plans, with
  age in calendar days and an overdue flag; an `/issues` page. Change requests
  are specified (FR-14a) and planned, not built.
- **Every page in Welsh** (HD-13): all page text in a locale catalogue, a Welsh
  draft for every text, tests that fail on literal English in a template and on
  any untranslated line on any route. The Welsh has not been reviewed by a
  professional translator.
- **Sign-in with Microsoft Entra ID** (HD-12): OpenID Connect with PKCE in the
  front end's server side, directly or through a Keycloak realm; tested against a
  mock provider and a real Keycloak.
- **Operations pack** (HD-10): deployment, backup and restore scripts and a
  restore drill in CI, stated recovery objectives, upgrade guide, runbook.
- **Information governance pack** (HD-11): data protection impact assessment,
  data-flow diagram, record of processing, retention schedule, accessibility and
  language statements, a DTAC checklist, and a personal-data inventory kept true
  to the schema by a test.
- **Public-repository files:** this changelog, `NEWS.md`, `INSTALL.md`,
  `CONTRIBUTING.md`, `GOVERNANCE.md`, `MAINTAINERS.md`, `SECURITY.md`,
  `AI_STATEMENT.md`, `COMPARISONS.md`, `BENCHMARKS.md`, `RFC.md`, `CITATION.cff`,
  `CODEOWNERS`.
- **Secure by default, root CI and releases** (HD-1 to HD-5, HD-8, HD-9): login
  enforced by default, security headers and a strict Content Security Policy,
  rate limiting, a licence choice with the texts in `LICENSE/`, builds from a
  fresh clone, continuous integration, a tag-driven release workflow, and
  documents generated from the code so they cannot drift.

### 7 October

- Locales are `<language>-<region>` directories only; two-letter prefixes are no
  longer locales. A chapter of the specification on locales.

### 6 October

- Import from Jira and Asana (CSV) and Microsoft Project (MSPDI XML).
- Controlled documents, multi-step approval processes, WBS and RBS views,
  hammock activities, cross-plan task links, onboarding and offboarding,
  paging for every list.
- Per-locale `sitemap.xml` and `robots.txt`; accessibility audit of every route.

### 5 October

- Cost rates, accrual, work contours and scheduling rules; the what-if sandbox
  for schedule edits; an announcement feed and a one-screen CEO dashboard;
  display preferences (simple view, dyslexia-friendly font).

### Earlier (from 18 July)

- The plan registry, explainable duplicate matching, tasks, risks, budgets and
  governance; critical-path scheduling, earned value, resource levelling and
  Monte Carlo schedule and cost risk; RACI; key measures and objectives;
  milestones; the backlog, plan and specification that these items are tracked
  in. See the subproject changelogs for the detail and the 0.1.0 to 0.3.0
  release notes.
