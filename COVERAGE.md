# Test coverage

How much of the service workspace's code the tests run, measured with
[cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov), and where tests are most needed. The numbers come from real
runs; what was not measured is said. **Per-crate Rust line floors are enforced in CI toward the 99% aim (OQ-28,
AU-156):** `domain` 99.48%, `datetime` 99.21%, `migration` 99.71%, `service` 97.56% (from CI run `51865435902` on
`af72bb8b`, 2026-12-26: **98.21%** overall, 114,369 of 116,458 lines across 370 files). Floors can only rise.

**Re-measured with cargo-llvm-cov (2026-12-01), `llvm-cov.sh --db`: 98.00% of lines (100,619 of 102,676 across 357 files; 96.95% functions, 94.92% regions): domain 99.15% (29,366 of 29,617), datetime 99.16% (2,369 of 2,389), migration 99.70% (330 of 331), service 97.46% (68,554 of 70,339).** Previous cargo-llvm-cov baseline (2026-11-29): 95.96% (96,418 of 100,477: domain 98.88%, datetime 97.69%, migration 97.89%, service 94.64%). Every file in the workspace now exceeds 82% line coverage; of the 2,057 uncovered lines in `llvm-cov-report.json`, 452 are LLVM macro/multi-line region artefacts with no zero-hit line in `lcov.info`, 139 are inside inline `#[cfg(test)]` modules (including `#[ignore]`d timing benchmarks and failure-branch panics), and the remaining 1,466 production zero-hit lines are predominantly `App::start` server-bind and relay loops, mid-handler database-disconnect/overflow/join error guards, and `tracing::warn!`/`error!` failure paths. No threshold was added, and `llvm-cov.sh`'s `IGNORE` regex was not widened. The historical figures below were measured with cargo-tarpaulin and its denominator; the two tools count lines a little differently, so they are not directly comparable.

## What is measured, and how

| | |
|---|---|
| Tool | cargo-llvm-cov 0.9.1, installed with `cargo install cargo-llvm-cov --version 0.9.1 --locked` (it replaced cargo-tarpaulin) |
| Code | the service workspace (`project-portfolio-management-service-with-rust`): the service, the domain, datetime and migration crates. The matcher is not measured; the web UI's unit tests are, below |
| Metric | line coverage: lines run at least once over lines that can run |
| Engine | LLVM source-based coverage (`-C instrument-coverage`), on macOS and Linux alike |
| Configuration | [`llvm-cov.sh`](project-portfolio-management-service-with-rust/llvm-cov.sh) (no database), and `llvm-cov.sh --db` (the database suites too) |
| Reports | `target/coverage/` in the service directory (ignored): `html/index.html`, `lcov.info`, `llvm-cov-report.json` |
| Summary | `python3 scripts/coverage-summary.py [--least N] [--crate NAME] [--markdown]`, totals by crate from the JSON report |

```bash
cd project-portfolio-management-service-with-rust
make coverage        # unit tests and the database-free integration tests (cargo test --workspace --lib; --test main)
make coverage-db     # the same and both database suites; needs Postgres and DB_URL (use a throwaway database)
```

Each run of `llvm-cov.sh` adds to one profile, and `cargo llvm-cov report` merges them into one report: the unit tests
(`--workspace --lib`), the integration binary without a database (`--test main`), and with `--db` the
request suites (`requests:: --ignored --test-threads=1`) and every other database suite (`--ignored
--test-threads=1 --skip requests:: --skip load_test::`), exactly as CI's `api-db` job splits them.

**Why LLVM and not ptrace on Linux.** macOS has only the LLVM engine, and using it on Linux too keeps the local and CI
figures comparable. More to the point, the suites that change process-wide state run each test in a child process
of the test binary (`axa_test::own_process!`, wrapped in `tests/main.rs`): LLVM's runtime writes a profile from every process (`%m-%p`), while
ptrace sees a child only with `--follow-exec`, and slower.

**Left out of the denominator** (each with its reason in `llvm-cov.sh`): integration-test code (`tests/`,
`domain/tests/`), the Criterion benches, the cargo-fuzz targets, `migration/build.rs`, the generated
`src/openapi_bodies.rs`, the four unit-test modules kept in files of their own (`src/auth/tests.rs`,
`src/auth/area_tests.rs`, `src/tba/tests.rs`, `src/datetime/golden.rs`) and anything under `target/`. Test functions
inside a source file are left out by `llvm-cov.sh`'s exclusion regex. A test, `tests/coverage_config.rs`, keeps the two files'
exclusion lists identical and refuses an exclusion that names nothing.

**Not measured:** the `keycloak` and `fluvio` features (built with default features only, so their code is not
compiled); the `keycloak_container` and `fluvio_relay` suites (they need Podman or a broker); `load_test` (it needs a
running service); doctests; branch coverage (not enabled).

## The web UI's unit tests (measured 2026-12-25)

`pnpm run test:coverage` in `project-portfolio-management-ui-with-svelte` runs the unit tests with Vitest's own tool (`@vitest/coverage-v8`) and counts every
`.ts` and `.svelte` file under `src`, also one that no test loads. The report is `coverage/index.html` there (ignored by Git).

| Part | Lines run by the unit tests |
|---|---|
| All | 30.36% (8,824 of 29,064) |
| TypeScript modules | 95.57% (8,031 of 8,403) |
| Components | 12.05% (712 of 5,907) |
| Pages and layouts | 0.55% (81 of 14,754) |

Pages and components are tested in a browser by Playwright, whose runs are **not** in these figures, so the figure for all does not say how much of the UI is
tested. CI does not run this command, and no threshold is set. `client-queries.test.ts` calls every method of the API client
and compares the request with the service's document, so 723 of the 725 lines of `src/lib/api/ppm.ts` are run; what the methods make of an answer is mostly not checked there.

## Mobile apps (AU-156b, measured locally 2026-12-29)

The [Mobile workflow](.github/workflows/mobile.yml) writes a line coverage table to each job summary.
Each total divides the sum of covered lines by the sum of executable lines. The suites overlap and
compile different code, so there is no combined mobile percentage. Execution alone cannot show
whether a test checked the result. There is no percentage floor.

| Suite | Covered / executable by module | Total |
|---|---|---:|
| Swift package on macOS | PortfolioAPI 431 / 482, PortfolioAuth 366 / 407, PortfolioStub 183 / 201, PortfolioUI 653 / 2,848 | 1,633 / 3,938 (41.47%) |
| iOS simulator UI tests | PortfolioUI 2,437 / 2,866, PortfolioMobile 21 / 21 | 2,458 / 2,887 (85.14%) |
| Android debug unit tests | api 200 / 213, auth 199 / 218, app 1,015 / 1,140 | 1,414 / 1,571 (90.01%) |

The [report reader](scripts/mobile-coverage.py) counts production source files in the checkout.
It excludes test code, generated files and Lily. SwiftPM's LLVM report covers PortfolioKit on macOS,
where the UIKit-only `AppDelegate.swift` is excluded. Xcode's simulator UI tests exercise the app with its stub service.
Xcode 27.2 reports only the app entry point and `PortfolioUI` from production sources in this suite.
The separate simulator run of the package tests is outside both measurements. Android uses each
module's own JaCoCo source line counters, including Robolectric in `app`. Neither platform includes
physical device runs. Missing source records, invalid counts and modules with no hits fail the reporting step.

To reproduce from the repository root with the [mobile prerequisites](AGENTS.md#gates) and Lily installed,
use a fresh result bundle path for each Xcode run.

```bash
set -e
(
  cd project-portfolio-management-mobile-app-with-swift/PortfolioKit
  swift test --enable-code-coverage
  python3 ../../scripts/mobile-coverage.py swift "$(swift test --show-codecov-path)"
)
(
  cd project-portfolio-management-mobile-app-with-swift
  results="$(mktemp -d)"
  xcodebuild -project PortfolioMobile.xcodeproj -scheme PortfolioMobile \
    -destination 'platform=iOS Simulator,name=iPhone 18 Pro,OS=27.2' \
    -enableCodeCoverage YES -resultBundlePath "$results/ui-tests.xcresult" test
  xcrun xccov view --report --json "$results/ui-tests.xcresult" > "$results/ios-lines.json"
  python3 ../scripts/mobile-coverage.py simulator "$results/ios-lines.json"
)
(
  cd project-portfolio-management-mobile-app-with-kotlin
  ./gradlew -PppmCoverage createDebugUnitTestCoverageReport
  python3 ../scripts/mobile-coverage.py android
)
```

## Baseline (measured 2026-11-18)

### Measurement after the first coverage tests (2026-11-26)

`make coverage-db` on a throwaway Postgres 18, after the tests in
`tests/requests/coverage_gaps.rs` and one unit test for phonetic search: **95.03% (51,139 of 53,816 lines)**: domain
98.12%, datetime 98.03%, migration 95.24%, service 94.07%. It exited 0; every runner passed. The margin over 95% is
**14 lines** (51,126 are needed), so a few lines of new code without tests would take it back under. The run before the
tests measured 94.39% (50,796 of 53,816), the same denominator.

What the 22 new request tests and the one unit test reach: component rename, skill-pool update, control withdrawal,
allocation removal, the grouped budget report as CSV, programme threshold removal, scorecard KPI replacement, the merge
entries in the executive decision feed and the auditor findings, the bulk import and export refusals and filters, bulk
task edit clearing and refusals, the ledger's allocation and cost-code refusals, rate-table, rate and task-cost
refusals, the roadmap change-set preview's problems, budget-baseline refusals, the de-escalation tracker's refusals, the
onboarding template, case and item refusals, the idea refusals, scheduled-action list filters, and review and
notification validation. Most of these are refusal branches (a 422 or 409 naming the field), not new behaviour.

**Not done:** the measurement is local (macOS, LLVM engine); CI's `coverage` job on Linux has since run it (see "In CI"). The largest uncovered blocks are still the spawn loops and shutdown paths (`relay.rs`,
`scheduler.rs`, `webhooks.rs`, `app.rs`), MSPDI import notes, `processes.rs` failure paths and the error arms of
`bulk.rs`. No threshold was added.

### Work-in-progress measurement (2026-11-20)

The latest complete database trace map (`make coverage-db`, 2026-11-20, after commit `19cb59c7`) measures
**94.38% (50,342 of 53,340 lines)**: domain 98.23%, datetime 98.20%, migration 95.32%, service 93.18%. Every runner
passed: 8 migration, 27 datetime, 865 domain (one intentional ignore), 474 service-unit, 27 database-free
integration, 242 request and 95 other database tests. Tarpaulin exited 0. At this denominator, strictly exceeding 95%
needs 332 more covered lines. The detailed 2026-11-18 baseline below remains the last per-crate summary with timings.

**Correction.** An earlier run here reported `Test failed during run` and blamed a test that runs a failing child
process. The cause was the licence-file test failing on a checkout with agent worktrees under `.claude/worktrees/`,
and a run with a failing test drops that run's coverage, so every hit from the database-free integration tests was
lost. That test now lists what git would commit (`19cb59c7`), and the run exits 0. No threshold was added.

| | |
|---|---|
| Machine | Apple M4 Max (16 cores), macOS 27.2.1, shared with other sessions' builds (one-minute load 6 to 18) |
| Toolchain | rustc 1.100.0, debug profile with coverage instrumentation |
| Code | commit `508f60bc` plus this change |
| Database | PostgreSQL 18.6, a throwaway database created for the run and dropped after |
| Time | `make coverage`: 4 minutes, the instrumented build included; `make coverage-db` straight after: 9 minutes 46 seconds (the build reused; the request suites 343 s and the other database suites 166 s of it) |
| Tests | 455 + 17 + 849 + 7 unit tests, 26 database-free integration tests, 232 request tests, 92 other database tests: all passed |

| Crate | Without a database | With the database suites |
|---|---|---|
| domain (`domain/src`, 122 files) | 94.1% (10,795 of 11,470 lines) | **96.3%** (11,044 of 11,470) |
| datetime (`datetime/src`) | 72.3% (805 of 1,114) | **73.8%** (822 of 1,114) |
| migration (`migration/src`) | 19.3% (33 of 171) | **88.3%** (151 of 171) |
| service (`src`, 409 files) | 15.5% (6,295 of 40,517) | **91.2%** (36,951 of 40,517) |
| of which `src/controllers` (143 files) | 3.8% (1,247 of 33,013) | **92.0%** (30,376 of 33,013) |
| **All** | **33.7%** (17,928 of 53,272) | **91.9%** (48,968 of 53,272) |

How to read it:

- **The domain crate is tested by its own unit tests**: 94% without a database, and the database suites add only two
  points. Its largest modules: `openapi_more` 99.8% (1,995 lines), `mspdi` 90.6% (435), `tracker_import` 95.3% (424),
  `schedule_health` 99.5% (387), `cpm` 97.4% (346), `dhcw_import` 85.8% (260), `director_pack_text` 74.1% (247),
  `leveling` 92.7% (247), `bulk` 90.9% (208), `public_roadmap` 96.6% (176), `sandbox` 94.9% (176), `schedule_risk`
  90.3% (175).
- **The service is tested through its database suites.** Without them the controllers are at 3.8%: the handlers run
  only behind a real request. That is why the CI job runs both database suites, and why a figure from `make
  coverage` alone says nothing about the controllers.
- **The datetime crate is the least covered**, at 74%: `weekday.rs` 15%, `error.rs` 40%, `schema.rs` 50%,
  `duration.rs` 62%, `instant.rs` 63%, `zone.rs` 64%. What is missed was not examined line by line; much of it
  appears to be the chrono-compatible API kept for completeness (methods no caller uses yet, such as `Weekday`'s
  `succ` and `pred`), and the crate's own unit tests cover less than the service's tests do.
- A line counts once it runs; it says nothing about whether a test checks its result. Mutation testing
  ([`BENCHMARKS.md`](BENCHMARKS.md#mutation-testing-measured-2026-11-17)) is the measure of that. The changed
  lines of the domain crate have it in CI since 12 December 2026, and every mutant was run once that day, in parts; the
  weekly run of every mutant had not run yet on 23 December. The controllers do not have it, as their tests need PostgreSQL.

## Where tests are most needed

**The ten least-covered domain modules** (with the database suites; modules of any size):

| Module | Covered | Lines | Coverage |
|---|---|---|---|
| `domain/src/director_pack_text.rs` | 183 | 247 | 74.1% |
| `domain/src/validation.rs` | 93 | 111 | 83.8% |
| `domain/src/dhcw_import.rs` | 223 | 260 | 85.8% |
| `domain/src/joint_risk.rs` | 96 | 110 | 87.3% |
| `domain/src/extract.rs` | 68 | 76 | 89.5% |
| `domain/src/schedule_risk.rs` | 158 | 175 | 90.3% |
| `domain/src/deployment_moves.rs` | 19 | 21 | 90.5% |
| `domain/src/mspdi.rs` | 394 | 435 | 90.6% |
| `domain/src/bulk.rs` | 189 | 208 | 90.9% |
| `domain/src/ccpm_estimates.rs` | 50 | 55 | 90.9% |

Without the database suites the order differs (`director_pack_text` 60%, `start_control` 71%, `ccpm_estimates` 80%,
`deployment_moves` 81%, `tz` 81%, `scheduling_rules` 81%, `effort` 82%, `validation` 82%, `approvals` 83%,
`register_completeness` 85%): those modules are exercised by the request tests more than by their own unit tests.

**Service controllers no test reaches:** none. With the database suites every one of the 143 controller files has
lines covered. Without them six have none at all (`engineering/agile.rs`, `engineering/devops.rs`,
`engineering/estate.rs`, `visibility/allocations.rs`, `visibility/dashboard.rs`, `visibility/milestones.rs`), and
the rest are reached only through their inline unit tests and route registration. The least-covered controllers with
the database suites:

| Controller | Covered | Lines | Coverage |
|---|---|---|---|
| `src/controllers/docs.rs` | 6 | 10 | 60.0% |
| `src/controllers/automation.rs` | 465 | 678 | 68.6% |
| `src/controllers/components.rs` | 87 | 118 | 73.7% |
| `src/controllers/canvas.rs` | 202 | 258 | 78.3% |
| `src/controllers/roadmap_publish.rs` | 173 | 215 | 80.5% |
| `src/controllers/leveling.rs` | 155 | 190 | 81.6% |
| `src/controllers/task_bulk.rs` | 215 | 263 | 81.7% |
| `src/controllers/collaboration.rs` | 307 | 374 | 82.1% |
| `src/controllers/ledger.rs` | 243 | 293 | 82.9% |
| `src/controllers/sinks.rs` | 182 | 219 | 83.1% |

**Outside the controllers**, the service's least-covered modules of 20 lines or more: `scheduler.rs` 24%,
`auth/policy.rs` 37%, `relay.rs` 42%, `tasks/search.rs` 44%, `email.rs` 59%, `tba/constraints.rs` 62%,
`streaming.rs` 63%, `webhooks.rs` 64%, `app.rs` 65%, `cache.rs` 66%. Two files have no line run at all:
`src/bin/main.rs` (6 lines, the binary's entry point) and `src/workers/downloader.rs` (3 lines).

None of these tests were written in this change.

## In CI

The `coverage` job in [`ci.yml`](.github/workflows/ci.yml) runs `./llvm-cov.sh --db` on Ubuntu against a PostgreSQL 19 service container (as `api-db` does), prints the totals by
crate and the least-covered files, writes them to the job summary, and uploads `target/coverage/` as the
`coverage-api` artifact (30 days), and fails if any crate drops below its floor (`--check-floors`, below).

It runs on every push and pull request, beside the other jobs, rather than weekly: locally the full run took under
ten minutes after the build, and CI's longest jobs (the UI and the database suites) already set the wall-clock time, so a
coverage job in parallel adds runner time but not waiting. Since OQ-28 (2026-12-25), it **is** part of `ci-ok`, and
`scripts/coverage-summary.py --check-floors` fails if any Rust crate drops below its last measured CI figure (rounded
to two decimal places; aim 99.0%):

| Crate | Floor | Aim | Baseline (CI run `51865435902`, 2026-12-26) |
| --- | --- | --- | --- |
| `domain` | 99.48% | 99.0% | 99.48% (36,496 / 36,687 lines in 122 files) |
| `datetime` | 99.21% | 99.0% | 99.21% (2,374 / 2,393 lines in 10 files) |
| `migration` | 99.71% | 99.0% | 99.71% (347 / 348 lines in 1 file) |
| `service` | 97.56% | 99.0% | 97.56% (75,152 / 77,030 lines in 237 files) |
| **all** | — | 99.0% | 98.21% (114,369 / 116,458 lines in 370 files) |

Earlier CI figure (2026-12-18, run 50371537169, 23 minutes): 98.06% of lines (107,151 of 109,276): domain 99.40%,
datetime 99.21%, migration 99.71%, service 97.39%.
